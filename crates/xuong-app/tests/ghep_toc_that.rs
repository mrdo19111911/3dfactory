//! Kho tóc thật: phần thường (không cần dữ liệu) + `#[ignore]` nạp Antonia thật.
use std::path::{Path, PathBuf};
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{NhanVat, TenVrm, TuyChonDung};

fn goc() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn nhan_vat_gia() -> NhanVat {
    NhanVat::default()
}

#[test]
fn danh_muc_co_ghi_cong_va_id_la_loi() {
    let mut k = KhoTocThat::moi(PathBuf::from("Z:/khong/ton/tai"));
    let dm = k.danh_muc();
    // 2 kiểu đọc từ tệp phải kèm ghi công; các kiểu còn lại sinh bằng code (không có tác giả ngoài)
    let (tep, code): (Vec<_>, Vec<_>) = dm.iter().partition(|m| !m.id.starts_with("sinh_"));
    assert_eq!(tep.len(), 2);
    assert!(tep.iter().all(|m| m.ten.contains("CC-BY-4.0") && m.ten.contains("zHairezt")));
    assert!(code.len() >= 4 && code.iter().all(|m| !m.ten.contains("CC-BY")));
    assert!(dm.iter().any(|m| m.id == "voluminous_long_ponytail_with_bones"));
    assert!(k.dung("khong_co", &nhan_vat_gia()).is_err());
    // gốc không tồn tại + id hợp lệ: Err, không panic
    assert!(k.dung(&dm[0].id, &nhan_vat_gia()).is_err());
}

/// Hộp đầu thật (Head ≥ 0,5) để so tâm.
fn tam_dau(nv: &NhanVat) -> xuong_kieu::kieu::Vec3 {
    let da = nv.da.as_ref().unwrap();
    let h = nv.khung.vrm_xuong(TenVrm::Head).unwrap() as u32;
    let ds: Vec<_> = (0..nv.dinh.len()).filter(|&i| da.hang(i).0.iter().zip(da.hang(i).1).any(|(&b, &w)| b == h && w >= 0.5)).map(|i| nv.dinh[i]).collect();
    let (lo, hi) = xuong_toc::hop_dau::hop_bao(&ds);
    (lo + hi) * 0.5
}

#[test]
#[ignore = "cần dữ liệu thật (Antonia + 2 tệp tóc dưới models/)"]
fn toc_that_nam_gan_dau() {
    let g = goc();
    let p = xuong_nguon::doc_ncm::tep_mac_dinh(&g);
    let ncm = xuong_nguon::doc_ncm::nap(&p).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let c = tam_dau(&nv);
    let mut k = KhoTocThat::moi(g);
    for m in k.danh_muc() {
        let t0 = std::time::Instant::now();
        let l = k.dung(&m.id, &nv).expect("dựng tóc");
        println!("{}: {:?}, {} đỉnh", m.id, t0.elapsed(), l[0].vi_tri.len());
        assert!(!l[0].vi_tri.is_empty() && l[0].vi_tri.iter().all(|p| p.is_finite()) && l[0].phap.len() == l[0].vi_tri.len());
        let tam = l[0].vi_tri.iter().fold(xuong_kieu::kieu::Vec3::ZERO, |a, &p| a + p) / l[0].vi_tri.len() as f32;
        assert!(tam.distance(c) < 0.3, "{}: tâm tóc cách đầu {} m", m.id, tam.distance(c));
    }
}
