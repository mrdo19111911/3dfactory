//! Dữ liệu giả cho vùng mí / nhãn cầu: hai nhãn cầu (cầu UV) + hai vỏ mí của `xuong_mat_hinh::gia_mi` (khe
//! giữa 8 mm), khớp rigify `joint_eye.*`, bờ mí `joint_lid.T/B.*` đặt trên hàng bờ. Chỉ biên dịch khi test.
#![cfg(test)]

use crate::kieu::{VaoVung, Vec3};
use xuong_mat::kieu::Muc;
use xuong_kieu::kieu::{KhopDinh, LoaiBe, NhanVat, NhomLuoi};
use xuong_mat::kieu::{KhopRigify, NhomTrongSo};
use xuong_mat_hinh::gia::cau;
use xuong_mat_hinh::gia_mi::{them_mi, MotMi, DAY_MI, NHAN_CAU};

/// Đầu giả: lưới (mắt trước, rồi vỏ mí), khớp, nhóm trọng số rỗng, thông tin vỏ mí.
pub struct DauMi {
    pub nv: NhanVat,
    pub khop: KhopRigify,
    pub nhom: NhomTrongSo,
    pub mi: Vec<MotMi>,
}

impl DauMi {
    pub fn vao(&self) -> VaoVung<'_> {
        VaoVung { luoi: &self.nv, nen_goc: &self.nv.dinh, l3: &[], nhom: &self.nhom, khop: &self.khop, muc: Muc::Phim }
    }
}

/// Đầu giả mí + mắt, khe giữa 8 mm.
pub fn dau_gia_mi_mat() -> DauMi {
    let (mut d, mut t) = (Vec::new(), Vec::new());
    for (c, r) in NHAN_CAU {
        let (dm, tm) = cau(c, r, 12, 24);
        let o = d.len() as u32;
        t.extend(tm.iter().map(|x| x.map(|i| i + o)));
        d.extend(dm);
    }
    let so_mat = t.len() as u32;
    let mi: Vec<MotMi> = NHAN_CAU.iter().map(|&(c, r)| them_mi(&mut d, &mut t, c, r + DAY_MI, 0.008)).collect();
    let mut khop = KhopRigify::default();
    for (b, (ten, (c, r))) in ["L", "R"].iter().zip(NHAN_CAU).enumerate() {
        khop.them(&format!("joint_eye.{ten}_head"), KhopDinh::co_dinh(c));
        khop.them(&format!("joint_eye.{ten}_tail"), KhopDinh::co_dinh(c + Vec3::Z * r));
        // Bờ: khoé ngoài, 3 điểm giữa (cột 4, 8, 12 của 17), khoé trong; bên phải khoé ngoài ở −x.
        let rr = r + DAY_MI;
        let s = if b == 0 { 1.0 } else { -1.0 };
        let khoe = |dau: f32| KhopDinh::co_dinh(c + rr * Vec3::new(dau * 45f32.to_radians().sin(), 0.0, 45f32.to_radians().cos()));
        let cot = |v: &[u32], j: usize| KhopDinh { chi_so: vec![v[j - 1]], trong_so: vec![1.0], lech: Vec3::ZERO };
        let thu: [usize; 3] = if b == 0 { [12, 8, 4] } else { [4, 8, 12] };
        let m = &mi[b];
        khop.them(&format!("joint_lid.T.{ten}_head"), khoe(s));
        for (k, j) in thu.iter().enumerate() {
            let hau = ["_tail", ".001_tail", ".002_tail"][k];
            khop.them(&format!("joint_lid.T.{ten}{hau}"), cot(&m.cap.tren, *j));
        }
        khop.them(&format!("joint_lid.T.{ten}.003_tail"), khoe(-s));
        for (k, j) in thu.iter().rev().enumerate() {
            let hau = ["_tail", ".001_tail", ".002_tail"][k];
            khop.them(&format!("joint_lid.B.{ten}{hau}"), cot(&m.cap.duoi, *j));
        }
        khop.them(&format!("joint_lid.B.{ten}.003_tail"), khoe(s));
    }
    let nhom = vec![
        NhomLuoi { tam: 0..so_mat, vat_lieu: 1, loai: LoaiBe::Mat },
        NhomLuoi { tam: so_mat..t.len() as u32, vat_lieu: 0, loai: LoaiBe::Da },
    ];
    let nv = NhanVat { ten: "dau_gia_mi".into(), dinh: d, tam: t, nhom, ..Default::default() };
    DauMi { nv, khop, nhom: NhomTrongSo::rong(), mi }
}
