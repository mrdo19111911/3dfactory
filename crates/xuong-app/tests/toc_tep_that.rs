//! Dựng MỌI kiểu của danh mục tóc tệp THẬT (G-3'') qua đúng đường `dung` của kho tóc thật, trên Antonia mặc định:
//! `cargo test --offline --profile thu -p xuong-app --test toc_tep_that -- --ignored --nocapture`.
//! Danh mục: `XUONG_TOC_TEP` hoặc `<gốc>/xuong/toc_tep/danh_muc.toml`; chưa có thì tự dựng danh mục tạm gồm mọi
//! `mh_*.glb` trong `xuong/ngoai/makehuman_toc/glb/`. Mỗi kiểu một dòng: `id | OK / LOI: … | ms | đỉnh | tam giác | ảnh màu`.
use std::path::PathBuf;
use std::time::Instant;
use xuong_app::ghep::toc_tep::{self, BangTocTep, TocTep};
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::TuyChonDung;

const GLB: &str = "xuong/ngoai/makehuman_toc/glb";

/// Danh mục tạm từ mọi `mh_*.glb` (ghi vào thư mục tạm, trả đường).
fn danh_muc_tam(goc: &std::path::Path) -> PathBuf {
    let mut ten: Vec<String> = std::fs::read_dir(goc.join(GLB)).expect("thư mục GLB").filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|t| t.starts_with("mh_") && t.ends_with(".glb")).collect();
    ten.sort();
    let s: String = ten.iter().map(|t| format!("[[toc]]\nid = \"{}\"\nten = \"{0}\"\ntep = \"{GLB}/{t}\"\n\n", t.trim_end_matches(".glb"))).collect();
    let p = std::env::temp_dir().join(format!("xuong_toc_tep_that_{}.toml", std::process::id()));
    std::fs::write(&p, s).unwrap();
    p
}

/// (hệ số co, số đo đẩy) khi đặt kiểu `t` như kho: có `dau_mau` ⇒ `can_dau_mau` (ma trận đầu mẫu tính một lần mỗi
/// đường), không ⇒ `can_vao_than`. Bài `toc_dau_mau_app` kiểm kho dùng đúng phép này (trùng từng bit).
fn so_dat<'a>(goc: &'a std::path::Path, nv: &'a xuong_kieu::kieu::NhanVat) -> impl FnMut(&TocTep) -> (f32, xuong_toc::kieu_can::DoCan) + 'a {
    use xuong_toc::{can_dau::ThamSoCan, can_dau_mau::*, nguon_toc::{can_vao_than, the_tu_nhom}};
    let luoi = move |p: &str| the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(p)).expect("đọc GLB").nhan_vat, |_| true).luoi;
    let (hop, kc) = (xuong_app::ghep::toc_that::hop_dau(nv).unwrap(), xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6));
    let mut nho = std::collections::HashMap::new();
    move |t| {
        let (m, so) = match &t.dau_mau {
            Some(d) => {
                let m = *nho.entry(d.clone()).or_insert_with(|| ma_tran_dau_mau(&luoi(d), hop, &kc).0);
                (m, dat_theo_dau_mau(&luoi(&t.tep), m, &kc, 1e-3).1)
            }
            None => {
                let (_, m, _, so) = can_vao_than(&luoi(&t.tep), hop, &kc, 1e-3, &ThamSoCan::default());
                (m, so)
            }
        };
        (m.to_scale_rotation_translation().0.x, so)
    }
}

#[test]
#[ignore = "cần Antonia + danh mục / GLB MakeHuman thật"]
fn dung_moi_kieu_danh_muc_that() {
    let goc = xuong_app::ghep::goc_du_an();
    let dm = toc_tep::duong(&goc).filter(|p| p.is_file()).unwrap_or_else(|| danh_muc_tam(&goc));
    let (b, e): (BangTocTep, _) = toc_tep::doc_tep(&dm);
    assert_eq!(e, None, "danh mục {} hỏng", dm.display());
    println!("danh mục {}: {} kiểu", dm.display(), b.toc.len());
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mut do_can = so_dat(&goc, &nv);
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().expect("kênh danh mục").write().unwrap() = b.clone(); // kho không tự đọc danh mục: đưa như app
    let (mut loi, mut cham) = (Vec::new(), Vec::new());
    println!("id | kết quả | ms | đỉnh | tam giác | ảnh | co | đỉnh bị đẩy | đẩy xa nhất mm");
    for khoi @ TocTep { id, .. } in &b.toc {
        let t0 = Instant::now();
        let kq = k.dung(id, &nv);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        match kq {
            Ok(l) => {
                let (d, t) = l.iter().fold((0, 0), |a, x| (a.0 + x.vi_tri.len(), a.1 + x.tam.len()));
                let anh = k.anh(id).map_or("không".to_string(), |a| format!("có {}×{}", a.anh.rong, a.anh.cao));
                let (co, so) = do_can(khoi);
                println!("{id} | OK | {ms:.0} | {d} | {t} | {anh} | {co:.4} | {} | {:.1}", so.so_day, so.doi_max * 1e3);
                if ms > 2000.0 {
                    cham.push(id.clone());
                }
            }
            Err(e) => {
                println!("{id} | LOI: {e} | {ms:.0} | - | - | -");
                loi.push(id.clone());
            }
        }
    }
    println!("LỖI ({}): {loi:?}\n> 2 s ({}): {cham:?}", loi.len(), cham.len());
    assert!(loi.is_empty(), "kiểu lỗi: {loi:?}");
}

/// Số căn (`can_vao_than`, như kho dùng) của vài kiểu: hệ số co, độ dời, hộp tóc sau căn so với hộp đầu (m).
/// `TOC_KIEU` = id cách nhau dấu phẩy (vắng: 6 kiểu chụp thử).
#[test]
#[ignore = "cần Antonia + danh mục / GLB MakeHuman thật"]
fn so_can_vai_kieu() {
    use xuong_toc::{can_dau::ThamSoCan, nguon_toc::{can_vao_than, the_tu_nhom}};
    let goc = xuong_app::ghep::goc_du_an();
    let b = toc_tep::doc_tep(&toc_tep::duong(&goc).expect("danh mục")).0;
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let hop = xuong_app::ghep::toc_that::hop_dau(&nv).unwrap();
    let kc = xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    println!("hộp đầu: {:?} – {:?}", hop.0, hop.1);
    let ds = std::env::var("TOC_KIEU").unwrap_or("mh_long01,mh_toigo_blunt_bob,mh_elvs_50s_updo,mh_short01,mh_ponytail01,mh_elvs_adrienne_hair".into());
    for id in ds.split(',') {
        let t = b.tim(id).expect(id);
        let kq = xuong_glb::kieu::doc_tep(&goc.join(&t.tep)).expect("đọc GLB");
        let the = the_tu_nhom(&kq.nhan_vat, |_| true);
        let (toc, m, ..) = can_vao_than(&the.luoi, hop, &kc, 1e-3, &ThamSoCan::default());
        let (lo, hi) = toc.dinh.iter().fold((xuong_kieu::kieu::Vec3::splat(f32::MAX), xuong_kieu::kieu::Vec3::splat(f32::MIN)), |a, p| (a.0.min(*p), a.1.max(*p)));
        let (co, _, doi) = m.to_scale_rotation_translation();
        println!("{id}: hệ số co {:.3} {:.3} {:.3}, dời {:.3} {:.3} {:.3}; hộp tóc {lo:.3} – {hi:.3}", co.x, co.y, co.z, doi.x, doi.y, doi.z);
    }
}
