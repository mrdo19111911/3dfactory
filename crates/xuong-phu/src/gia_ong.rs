//! Ống thử thứ hai (chuyển từ `bo_xuong/_phu_ong.py`): một "cái chân" dọc −z (hệ Python), tiết diện ELIP, 4 xương
//! hong → dui → ong_chan → ban_chan, vùng trộn smoothstep rộng `rong_tron`; ten_vrm leftUpperLeg/LowerLeg/Foot.
//! Kèm `tu_the_gia` (= `tu_the` của Python): chuyển động 1 khung từ các vectơ trục–góc cục bộ.

use glam::{DVec3, Quat, Vec3};
use xuong_kieu::kieu::{BoKhung, ChuyenDong, NhanVat};

use crate::gia::{Gia64, GiaPy};
use crate::gia_toan::{khung_dau_duoi, linspace, tam_ong, tron, TRUC_PHU_PY};
use crate::kieu::LoiPhu;

/// Tham số của `ong_thu` (mặc định như Python).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoOng {
    /// Độ dài đùi, ống chân, bàn chân (mét).
    pub dai: [f64; 3],
    /// Bán trục elip (ngang x, sâu y của hệ Python) ở háng.
    pub ban_truc: [f64; 2],
    pub rong_tron: f64,
    pub so_vong: usize,
    pub so_tang: usize,
}

impl Default for ThamSoOng {
    fn default() -> Self {
        ThamSoOng { dai: [0.45, 0.42, 0.15], ban_truc: [0.08, 0.06], rong_tron: 0.12, so_vong: 20, so_tang: 61 }
    }
}

/// Bản f64 (hệ glTF) của `ong_thu`.
pub fn ong_thu_f64(ts: &ThamSoOng) -> Gia64 {
    let [d0, d1, d2] = ts.dai;
    let (goi, co_chan, cuoi) = (d0, d0 + d1, 0.0 + d0 + d1 + d2);
    let s = linspace(0.0, cuoi, ts.so_tang, true);
    let goc = linspace(0.0, 2.0 * std::f64::consts::PI, ts.so_vong, false);
    let mut dinh = Vec::with_capacity(ts.so_tang * ts.so_vong);
    for &x in &s {
        let k = 1.0 - 0.35 * x / cuoi;
        for &g in &goc {
            dinh.push(DVec3::new(0.1 + ts.ban_truc[0] * k * g.cos(), ts.ban_truc[1] * k * g.sin(), 0.9 - x));
        }
    }
    let diem: Vec<DVec3> = [0.0, goi, co_chan, cuoi].iter().map(|&x| DVec3::new(0.1, 0.0, 0.9 - x)).collect();
    let mut nghi = vec![khung_dau_duoi(DVec3::new(0.1, 0.0, 1.0), diem[0], TRUC_PHU_PY).expect("xương dài > 0")];
    for i in 0..3 {
        nghi.push(khung_dau_duoi(diem[i], diem[i + 1], TRUC_PHU_PY).expect("xương dài > 0"));
    }
    let mut w = Vec::with_capacity(dinh.len() * 4);
    for p in &dinh {
        let x = 0.9 - p.z;
        let w2 = tron(x, goi, ts.rong_tron) * (1.0 - tron(x, co_chan, ts.rong_tron));
        let w3 = tron(x, co_chan, ts.rong_tron);
        w.extend_from_slice(&[0.0, 1.0 - w2 - w3, w2, w3]);
    }
    let n = dinh.len();
    Gia64::tu_py(GiaPy {
        nguon: "ong_thu",
        dinh,
        tam: tam_ong(ts.so_vong, ts.so_tang, 0),
        ten: &["hong", "dui", "ong_chan", "ban_chan"],
        cha: &[-1, 0, 1, 2],
        nghi,
        dai: vec![0.1, d0, d1, d2],
        vrm: &[("leftUpperLeg", "dui"), ("leftLowerLeg", "ong_chan"), ("leftFoot", "ban_chan")],
        k: 4,
        cot: (0..n).flat_map(|_| 0u32..4).collect(),
        w,
    })
}

/// `ong_thu` với tham số tuỳ chọn, ép f32.
pub fn ong_thu_voi(ts: &ThamSoOng) -> NhanVat {
    ong_thu_f64(ts).thanh_nhan_vat()
}

/// `ong_thu()` mặc định của Python: 20 vòng × 61 tầng = 1220 đỉnh, 2400 tam giác, 4 xương.
pub fn ong_thu() -> NhanVat {
    ong_thu_voi(&ThamSoOng::default())
}

/// Chuyển động 1 khung (30 fps): `xoay` = (tên xương, vectơ trục–góc rad trong hệ CỤC BỘ của xương — không đổi
/// khi đổi trục). Xương không nêu đứng nghỉ. Tên lạ → `KhongCoXuong`.
pub fn tu_the_gia(khung: &BoKhung, xoay: &[(&str, Vec3)]) -> Result<ChuyenDong, LoiPhu> {
    let mut cd = ChuyenDong::nghi(khung, 1, 30.0, "tu_the");
    for (ten, tg) in xoay {
        let b = khung.vi_tri(ten).ok_or_else(|| LoiPhu::KhongCoXuong(ten.to_string()))?;
        let o = cd.o(0, b);
        cd.xoay[o] = Quat::from_scaled_axis(*tg);
    }
    Ok(cd)
}
