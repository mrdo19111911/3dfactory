//! GIỚI HẠN GIÃN THEO DA cho mảnh ÔM (VAI-3.5/3.6): vải ôm thật không giãn hơn lớp da ngay dưới nó. Mỗi cạnh áo e có
//! độ dài trần L_e = l0_e · s_e · (1 + `bien`), s_e = tỉ số giãn da thân dọc hướng cạnh tại tam giác thân gần trung
//! điểm cạnh lúc nghỉ (cùng định nghĩa "cùng chỗ, cùng hướng" của `gian_vuot::ti_so_da`). Ràng buộc MỘT PHÍA: chỉ rút
//! cạnh dài hơn trần (vải co/nhăn thì tự do). Phần này chỉ lo dữ liệu cạnh + lượt rút; vòng rút ↔ đẩy và khởi động ấm
//! nằm ở `bam_om` (đường sản phẩm "bám da mảnh ôm một khung").
//! Lý do (đo `tests/vua_goc.rs`): vượt thân của mảnh ôm đến từ (1) da co mạnh ở nếp (háng, nách, cổ: −35…−63 %) mà
//! vải bám tam giác khác không co theo; (2) bước đẩy xô đỉnh ra khỏi đùi tự chồng vào bụng khi squat (×35).
//! Tính nhanh tỉ số da: lúc dựng tính sẵn w = P⁻¹·s (P = hai cạnh tam giác nghỉ trong khung 2D riêng, s = hình chiếu
//! hướng cạnh áo) và |s|; mỗi khung s_e = |w₀·e₀' + w₁·e₁'| / |s| (e' = cạnh tam giác tư thế, 3D) — bằng |F·s|/|s|
//! của `ti_so_da` mà không dựng khung 2D. Cạnh không có tam giác / hướng vuông góc mặt: s = 1. Thứ tự cố định → tất định.

use crate::gian_vuot::ThanNghi;
use crate::kieu::Vec3;

/// Tham số.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoGioiHan {
    /// Bật giới hạn giãn. MẶC ĐỊNH TẮT (2026-12-13): bật làm VAI-2.6 lùi (da lộ thun 0,155 → 0,489 %, jean 0,144 → 0,628 %,
    /// nhóm "ho" — áo bị rút khỏi da ở tư thế); tắt thì vượt thân mảnh ôm do_chien/bo_cong_so lên lại (xem `doi_mac_dinh.md`).
    pub bat: bool,
    /// Dư cho phép trên tỉ số da (0.02 = cạnh ≤ 1,02 × giãn da).
    pub bien: f32,
    /// Số lượt rút cạnh giữa hai lần đẩy, trần số vòng (rút + đẩy). `vong = 0` = tắt giới hạn.
    pub lap: u32,
    pub vong: u32,
    /// Khởi động ấm từ phần sửa của khung trước (`bam_om`). TẮT: đo 2026-12-13 bật thì găng bo_cong_so squat không
    /// hội tụ trong `vong` (vượt max 10 % so với 2 % khi tắt).
    pub khoi_dong_am: bool,
    /// Bán kính tìm tam giác thân (m).
    pub ban_kinh: f32,
    /// Hoà giải VAI-2.6 (thử 2026-12-13): sau vòng rút ↔ đẩy, kẹp độ dời mỗi đỉnh so với bám da thô ≤ `truot_max` (m)
    /// rồi đẩy lại — giữ áo trên vùng da nó phủ. 0 = không kẹp.
    pub truot_max: f32,
}

impl Default for ThamSoGioiHan {
    fn default() -> Self {
        ThamSoGioiHan { bat: false, bien: 0.02, lap: 8, vong: 160, khoi_dong_am: false, ban_kinh: 0.2, truot_max: 0.0 }
    }
}

/// Dữ liệu cạnh dựng một lần mỗi mảnh ở dáng nghỉ.
#[derive(Clone, Debug, Default)]
pub struct GioiHanOm {
    pub canh: Vec<[u32; 2]>,
    l0: Vec<f32>,
    /// Tam giác thân (u32::MAX = không có → s = 1), w = P⁻¹·s, 1/|s|.
    tam: Vec<u32>,
    w: Vec<[f32; 2]>,
    nghich_ls: Vec<f32>,
    pub ts: ThamSoGioiHan,
}

/// w = P⁻¹·s và |s| của hướng `d` trên tam giác nghỉ `t0` (None như `ti_so_da`: suy biến / vuông góc mặt).
fn tinh_w(t0: [Vec3; 3], d: Vec3) -> Option<([f32; 2], f32)> {
    let (e0, e1) = (t0[1] - t0[0], t0[2] - t0[0]);
    let n = e0.cross(e1);
    let (l0, ln) = (e0.length(), n.length());
    if !(l0 > 0.0) || !(ln > 1e-12 * (l0 * l0).max(1e-30)) || !ln.is_finite() {
        return None;
    }
    let (x, y) = (e0 / l0, (n / ln).cross(e0 / l0));
    let p1 = [e1.dot(x), e1.dot(y)];
    let det = l0 * p1[1];
    let s = [d.dot(x), d.dot(y)];
    let ls = (s[0] * s[0] + s[1] * s[1]).sqrt();
    if !(det.abs() > 0.0) || !(ls > 1e-3 * d.length()) {
        return None;
    }
    let w = [(p1[1] * s[0] - p1[0] * s[1]) / det, l0 * s[1] / det];
    Some((w, ls))
}

impl GioiHanOm {
    /// Cạnh duy nhất của `tam_ao` (đỉnh `ao` lúc nghỉ đã vừa) + tam giác thân gần trung điểm trên `than`.
    pub fn moi(ao: &[Vec3], tam_ao: &[[u32; 3]], than: &ThanNghi, ts: ThamSoGioiHan) -> GioiHanOm {
        let mut ds: Vec<[u32; 2]> = tam_ao.iter().flat_map(|t| (0..3).map(move |k| [t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])])).collect();
        ds.sort_unstable();
        ds.dedup();
        let mut g = GioiHanOm { ts, ..Default::default() };
        for [a, b] in ds {
            let (pa, pb) = (ao[a as usize], ao[b as usize]);
            let l0 = pa.distance(pb);
            if !(l0 > 0.0) || !l0.is_finite() {
                continue;
            }
            let ti = than.gan_nhat((pa + pb) * 0.5, ts.ban_kinh);
            let wl = ti.and_then(|ti| tinh_w(than.tam[ti as usize].map(|i| than.dinh[i as usize]), pb - pa));
            let (ti, w, nl) = match (ti, wl) {
                (Some(ti), Some((w, ls))) => (ti, w, 1.0 / ls),
                _ => (u32::MAX, [0.0; 2], 0.0),
            };
            g.canh.push([a, b]);
            g.l0.push(l0);
            g.tam.push(ti);
            g.w.push(w);
            g.nghich_ls.push(nl);
        }
        g
    }

    /// Bật giới hạn (`ts.bat`, có cạnh và `vong > 0`).
    pub fn bat(&self) -> bool {
        self.ts.bat && self.ts.vong > 0 && !self.canh.is_empty()
    }

    /// Độ dài trần mỗi cạnh trên thân tư thế `than_sau` (cùng topology thân nghỉ) vào `tran`.
    pub fn tran(&self, than_tam: &[[u32; 3]], than_sau: &[Vec3], tran: &mut Vec<f32>) {
        tran.clear();
        tran.extend((0..self.canh.len()).map(|k| {
            let s = match self.tam[k] {
                u32::MAX => 1.0,
                ti => {
                    let t = than_tam[ti as usize].map(|i| than_sau[i as usize]);
                    let v = (t[1] - t[0]) * self.w[k][0] + (t[2] - t[0]) * self.w[k][1];
                    let s = v.length() * self.nghich_ls[k];
                    if s.is_finite() { s.max(1e-3) } else { 1.0 }
                }
            };
            self.l0[k] * s * (1.0 + self.ts.bien)
        }));
    }

    /// Số cạnh dài hơn trần (dung sai 1e-4 tương đối).
    pub fn dem(&self, dinh: &[Vec3], tran: &[f32]) -> u32 {
        self.canh.iter().zip(tran).filter(|([a, b], &l)| dinh[*a as usize].distance(dinh[*b as usize]) > l * 1.0001).count() as u32
    }

    /// Một lượt Gauss–Seidel trên cạnh `ds` (chỉ số cạnh): rút cạnh dài hơn trần về đúng trần (hai đầu dời đều); đánh
    /// dấu đỉnh bị dời vào `doi`. Trả số cạnh đã rút.
    pub fn rut(&self, ds: &[u32], dinh: &mut [Vec3], tran: &[f32], doi: &mut [bool]) -> u32 {
        let mut so = 0;
        for &k in ds {
            let ([a, b], l) = (self.canh[k as usize], tran[k as usize]);
            let (a, b) = (a as usize, b as usize);
            let d = dinh[b] - dinh[a];
            let lc = d.length();
            if lc > l && lc.is_finite() {
                let c = d * (0.5 * (lc - l) / lc);
                dinh[a] += c;
                dinh[b] -= c;
                (doi[a], doi[b], so) = (true, true, so + 1);
            }
        }
        so
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gian_vuot::ti_so_da;

    /// Tỉ số da tính nhanh trùng `ti_so_da` (sai số f32) trên tam giác méo bất kỳ.
    #[test]
    fn ti_so_nhanh_trung_ti_so_da() {
        let t0 = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.03, 0.002, 0.001), Vec3::new(0.004, 0.025, -0.003)];
        let t1 = [Vec3::new(0.01, 0.0, 0.0), Vec3::new(0.05, 0.01, 0.0), Vec3::new(0.0, 0.02, 0.01)];
        for d in [Vec3::new(1.0, 0.2, 0.0), Vec3::new(-0.3, 1.0, 0.1), Vec3::new(0.7, 0.7, 0.3)] {
            let (w, ls) = tinh_w(t0, d).unwrap();
            let v = (t1[1] - t1[0]) * w[0] + (t1[2] - t1[0]) * w[1];
            let a = ti_so_da(t0, t1, d).unwrap();
            assert!((v.length() / ls - a).abs() < 1e-4 * a.max(1.0), "{} vs {a}", v.length() / ls);
        }
    }

    /// Thân co 50 % theo x → cạnh áo theo x bị rút về ≤ 0,5·l0·(1+bien).
    #[test]
    fn rut_canh_theo_da_co() {
        let td = vec![Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
        let tt = vec![[0u32, 1, 2]];
        let than = ThanNghi::moi(&td, &tt);
        let ao = vec![Vec3::new(0.0, 0.0, 0.01), Vec3::new(0.1, 0.0, 0.01), Vec3::new(0.0, 0.1, 0.01)];
        let g = GioiHanOm::moi(&ao, &[[0, 1, 2]], &than, ThamSoGioiHan::default());
        let sau: Vec<Vec3> = td.iter().map(|p| Vec3::new(p.x * 0.5, p.y, p.z)).collect();
        let (mut d, mut tran, mut doi) = (ao.clone(), Vec::new(), vec![false; 3]);
        g.tran(&tt, &sau, &mut tran);
        assert!(g.dem(&d, &tran) > 0);
        let ds: Vec<u32> = (0..g.canh.len() as u32).collect();
        for _ in 0..50 {
            g.rut(&ds, &mut d, &tran, &mut doi);
        }
        assert_eq!(g.dem(&d, &tran), 0);
        assert!(d[0].distance(d[1]) <= 0.1 * 0.5 * 1.02 + 1e-5);
    }
}
