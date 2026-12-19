//! Dữ liệu giả để thử quần áo độc lập (VAI-0.2): thân trụ kín 3 xương (của xuong-va-cham), áo trụ (r + 5 mm),
//! váy nón, trường kc giải tích của thân trụ, và kho giả đúng 2 bộ. Hệ glTF, mét.

use crate::kieu::{BoDo, BoKhung, Da, KhoDo, LoaiManh, LopDo, Manh, ThanMac, TruongKc, Vec3};

/// Thân trụ (của `xuong_va_cham::gia::than_tru_gia`): bán kính, đáy, đỉnh (mét).
pub const R_THAN: f32 = 0.10;
pub const Y_DAY: f32 = 0.9;
pub const Y_DINH: f32 = 1.7;

/// Thân giả sở hữu dữ liệu; `mac()` mượn ra `ThanMac`.
#[derive(Clone, Debug, PartialEq)]
pub struct ThanGia {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub khung: BoKhung,
    pub da: Da,
    pub moc: Vec<(String, Vec3)>,
}

impl ThanGia {
    pub fn mac(&self) -> ThanMac<'_> {
        ThanMac { dinh: &self.dinh, tam: &self.tam, khung: &self.khung, da: &self.da, moc: &self.moc }
    }
}

/// Ống hở (r0 ở y0 → r1 ở y1), `so_vong` đỉnh mỗi vòng, `so_tang` vòng; đỉnh vòng k, góc θ_j = 2πj/so_vong:
/// (r sinθ, y, r cosθ), chỉ số k·so_vong + j. Pháp tuyến tam giác hướng RA khỏi trục.
pub fn ong(r0: f32, r1: f32, y0: f32, y1: f32, so_vong: usize, so_tang: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut dinh = Vec::with_capacity(so_vong * so_tang);
    for k in 0..so_tang {
        let t = k as f32 / (so_tang - 1) as f32;
        let (r, y) = (r0 + (r1 - r0) * t, y0 + (y1 - y0) * t);
        for j in 0..so_vong {
            let g = std::f32::consts::TAU * j as f32 / so_vong as f32;
            dinh.push(Vec3::new(r * g.sin(), y, r * g.cos()));
        }
    }
    let mut tam = Vec::with_capacity(2 * so_vong * (so_tang - 1));
    let sv = so_vong as u32;
    for k in 0..so_tang as u32 - 1 {
        for j in 0..sv {
            let (a, b) = (k * sv + j, k * sv + (j + 1) % sv);
            let (c, d) = (a + sv, b + sv);
            tam.push([a, b, c]);
            tam.push([b, d, c]);
        }
    }
    (dinh, tam)
}

/// Thân trụ KÍN r = 0.10, y 0.9 → 1.7 (2050 đỉnh, 4096 tam giác, 3 xương Hips/Chest/Head) — dùng lại
/// `xuong_va_cham::gia::than_tru_gia`, thêm mốc "hong" 0.95, "eo" 1.1, "nguc" 1.3, "co" 1.45, "dinh_dau" 1.7
/// (trên trục y).
pub fn than_tru() -> ThanGia {
    let t = xuong_va_cham::gia::than_tru_gia();
    let moc = [("hong", 0.95), ("eo", 1.1), ("nguc", 1.3), ("co", 1.45), ("dinh_dau", Y_DINH)]
        .iter()
        .map(|(ten, y)| (ten.to_string(), Vec3::new(0.0, *y, 0.0)))
        .collect();
    ThanGia { dinh: t.dinh, tam: t.tam, khung: t.khung, da: t.da, moc }
}

/// Áo trụ ôm: ống hở r = R_THAN + 5 mm, y 1.0 → 1.4, 32×17 đỉnh; Om, Ngoai.
pub fn ao_tru() -> Manh {
    let (dinh, tam) = ong(R_THAN + 0.005, R_THAN + 0.005, 1.0, 1.4, 32, 17);
    Manh { ten: "ao_tru".into(), dinh, tam, loai: LoaiManh::Om, lop: LopDo::Ngoai, ..Default::default() }
}

/// Váy nón: ống hở r 0.25 ở gấu y = 0.6 → r 0.105 ở eo y = 1.0, 32×17 đỉnh (vòng k = 16, đỉnh 512..544,
/// là eo); Rong, Ngoai; pháp tuyến hướng ra.
pub fn vay_non() -> Manh {
    let (dinh, tam) = ong(0.25, R_THAN + 0.005, 0.6, 1.0, 32, 17);
    Manh { ten: "vay_non".into(), dinh, tam, loai: LoaiManh::Rong, lop: LopDo::Ngoai, ..Default::default() }
}

/// Trường kc giải tích của trụ kín (trục y, x = z = 0): kc có dấu chính xác, pháp tuyến hướng ra.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TruGiai {
    pub r: f32,
    pub y0: f32,
    pub y1: f32,
}

impl TruGiai {
    /// Trụ của `than_tru()`.
    pub fn than() -> TruGiai {
        TruGiai { r: R_THAN, y0: Y_DAY, y1: Y_DINH }
    }
}

impl TruongKc for TruGiai {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let q = Vec3::new(p.x, 0.0, p.z);
        let l = q.length();
        let huong = if l > 1e-12 { q / l } else { Vec3::Z };
        let (yc, h) = (0.5 * (self.y0 + self.y1), 0.5 * (self.y1 - self.y0));
        let dy_dau = if p.y >= yc { Vec3::Y } else { Vec3::NEG_Y };
        let (dx, dy) = (l - self.r, (p.y - yc).abs() - h);
        if dx > 0.0 && dy > 0.0 {
            let v = huong * dx + dy_dau * dy;
            return (v.length(), v.normalize());
        }
        if dx > dy {
            (dx, huong)
        } else {
            (dy, dy_dau)
        }
    }
}

/// Kho giả đúng 2 bộ, thứ tự: "bo_ao_tru" (áo trụ), "bo_vay_non" (váy nón).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KhoGia;

impl KhoDo for KhoGia {
    fn liet_ke(&self) -> Vec<String> {
        vec!["bo_ao_tru".into(), "bo_vay_non".into()]
    }

    fn nap(&self, ten: &str) -> Result<BoDo, String> {
        let manh = match ten {
            "bo_ao_tru" => ao_tru(),
            "bo_vay_non" => vay_non(),
            _ => return Err(format!("kho giả không có bộ {ten}")),
        };
        Ok(BoDo { ten: ten.into(), nguon: "gia".into(), manh: vec![manh], ..Default::default() })
    }
}
