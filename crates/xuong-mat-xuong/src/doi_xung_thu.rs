use super::*;
use crate::kieu::{KhopDinh, KHONG_CHA};

fn xuong(ten: &str, p: Vec3) -> XuongMat {
    XuongMat { ten: ten.into(), cha: KHONG_CHA, dau: KhopDinh::co_dinh(p), duoi: KhopDinh::co_dinh(p + Vec3::Y * 0.01) }
}

#[test]
fn ghep_dinh() {
    let dinh = vec![
        Vec3::new(0.01, 1.0, 0.0),
        Vec3::new(-0.01, 1.0, 0.00002),
        Vec3::new(0.0, 1.1, 0.0),
        Vec3::new(0.03, 1.0, 0.0),
        Vec3::new(f32::NAN, 0.0, 0.0),
    ];
    let g = guong_dinh(&dinh, DUNG_SAI_DINH);
    assert_eq!(g, vec![1, 0, 2, KHONG_GUONG, KHONG_GUONG]);
    assert!(guong_dinh(&dinh, 0.0).iter().all(|&j| j == KHONG_GUONG));
    assert!(guong_dinh(&[], DUNG_SAI_DINH).is_empty());
}

#[test]
fn ghep_xuong_theo_ho() {
    let x = vec![
        xuong("moi.ngoai.L.00", Vec3::new(0.02, 1.0, 0.0)),
        xuong("moi.ngoai.R.07", Vec3::new(-0.0212, 1.0, 0.0)),
        xuong("moi.trong.R.16", Vec3::new(-0.0201, 1.0, 0.0)),
        xuong("lip.T", Vec3::new(0.0, 1.1, 0.0)),
        xuong("mi.bo.L.01", Vec3::new(0.05, 1.2, 0.0)),
    ];
    assert_eq!(ho_xuong("moi.ngoai.L.07"), "moi.ngoai");
    assert_eq!(ho_xuong("lip.B.R.001"), "lip.B");
    // moi.ngoai.L.00 ghép moi.ngoai.R.07 (cùng họ) dù moi.trong.R.16 gần hơn; lip.T giữa mặt ghép chính nó.
    assert_eq!(guong_xuong(&x, &[], DUNG_SAI_XUONG), vec![1, 0, KHONG_GUONG, 3, KHONG_GUONG]);
    // Hai đầu trùng ở giữa: ghép theo tên đổi bên.
    let giua = vec![xuong("lip.B.L", Vec3::ZERO), xuong("lip.B.R", Vec3::ZERO), xuong("lip.B", Vec3::ZERO)];
    assert_eq!(guong_xuong(&giua, &[], DUNG_SAI_XUONG), vec![1, 0, 2]);
    let mut hong = x.clone();
    hong[0].dau = KhopDinh { chi_so: vec![9], trong_so: vec![1.0], lech: Vec3::ZERO };
    assert_eq!(guong_xuong(&hong, &[], DUNG_SAI_XUONG)[..2], [KHONG_GUONG, KHONG_GUONG]);
}

#[test]
fn trung_binh_khoang_cach() {
    let kc = vec![vec![(0, 1.0), (2, 5.0), (3, 2.0)], vec![(1, 3.0), (3, 4.0)], vec![(0, 7.0)]];
    let gd = vec![1, 0, KHONG_GUONG];
    let gx = vec![1, 0, KHONG_GUONG, 3];
    let r = doi_xung_kc(&kc, &gd, &gx);
    assert_eq!(r[0], vec![(0, 2.0), (2, 5.0), (3, 3.0)]);
    assert_eq!(r[1], vec![(1, 2.0), (3, 3.0)]);
    assert_eq!(r[2], kc[2]);
    // Thiếu bên gương → bỏ.
    let r = doi_xung_kc(&[vec![(0, 1.0)], vec![]], &[1, 0], &[1, 0]);
    assert!(r[0].is_empty());
}
