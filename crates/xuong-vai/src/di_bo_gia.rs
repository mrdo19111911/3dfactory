//! Chu kỳ đi bộ GIẢ cho VAI-3.3 (dữ liệu giả — CHƯA phải chuyển động đi bộ thật của miền Chuyển động):
//! thân = viên nang đứng, hai đùi = viên nang treo ở khớp hông đung đưa ngược pha quanh trục x; hông lắc
//! ngang (1 lần/chu kỳ), nhún (2 lần/chu kỳ), xoay quanh y. Biên độ tăng trơn (smoothstep) trong `khoi_dong`.
//! Hạt giống làm lệch ±10 % biên độ/chu kỳ và chọn pha → lặp lại bit với cùng hạt giống. Hệ cục bộ gốc hông.

use crate::kieu_rong::{DiBoGia, TuTheDiBo};
use xuong_kieu::kieu::{HinhVaCham, Mat4, Quat, Vec3, VienNang};
use xuong_va_cham::gia::XorShift;
use xuong_va_cham::kieu::VaChamTheGioi;

impl Default for DiBoGia {
    /// Cỡ người lớn: sải 1,1 s, đùi ±30°, lắc 2 cm, nhún 1,5 cm, xoay ±6°; đùi dài 40 cm r 7 cm, khớp đùi
    /// (±8,5 cm, −12 cm) — lúc nghỉ đùi cách `gia::vay_non` ~1 cm, khi bước thì chạm váy; thân r 10 cm từ +5 cm lên +65 cm (hợp `gia::than_tru` khi gốc hông y = 0.95).
    fn default() -> Self {
        DiBoGia {
            chu_ky: 1.1,
            bien_dui: 30f32.to_radians(),
            lac_ngang: 0.02,
            nhun: 0.015,
            xoay: 6f32.to_radians(),
            pha: 0.0,
            khoi_dong: 1.0,
            khop_dui: Vec3::new(0.085, -0.12, 0.0),
            dai_dui: 0.40,
            r_dui: 0.07,
            than_a: Vec3::new(0.0, 0.05, 0.0),
            than_b: Vec3::new(0.0, 0.65, 0.0),
            r_than: 0.10,
        }
    }
}

impl DiBoGia {
    /// Mặc định lệch ngẫu nhiên ±10 % (chu kỳ, biên độ) + pha ngẫu nhiên, theo hạt giống.
    pub fn tu_hat_giong(seed: u64) -> DiBoGia {
        let mut r = XorShift::moi(seed);
        let d = DiBoGia::default();
        let mut l = |x: f32| x * r.khoang(0.9, 1.1);
        let (chu_ky, bien_dui, lac_ngang, nhun, xoay) = (l(d.chu_ky), l(d.bien_dui), l(d.lac_ngang), l(d.nhun), l(d.xoay));
        let pha = r.khoang(0.0, std::f32::consts::TAU);
        DiBoGia { chu_ky, bien_dui, lac_ngang, nhun, xoay, pha, ..d }
    }

    /// Hệ số biên độ (0 → 1, smoothstep trong `khoi_dong`).
    fn he_so(&self, t: f32) -> f32 {
        if self.khoi_dong <= 0.0 {
            return 1.0;
        }
        let s = (t / self.khoi_dong).clamp(0.0, 1.0);
        s * s * (3.0 - 2.0 * s)
    }

    /// Tư thế lúc `t` (giây). t = 0 (và mọi t khi biên độ 0) = tư thế nghỉ: hông đơn vị, đùi thẳng đứng.
    pub fn tu_the(&self, t: f32) -> TuTheDiBo {
        let k = self.he_so(t);
        let g = std::f32::consts::TAU * t / self.chu_ky + self.pha;
        let doi = Vec3::new(k * self.lac_ngang * g.sin(), k * self.nhun * (2.0 * g).cos() - k * self.nhun, 0.0);
        let hong = Mat4::from_rotation_translation(Quat::from_rotation_y(k * self.xoay * g.sin()), doi);
        let goc = k * self.bien_dui * g.sin();
        let mut hinh = Vec::with_capacity(3);
        let vn = |a: Vec3, b: Vec3, r: f32| {
            HinhVaCham::VienNang(VienNang { xuong: 0, a: hong.transform_point3(a), b: hong.transform_point3(b), r })
        };
        hinh.push(vn(self.than_a, self.than_b, self.r_than));
        for (dau, goc_dui) in [(1.0f32, goc), (-1.0, -goc)] {
            let khop = Vec3::new(dau * self.khop_dui.x, self.khop_dui.y, self.khop_dui.z);
            let goi = khop + Quat::from_rotation_x(goc_dui) * Vec3::new(0.0, -self.dai_dui, 0.0);
            hinh.push(vn(khop, goi, self.r_dui));
        }
        TuTheDiBo { hong, vc: VaChamTheGioi { hinh, nhom: vec![vec![0, 1, 2]] } }
    }
}
