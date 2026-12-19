//! Đo gia tốc khớp (sai phân bậc hai theo fps, vòng nếu lặp kín) và GAI = lỗi MỘT khung (phần dư nội suy, xem dưới).
//!
//! Gia tốc: a[f][b] = |p[f+1][b] − 2p[f][b] + p[f−1][b]| · fps² (m/s²), p = vị trí thế giới đầu xương.
//! - Clip lặp (`cd.lap`): f chạy 0..F, khung ngoài [0, F) lấy vòng qua mối nối, cộng/trừ dịch chu kỳ
//!   (`lap_kin::dich_chu_ky`, cho clip `tai_cho = false`). Clip không lặp: f chạy 1..F−1 (bỏ hai đầu).
//!
//! GAI (2026-12-11, sửa sau đợt kiểm 5 — bản "ngược chiều hai khung kề / gia tốc ở f±2" lọt gai 1–2 cm trên clip
//! thật vì nền là gia tốc của chính khớp). Đo trên các CHUỖI 3D (mét): vị trí mỗi điểm; với mỗi CẶP CỨNG (j, k)
//! (k trong `SO_LANG_GIENG` điểm gần j nhất ở khung 0, trung vị |khoảng cách − trung vị| < `CUNG_M`): véc-tơ
//! p_j − p_k (bỏ chuyển động chung của nhóm) và độ dài |p_j − p_k| (bất biến với chuyển động đúng ⇒ rất nhạy).
//! Mỗi chuỗi, mỗi khung f: CỬA 7 khung chứa f (lặp: f−3..f+3 lấy vòng; không lặp: kẹp trong [0, F) ⇒ hai đầu clip
//! thành ngoại suy một phía), khớp đa thức bậc ba bình phương tối thiểu qua 6 khung còn lại (bỏ f):
//! - e = min(|c[f] − đa thức(f)|, |c[f] − ngoại suy bậc hai từ 3 khung trái|, … phải) (mét): một khung lệch D ⇒
//!   e ≈ D; gãy vận tốc (góc) ở một phía ⇒ một phía ngoại suy khớp ⇒ e ≈ 0;
//! - ρ = √(Σ phần dư² / 2) của 6 khung đó (độ nhám cục bộ KHÔNG gồm f): cụm ≥ 3 khung lệch/gia tốc cao làm ρ lớn;
//! - thang = max(`SAN_GAI_M` (1 mm), `HE_SO_NHAM`·γ·ρ, `HE_SO_TRUNG_VI`·trung vị sạch_f e của chuỗi);
//!   γ = (e/ρ của t⁴ ở vị trí f trong cửa) / (e/ρ của t⁴ ở giữa cửa) — bù cho ngoại suy ở hai đầu;
//! - gai = max e / thang trên mọi chuỗi, mọi khung. Trơn bậc 4 → ≈ 1,27/`HE_SO_NHAM`; gai D trên khớp trơn →
//!   D / 1 mm (2 cm → 20). Không phụ thuộc fps (đơn vị mét). O(B·F·CUA²) + cặp cứng O(B·`SO_LANG_GIENG`·F·log F).
//! - Điểm đo: đầu mọi xương + "ngọn" mọi xương LÁ (đầu + trục Y·dài, dài < 1 mm → `DAI_LA_MAC_DINH`) — để gai
//!   chỉ ở xoay xương lá (ngón, mũi chân) cũng hiện (chỉ đường `do_gia_toc*`; ngọn không vào max/p95).
//! - max < `nguong::GIA_TOC_TOI_THIEU_GAI` (0,1 m/s²) hoặc ≤ `SAN_GIA_TOC` ⇒ gai = 0. Có vị trí/gia tốc NaN/vô
//!   cực ⇒ gai = +∞ (FAIL). Dưới `CUA` (7) khung → gai 0; dưới 3 khung → mọi số 0. `p95` chỉ để in.

use crate::kieu::{BoKhung, ChuyenDong, V3};
use crate::lap_kin::{dich_chu_ky, diem_vong};
use crate::nguong::GIA_TOC_TOI_THIEU_GAI;
use glam::{DMat4, DVec4};
use xuong_dong::xoay_tg::the_gioi_d;

/// Sàn nhiễu gia tốc (m/s²): max nhỏ hơn coi như clip đứng yên ⇒ gai 0.
pub const SAN_GIA_TOC: f64 = 1e-3;
/// Sàn tuyệt đối của thang gai (mét): khớp trơn, gai một khung D → gai = D / 1 mm.
pub const SAN_GAI_M: f64 = 1e-3;
/// Hệ số độ nhám cục bộ ρ trong thang gai.
pub const HE_SO_NHAM: f64 = 1.2;
/// Hệ số trung vị e của từng điểm trong thang gai (nhiễu đều, vd. clip nhập, không thành gai).
pub const HE_SO_TRUNG_VI: f64 = 2.0;
/// Số khung của cửa nội suy (f và 6 khung quanh).
pub const CUA: usize = 7;
/// Số điểm gần nhất (ở khung 0) được thử làm cặp cứng.
pub const SO_LANG_GIENG: usize = 6;
/// Ngưỡng "cứng" của một cặp: lệch tuyệt đối trung vị của khoảng cách (mét).
pub const CUNG_M: f64 = 1e-4;
/// Độ dài ngọn ảo của xương lá có `dai` < 1 mm (mét).
pub const DAI_LA_MAC_DINH: f64 = 0.05;

/// Vị trí thế giới đầu mọi xương, F·B phần tử (ô f·B + b) — FK f64 qua `the_gioi_d`.
pub fn vi_tri_khop(k: &BoKhung, cd: &ChuyenDong) -> Vec<V3> {
    let mut ra = Vec::with_capacity(cd.so_khung * k.so_xuong());
    for f in 0..cd.so_khung {
        ra.extend(the_gioi_d(k, cd, f).iter().map(|m| m.w_axis.truncate()));
    }
    ra
}

/// (vị trí đầu mọi xương F·B, ngọn xương lá F·L) trong MỘT lượt FK.
pub fn vi_tri_va_ngon_la(k: &BoKhung, cd: &ChuyenDong) -> (Vec<V3>, Vec<V3>) {
    let mut co_con = vec![false; k.so_xuong()];
    k.xuong.iter().filter_map(|x| x.cha).for_each(|c| co_con[c] = true);
    let la: Vec<(usize, f64)> = (0..k.so_xuong())
        .filter(|&i| !co_con[i])
        .map(|i| (i, if k.xuong[i].dai as f64 >= 1e-3 { k.xuong[i].dai as f64 } else { DAI_LA_MAC_DINH }))
        .collect();
    let (mut p, mut ngon) = (Vec::with_capacity(cd.so_khung * k.so_xuong()), Vec::with_capacity(cd.so_khung * la.len()));
    for f in 0..cd.so_khung {
        let m = the_gioi_d(k, cd, f);
        p.extend(m.iter().map(|m| m.w_axis.truncate()));
        ngon.extend(la.iter().map(|&(i, l)| m[i].w_axis.truncate() + m[i].y_axis.truncate() * l));
    }
    (p, ngon)
}

/// Gia tốc từng khớp × khung đã tính: ô (f − khung_dau)·B + b, đơn vị m/s². `d` = véc-tơ (cùng ô), `lap` = lấy
/// vòng. `p` (F·B, có thể rỗng — khi đó gai chỉ còn luật NaN) và `dich` dùng cho chỉ số gai.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GiaTocKhop {
    pub khung_dau: usize,
    pub so_xuong: usize,
    pub a: Vec<f64>,
    pub d: Vec<V3>,
    pub lap: bool,
    pub p: Vec<V3>,
    pub dich: V3,
}

/// Thống kê gia tốc: max (m/s²) tại (khớp, khung), p95, gai.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThongKeGiaToc {
    pub max: f64,
    pub khop: usize,
    pub khung: usize,
    pub p95: f64,
    pub gai: f64,
}

/// Lõi thuần: gia tốc mọi khớp từ mảng vị trí F·B, `fps`, `lap` (vòng qua mối nối với dịch `dich`).
pub fn gia_toc_mang(p: &[V3], so_xuong: usize, fps: f64, lap: bool, dich: V3) -> GiaTocKhop {
    let n = if so_xuong == 0 { 0 } else { p.len() / so_xuong };
    if n < 3 {
        return GiaTocKhop { khung_dau: 0, so_xuong, lap, ..Default::default() };
    }
    let (dau, cuoi) = if lap { (0, n) } else { (1, n - 1) };
    let mut d = Vec::with_capacity((cuoi - dau) * so_xuong);
    for f in dau..cuoi {
        let f = f as isize;
        for b in 0..so_xuong {
            let d2 = diem_vong(p, so_xuong, f + 1, b, dich) - 2.0 * diem_vong(p, so_xuong, f, b, dich)
                + diem_vong(p, so_xuong, f - 1, b, dich);
            d.push(d2 * (fps * fps));
        }
    }
    let a = d.iter().map(|v| v.length()).collect();
    GiaTocKhop { khung_dau: dau, so_xuong, a, d, lap, p: p[..n * so_xuong].to_vec(), dich }
}

/// Max (kèm khớp, khung), p95 hạng gần nhất, gai — xem doc đầu file.
pub fn thong_ke_gia_toc(g: &GiaTocKhop) -> ThongKeGiaToc {
    if g.a.is_empty() || g.so_xuong == 0 {
        return ThongKeGiaToc::default();
    }
    let (i_max, max) = g.a.iter().copied().enumerate().fold((0, 0.0), |m, (i, v)| if v > m.1 { (i, v) } else { m });
    let mut xep = g.a.clone();
    xep.sort_by(|x, y| x.total_cmp(y));
    let hang = ((0.95 * xep.len() as f64).ceil() as usize).clamp(1, xep.len());
    let p95 = xep[hang - 1];
    let gai = if g.a.iter().any(|x| !x.is_finite()) || g.p.iter().any(|v| !v.is_finite()) {
        f64::INFINITY
    } else if max <= SAN_GIA_TOC || max < GIA_TOC_TOI_THIEU_GAI {
        0.0
    } else {
        chi_so_gai(&g.p, g.so_xuong, g.lap, g.dich)
    };
    ThongKeGiaToc { max, khop: i_max % g.so_xuong, khung: g.khung_dau + i_max / g.so_xuong, p95, gai }
}

/// Mẫu cửa khi f ở vị trí `vt` (0..CUA): lệch 6 khung còn lại, trọng số dự đoán, ma trận phần dư (I − H), γ.
struct MauCua {
    lech: [isize; 6],
    w: [f64; 6],
    r: [[f64; 6]; 6],
    e_t4: f64,
    rho_t4: f64,
}

fn mau_cua(vt: usize) -> MauCua {
    let lech: [isize; 6] = std::array::from_fn(|j| if j < vt { j as isize - vt as isize } else { j as isize + 1 - vt as isize });
    let x: [DVec4; 6] = std::array::from_fn(|j| {
        let t = lech[j] as f64;
        DVec4::new(1.0, t, t * t, t * t * t)
    });
    let a = x.iter().fold(DMat4::ZERO, |m, v| m + DMat4::from_cols(*v * v.x, *v * v.y, *v * v.z, *v * v.w));
    let ai = a.inverse();
    let w = std::array::from_fn(|j| (ai * x[j]).x);
    let r = std::array::from_fn(|i| std::array::from_fn(|j| (i == j) as u8 as f64 - x[i].dot(ai * x[j])));
    let mut m = MauCua { lech, w, r, e_t4: 0.0, rho_t4: 0.0 };
    let y: [f64; 6] = std::array::from_fn(|j| (lech[j] as f64).powi(4));
    m.e_t4 = (0..6).map(|j| m.w[j] * y[j]).sum::<f64>().abs();
    m.rho_t4 = ((0..6).map(|i| (0..6).map(|j| m.r[i][j] * y[j]).sum::<f64>().powi(2)).sum::<f64>() / 2.0).sqrt();
    m
}

/// "Trung vị sạch": phần tử hạng (n − `CUA`)/2 của `v` (đổi thứ tự `v`) — trung vị của n khung sau khi bỏ `CUA`
/// khung lớn nhất (một gai làm bẩn e của chính nó và 6 khung quanh), để clip ngắn vẫn không bị một gai kéo thang lên.
fn trung_vi(v: &mut [f64]) -> f64 {
    if v.len() < CUA {
        return 0.0;
    }
    let k = (v.len() - CUA) / 2;
    *v.select_nth_unstable_by(k, |x, y| x.total_cmp(y)).1
}

/// Bộ mẫu cửa cho mọi vị trí của f trong cửa, kèm γ (đã chia cho γ giữa cửa).
struct BoMau {
    mau: Vec<MauCua>,
    gamma: Vec<f64>,
}

fn bo_mau() -> BoMau {
    let mau: Vec<MauCua> = (0..CUA).map(mau_cua).collect();
    let giua = mau[CUA / 2].e_t4 / mau[CUA / 2].rho_t4;
    let gamma = mau.iter().map(|m| m.e_t4 / m.rho_t4 / giua).collect();
    BoMau { mau, gamma }
}

/// Điểm gai lớn nhất của MỘT chuỗi `c` (n ≥ `CUA` khung, mét); lặp: lấy vòng, mỗi vòng cộng `dich`.
fn gai_chuoi(c: &[V3], lap: bool, dich: V3, bm: &BoMau, e: &mut [f64], th: &mut [f64], tam: &mut [f64]) -> f64 {
    let n = c.len();
    let at = |f: isize| c[f.rem_euclid(n as isize) as usize] + dich * f.div_euclid(n as isize) as f64;
    for f in 0..n {
        let vt = if lap { CUA / 2 } else { f - f.saturating_sub(CUA / 2).min(n - CUA) };
        let m = &bm.mau[vt];
        // Trừ c[f] trước cho đỡ triệt tiêu số lớn (đa thức có hằng số nên kết quả không đổi).
        let y: [V3; 6] = std::array::from_fn(|j| at(f as isize + m.lech[j]) - c[f]);
        e[f] = (0..6).map(|j| y[j] * m.w[j]).sum::<V3>().length();
        // Gãy vận tốc (góc) ở một phía: ngoại suy bậc hai từ phía kia khớp c[f] ⇒ không phải gai. Lấy min.
        let fi = f as isize;
        let trong = |x: isize| lap || (0..n as isize).contains(&x);
        for s in [-1isize, 1] {
            if trong(fi + 3 * s) {
                let ng = at(fi + s) * 3.0 - at(fi + 2 * s) * 3.0 + at(fi + 3 * s) - c[f];
                e[f] = e[f].min(ng.length());
            }
        }
        let rho2: f64 = (0..6).map(|i| (0..6).map(|j| y[j] * m.r[i][j]).sum::<V3>().length_squared()).sum();
        th[f] = HE_SO_NHAM * bm.gamma[vt] * (rho2 / 2.0).sqrt();
    }
    tam.copy_from_slice(e);
    let nen = (HE_SO_TRUNG_VI * trung_vi(tam)).max(SAN_GAI_M);
    (0..n).map(|f| e[f] / th[f].max(nen)).fold(0.0, f64::max)
}

/// Cặp điểm CỨNG (j < k): k thuộc `SO_LANG_GIENG` điểm gần j nhất ở khung 0 và khoảng cách |p_j − p_k| gần như
/// không đổi (lệch tuyệt đối trung vị quanh trung vị < `CUNG_M` — một khung gai không làm hỏng phép thử).
fn cap_cung(p: &[V3], nb: usize, n: usize) -> Vec<(usize, usize)> {
    let mut ra = Vec::new();
    let mut kc = vec![0.0; n];
    for j in 0..nb {
        let mut gan: Vec<(f64, usize)> = (0..nb).filter(|&k| k != j).map(|k| ((p[k] - p[j]).length_squared(), k)).collect();
        let m = SO_LANG_GIENG.min(gan.len());
        if m == 0 {
            continue;
        }
        gan.select_nth_unstable_by(m - 1, |x, y| x.0.total_cmp(&y.0));
        for &(_, k) in &gan[..m] {
            let (a, b) = (j.min(k), j.max(k));
            if ra.contains(&(a, b)) {
                continue;
            }
            kc.iter_mut().enumerate().for_each(|(f, x)| *x = (p[f * nb + a] - p[f * nb + b]).length());
            let giua = *kc.clone().select_nth_unstable_by(n / 2, |x, y| x.total_cmp(y)).1;
            kc.iter_mut().for_each(|x| *x = (*x - giua).abs());
            if *kc.select_nth_unstable_by(n / 2, |x, y| x.total_cmp(y)).1 < CUNG_M {
                ra.push((a, b));
            }
        }
    }
    ra
}

/// Chỉ số gai thuần trên mảng vị trí F·B (mét) — xem doc đầu file. NaN → +∞; dưới `CUA` khung → 0.
/// O(B·F·CUA²) cho vị trí + O(B·`SO_LANG_GIENG`·F·log F) cho cặp cứng.
pub fn chi_so_gai(p: &[V3], so_diem: usize, lap: bool, dich: V3) -> f64 {
    let n = if so_diem == 0 { 0 } else { p.len() / so_diem };
    if p.iter().any(|v| !v.is_finite()) {
        return f64::INFINITY;
    }
    if n < CUA {
        return 0.0;
    }
    let bm = bo_mau();
    let (mut e, mut th, mut tam, mut c) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![V3::ZERO; n]);
    let mut gai: f64 = 0.0;
    for b in 0..so_diem {
        c.iter_mut().enumerate().for_each(|(f, x)| *x = p[f * so_diem + b]);
        gai = gai.max(gai_chuoi(&c, lap, dich, &bm, &mut e, &mut th, &mut tam));
    }
    // Cặp cứng: véc-tơ tương đối (bỏ chuyển động chung của cả nhóm) và độ dài (bất biến với chuyển động đúng).
    for (j, k) in cap_cung(p, so_diem, n) {
        c.iter_mut().enumerate().for_each(|(f, x)| *x = p[f * so_diem + j] - p[f * so_diem + k]);
        gai = gai.max(gai_chuoi(&c, lap, V3::ZERO, &bm, &mut e, &mut th, &mut tam));
        c.iter_mut().for_each(|x| *x = V3::new(x.length(), 0.0, 0.0));
        gai = gai.max(gai_chuoi(&c, lap, V3::ZERO, &bm, &mut e, &mut th, &mut tam));
    }
    gai
}

/// Thống kê gia tốc đầy đủ của clip (FK f64, fps của clip); gai gồm cả ngọn xương lá.
pub fn do_gia_toc_chi_tiet(k: &BoKhung, cd: &ChuyenDong) -> ThongKeGiaToc {
    if cd.so_khung < 3 {
        return ThongKeGiaToc::default();
    }
    let (p, ngon) = vi_tri_va_ngon_la(k, cd);
    let b = k.so_xuong();
    let dich = if cd.lap { dich_chu_ky(cd, &p, b) } else { V3::ZERO };
    let mut t = thong_ke_gia_toc(&gia_toc_mang(&p, b, cd.fps as f64, cd.lap, dich));
    if t.gai.is_finite() && t.max > SAN_GIA_TOC && t.max >= GIA_TOC_TOI_THIEU_GAI && b > 0 {
        let so_la = ngon.len() / cd.so_khung;
        t.gai = t.gai.max(chi_so_gai(&ngon, so_la, cd.lap, dich));
    }
    t
}

/// (gia tốc lớn nhất m/s², gai). Dưới 3 khung → (0, 0).
pub fn do_gia_toc(k: &BoKhung, cd: &ChuyenDong) -> (f64, f64) {
    let t = do_gia_toc_chi_tiet(k, cd);
    (t.max, t.gai)
}
