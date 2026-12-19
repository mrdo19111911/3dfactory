//! G4: thẻ Biểu cảm — bấm "Cười" → một ApMau đặt đúng núm, giữ khoá không phải ARKit; ô chớp/nhìn phát LenhXem.
use std::collections::BTreeMap;
use xuong_bang::bieu_cam::{BangBieuCam, CHU_CHOP};
use xuong_bang::chay_thu::{bam, chay_khung};
use xuong_bang::gia;
use xuong_bang::kieu::*;

fn bam_chu(chu: &str, xem: &XemBoCuc) -> Vec<Lenh> {
    let mut b = BangBieuCam::default();
    let mut k = chay_khung(&mut b, xem, vec![vec![]]);
    let o = b.vi_tri.lay(chu).expect("nút phải được vẽ");
    let r = chay_khung(&mut b, xem, [vec![vec![]], bam(o.center())].concat());
    k.extend(r);
    k.into_iter().flat_map(|k| k.lenh).collect()
}

fn xem() -> XemBoCuc {
    let mut x = XemBoCuc::default();
    x.tao_mat = gia::tao_mat();
    let mat: BTreeMap<String, f32> = [("eyeBlinkLeft".to_string(), 1.0), ("Eo thon".to_string(), 0.5)].into();
    x.thu_vien.hien_tai.mat = Some(mat);
    x
}

#[test]
fn bam_cuoi_dat_dung_num() {
    let l = bam_chu("Cười", &xem());
    assert_eq!(l.len(), 1, "{l:?}");
    let Lenh::ApMau { moi, .. } = &l[0] else { panic!("{l:?}") };
    let m = moi.mat.as_ref().unwrap();
    assert_eq!(m.get("mouthSmileLeft"), Some(&0.8));
    assert_eq!(m.get("Eo thon"), Some(&0.5));
    assert!(!m.contains_key("eyeBlinkLeft"), "núm ARKit cũ phải bị bỏ");
}

#[test]
fn mat_nghi_ve_khong_va_o_chop_phat_lenh_xem() {
    let l = bam_chu("Mặt nghỉ", &xem());
    let Lenh::ApMau { moi, .. } = &l[0] else { panic!("{l:?}") };
    assert_eq!(moi.mat.as_ref().unwrap().len(), 1);
    let l = bam_chu(CHU_CHOP, &xem());
    assert!(matches!(l.as_slice(), [Lenh::Xem(LenhXem::ChopMat(true))]), "{l:?}");
}
