//! Đầu cho bộ sinh tóc: mốc theo hộp đầu, bắn tia tìm da đầu, đường chân tóc theo phương vị, rải gốc đều.
//! Luật chỉ dùng tỉ lệ cằm → đỉnh (không chỉ số đỉnh, không tên nhân vật) — theo `newcharmorph/_toc_sinh_da_dau.py`.

use crate::kieu::{TruongKc, Vec3};
use crate::sinh_kieu::KieuSinh;

/// Đường chân tóc: (phương vị độ tính từ mặt trước, độ cao theo tỉ lệ cằm → đỉnh).
/// Có tóc mai trước tai (~78°), vòng trên tai rồi xuống gáy.
const CHAN_TOC: [(f32, f32); 11] = [
    (0.0, 0.80), (25.0, 0.795), (42.0, 0.75), (56.0, 0.66), (68.0, 0.55), (78.0, 0.47), (88.0, 0.52), (100.0, 0.57), (116.0, 0.50), (138.0, 0.27), (180.0, 0.22),
];

/// Mốc của đầu. `tam` = tâm bắn tia (giữa hộp sọ).
#[derive(Clone, Copy, Debug)]
pub struct MocDau {
    pub tam: Vec3,
    pub cam: f32,
    pub cao: f32,
}

/// Nội suy trơn (smoothstep từng khoảng) bảng x tăng dần, kẹp hai đầu.
pub fn noi_suy(bang: &[(f32, f32)], x: f32) -> f32 {
    let i = bang.partition_point(|p| p.0 < x).clamp(1, bang.len() - 1);
    let ((x0, y0), (x1, y1)) = (bang[i - 1], bang[i]);
    let t = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
    y0 + (y1 - y0) * t * t * (3.0 - 2.0 * t)
}

/// Hướng đơn vị từ phương vị (rad, 0 = +z trước, dương = +x) và độ cao góc (rad).
pub fn huong(pv: f32, len: f32) -> Vec3 {
    Vec3::new(pv.sin() * len.cos(), len.sin(), pv.cos() * len.cos())
}

impl MocDau {
    /// Cằm = đáy hộp đầu đo lại bằng tia: hộp Head có thể lấn xuống cổ sau gáy nên lấy chỗ da thấp nhất phía trước.
    pub fn moi<D: TruongKc>((lo, hi): (Vec3, Vec3), da: &D) -> MocDau {
        let giua = (lo + hi) * 0.5;
        let cao0 = hi.y - lo.y;
        // nửa trước đầu, dưới miệng: điểm da thấp nhất còn nhô ra trước = cằm
        let mut cam = lo.y;
        for i in 0..40 {
            let y = lo.y + cao0 * 0.4 * i as f32 / 40.0;
            let p = Vec3::new(giua.x, y, lo.z + (hi.z - lo.z) * 0.80);
            if da.kc(p).0 < 0.004 {
                cam = y;
                break;
            }
        }
        let cao = hi.y - cam;
        MocDau { tam: Vec3::new(giua.x, cam + 0.62 * cao, giua.z), cam, cao }
    }

    /// Độ cao thế giới của tỉ lệ `y` (0 = cằm, 1 = đỉnh).
    pub fn y(&self, y: f32) -> f32 {
        self.cam + y * self.cao
    }

    /// Phương vị (độ, 0 trước … 180 sau) của một điểm quanh tâm đầu.
    pub fn phuong_vi(&self, p: Vec3) -> f32 {
        let d = p - self.tam;
        d.x.abs().atan2(d.z).to_degrees()
    }

    pub fn y_chan(&self, pv_do: f32) -> f32 {
        self.y(noi_suy(&CHAN_TOC, pv_do))
    }

    /// Điểm da đầu theo hướng `h` từ tâm (đi từ ngoài vào theo khoảng cách) và pháp tuyến ở đó.
    pub fn tia<D: TruongKc>(&self, h: Vec3, da: &D) -> (Vec3, Vec3) {
        let mut t = 0.8 * self.cao;
        let mut n = h;
        for _ in 0..40 {
            let (d, m) = da.kc(self.tam + h * t);
            n = m;
            if d < 2e-4 || t < 0.05 * self.cao {
                break;
            }
            t -= d.max(2e-4);
        }
        (self.tam + h * t, n)
    }

    /// Độ cao góc (rad) của đường chân tóc ở phương vị `pv` (rad): chia đôi trên tia.
    pub fn goc_chan<D: TruongKc>(&self, pv: f32, da: &D) -> f32 {
        let y = self.y_chan(pv.sin().abs().atan2(pv.cos()).to_degrees());
        let (mut a, mut b) = (-1.1f32, 1.4f32);
        for _ in 0..12 {
            let g = 0.5 * (a + b);
            if self.tia(huong(pv, g), da).0.y < y { a = g } else { b = g }
        }
        0.5 * (a + b)
    }

    /// Gốc búi trên da đầu + pháp tuyến.
    pub fn goc_bui<D: TruongKc>(&self, k: &KieuSinh, da: &D) -> (Vec3, Vec3) {
        self.tia(huong(std::f32::consts::PI, k.bui[0].to_radians()), da)
    }

    /// `n` gốc tóc đều trên da đầu (dãy R2 phủ đều mặt cầu, bỏ điểm dưới đường chân tóc) sau một hàng n/4 gốc so le dọc
    /// đường chân tóc (mép tóc là ngọn sợi, không phải mép mũ): (điểm, pháp tuyến).
    pub fn rai_goc<D: TruongKc>(&self, n: usize, da: &D) -> Vec<(Vec3, Vec3)> {
        let (a1, a2) = (0.754_877_7f64, 0.569_840_3f64);
        let m = n / 4;
        let mut ra: Vec<_> = (0..m)
            .map(|i| {
                let pv = (i as f32 + 0.5) / m as f32 * std::f32::consts::TAU;
                let lech = (i as f64 * a1).fract() as f32 * 0.07 - 0.02;
                self.tia(huong(pv, self.goc_chan(pv, da) + lech), da)
            })
            .collect();
        let n = n + m;
        for i in 1..20 * n {
            let (u, v) = ((i as f64 * a1).fract() as f32, (i as f64 * a2).fract() as f32);
            let h = huong(u * std::f32::consts::TAU, (v * 1.85 - 0.85).clamp(-1.0, 1.0).asin());
            let (p, m) = self.tia(h, da);
            if p.y >= self.y_chan(self.phuong_vi(p)) {
                ra.push((p, m));
                if ra.len() == n {
                    break;
                }
            }
        }
        ra
    }
}
