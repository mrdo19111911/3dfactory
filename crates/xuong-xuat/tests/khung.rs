//! XUAT-2.1: mọi thân giả chạy không panic và trả Ok (đầu vào giả) hoặc đúng loại lỗi (đầu vào hỏng); interface dùng được từ ngoài crate.

use xuong_kieu::kieu::{Da, TenVrm};
use xuong_xuat::gia::{BoXuatGia, DuLieuGia};
use xuong_xuat::kieu::*;
use xuong_xuat::{bo_glb, cat_da, cay_nut, dang_ky, doi_ten, hinh, hoat_anh, khu_hoi, luoi, phap_tuyen, skin, vat_lieu};

/// Hàm đã có thân thật: phải Ok với đầu vào hợp lệ.
fn ok<T>(r: Result<T, LoiXuat>, id: &str) -> T {
    r.unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// Đầu vào hỏng: phải trả đúng loại lỗi (không panic, không `ChuaLam`).
fn sai_dau_vao<T>(r: Result<T, LoiXuat>, id: &str) {
    match r {
        Err(LoiXuat::DauVaoSai(_)) => {}
        Err(e) => panic!("{id}: cần DauVaoSai, được {e}"),
        Ok(_) => panic!("{id}: cần Err, được Ok"),
    }
}

#[test]
fn than_gia_khong_panic() {
    let g = DuLieuGia::moi();
    let nv = &g.nhan_vat;
    let da = nv.da.clone().unwrap_or_default();
    let cay = ok(cay_nut::dung(&nv.khung, BangTen::Vrm), "XUAT-2.2");
    assert_eq!(ok(cay_nut::sang_json(&cay), "XUAT-2.2").len(), cay.nut.len());
    sai_dau_vao(cay_nut::dung(&Default::default(), BangTen::Vrm), "XUAT-2.2 khung rỗng");
    let _ = skin::ma_tran_gan_nguoc(&nv.khung);
    ok(skin::json(4, 0, 0), "XUAT-2.3");
    let _ = (cat_da::k_du_dung(&da), cat_da::kieu_khop(300));
    ok(cat_da::dong_goi(&da, 4, 4), "XUAT-2.4");
    assert_eq!(phap_tuyen::tinh(&nv.dinh, &nv.tam).len(), nv.dinh.len());
    let _ = luoi::chi_so_nhom(&nv.tam, &nv.nhom_hieu_luc()[0], nv.dinh.len());
    let phap = phap_tuyen::tinh(&nv.dinh, &nv.tam);
    assert_eq!(ok(luoi::dung(nv, &phap), "XUAT-2.6").vi_tri.len(), nv.dinh.len());
    sai_dau_vao(luoi::dung(nv, &[]), "XUAT-2.6 phap rỗng");
    let hx = ok(hinh::dung(&nv.hinh, nv.dinh.len(), CachGhiHinh::Thua), "XUAT-2.7");
    assert_eq!(hx.len(), nv.hinh.len());
    assert_eq!(hinh::ten(&hx).len(), hx.len());
    let ten_hinh = vec!["phinh".to_string()];
    ok(hinh::extras(&ten_hinh), "XUAT-2.7");
    sai_dau_vao(hinh::extras(&["a".into(), "a".into()]), "XUAT-2.7 tên trùng");
    let mut q = g.chuyen_dong[0].xoay.clone();
    hoat_anh::cung_ban_cau(&mut q, 4);
    ok(hoat_anh::dung(&nv.khung, &g.chuyen_dong[0], &ten_hinh), "XUAT-2.8");
    assert_eq!(vat_lieu::mac_dinh().mau_goc, [0.80, 0.62, 0.52, 1.0]);
    ok(vat_lieu::chuan_bi_anh(&g.anh, 4096), "XUAT-2.9");
    ok(vat_lieu::json(&g.vat_lieu, &[0], &["image/png"]), "XUAT-2.9");
    assert!(matches!(khu_hoi::doc_lai(b"glTF"), Err(LoiXuat::Glb(_))));
    sai_dau_vao(khu_hoi::luoi_khung(&khu_hoi::DocLai::default(), 0, 0), "XUAT-2.10");
    assert_eq!(khu_hoi::lech_lon_nhat(&nv.dinh, &nv.dinh), 0.0);
    let _ = (doi_ten::ten_unity(TenVrm::Hips), doi_ten::tu_unity("Hips"));
    let _ = Da::default();
}

#[test]
fn bo_glb_va_kho_qua_dyn() {
    let g = DuLieuGia::moi();
    let bo: Box<dyn BoXuat> = Box::new(bo_glb::BoXuatGlb);
    assert_eq!((bo.ten(), bo.duoi()), ("glb", "glb"));
    ok(bo.xuat(&g.goi(), &TuyChonXuat::default()), "XUAT-2.11");
    let mut kho = dang_ky::KhoBoXuat::moi();
    ok(kho.dang_ky(Box::new(BoXuatGia)), "XUAT-2.12");
    let _ = (kho.theo_ten("gia").is_some(), kho.theo_duoi("glb").is_some(), kho.ten_tat_ca());
}

#[test]
fn mac_dinh_va_hien_thi() {
    let tc = TuyChonXuat::default();
    assert_eq!((tc.so_xuong_moi_dinh, tc.hinh, tc.bang_ten, tc.anh_canh_toi_da), (0, CachGhiHinh::Thua, BangTen::Vrm, 4096));
    assert_eq!(ThongKeXuat::default().kieu_khop, KieuKhop::U8);
    assert!(LoiXuat::ChuaLam("XUAT-2.2").to_string().contains("XUAT-2.2"));
    let e: Box<dyn std::error::Error> = Box::new(LoiXuat::ThieuXuongVrm(vec!["hips".into()]));
    assert!(e.to_string().contains("hips"));
    let m = MetaVrm::default();
    assert!(m.con_giu_cho());
    assert_eq!(m.avatar_permission.ten(), "onlyAuthor");
    assert_eq!(m.commercial_usage.ten(), "personalNonProfit");
    assert_eq!(m.modification.ten(), "prohibited");
    assert!(!m.allow_redistribution && !m.allow_excessively_sexual_usage);
    let v = ThemVrm::default();
    assert!(v.bieu_cam.is_empty() && v.nhin.is_none() && v.nguoi_dau.is_empty());
    assert_eq!(KieuNguoiDau::default().ten(), "auto");
    assert_eq!(CheDoChan::default().ten(), "none");
    assert_eq!(KieuNhin::Xuong.ten(), "bone");
}
