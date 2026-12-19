//! Biểu cảm giả `BieuCamGia` (3 biểu cảm trên 6 xương mặt của `gia::khung_gia`). Re-export qua `gia`.

use super::TEN_BIEU_CAM;
use xuong_kieu::kieu::*;

/// Biểu cảm giả: mỗi biểu cảm = danh sách (xương, xoay thêm, dịch thêm) cộng lên TRS nghỉ cục bộ.
#[derive(Clone, Debug, PartialEq)]
pub struct BieuCamGia {
    pub xuong_mat: Vec<usize>,
    /// TRS nghỉ cục bộ của mọi xương (`dong_hoc::nghi_cuc_bo`).
    pub nghi: Vec<Trs>,
    pub bieu_cam: Vec<(String, Vec<(usize, Quat, Vec3)>)>,
}

impl BieuCamGia {
    /// Dựng từ khung của `nv` (tra xương theo tên; khung phải là `khung_gia()`).
    pub fn moi(nv: &NhanVat) -> Self {
        let k = &nv.khung;
        let b = |ten: &str| k.vi_tri(ten).expect("xương mặt giả");
        let mm = |x: f32, y: f32| Vec3::new(x, y, 0.0) * 1e-3;
        let q0 = Quat::IDENTITY;
        let bieu_cam = vec![
            (b("ham"), Quat::from_rotation_x(20f32.to_radians()), Vec3::ZERO),
            (b("khoe_mieng_trai"), q0, mm(0.0, -3.0)),
            (b("khoe_mieng_phai"), q0, mm(0.0, -3.0)),
        ];
        let cuoi = vec![(b("khoe_mieng_trai"), q0, mm(4.0, 4.0)), (b("ma_trai"), q0, mm(0.0, 3.0))];
        let may = vec![
            (b("long_may_trai"), Quat::from_rotation_z(5f32.to_radians()), mm(0.0, 5.0)),
            (b("long_may_phai"), Quat::from_rotation_z(-5f32.to_radians()), mm(0.0, 5.0)),
        ];
        let ds = [bieu_cam, cuoi, may];
        BieuCamGia {
            xuong_mat: (0..k.so_xuong()).filter(|&i| k.xuong[i].lop == LopXuong::Mat).collect(),
            nghi: nghi_cuc_bo(k),
            bieu_cam: TEN_BIEU_CAM.iter().zip(ds).map(|(t, v)| (t.to_string(), v)).collect(),
        }
    }
}

impl BieuCamXuong for BieuCamGia {
    fn so(&self) -> usize {
        self.bieu_cam.len()
    }
    fn ten(&self, i: usize) -> &str {
        &self.bieu_cam[i].0
    }
    fn xuong_mat(&self) -> &[usize] {
        &self.xuong_mat
    }
    fn tu_the(&self, i: usize, ra: &mut TuThe) {
        for &(b, q, t) in &self.bieu_cam[i].1 {
            if let (Some(o), Some(n)) = (ra.cuc_bo.get_mut(b), self.nghi.get(b)) {
                *o = Trs { t: n.t + t, r: (n.r * q).normalize(), s: n.s };
            }
        }
    }
}
