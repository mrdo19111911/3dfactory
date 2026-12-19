//! Kiểm dữ liệu giả của xuong-vai (VAI-0.2) + mọi chữ ký khung gọi được.

use xuong_vai::kieu::*;
use xuong_vai::{bam_truot, chuyen_trong_so, day_ao, do_xuyen, ghim_than, gia, mat_na_an, nap_kho};
use xuong_vai::{phan_loai_manh, proxy, vai_rong, vay_lo_xo, vua_dang};

#[test]
fn kho_gia_hai_bo_co_lop() {
    let kho: &dyn KhoDo = &gia::KhoGia;
    let ds = kho.liet_ke();
    assert_eq!(ds, vec!["bo_ao_tru".to_string(), "bo_vay_non".to_string()]);
    let ao = kho.nap("bo_ao_tru").unwrap();
    let vay = kho.nap("bo_vay_non").unwrap();
    assert_eq!((ao.manh.len(), vay.manh.len()), (1, 1));
    assert_eq!((ao.manh[0].loai, ao.manh[0].lop), (LoaiManh::Om, LopDo::Ngoai));
    assert_eq!((vay.manh[0].loai, vay.manh[0].lop), (LoaiManh::Rong, LopDo::Ngoai));
    assert!(kho.nap("khong_co").is_err());
}

#[test]
fn ten_loai_lop_khu_hoi() {
    for l in [LoaiManh::Om, LoaiManh::Rong, LoaiManh::Cung] {
        assert_eq!(LoaiManh::tu_ten(l.ten()), Some(l));
    }
    for l in [LopDo::Trong, LopDo::Ngoai, LopDo::Giay, LopDo::PhuKien] {
        assert_eq!(LopDo::tu_ten(l.ten()), Some(l));
    }
}

#[test]
fn than_tru_hop_le() {
    let t = gia::than_tru();
    assert_eq!((t.dinh.len(), t.tam.len()), (2050, 4096));
    assert_eq!(t.khung.so_xuong(), 3);
    assert_eq!(t.da.so_dinh(), t.dinh.len());
    for i in 0..t.da.so_dinh() {
        let (_, w) = t.da.hang(i);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
    // lưới kín, pháp tuyến hướng ra: thể tích dương ≈ π r² h
    let the_tich: f64 = t.tam.iter().map(|f| {
        let [a, b, c] = f.map(|i| t.dinh[i as usize].as_dvec3());
        a.dot(b.cross(c)) / 6.0
    }).sum();
    let mong = std::f64::consts::PI * 0.01 * 0.8;
    assert!(the_tich > 0.97 * mong && the_tich < mong, "{the_tich}");
    // trường kc giải tích: đỉnh thân trên mặt (kc ≈ 0), áo cách 5 mm
    let kc = gia::TruGiai::than();
    assert!(t.dinh.iter().all(|p| kc.kc(*p).0.abs() < 1e-5));
    assert!(gia::ao_tru().dinh.iter().all(|p| (kc.kc(*p).0 - 0.005).abs() < 1e-5));
    let mac = t.mac();
    assert_eq!(mac.moc.len(), 5);
}

#[test]
fn vay_non_eo_va_phap_tuyen() {
    let v = gia::vay_non();
    assert_eq!(v.dinh.len(), 32 * 17);
    assert!(v.dinh[512..].iter().all(|p| (p.y - 1.0).abs() < 1e-6));
    for f in &v.tam {
        let [a, b, c] = f.map(|i| v.dinh[i as usize]);
        let n = (b - a).cross(c - a);
        let giua = (a + b + c) / 3.0;
        assert!(n.dot(Vec3::new(giua.x, 0.0, giua.z)) > 0.0);
    }
}

#[test]
fn khung_goi_duoc() {
    let t = gia::than_tru();
    let than = t.mac();
    let kc = gia::TruGiai::than();
    let kho = gia::KhoGia;
    let mut bo = kho.nap("bo_ao_tru").unwrap();
    let ao = bo.manh[0].clone();
    phan_loai_manh::phan_loai_bo(&mut bo, &than, &kc, &[]);
    let _ = (phan_loai_manh::doc_ghi_de("[]"), nap_kho::doc_ket_qua("{}"));
    assert_eq!(vua_dang::vua_dang(&bo, &than).manh.len(), 1);
    let _ = vua_dang::vua_dang_voi(&bo, &than, &kc, KHOANG_HO);
    assert_eq!(chuyen_trong_so::chuyen_trong_so(&ao, &than).so_dinh(), ao.dinh.len());
    assert_eq!(chuyen_trong_so::da_mot_xuong(3, 2).hang(1), (&[2u32][..], &[1.0f32][..]));
    let ax = bam_truot::bam(&ao, &than);
    assert_eq!(bam_truot::ap_bam(&ax, &t.dinh, &t.tam).len(), ao.dinh.len());
    assert_eq!(mat_na_an::mat_na_an(&than, &[&ao]).len(), t.tam.len());
    let mut d = ao.dinh.clone();
    day_ao::day_ao(&mut d, &kc, KHOANG_HO);
    let an = vec![false; t.tam.len()];
    let _ = do_xuyen::do_xuyen(&d, &kc, &an);
    let _ = do_xuyen::do_xuyen_than(&d, &ao.tam, &than, &kc, &an);
    let vay = gia::vay_non();
    let gt = ghim_than::chon_ghim(&vay, &than, &kc, 0.01);
    let _ = ghim_than::cap_nhat_ghim(&gt, &t.dinh, &t.tam, 0.0);
    let px = proxy::dung_proxy(&vay, 5000);
    assert_eq!(proxy::ap_proxy(&px, &px.dinh).len(), px.dinh.len());
    let mut mp = vai_rong::khoi_tao(&vay, &than, &ThamSoVai::default(), 0.2);
    vai_rong::buoc_rong(&mut mp, &t.dinh, &t.tam, &kc, 1.0 / 60.0);
    let _ = vai_rong::dinh_dep(&mp);
    let lx = xuong_toc::kieu::ThamSoLoXoToc::default();
    let kq = vay_lo_xo::vay_thanh_lo_xo(&vay, &than, 12, 4, &lx);
    assert!(kq.chuoi.len() <= 16 && kq.da.so_dinh() == vay.dinh.len());
}
