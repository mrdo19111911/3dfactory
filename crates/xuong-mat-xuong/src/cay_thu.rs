//! Thử luật cây cha (`cay`).

use super::*;

fn xuong(ten: &str) -> XuongMat {
    XuongMat { ten: ten.into(), cha: 0, dau: Default::default(), duoi: Default::default() }
}

#[test]
fn luat_ten() {
    assert_eq!(cha_theo_ten("head"), "");
    assert_eq!(cha_theo_ten("jaw"), "head");
    assert_eq!(cha_theo_ten("lip.B.L.001"), "lip.B.L");
    assert_eq!(cha_theo_ten("lip.B.R"), "jaw");
    assert_eq!(cha_theo_ten("tongue.002"), "tongue.001");
    assert_eq!(cha_theo_ten("lid.B.R"), "lid.T.R.003");
    assert_eq!(noi_voi("nose.L").as_deref(), Some("cheek.T.L.001"));
    assert_eq!(noi_voi("forehead.L.001"), None);
    assert_eq!(noi_voi("eye.L"), None);
    assert!(la_chuoi_so("brow.B.L.002") && !la_chuoi_so("brow.T.L") && !la_chuoi_so("nose"));
}

#[test]
fn nhom_cam_ham_theo_jaw() {
    // Cha biến đổi đổi sang phía hàm; xương nối (suy vị trí) giữ nguyên.
    assert_eq!(cha_theo_ten("jaw.L.001"), "jaw");
    assert_eq!(noi_voi("jaw.L.001").as_deref(), Some("jaw.L"));
    assert_eq!(cha_theo_ten("chin.R"), "jaw.R.001");
    assert_eq!(cha_theo_ten("cheek.B.L"), "chin.L");
    assert_eq!(cha_theo_ten("cheek.B.L.001"), "head");
    assert_eq!(noi_voi("cheek.B.L.001").as_deref(), Some("cheek.B.L"));
    assert_eq!(cha_theo_ten("chin"), "jaw");
    assert_eq!(cha_theo_ten("chin.001"), "chin");
    // Xương theo đầu nối đuôi xương theo hàm → cha head; xương ngoài nhóm giữ cha (= xương nối) cũ.
    assert_eq!(cha_theo_ten("brow.T.R"), "cheek.B.R.001");
    assert_eq!(noi_voi("brow.T.R").as_deref(), Some("cheek.B.R.001"));
    assert_eq!(cha_theo_ten("brow.T.R.001"), "brow.T.R");
    assert_eq!(cha_theo_ten("jaw.L"), "temple.L");
    assert_eq!(cha_theo_ten("lip.T.L"), "head");
    for t in ["jaw", "chin.L", "jaw.R.001", "cheek.B.R", "lip.B.L.001", "tongue.002", "chin.001"] {
        assert!(theo_ham(t), "{t}");
    }
    for t in ["head", "jaw.L", "temple.R", "brow.T.L", "cheek.B.L.001", "lip.T.R.001", "teeth.T", "cheek.T.L"] {
        assert!(!theo_ham(t), "{t}");
    }
}

#[test]
fn sap_to_po_va_vong() {
    let mut x: Vec<XuongMat> = ["lip.B.L.001", "lip.B.L", "eye.L", "jaw"].iter().map(|t| xuong(t)).collect();
    let hv = gan_cha(&mut x).unwrap();
    assert_eq!(hv, vec![2, 3, 1, 0]);
    kiem_cay(&x).unwrap();
    assert_eq!(ten_cha(&x, 0), "head");
    assert_eq!(ten_cha(&x, 3), "lip.B.L");
    let mut thieu = vec![xuong("lip.B.L")];
    assert!(gan_cha(&mut thieu).is_err());
    let mut sai = x.clone();
    sai[0].cha = 3;
    assert!(kiem_cay(&sai).is_err());
}
