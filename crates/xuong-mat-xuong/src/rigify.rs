//! Xương rigify mặt dựng từ khớp tổ hợp đỉnh (`joint_<tên>_head` / `joint_<tên>_tail`) + nhóm trọng số đầu.
//!
//! Danh sách xương lấy từ TÊN nhóm trọng số (`DEF-`/`MCH-`/`ORG-` + gốc tên mặt, bỏ tai) theo thứ tự tệp:
//! 93 nhóm đầu − 10 nhóm tai (`ear.*`) = 83 xương. CharMorph chỉ lưu khớp ĐẦU cho xương không nối liền cha;
//! xương nối liền lấy đầu = đuôi cha nối (`cay::noi_voi`): chuỗi số (`X.00k` ← `X.00(k−1)`) hoặc bảng quy ước
//! rigify (`cay::DAU_CHUOI`, chờ xác nhận bằng `metarig.blend`). Đầu/đuôi là `KhopDinh` nên đi theo dáng.

use crate::cay::{gan_cha, la_chuoi_so, noi_voi};
use crate::kieu::{KhopRigify, LoiMat, NhomTrongSo, XuongMat, KHONG_CHA};

/// Gốc tên (phần trước dấu chấm đầu) của xương mặt rigify; tai (`ear`) KHÔNG thuộc 83 xương mặt.
pub const GOC_MAT: [&str; 13] =
    ["brow", "cheek", "chin", "forehead", "jaw", "lid", "lip", "nose", "pupil", "temple", "tongue", "eye", "teeth"];
const TIEN_TO: [&str; 3] = ["DEF-", "MCH-", "ORG-"];

/// Đầu xương lấy từ đâu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NguonDau {
    /// Khớp `joint_<x>_head` có trong dữ liệu.
    Rieng,
    /// Đuôi xương trước trong chuỗi số (`X.00k` ← `X.00(k−1)`).
    ChuoiSo,
    /// Đuôi cha nối theo bảng quy ước rigify (suy, chờ xác nhận bằng metarig.blend).
    QuyUoc,
}

/// Kết quả dựng: xương (thứ tự tô-pô, cha trước con) + nguồn đầu từng xương (cùng chỉ số).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XuongRigify {
    pub xuong: Vec<XuongMat>,
    pub nguon_dau: Vec<NguonDau>,
}

/// Tên nhóm trọng số → tên xương mặt (bỏ tiền tố); None nếu không phải xương mặt (vd tai, thân).
pub fn ten_xuong_tu_nhom(ten_nhom: &str) -> Option<&str> {
    let ten = TIEN_TO.iter().find_map(|t| ten_nhom.strip_prefix(t))?;
    let goc = ten.split('.').next()?;
    GOC_MAT.contains(&goc).then_some(ten)
}

fn khop<'a>(k: &'a KhopRigify, xuong: &str, dau: bool) -> Option<&'a xuong_kieu::kieu::KhopDinh> {
    k.tim(&format!("joint_{xuong}_{}", if dau { "head" } else { "tail" }))
}

/// Dựng xương mặt rigify; thiếu khớp đuôi, hoặc thiếu đầu mà không suy được → `LoiMat::ThieuDuLieu`.
pub fn dung_rigify(khop_r: &KhopRigify, nhom: &NhomTrongSo) -> Result<XuongRigify, LoiMat> {
    let (mut xuong, mut nguon) = (Vec::new(), Vec::new());
    for ten in nhom.ten.iter().filter_map(|t| ten_xuong_tu_nhom(t)) {
        let duoi = khop(khop_r, ten, false).ok_or_else(|| LoiMat::ThieuDuLieu(format!("joint_{ten}_tail")))?;
        let (dau, ng) = match khop(khop_r, ten, true) {
            Some(d) => (d, NguonDau::Rieng),
            None => {
                let cha = noi_voi(ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("joint_{ten}_head (xương rời, không suy được)")))?;
                let d = khop(khop_r, &cha, false).ok_or_else(|| LoiMat::ThieuDuLieu(format!("joint_{cha}_tail (đầu của {ten})")))?;
                (d, if la_chuoi_so(ten) { NguonDau::ChuoiSo } else { NguonDau::QuyUoc })
            }
        };
        xuong.push(XuongMat { ten: ten.to_string(), cha: KHONG_CHA, dau: dau.clone(), duoi: duoi.clone() });
        nguon.push(ng);
    }
    if xuong.is_empty() {
        return Err(LoiMat::ThieuDuLieu("nhóm trọng số xương mặt rigify".into()));
    }
    let hv = gan_cha(&mut xuong)?;
    let nguon_dau = hv.iter().map(|&i| nguon[i]).collect();
    Ok(XuongRigify { xuong, nguon_dau })
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_kieu::kieu::{KhopDinh, Vec3};

    fn diem(x: f32) -> KhopDinh {
        KhopDinh::co_dinh(Vec3::new(x, 0.0, 0.0))
    }

    #[test]
    fn dung_tu_khop_gia() {
        let mut nhom = NhomTrongSo::rong();
        for t in ["DEF-lid.B.L", "DEF-lid.T.L.003", "DEF-ear.L", "MCH-eye.L", "DEF-lid.T.L.001", "DEF-lid.T.L.002"] {
            nhom.them(t, &[], &[]);
        }
        nhom.them("DEF-lid.T.L", &[], &[]);
        nhom.them("DEF-spine", &[], &[]);
        let mut k = KhopRigify::default();
        k.them("joint_lid.T.L_head", diem(0.0));
        for (t, x) in [("lid.T.L", 1.0), ("lid.T.L.001", 2.0), ("lid.T.L.002", 3.0), ("lid.T.L.003", 4.0), ("lid.B.L", 5.0)] {
            k.them(&format!("joint_{t}_tail"), diem(x));
        }
        k.them("joint_eye.L_head", diem(8.0));
        k.them("joint_eye.L_tail", diem(9.0));
        let r = dung_rigify(&k, &nhom).unwrap();
        let ten: Vec<&str> = r.xuong.iter().map(|x| x.ten.as_str()).collect();
        assert_eq!(ten, ["eye.L", "lid.T.L", "lid.T.L.001", "lid.T.L.002", "lid.T.L.003", "lid.B.L"]);
        use NguonDau::*;
        assert_eq!(r.nguon_dau, [Rieng, Rieng, ChuoiSo, ChuoiSo, ChuoiSo, QuyUoc]);
        assert_eq!(r.xuong[5].dau, diem(4.0));
        assert_eq!(r.xuong[2].dau, diem(1.0));
        assert_eq!(r.xuong[5].cha, 4);
        let i = k.ten.iter().position(|t| t == "joint_lid.T.L.003_tail").unwrap();
        k.ten.remove(i);
        k.khop.remove(i);
        assert!(dung_rigify(&k, &nhom).is_err());
    }
}
