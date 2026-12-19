//! Dữ liệu GIẢ để mọi miền chạy và thử độc lập (bản Rust của `bo_xuong/gia.py`, ĐÃ ở hệ glTF:
//! điểm Python (x, y, z) → (x, z, −y)). Ống "cánh tay" dọc trục +x (bên trái nhân vật), tâm ở y = 1,2 m.

use crate::chuyen_dong::ChuyenDong;
use crate::loi::LoiKieu;
use crate::luoi::{Hinh, NhanVat};
use crate::may_nguoi::{MayHinhNguoi, ThanhTruot, TuyChonDung};
use dung::{da_gia, khung_gia, linspace, BAN_KINH_D, CAO_D, CUOI_D};
use glam::{DVec3, Vec3};
use std::collections::BTreeMap;

/// Vị trí khuỷu, cổ tay, cuối ống trên trục x (mét) và bán kính ống.
pub const KHUYU: f32 = 0.30;
pub const CO_TAY: f32 = 0.55;
pub const CUOI: f32 = 0.65;
pub const BAN_KINH: f32 = 0.04;
/// Độ cao trục ống (mét, trục y glTF).
pub const CAO: f32 = 1.2;

/// Ống `so_vong` đỉnh mỗi vòng × `so_tang` tầng (mặc định 12 × 25), 4 xương goc → canh_tay → cang_tay →
/// ban_tay (truc_phu khi dựng khung = +z glTF), da trộn mượt quanh khớp (K ≤ 4), nút gạt "phinh" giữa cẳng
/// tay; ten_vrm leftUpperArm/leftLowerArm/leftHand. Đỉnh/nghi trùng golden `loi/gia_fk` ≤ 1e-6.
pub fn nhan_vat_gia(so_vong: usize, so_tang: usize) -> NhanVat {
    let xs = linspace(0.0, CUOI_D, so_tang, true);
    let goc = linspace(0.0, 2.0 * std::f64::consts::PI, so_vong, false);
    // Điểm Python (x, R·cos g, 1,2 + R·sin g) → glTF (x, 1,2 + R·sin g, −R·cos g).
    let py: Vec<[f64; 3]> =
        xs.iter().flat_map(|&x| goc.iter().map(move |&g| [x, BAN_KINH_D * g.cos(), CAO_D + BAN_KINH_D * g.sin()])).collect();
    let dinh = py.iter().map(|p| Vec3::new(p[0] as f32, p[2] as f32, -p[1] as f32)).collect();
    let mut tam = Vec::with_capacity(2 * so_vong * so_tang.saturating_sub(1));
    for t in 0..so_tang.saturating_sub(1) {
        for v in 0..so_vong {
            let (a, b) = ((t * so_vong + v) as u32, (t * so_vong + (v + 1) % so_vong) as u32);
            let n = so_vong as u32;
            tam.push([a, b, a + n]);
            tam.push([b, b + n, a + n]);
        }
    }
    let x_dinh: Vec<f64> = py.iter().map(|p| p[0]).collect();
    // "phinh": đỉnh |x − 0,42| < 0,08, delta = 0,5·(hướng ra từ trục, bỏ x); Python (0, hy, hz) → glTF (0, hz, −hy).
    let mut phinh = Hinh { ten: "phinh".into(), ..Default::default() };
    for (i, p) in py.iter().enumerate().filter(|(_, p)| (p[0] - 0.42).abs() < 0.08) {
        let (hy, hz) = (p[1] * 0.5, (p[2] - CAO_D) * 0.5);
        phinh.chi_so.push(i as u32);
        phinh.delta.push(Vec3::new(0.0, hz as f32, -hy as f32));
    }
    NhanVat {
        ten: "gia".into(),
        dinh,
        tam,
        khung: khung_gia(),
        da: Some(da_gia(&x_dinh)),
        hinh: vec![phinh],
        ghi_chu: BTreeMap::from([("nguon".to_string(), "\"gia\"".to_string())]),
        ..Default::default()
    }
}

/// Gập khuỷu 0 → 90° → 0 quanh trục Z cục bộ cẳng tay, vặn cổ tay ±60° quanh trục Y cục bộ bàn tay,
/// nút gạt "phinh" 0 → 1 → 0; fps 30, ten "gia".
pub fn chuyen_dong_gia(nv: &NhanVat, so_khung: usize) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(&nv.khung, so_khung, 30.0, "gia");
    let pha: Vec<f64> = linspace(0.0, std::f64::consts::PI, so_khung, true).iter().map(|a| a.sin()).collect();
    let van: Vec<f64> = linspace(0.0, 2.0 * std::f64::consts::PI, so_khung, true).iter().map(|a| a.sin()).collect();
    // Quaternion trục–góc tính ở f64 (như q_tu_truc_goc Python) rồi ép f32.
    let q = |truc: DVec3, goc: f64| glam::DQuat::from_axis_angle(truc, goc).as_quat();
    for f in 0..so_khung {
        if let Some(b) = nv.khung.vi_tri("cang_tay") {
            let o = cd.o(f, b);
            cd.xoay[o] = q(DVec3::Z, pha[f] * std::f64::consts::FRAC_PI_2);
        }
        if let Some(b) = nv.khung.vi_tri("ban_tay") {
            let o = cd.o(f, b);
            cd.xoay[o] = q(DVec3::Y, van[f] * std::f64::consts::FRAC_PI_3);
        }
    }
    cd.hinh = vec![("phinh".into(), pha.iter().map(|v| *v as f32).collect())];
    cd
}

/// Máy người giả trên ống: 2 thanh "dai_tay" (co dãn dọc trục x, 0,8–1,2, mặc định 1) và "phinh"
/// (0–1, mặc định 0, cộng nút gạt "phinh" vào lưới nghỉ).
#[derive(Clone, Debug, PartialEq)]
pub struct MayNguoiGia {
    /// Nhân vật gốc (thanh ở mặc định).
    pub goc: NhanVat,
    pub thanh: Vec<ThanhTruot>,
    pub gia_tri: Vec<f32>,
}

impl MayNguoiGia {
    /// Dựng trên `nhan_vat_gia(12, 25)`.
    pub fn moi() -> Self {
        let thanh = |ten: &str, nho_nhat, lon_nhat, mac_dinh| ThanhTruot {
            ten: ten.into(),
            nho_nhat,
            lon_nhat,
            mac_dinh,
            nhom: "Tay".into(),
        };
        let thanh = vec![thanh("dai_tay", 0.8, 1.2, 1.0), thanh("phinh", 0.0, 1.0, 0.0)];
        let gia_tri = thanh.iter().map(|t| t.mac_dinh).collect();
        MayNguoiGia { goc: nhan_vat_gia(12, 25), thanh, gia_tri }
    }
}

impl MayHinhNguoi for MayNguoiGia {
    fn thanh(&self) -> &[ThanhTruot] {
        &self.thanh
    }
    fn gia_tri(&self, k: usize) -> f32 {
        self.gia_tri[k]
    }
    fn dat_thanh(&mut self, k: usize, x: f32) {
        let t = &self.thanh[k];
        self.gia_tri[k] = x.clamp(t.nho_nhat, t.lon_nhat);
    }
    /// "dai_tay" dời khớp → khung bẩn; "phinh" chỉ đổi lưới.
    fn thanh_doi_xuong(&self, k: usize) -> bool {
        self.thanh[k].ten == "dai_tay"
    }
    fn tam(&self) -> &[[u32; 3]] {
        &self.goc.tam
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        may::luoi_nghi(&self.goc, self.gia_tri[0], self.gia_tri[1], ra);
    }
    fn dung_nhan_vat(&self, tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        may::dung(&self.goc, self.gia_tri[0], self.gia_tri[1], tc)
    }
}

#[path = "gia_dung.rs"]
mod dung;

#[path = "gia_may.rs"]
mod may;

#[cfg(test)]
#[path = "gia_thu.rs"]
mod thu;
