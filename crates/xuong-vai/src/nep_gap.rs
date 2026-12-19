//! Đỉnh áo ở vùng thân TỰ CHỒNG / CHẠM (nếp gập LBS khi khớp gập sâu, hai phần thân áp nhau) cho
//! `day_ao::DayAoNhanh` (VAI-2.7). Đi bộ chỉ cho cực tiểu CỤC BỘ trên một tấm thân: đỉnh đẩy ra khỏi tấm này có
//! thể vẫn nằm trong tấm kia. Chỉ những đỉnh mà `OThan::an_toan` không chứng nhận được mới vào đây (số ít):
//! tìm tam giác gần nhất CHÍNH XÁC (cây hộp bao), đẩy ra `offset` theo hướng ra ngoài tại điểm gần nhất, lặp — tương
//! đương chiếu luân phiên lên các nửa không gian "cách mỗi tấm ≥ offset", hội tụ về vùng ngoài chung (khe nếp).

use crate::kieu::Vec3;
use crate::than_khung::ThanKhung;

/// Số lượt đẩy chính xác tối đa mỗi đỉnh mỗi khung.
pub const LUOT_CHINH_XAC: usize = 12;
/// kc ≥ offset·(1 − DUNG_SAI_TUONG_DOI) coi là đủ (sai số làm tròn sau một lượt đẩy).
pub const DUNG_SAI_TUONG_DOI: f32 = 1e-3;

/// Bộ nhớ của `DayAoNhanh`: thân khung riêng (cho `day` tự chuẩn bị; `day_voi` dùng thân khung chung) + bộ đệm.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NhoDay {
    pub than: ThanKhung,
    /// Số luồng dùng khi đủ đỉnh áo (≤ `day_nhanh::LUONG_TOI_DA`).
    pub so_luong: usize,
    /// kc đi bộ và cờ mỗi đỉnh áo của khung đang xử lý (pha 1 → pha 2 của `day_nhanh`).
    pub kc: Vec<f32>,
    pub co: Vec<u8>,
}

/// Đẩy chính xác một đỉnh `p` (đi bộ cho kc `d` tới tam giác `*t`). Mỗi lượt: tam giác gần nhất chính xác; thiếu
/// → thêm ràng buộc nửa không gian h·x ≥ h·q + s·offset (h = hướng ra tại điểm gần q) rồi lấy điểm GẦN p NHẤT thoả
/// mọi ràng buộc đã gặp (`chieu_giao`) — giải đúng nếp gập hình nêm (chiếu luân phiên ở đó hội tụ rất chậm). Khe
/// giữa hai tấm gần song song hẹp hơn 2·offset: lời giải với s = 1 nằm rất xa → hạ s (chia đôi, ≥ `S_NHO_NHAT`)
/// tới khi dời ≤ giới hạn (2 × lần đẩy đơn lớn nhất + offset) — đỉnh nằm giữa khe, NGOÀI cả hai tấm. Trả (điểm
/// mới, còn thiếu không). Cập nhật `*t` = tam giác gần nhất cuối cùng.
pub fn day_chinh_xac(p: Vec3, d: f32, t: &mut u32, than: &ThanKhung, dinh: &[Vec3], tam: &[[u32; 3]], offset: f32)
    -> (Vec3, bool) {
    let (mut x, mut r) = (p, d.abs().max(offset) * (1.0 + 1e-3) + 1e-6);
    let mut mp = [(Vec3::ZERO, 0.0f32); RANG_BUOC_TOI_DA];
    let (mut so, mut s, mut don) = (0, 1.0f32, 0.0f32);
    // Vị trí tốt nhất đã đo (kc lớn nhất) — trả về nếu hết lượt mà chưa đạt.
    let mut tot = (f32::NEG_INFINITY, p, *t);
    for lan in 0..=LUOT_CHINH_XAC {
        let Some((kc, q, bi)) = than.o.gan_nhat(x, r, dinh, tam, &than.mat) else {
            *t = tot.2;
            return (tot.1, true);
        };
        if kc > tot.0 {
            tot = (kc, x, bi);
        }
        let du = s * offset * (1.0 - DUNG_SAI_TUONG_DOI);
        if (kc >= du && kc > 0.0) || lan == LUOT_CHINH_XAC {
            *t = tot.2;
            return (tot.1, tot.0 < offset * (1.0 - DUNG_SAI_TUONG_DOI));
        }
        let v = x - q;
        let l = v.length();
        let h = if l > 1e-9 { v * (kc.signum() / l) } else { than.mat[bi as usize].n };
        if h == Vec3::ZERO || !h.is_finite() {
            *t = tot.2;
            return (tot.1, true);
        }
        mp[so % RANG_BUOC_TOI_DA] = (h, h.dot(q));
        so += 1;
        let k = so.min(RANG_BUOC_TOI_DA);
        don = don.max(h.dot(q) + offset - h.dot(p));
        let gioi = 2.0 * don + offset;
        x = loop {
            let ds: [(Vec3, f32); RANG_BUOC_TOI_DA] = mp.map(|(n, b)| (n, b + s * offset));
            match chieu_giao(p, &ds[..k]) {
                Some(y) if (y - p).length() <= gioi => break y,
                _ if s > S_NHO_NHAT => s *= 0.5,
                _ => break q + s * offset * h,
            }
        };
        r = (x - q).length() * (1.0 + 1e-3) + 1e-6;
    }
    *t = tot.2;
    (tot.1, true)
}

/// Hệ số offset nhỏ nhất khi hạ cho khe hẹp (offset·S_NHO_NHAT ≈ 0.04 mm với offset 5 mm).
pub const S_NHO_NHAT: f32 = 1.0 / 128.0;

/// Số ràng buộc nửa không gian giữ lại (mới nhất).
pub const RANG_BUOC_TOI_DA: usize = 4;

/// Điểm gần `p` nhất thoả mọi n·x ≥ b (n đơn vị, ≤ 4 ràng buộc): duyệt tập hoạt động ≤ 3 mặt (KKT: nhân tử ≥ 0,
/// thoả mọi ràng buộc). None: không tập nào hợp lệ (suy biến).
pub fn chieu_giao(p: Vec3, mp: &[(Vec3, f32)]) -> Option<Vec3> {
    let thoa = |x: Vec3| mp.iter().all(|&(n, b)| n.dot(x) >= b - 1e-7);
    if thoa(p) {
        return Some(p);
    }
    let mut tot: Option<(f32, Vec3)> = None;
    for mask in 1u32..(1 << mp.len()) {
        if mask.count_ones() > 3 {
            continue;
        }
        let s: Vec3Idx = chon(mask);
        let Some(x) = chieu_phang(p, mp, &s) else { continue };
        let l = (x - p).length_squared();
        if thoa(x) && tot.map_or(true, |(m, _)| l < m) {
            tot = Some((l, x));
        }
    }
    tot.map(|(_, x)| x)
}

/// Chỉ số các ràng buộc trong mặt nạ (≤ 3), `usize::MAX` = trống.
type Vec3Idx = [usize; 3];

fn chon(mask: u32) -> Vec3Idx {
    let mut s = [usize::MAX; 3];
    let mut k = 0;
    for i in 0..RANG_BUOC_TOI_DA {
        if mask & (1 << i) != 0 {
            s[k] = i;
            k += 1;
        }
    }
    s
}

/// Chiếu p lên giao các mặt phẳng n_i·x = b_i (i ∈ s): x = p + Σ λ_i n_i, G λ = b − N p (Cramer); cần λ ≥ 0.
fn chieu_phang(p: Vec3, mp: &[(Vec3, f32)], s: &Vec3Idx) -> Option<Vec3> {
    let k = s.iter().filter(|&&i| i != usize::MAX).count();
    let n = |a: usize| mp[s[a]].0;
    let r = |a: usize| mp[s[a]].1 - mp[s[a]].0.dot(p);
    let lam: [f32; 3] = match k {
        1 => [r(0), 0.0, 0.0],
        2 => {
            let g = n(0).dot(n(1));
            let det = 1.0 - g * g;
            if !(det > 1e-6) {
                return None;
            }
            [(r(0) - g * r(1)) / det, (r(1) - g * r(0)) / det, 0.0]
        }
        _ => {
            // G = [n_i·n_j]; λ = G⁻¹ r qua tích hỗn tạp (Cramer 3×3).
            let c = [0, 1, 2].map(|i| [0, 1, 2].map(|j| n(i).dot(n(j))));
            let m = |a: [f32; 3], b: [f32; 3], c3: [f32; 3]| Vec3::from(a).dot(Vec3::from(b).cross(Vec3::from(c3)));
            let det = m(c[0], c[1], c[2]);
            if !(det.abs() > 1e-6) {
                return None;
            }
            let rv = [r(0), r(1), r(2)];
            let cot = |j: usize| [0, 1, 2].map(|i| if i == j { rv } else { c[i] });
            [0, 1, 2].map(|j| { let q = cot(j); m(q[0], q[1], q[2]) / det })
        }
    };
    if lam[..k].iter().any(|&l| !(l >= -1e-9)) {
        return None;
    }
    Some((0..k).fold(p, |x, a| x + lam[a] * n(a)))
}
