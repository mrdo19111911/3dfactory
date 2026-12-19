//! Test của `vai_that.rs` (tách ra để tệp chính dưới 300 dòng; module con nên thấy được mục riêng của cha).
use super::*;

#[test]
#[ignore = "cần thân Antonia + quan_ao thật; chạy với --nocapture"]
fn duong_lui_antonia_khong_do_mac() {
    let goc = PathBuf::from(std::env::var("SP4_GOC").unwrap_or(r"D:\single-person-v4".into()));
    let nv = dung_than_goc(&goc).expect("dựng thân Antonia");
    let k = KhoVaiThat::moi(goc);
    for (id, _) in crate::goi::bo_do::nhung() {
        println!("{id}: {:?}", k.mac_tu_tep(&id, &nv, &nv.dinh, false).map(|m| m.luoi.vi_tri.len()));
    }
}

#[test]
fn bo_bi_loai_manh_thi_khong_mac() {
    assert!(chan_manh_loai("do_chien", "Đồ chiến", &[]).is_ok());
    let e = chan_manh_loai("do_chien", "Đồ chiến", &[("tat".into(), 0.1)]).unwrap_err();
    assert_eq!(e, "Bộ Đồ chiến không vừa thân này nên không mặc.");
    // đã từ chối trên thân này thì trả lại ngay lời cũ; thân khác thì mặc thử lại (ở đây kho rỗng nên lỗi khác)
    let (nv, mut k) = (NhanVat { dinh: vec![Vec3::ZERO], ..Default::default() }, KhoVaiThat::moi("khong_co".into()));
    k.tu_choi.get_mut().insert("do_chien".into(), (nv.dinh.clone(), e.clone()));
    assert_eq!(k.mac("do_chien", &nv, &[Vec3::ZERO], false).unwrap_err(), e);
    assert_ne!(k.mac("do_chien", &nv, &[Vec3::X], false).unwrap_err(), e);
}

#[test]
fn bo_da_mac_con_dung_khi_chi_moi_nhich() {
    let than = vec![Vec3::ZERO, Vec3::new(0.0, 1.5, 0.1), Vec3::new(0.0, 1.7, 0.0)];
    let nv = NhanVat { da: Some(Da::default()), ..Default::default() };
    let luoi = LuoiVe { vi_tri: vec![Vec3::new(0.0, 1.4, 0.1)], ..Default::default() };
    let m = DaMac { than: than.clone(), khung: nv.khung.clone(), da_than: Da::default(), luoi, da: None, bo: Arc::default(), may: None };
    let doi = |i: usize, d: Vec3| {
        let mut t = than.clone();
        t[i] += d;
        m.con_dung(&t, &nv)
    };
    assert!(doi(1, Vec3::X * 5e-4), "môi nhích 0,5 mm, cách áo 10 cm: giữ");
    assert!(!doi(1, Vec3::X * 2e-3), "nhích 2 mm: mặc lại");
    assert!(!doi(2, Vec3::Y * 5e-4), "chiều cao đổi: mặc lại");
    assert!(!m.con_dung(&than, &NhanVat::default()), "da đổi: mặc lại");
    let gan = DaMac { luoi: LuoiVe { vi_tri: vec![Vec3::new(0.0, 1.48, 0.1)], ..Default::default() }, than: m.than.clone(), khung: m.khung.clone(), da_than: Da::default(), da: None, bo: Arc::default(), may: None };
    let mut t = than.clone();
    t[1].x += 5e-4;
    assert!(!gan.con_dung(&t, &nv), "áo cách 2 cm: mặc lại");
}
