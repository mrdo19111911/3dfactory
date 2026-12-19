//! Dữ liệu giả cho vùng hàm: đầu giả có mốc (`vung_gia`) thêm khớp gốc tai, khối răng trên / răng dưới (mỗi hàm hai hộp kín trái/phải,
//! nhóm `LoaiBe::Rang`, trọng số `ORG-teeth.T/B`), khối lưỡi (`LoaiBe::Luoi`). Răng cắn phủ 1 mm ở khe miệng.
#![cfg(test)]

use crate::kieu::Vec3;
use crate::vung_gia::dau_gia_co_moc;
use xuong_kieu::kieu::{LoaiBe, NhomLuoi};
use xuong_mat::gia::DauGia;
use xuong_mat::kieu::KhopDinh;

/// Độ cao khe miệng của đầu giả (răng dưới nằm dưới mức này).
pub const Y_KHOP: f32 = 1.564;

/// Hộp kín [lo, hi]: 8 đỉnh, 12 tam giác (chỉ số cục bộ).
fn hop(lo: Vec3, hi: Vec3) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let d = (0..8).map(|k| Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z })).collect();
    let t = vec![[0, 2, 1], [1, 2, 3], [4, 5, 6], [5, 7, 6], [0, 1, 4], [1, 5, 4], [2, 6, 3], [3, 6, 7], [0, 4, 2], [2, 4, 6], [1, 3, 5], [3, 7, 5]];
    (d, t)
}

/// Đầu giả đủ dữ liệu cho vùng hàm.
pub fn dau_gia_ham() -> DauGia {
    let mut g = dau_gia_co_moc();
    for (b, s) in [("L", 1.0f32), ("R", -1.0)] {
        g.khop.them(&format!("joint_ear.{b}_head"), KhopDinh::co_dinh(Vec3::new(0.087 * s, 1.605, -0.022)));
    }
    let khoi = [
        ("ORG-teeth.T", LoaiBe::Rang, Vec3::new(-0.02, 1.5625, 0.050), Vec3::new(0.0, 1.575, 0.068)),
        ("ORG-teeth.T", LoaiBe::Rang, Vec3::new(0.0, 1.5625, 0.050), Vec3::new(0.02, 1.575, 0.068)),
        ("ORG-teeth.B", LoaiBe::Rang, Vec3::new(-0.02, 1.552, 0.048), Vec3::new(0.0, 1.5635, 0.066)),
        ("ORG-teeth.B", LoaiBe::Rang, Vec3::new(0.0, 1.552, 0.048), Vec3::new(0.02, 1.5635, 0.066)),
        ("DEF-tongue", LoaiBe::Luoi, Vec3::new(-0.012, 1.548, 0.020), Vec3::new(0.012, 1.556, 0.045)),
    ];
    for (ten, loai, lo, hi) in khoi {
        let (d, t) = hop(lo, hi);
        let (o, ot) = (g.nv.dinh.len() as u32, g.nv.tam.len() as u32);
        g.nv.dinh.extend(d);
        g.nv.tam.extend(t.iter().map(|x| x.map(|i| i + o)));
        g.nv.nhom.push(NhomLuoi { tam: ot..g.nv.tam.len() as u32, vat_lieu: 2, loai });
        let v: Vec<u32> = (o..o + 8).collect();
        g.nhom.them(ten, &v, &[1.0; 8]);
    }
    g
}
