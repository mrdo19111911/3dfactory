//! Test dữ liệu giả: dựng được, nhất quán kích thước; BoXuatGia qua `Box<dyn BoXuat>`.

use super::*;

/// Kiểm RIÊNG TƯ thay cho `NhanVat::kiem` / `Da::kiem` / `ChuyenDong::kiem` (còn `todo!`) — chờ LOI-1.5.
fn kiem_gia(nv: &NhanVat, cd: &ChuyenDong) {
    let n = nv.dinh.len();
    assert!(nv.dinh.iter().all(|p| p.is_finite()));
    assert!(nv.tam.iter().flatten().all(|&i| (i as usize) < n));
    let da = nv.da.as_ref().expect("có da");
    assert_eq!(da.so_dinh(), n);
    assert_eq!(da.con_tro[0], 0);
    assert_eq!(*da.con_tro.last().unwrap() as usize, da.xuong.len());
    assert_eq!(da.xuong.len(), da.trong_so.len());
    for i in 0..n {
        let (x, w) = da.hang(i);
        assert!(x.iter().all(|&b| (b as usize) < nv.khung.so_xuong()));
        assert!(w.windows(2).all(|c| c[0] >= c[1]), "đỉnh {i} không giảm dần");
        let tong: f32 = w.iter().sum();
        assert!((tong - 1.0).abs() <= nguong::TONG_TRONG_SO, "đỉnh {i}: Σw = {tong}");
    }
    for h in &nv.hinh {
        assert_eq!(h.chi_so.len(), h.delta.len());
        assert!(h.chi_so.windows(2).all(|c| c[0] < c[1]));
        assert!(h.chi_so.iter().all(|&i| (i as usize) < n));
    }
    let fb = cd.so_khung * cd.so_xuong;
    assert_eq!(cd.so_xuong, nv.khung.so_xuong());
    assert_eq!((cd.xoay.len(), cd.tinh_tien.len()), (fb, fb));
    assert!(cd.xoay.iter().all(|q| (q.length() - 1.0).abs() <= 1e-3));
    assert!(cd.hinh.iter().all(|(t, v)| v.len() == cd.so_khung && nv.vi_tri_hinh(t).is_some()));
}

#[test]
fn gia_dung_duoc_va_nhat_quan() {
    let g = DuLieuGia::moi();
    let nv = &g.nhan_vat;
    assert_eq!(nv.dinh.len(), SO_VONG * SO_TANG);
    assert_eq!(nv.tam.len(), 2 * SO_VONG * (SO_TANG - 1));
    assert_eq!(nv.khung.so_xuong(), 4);
    assert_eq!(nv.khung.vrm("leftLowerArm"), Some(2));
    assert!(nv.khung.duoi(3).abs_diff_eq(Vec3::new(CUOI as f32, CAO as f32, 0.0), 1e-6));
    assert_eq!(nv.hinh.len(), 1);
    assert!(!nv.hinh[0].chi_so.is_empty());
    assert!(nv.da.as_ref().unwrap().nhieu_nhat() <= 4);
    assert_eq!(g.chuyen_dong[0].so_khung, SO_KHUNG);
    kiem_gia(nv, &g.chuyen_dong[0]);
    match &g.anh[0] {
        Anh::Tho(a) => assert_eq!(a.dl.len(), (a.rong * a.cao * 4) as usize),
        Anh::Ma { .. } => panic!("ảnh giả phải thô"),
    }
    assert_eq!(g.vat_lieu[0].anh_mau, Some(0));
}

#[test]
fn he_gltf_dung() {
    // Hệ cục bộ xương là hệ phải, trục Y dọc xương (+x thế giới), Z = +z glTF.
    let nv = nhan_vat_gia();
    for x in &nv.khung.xuong {
        let m = x.nghi;
        assert!((m.determinant() - 1.0).abs() < 1e-6);
        assert_eq!(m.y_axis.truncate(), Vec3::X);
        assert_eq!(m.z_axis.truncate(), Vec3::Z);
    }
    // Đỉnh nằm trên ống bán kính 4 cm quanh trục y = 1,2, z = 0.
    for p in &nv.dinh {
        let r = Vec2::new(p.y - CAO as f32, p.z).length();
        assert!((r - BAN_KINH as f32).abs() < 1e-6);
    }
}

#[test]
fn bo_xuat_gia_qua_dyn() {
    let g = DuLieuGia::moi();
    let bo: Box<dyn BoXuat> = Box::new(BoXuatGia);
    assert_eq!((bo.ten(), bo.duoi()), ("gia", "gia"));
    let kq = bo.xuat(&g.goi(), &TuyChonXuat::default()).expect("xuất giả");
    assert_eq!(kq.byte, BYTE_GIA);
    assert_eq!(kq.thong_ke.so_dinh as usize, g.nhan_vat.dinh.len());
    assert_eq!((kq.thong_ke.so_hoat_anh, kq.thong_ke.so_khung), (1, SO_KHUNG as u32));
    let rong = NhanVat::default();
    let goi = GoiXuat { nhan_vat: &rong, ..g.goi() };
    assert!(matches!(bo.xuat(&goi, &TuyChonXuat::default()), Err(LoiXuat::DauVaoSai(_))));
}
