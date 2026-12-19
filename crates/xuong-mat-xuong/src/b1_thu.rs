//! Thử `b1` trên dữ liệu giả: 2 xương thân (neck, head) + 3 xương mặt (jaw, chin dưới jaw, lip.T dưới head).

use super::*;
use crate::kieu::KhopDinh;

fn xuong(ten: &str, cha: u16, p: Vec3) -> XuongMat {
    XuongMat { ten: ten.into(), cha, dau: KhopDinh::co_dinh(p), duoi: KhopDinh::co_dinh(p + Vec3::Z * 0.01) }
}

fn gia() -> (Vec<Vec3>, Da, Vec<XuongMat>) {
    let dinh = vec![Vec3::new(0.0, 1.50, 0.08), Vec3::new(0.0, 1.55, 0.09), Vec3::new(0.0, 1.45, 0.05), Vec3::new(0.0, 1.53, 0.09)];
    let xuong = vec![xuong("jaw", KHONG_CHA, Vec3::new(0.0, 1.52, 0.02)), xuong("chin", 0, Vec3::new(0.0, 1.50, 0.07)), xuong("lip.T", KHONG_CHA, Vec3::new(0.0, 1.55, 0.08))];
    // Hàng: v0 chin 1; v1 head thân 1; v2 neck 0,5 + head 0,5; v3 lip.T 0,5 + jaw 0,5.
    let da = Da { con_tro: vec![0, 1, 2, 4, 6], xuong: vec![3, 1, 0, 1, 4, 2], trong_so: vec![1.0, 1.0, 0.5, 0.5, 0.5, 0.5] };
    (dinh, da, xuong)
}

#[test]
fn cay_con_va_tu_the() {
    let (_, _, x) = gia();
    assert_eq!(cay_con_ham(&x), [true, true, false]);
    let tt = tu_the_chuan(0.2);
    assert_eq!(tt.len(), 12);
    assert!(tt.iter().filter(|t| t.goc_ham == 0.0).count() == 6 && tt.iter().all(|t| t.xoay_dau.is_normalized()));
    assert_eq!(p95_max(&[]), (0.0, 0.0));
    let (p, m) = p95_max(&(1..=100).map(|k| k as f32).collect::<Vec<_>>());
    assert_eq!((p, m), (95.0, 100.0));
}

#[test]
fn lech_dung_nhom() {
    let (dinh, da, x) = gia();
    let nghi_dau = Mat4::from_translation(Vec3::new(0.0, 1.57, -0.03));
    let vao = VaoB1 { dinh: &dinh, da: &da, so_than: 2, dau: 1, nghi_dau, xuong: &x };
    let tap = [0, 1, 2, 3];
    let cui = TuTheB1 { ten: "cúi".into(), xoay_dau: Quat::from_rotation_x(0.6), goc_ham: 0.0 };
    let l = lech_cung(&vao, &cui, &tap).unwrap();
    assert!(l[0] < 1e-6 && l[1] < 1e-6 && l[3] < 1e-6, "{l:?}");
    assert!(l[2] > 1e-3, "cổ không theo đầu: {l:?}");
    let ha = TuTheB1 { ten: "há".into(), xoay_dau: Quat::IDENTITY, goc_ham: 0.3 };
    let l = lech_cung(&vao, &ha, &tap).unwrap();
    assert!(l[0] < 1e-6, "chin dưới jaw đi cứng theo hàm: {l:?}");
    assert!(l[1] > 1e-3 && l[3] > 1e-3, "đỉnh theo đầu lệch khỏi head∘ham: {l:?}");
    // Đổi cha chin sang head → v0 hết cứng theo hàm.
    let mut x2 = x.clone();
    x2[1].cha = KHONG_CHA;
    let vao2 = VaoB1 { xuong: &x2, ..vao };
    assert!(lech_cung(&vao2, &ha, &[0]).unwrap()[0] > 1e-3);
}

#[test]
fn y_va_loi() {
    let (dinh, da, x) = gia();
    let nghi_dau = Mat4::from_translation(Vec3::new(0.0, 1.57, -0.03));
    let vao = VaoB1 { dinh: &dinh, da: &da, so_than: 2, dau: 1, nghi_dau, xuong: &x };
    assert!((y_he_dau(&nghi_dau, dinh[0]) + 0.07).abs() < 1e-6);
    assert!((y_co_cao_nhat(&vao, 0).unwrap() - (1.45 - 1.57)).abs() < 1e-6);
    assert!(y_co_cao_nhat(&vao, 5).is_none());
    let tt = &tu_the_chuan(0.1)[0];
    assert!(lech_cung(&vao, tt, &[9]).is_err());
    let khong_ham: Vec<XuongMat> = x[1..].to_vec();
    assert!(lech_cung(&VaoB1 { xuong: &khong_ham, ..vao }, tt, &[0]).is_err());
}
