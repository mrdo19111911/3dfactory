//! Kiểu danh mục có `dau_mau` (G-5 / G-5b) trong kho tóc thật, danh mục TẠM (chuỗi) trỏ tóc `glb_khop/` + đầu mẫu
//! MakeHuman: (a) mọi kiểu đặt bằng CÙNG một ma trận đầu mẫu (lưới của kho = `dat_theo_dau_mau(tóc thô, m)` từng bit);
//! (b) `dau_mau` trỏ tệp không có ⇒ lỗi một dòng cho kiểu đó, không panic, kiểu khác vẫn dựng. Thiếu dữ liệu: bỏ qua.
use std::path::{Path, PathBuf};
use std::time::Instant;
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::TuyChonDung;
use xuong_toc::can_dau_mau::{dat_theo_dau_mau, ma_tran_dau_mau};
use xuong_toc::kieu::LuoiToc;
use xuong_va_cham::kc_hop::KcHop;

const KHOP: &str = "xuong/ngoai/makehuman_toc/glb_khop";
const DAU: &str = "xuong/ngoai/makehuman_toc/glb/dau_mau_makehuman.glb";
const KIEU: [&str; 3] = ["mh_long01", "mh_short01", "mh_elvs_adrienne_hair"];

/// Lưới tóc thô của một GLB, đọc như kho (`the_tu_nhom`, mọi nhóm).
fn luoi(p: &Path) -> LuoiToc {
    let kq = xuong_glb::kieu::doc_tep(p).expect("đọc GLB");
    LuoiToc::clone(&xuong_toc::nguon_toc::the_tu_nhom(&kq.nhan_vat, |_| true).luoi)
}

fn khoi(id: &str, tep: &str, dau: &str) -> String {
    format!("[[toc]]\nid = \"{id}\"\nten = \"{id}\"\ntep = \"{tep}\"\ndau_mau = \"{dau}\"\n\n")
}

#[test]
fn dau_mau_mot_ma_tran_cho_ca_ho_va_tep_thieu_bao_loi() {
    let goc: PathBuf = xuong_app::ghep::goc_du_an();
    let npz = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    let tep = |id: &str| format!("{KHOP}/{id}.glb");
    if !npz.is_file() || !goc.join(DAU).is_file() || KIEU.iter().any(|id| !goc.join(tep(id)).is_file()) {
        eprintln!("bỏ qua: thiếu Antonia / đầu mẫu / GLB glb_khop");
        return;
    }
    let mut s: String = KIEU.iter().map(|id| khoi(id, &tep(id), DAU)).collect();
    s += &khoi("mh_mat_dau", &tep("mh_long01"), "xuong/ngoai/makehuman_toc/glb/khong_co_dau_mau.glb");
    let ncm = xuong_nguon::doc_ncm::nap(&npz).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().expect("kênh danh mục").write().unwrap() = toc_tep::doc(&s).expect("danh mục tạm");

    // (b) trước: lỗi đầu mẫu không làm hỏng kho cho kiểu sau
    let e = k.dung("mh_mat_dau", &nv).expect_err("đầu mẫu không có phải lỗi");
    println!("mh_mat_dau: {e}");
    assert!(e.contains("mh_mat_dau") && e.contains("khong_co_dau_mau.glb") && !e.contains('\n'), "{e}");

    let (hop, kc) = (hop_dau(&nv).unwrap(), KcHop::moi(&nv.dinh, &nv.tam, 1e-6));
    let t0 = Instant::now();
    let (m, _) = ma_tran_dau_mau(&luoi(&goc.join(DAU)), hop, &kc);
    let co = m.to_scale_rotation_translation().0.x;
    println!("ma_tran_dau_mau: {:.0} ms (gồm đọc GLB đầu mẫu), co {co:.4}", t0.elapsed().as_secs_f64() * 1e3);
    for id in KIEU {
        let t0 = Instant::now();
        let l = k.dung(id, &nv).unwrap_or_else(|e| panic!("{id}: {e}"));
        println!("{id}: {:.0} ms, {} đỉnh", t0.elapsed().as_secs_f64() * 1e3, l[0].vi_tri.len());
        let (mong, _) = dat_theo_dau_mau(&luoi(&goc.join(tep(id))), m, &kc, 1e-3);
        assert!(l[0].vi_tri == mong.dinh, "{id}: phải đặt bằng cùng một ma trận đầu mẫu");
    }
}
