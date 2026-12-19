//! Dữ liệu giả có KHỚP CẦU (chuyển từ `bo_xuong/_phu_khop_gia.py`):
//! - `vai_gia`: ống dọc +x (Python), 5 xương nguc → vai → canh_tay → cang_tay → ban_tay; thân 7 cm thon về 4,5 cm.
//! - `hang_gia`: ống dọc −z, tiết diện elip, hong (chĩa LÊN) → dui → ong_chan → ban_chan, thêm `lung` con của hong.
//! - `ong_khop`: hàm dựng chung (20 vòng × 69 tầng).

use glam::{DMat4, DVec3};
use xuong_kieu::kieu::NhanVat;

use crate::gia::{Gia64, GiaPy};
use crate::gia_toan::{chia_tong, da_chuoi, kep, khung_dau_duoi, linspace, tam_ong, tron, TRUC_PHU_PY};

/// Kết quả `ong_khop`: đỉnh, tam giác, điểm mốc, u (N × (len(moc) − 2)) — hệ Python.
pub struct OngKhop {
    pub dinh: Vec<DVec3>,
    pub tam: Vec<[u32; 3]>,
    pub diem: Vec<DVec3>,
    pub u: Vec<f64>,
}

/// `ong_khop(goc, huong, ngang, moc, rong_tron, ban_truc_than, ban_truc_chi, so_vong, so_tang)` (hệ Python).
#[allow(clippy::too_many_arguments)]
pub fn ong_khop(goc: DVec3, huong: DVec3, ngang: DVec3, moc: &[f64], rong_tron: &[f64], than: [f64; 2],
                chi: [f64; 2], so_vong: usize, so_tang: usize) -> OngKhop {
    let doc = huong.cross(ngang);
    let (m2, mc) = (moc[2], moc[moc.len() - 1]);
    let s = linspace(moc[0], mc, so_tang, true);
    let vong = linspace(0.0, 2.0 * std::f64::consts::PI, so_vong, false);
    let mut dinh = Vec::with_capacity(so_tang * so_vong);
    let mut u = Vec::with_capacity(so_tang * so_vong * rong_tron.len());
    for &x in &s {
        let to = tron(x, m2, 0.14);
        let thon = 1.0 - 0.3 * kep((x - m2) / (mc - m2), 0.0, 1.0);
        let a = (than[0] * (1.0 - to) + chi[0] * to) * thon;
        let b = (than[1] * (1.0 - to) + chi[1] * to) * thon;
        for &g in &vong {
            dinh.push(goc + huong * x + ngang * (a * g.cos()) + doc * (b * g.sin()));
            u.extend(moc[1..moc.len() - 1].iter().zip(rong_tron).map(|(&m, &r)| tron(x, m, r)));
        }
    }
    let diem = moc.iter().map(|&m| goc + huong * m).collect();
    OngKhop { dinh, tam: tam_ong(so_vong, so_tang, 0), diem, u }
}

/// Trọng số chuỗi đã chuẩn hoá, cột theo `thu_tu` (cột j của kết quả = cột `thu_tu[j]` của `_da_chuoi`).
fn da_khop(o: &OngKhop, so_khop: usize, thu_tu: &[usize]) -> Vec<f64> {
    let mut w = Vec::with_capacity(o.dinh.len() * thu_tu.len());
    for u in o.u.chunks(so_khop) {
        let c = da_chuoi(u);
        let mut h: Vec<f64> = thu_tu.iter().map(|&j| c[j]).collect();
        chia_tong(&mut h);
        w.extend(h);
    }
    w
}

fn kh(a: DVec3, b: DVec3) -> DMat4 {
    khung_dau_duoi(a, b, TRUC_PHU_PY).expect("xương dài > 0")
}

/// Bản f64 (hệ glTF) của `vai_gia`.
pub fn vai_gia_f64() -> Gia64 {
    let moc = [0.0, 0.13, 0.25, 0.53, 0.77, 0.85];
    let o = ong_khop(DVec3::new(-0.25, 0.0, 1.3), DVec3::X, DVec3::Y, &moc, &[0.10, 0.12, 0.06, 0.06],
                     [0.07, 0.07], [0.045, 0.045], 20, 69);
    let nghi = (0..5).map(|i| kh(o.diem[i], o.diem[i + 1])).collect();
    let w = da_khop(&o, 4, &[0, 1, 2, 3, 4]);
    let n = o.dinh.len();
    Gia64::tu_py(GiaPy {
        nguon: "vai_gia",
        tam: o.tam,
        ten: &["nguc", "vai", "canh_tay", "cang_tay", "ban_tay"],
        cha: &[-1, 0, 1, 2, 3],
        nghi,
        dai: moc.windows(2).map(|c| c[1] - c[0]).collect(),
        vrm: &[("upperChest", "nguc"), ("leftShoulder", "vai"), ("leftUpperArm", "canh_tay"),
               ("leftLowerArm", "cang_tay"), ("leftHand", "ban_tay")],
        k: 5,
        cot: (0..n).flat_map(|_| 0u32..5).collect(),
        w,
        dinh: o.dinh,
    })
}

/// Bản f64 (hệ glTF) của `hang_gia`.
pub fn hang_gia_f64() -> Gia64 {
    let moc = [0.0, 0.10, 0.22, 0.68, 1.10, 1.22];
    let o = ong_khop(DVec3::new(0.1, 0.0, 1.2), DVec3::NEG_Z, DVec3::X, &moc, &[0.08, 0.16, 0.12, 0.06],
                     [0.11, 0.09], [0.085, 0.07], 20, 69);
    let d = &o.diem;
    let nghi = vec![
        kh(d[2] + DVec3::new(0.0, 0.0, 0.02), d[1]),
        kh(d[1], d[0]),
        kh(d[2], d[3]),
        kh(d[3], d[4]),
        kh(d[4], d[5]),
    ];
    let w = da_khop(&o, 4, &[1, 0, 2, 3, 4]);
    let n = o.dinh.len();
    let hieu: Vec<f64> = moc.windows(2).map(|c| c[1] - c[0]).collect();
    Gia64::tu_py(GiaPy {
        nguon: "hang_gia",
        tam: o.tam,
        ten: &["hong", "lung", "dui", "ong_chan", "ban_chan"],
        cha: &[-1, 0, 0, 2, 3],
        nghi,
        dai: vec![0.10, 0.10, hieu[2], hieu[3], hieu[4]],
        vrm: &[("hips", "hong"), ("spine", "lung"), ("leftUpperLeg", "dui"), ("leftLowerLeg", "ong_chan"),
               ("leftFoot", "ban_chan")],
        k: 5,
        cot: (0..n).flat_map(|_| 0u32..5).collect(),
        w,
        dinh: o.dinh,
    })
}

/// `vai_gia()` ép f32, hệ glTF: 1380 đỉnh, 5 xương.
pub fn vai_gia() -> NhanVat {
    vai_gia_f64().thanh_nhan_vat()
}

/// `hang_gia()` ép f32, hệ glTF: 1380 đỉnh, 5 xương.
pub fn hang_gia() -> NhanVat {
    hang_gia_f64().thanh_nhan_vat()
}
