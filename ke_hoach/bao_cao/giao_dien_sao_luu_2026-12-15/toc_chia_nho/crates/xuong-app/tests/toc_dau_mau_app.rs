//! Kiểu danh mục có `dau_mau` (G-5 / G-5b / G-9) trong kho tóc thật, danh mục TẠM (chuỗi) trỏ tóc `glb_khop/` + đầu mẫu
//! MakeHuman: (a) mọi kiểu đặt bằng CÙNG một ma trận đầu mẫu + CÙNG một bảng xuyên tâm (lưới của kho =
//! `dat_xuyen_tam(tóc thô, m, Δy = 0, bảng)` từng bit, G-9);
//! (b) `dau_mau` trỏ tệp không có ⇒ lỗi một dòng cho kiểu đó, không panic, kiểu khác vẫn dựng. Thiếu dữ liệu: bỏ qua.
use std::path::{Path, PathBuf};
use std::time::Instant;
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::TuyChonDung;
use xuong_toc::can_dau_mau::{bang_dau_mau, dat_theo_dau_mau, dat_xuyen_tam, ma_tran_dau_mau};
use xuong_toc::xuyen_tam::ThamSoXt;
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
    let dau = luoi(&goc.join(DAU));
    let (m, _) = ma_tran_dau_mau(&dau, hop, &kc);
    // kho trong bài này không được `dat_dinh_mat` ⇒ Δy = 0, vẫn chiếu xuyên tâm
    let bang = bang_dau_mau(&dau, m, 0.0, hop, &kc, &ThamSoXt::default());
    let co = m.to_scale_rotation_translation().0.x;
    println!("ma_tran_dau_mau: {:.0} ms (gồm đọc GLB đầu mẫu), co {co:.4}", t0.elapsed().as_secs_f64() * 1e3);
    for id in KIEU {
        let t0 = Instant::now();
        let l = k.dung(id, &nv).unwrap_or_else(|e| panic!("{id}: {e}"));
        println!("{id}: {:.0} ms, {} đỉnh", t0.elapsed().as_secs_f64() * 1e3, l[0].vi_tri.len());
        let tho = luoi(&goc.join(tep(id)));
        let (mong, _, _) = dat_xuyen_tam(&tho, m, 0.0, &bang, &kc, 1e-3);
        let cu = dat_theo_dau_mau(&tho, m, &kc, 1e-3).0.dinh;
        if cu.len() == mong.dinh.len() {
            let mut d: Vec<f32> = cu.iter().zip(&mong.dinh).map(|(a, b)| a.distance(*b) * 1e3).collect();
            d.sort_by(|a, b| a.total_cmp(b));
            println!("{id}: G-9 so với G-5: lớn nhất {:.3} mm, trung vị {:.3} mm", d[d.len() - 1], d[d.len() / 2]);
        } else {
            println!("{id}: số đỉnh G-9 {} khác G-5 {}", mong.dinh.len(), cu.len());
        }
        assert!(l[0].vi_tri == mong.dinh, "{id}: phải đặt bằng cùng một ma trận đầu mẫu + cùng bảng xuyên tâm (G-9)");
    }
    assert_eq!(k.xuyen_tam().so_lan_dung_bang, 1, "ba kiểu cùng đầu mẫu phải dùng chung MỘT bảng");
    assert_eq!(k.xuyen_tam().dy_gan_nhat, Some(0.0));
}
