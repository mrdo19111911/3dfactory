//! Dữ liệu giả cho vùng mày/mũi/má: đầu giả của `xuong_mat::gia` thêm khớp rigify cung mày, bờ mí, cánh mũi, má
//! (đặt trên mặt cầu da, đối xứng gương), và bộ kiểm chung trên đầu giả đó. Chỉ biên dịch khi test.
#![cfg(test)]

use crate::kieu::{Trs, Vec3, VungMat};
use xuong_mat::gia::{dau_gia, DauGia, R_DAU, TAM_DAU};
use xuong_mat::kieu::{KhopDinh, Muc};

/// Khớp thêm (tên có `{B}`, x bên trái, y tuyệt đối) — vị trí cỡ người thật quanh mắt giả ở y = 1,62.
const KHOP_THEM: [(&str, f32, f32); 16] = [
    ("joint_brow.T.{B}_tail", 0.050, 1.645),
    ("joint_brow.T.{B}.001_tail", 0.035, 1.652),
    ("joint_brow.T.{B}.002_tail", 0.016, 1.648),
    ("joint_nose.{B}_tail", 0.017, 1.594),
    ("joint_cheek.T.{B}_tail", 0.040, 1.600),
    ("joint_cheek.B.{B}_tail", 0.050, 1.570),
    ("joint_lip.T.{B}.001_tail", 0.025, 1.564),
    ("joint_lid.T.{B}_head", 0.044, 1.620),
    ("joint_lid.T.{B}_tail", 0.040, 1.627),
    ("joint_lid.T.{B}.001_tail", 0.032, 1.629),
    ("joint_lid.T.{B}.002_tail", 0.025, 1.627),
    ("joint_lid.T.{B}.003_tail", 0.020, 1.620),
    ("joint_lid.B.{B}_tail", 0.025, 1.613),
    ("joint_lid.B.{B}.001_tail", 0.032, 1.611),
    ("joint_lid.B.{B}.002_tail", 0.040, 1.613),
    ("joint_lid.B.{B}.003_tail", 0.044, 1.620),
];

/// Điểm trên mặt cầu da giả (phía trước) tại (x, y).
fn tren_da(x: f32, y: f32) -> Vec3 {
    let z = (R_DAU * R_DAU - x * x - (y - TAM_DAU.y).powi(2)).max(0.0).sqrt();
    Vec3::new(x, y, z)
}

/// Đầu giả có thêm khớp mày/mũi/má/khoé miệng cả hai bên.
pub fn dau_gia_co_moc() -> DauGia {
    let mut g = dau_gia();
    for (ten, x, y) in KHOP_THEM {
        for (b, s) in [("L", 1.0), ("R", -1.0)] {
            g.khop.them(&ten.replace("{B}", b), KhopDinh::co_dinh(tren_da(s * x, y)));
        }
    }
    g
}

/// Kiểm chung một vùng trên đầu giả có mốc: dựng được, đủ `so_sua` hình sửa hữu hạn khác 0, da 100 % một
/// xương, có xương theo dõi chuyển động, và mọi đỉnh cách các xương theo dõi > 45 mm không dời.
pub fn kiem_vung_gia(v: &dyn VungMat, so_sua: usize) {
    let g = dau_gia_co_moc();
    let ra = v.dung(&g.vao(Muc::Phim)).expect("dựng trên đầu giả có mốc");
    let n = g.nv.dinh.len();
    assert_eq!(ra.da.so_dinh(), n);
    assert!((0..n).all(|i| (ra.da.hang(i).1.iter().sum::<f32>() - 1.0).abs() < 1e-6));
    assert_eq!(ra.sua.len(), so_sua);
    let moc: Vec<Vec3> = ra.xuong[1..].iter().map(|x| x.dau.vi_tri(&g.nv.dinh)).collect();
    for s in &ra.sua {
        assert!(!s.hinh.chi_so.is_empty(), "{} rỗng", s.ten);
        for (&i, d) in s.hinh.chi_so.iter().zip(&s.hinh.delta_khung) {
            assert!(Vec3::from(*d).is_finite());
            let p = g.nv.dinh[i as usize];
            assert!(moc.iter().any(|m| m.distance(p) < 0.045), "{}: đỉnh {i} xa vùng vẫn dời", s.ten);
        }
    }
    let mut w = [0.0f32; 52];
    v.nut().iter().for_each(|k| w[k.chi_so()] = 1.0);
    let mut tt = vec![Trs::DON_VI; ra.xuong.len()];
    v.lai(&ra, &w, &mut tt);
    assert!(tt.iter().any(|t| *t != Trs::DON_VI), "{:?} không lái xương nào", v.ten());
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khop_them_doi_xung() {
        let g = dau_gia_co_moc();
        let l = g.khop.tim("joint_nose.L_tail").unwrap().vi_tri(&g.nv.dinh);
        let r = g.khop.tim("joint_nose.R_tail").unwrap().vi_tri(&g.nv.dinh);
        assert!((l.x + r.x).abs() < 1e-7 && (l.y - r.y).abs() < 1e-7 && (l.distance(TAM_DAU) - R_DAU).abs() < 1e-6);
    }
}
