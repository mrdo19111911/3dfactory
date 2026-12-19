//! Test dữ liệu giả (XUAT-5.1): kích thước nhất quán, da Σw = 1, đúng 6 xương mặt, 3 biểu cảm qua `&dyn`.

use super::*;

#[test]
fn khung_va_luoi_nhat_quan() {
    let nv = nhan_vat_gia();
    assert_eq!(nv.khung.so_xuong(), SO_XUONG_THAN + SO_XUONG_MAT);
    assert_eq!(nv.dinh.len(), SO_VONG * SO_TANG);
    assert_eq!(nv.tam.len(), 2 * SO_VONG * (SO_TANG - 1));
    assert_eq!(nv.kiem(), Ok(()));
    let mat: Vec<usize> = (0..nv.khung.so_xuong()).filter(|&i| nv.khung.xuong[i].lop == LopXuong::Mat).collect();
    assert_eq!(mat, (2..8).collect::<Vec<_>>());
    assert!(mat.iter().all(|&i| nv.khung.xuong[i].cha == Some(1)));
}

#[test]
fn da_tong_mot_va_tro_ca_xuong_mat() {
    let nv = nhan_vat_gia();
    let da = nv.da.as_ref().unwrap();
    assert_eq!(da.con_tro.len(), nv.dinh.len() + 1);
    let mut dung = vec![false; nv.khung.so_xuong()];
    for i in 0..nv.dinh.len() {
        let (x, w) = da.hang(i);
        let s: f32 = w.iter().sum();
        assert!((s - 1.0).abs() <= 1e-5, "đỉnh {i}: Σw = {s}");
        assert!(w.windows(2).all(|c| c[0] >= c[1]) && w.iter().all(|&v| v > 0.0));
        x.iter().for_each(|&b| dung[b as usize] = true);
    }
    assert!(dung.iter().all(|&d| d), "mọi xương (gồm 6 xương mặt) đều có đỉnh: {dung:?}");
}

#[test]
fn bieu_cam_qua_dyn() {
    let nv = nhan_vat_gia();
    let bc = BieuCamGia::moi(&nv);
    let d: &dyn BieuCamXuong = &bc;
    assert_eq!(d.so(), 3);
    let ten: Vec<&str> = (0..d.so()).map(|i| d.ten(i)).collect();
    assert_eq!(ten, TEN_BIEU_CAM);
    assert_eq!(d.xuong_mat().len(), SO_XUONG_MAT);
    for i in 0..d.so() {
        let mut tt = nv.tu_the_nghi();
        let nghi = tt.clone();
        d.tu_the(i, &mut tt);
        let doi: Vec<usize> = (0..tt.cuc_bo.len()).filter(|&b| tt.cuc_bo[b] != nghi.cuc_bo[b]).collect();
        assert!(!doi.is_empty() && doi.iter().all(|b| d.xuong_mat().contains(b)), "biểu cảm {i}: {doi:?}");
    }
}

#[test]
fn chuyen_dong_va_hoat_anh() {
    let nv = nhan_vat_gia();
    let cd = chuyen_dong_gia(&nv);
    assert_eq!(cd.kiem(&nv.khung), Ok(()));
    let ha = hoat_anh_gia();
    assert_eq!(ha.thoi_gian.len(), SO_KHUNG);
    assert!(ha.xoay.iter().all(|(_, q)| q.len() == SO_KHUNG));
    assert!(ha.tinh_tien.iter().all(|(_, t)| t.len() == SO_KHUNG));
    // Khoá 2 nằm giữa 0 và 4 trên slerp (đoạn tuyến tính cho 5.4 rút).
    let q = &ha.xoay[1].1;
    assert!(q[0].slerp(q[4], 0.5).angle_between(q[2]) < 1e-5);
}

#[test]
fn goi_va_anh() {
    let dl = DuLieuGiaWeb::moi();
    let g = dl.goi();
    assert_eq!(g.bieu_cam.map(|b| b.so()), Some(3));
    assert_eq!(g.chuyen_dong.len(), 1);
    match &dl.anh[0] {
        Anh::Tho(a) => assert_eq!((a.rong, a.cao, a.dl.len()), (64, 32, 64 * 32 * 4)),
        _ => panic!("ảnh giả phải thô"),
    }
}
