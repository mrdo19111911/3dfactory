//! G-9 phía app (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TOC_TEP.md` G-9): đọc mốc mắt `.moc.toml`, `dat_dinh_mat` mặc
//! định không làm gì; `#[ignore]` dữ liệu thật: Antonia mặc định + kiểu danh mục ⇒ Δy 15,3 ± 1 mm, đổi kiểu không dựng
//! lại bảng, 2 kiểu cũ trùng từng bit `can_vao_than` như trước.
use std::sync::Arc;
use std::time::Instant;
use xuong_app::ghep::toc_xuyen_tam::{doc_moc, duong_moc, y_mat};
use xuong_app::kieu::LuoiVe;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{TuyChonDung, Vec3};

fn tam(ten: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_toc_g9_{ten}_{}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

#[test]
fn doc_moc_dung_thieu_hong() {
    let d = tam("moc");
    let glb = d.join("dau_mau_makehuman.glb");
    let p = duong_moc(&glb);
    assert_eq!(p, d.join("dau_mau_makehuman.moc.toml"));
    assert!(doc_moc(&p).is_err(), "thiếu tệp ⇒ lỗi");
    std::fs::write(&p, "# chú thích\nmat = [0.000000, 7.284139, 1.245356]\nkhac = 1\n").unwrap();
    assert_eq!(doc_moc(&p).unwrap(), Vec3::new(0.0, 7.284139, 1.245356));
    for hong in ["mat = [1.0, 2.0]\n", "mat = \"x\"\n", "mat = [1.0, 2.0,\n", "khong_co_mat = 1\n", "mat = [nan, 0.0, 0.0]\n"] {
        std::fs::write(&p, hong).unwrap();
        let e = doc_moc(&p).expect_err(hong);
        assert!(e.contains("moc.toml") && !e.contains('\n'), "{hong}: {e}");
    }
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn y_mat_rong_va_ngoai_pham_vi() {
    let nv = xuong_vrm::gia::nhan_vat_a();
    assert_eq!(y_mat(&nv, &[]), None);
    assert_eq!(y_mat(&nv, &[0, nv.dinh.len() as u32]), None);
    let y = y_mat(&nv, &[0, 1, 1]).unwrap();
    assert_eq!(y, (nv.dinh[0].y + nv.dinh[1].y + nv.dinh[1].y) / 3.0);
}

#[test]
fn dat_dinh_mat_mac_dinh_khong_lam_gi() {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let mut kho = xuong_app::gia_ghep::KhoTocGia;
    let truoc = kho.dung("toc_gia_vua", &nv).unwrap();
    kho.dat_dinh_mat(Arc::from(vec![0u32, 1, 2]));
    let sau = kho.dung("toc_gia_vua", &nv).unwrap();
    assert_eq!(bit(&truoc[0].vi_tri), bit(&sau[0].vi_tri));
}

/// Dữ liệu thật: Antonia mặc định, danh mục thật, mốc mắt thật.
#[test]
#[ignore]
fn that_antonia_g9() {
    let goc = xuong_app::ghep::goc_du_an();
    let log = xuong_nhat_ky::mo(&tam("nhat_ky"));
    let (b, loi) = xuong_app::ghep::toc_tep::doc_tep(&xuong_app::ghep::toc_tep::duong(&goc).expect("danh mục"));
    assert!(loi.is_none(), "{loi:?}");
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).expect("dữ liệu mặt");
    let pm = xuong_app::ghep::mat_mi::nap(&goc, &ncm, &mat.khop).expect("chia mặt");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mut kho = xuong_app::ghep::toc_that::KhoTocThat::moi(goc.clone());
    *kho.tep().unwrap().write().unwrap() = b.clone();
    kho.dat_dinh_mat(pm.tam[1].iter().flatten().copied().collect());
    let ds: Vec<&str> = b.toc.iter().filter(|t| t.dau_mau.is_some()).map(|t| t.id.as_str()).take(2).collect();
    assert_eq!(ds.len(), 2, "danh mục cần ≥ 2 kiểu có đầu mẫu");
    // lần 1: dựng bảng
    let t = Instant::now();
    kho.dung(ds[0], &nv).unwrap();
    let ms1 = t.elapsed().as_secs_f64() * 1e3;
    let dy = kho.xuyen_tam().dy_gan_nhat.unwrap();
    println!("{}: Δy {:+.2} mm, dựng {ms1:.0} ms (gồm đọc GLB + bảng)", ds[0], dy * 1e3);
    assert!((dy * 1e3 - 15.3).abs() <= 1.0, "Δy {} mm", dy * 1e3);
    assert_eq!(kho.xuyen_tam().so_lan_dung_bang, 1);
    assert_eq!(kho.anh(ds[0]).map(|a| a.lam_sac), Some(true), "ảnh kiểu danh mục bật lam_sac");
    // lần 2: kiểu khác, cùng nhân vật ⇒ dùng lại bảng
    let t = Instant::now();
    kho.dung(ds[1], &nv).unwrap();
    println!("{}: dựng {:.0} ms (bảng dùng lại)", ds[1], t.elapsed().as_secs_f64() * 1e3);
    assert_eq!(kho.xuyen_tam().so_lan_dung_bang, 1, "đổi kiểu không được dựng lại bảng");
    assert_eq!(kho.xuyen_tam().dy_gan_nhat, Some(dy));
    // 2 kiểu cũ: trùng từng bit `can_vao_than` như trước
    let hop = xuong_app::ghep::toc_that::hop_dau(&nv).unwrap();
    let kc = xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    for id in ["voluminous_long_ponytail_with_bones", "white_hair_arraged_to_one_side_with_bones"] {
        let n = xuong_toc::kieu::NGUON_TOC_DA_CHOT.iter().find(|n| n.tep.ends_with(&format!("{id}.glb"))).expect(id);
        let t = Instant::now();
        let l: Vec<LuoiVe> = kho.dung(id, &nv).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let tho = xuong_toc::nguon_toc::the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(n.tep)).unwrap().nhan_vat, |_| true).luoi;
        let (cu, ..) = xuong_toc::nguon_toc::can_vao_than(&tho, hop, &kc, 1e-3, &xuong_toc::can_dau::ThamSoCan::default());
        assert_eq!(bit(&l[0].vi_tri), bit(&cu.dinh), "{id}");
        assert_eq!(kho.anh(id).map(|a| a.lam_sac).unwrap_or(false), false, "{id}: kiểu cũ không lam_sac");
        println!("{id}: trùng bit, {ms:.0} ms");
    }
    assert_eq!(kho.xuyen_tam().so_lan_dung_bang, 1);
    if let Some(p) = log {
        let s = std::fs::read_to_string(&p).unwrap_or_default();
        s.lines().filter(|d| d.contains("toc")).for_each(|d| println!("NHẬT KÝ {d}"));
    }
}
