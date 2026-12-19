//! Kho tóc thật giữ tối đa 3 kiểu DANH MỤC trong bộ nhớ (ảnh màu giải mã rất nặng): dựng 5 kiểu liên tiếp ⇒ kiểu bị đẩy
//! khỏi trần được giải phóng thật (`Weak` của ảnh hết sống), dựng lại thì lưới trùng từng bit; kiểu cũ không bị tính.
//! Dùng GLB thật `glb_khop/` (thiếu: bỏ qua) nên đánh dấu `#[ignore]`: chạy bằng `-- --ignored`.
use std::sync::{Arc, Weak};
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::ghep::toc_tep;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::TuyChonDung;
use xuong_toc::toc_the_kieu::AnhToc;

const KHOP: &str = "xuong/ngoai/makehuman_toc/glb_khop";
const KIEU: [&str; 5] = ["mh_long01", "mh_short01", "mh_elvs_adrienne_hair", "mh_bob01", "mh_afro01"];

#[test]
#[ignore = "cần GLB thật trong ngoai/makehuman_toc/glb_khop"]
fn kho_chi_giu_toi_da_3_kieu_danh_muc() {
    let goc = xuong_app::ghep::goc_du_an();
    let npz = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    let tep = |id: &str| format!("{KHOP}/{id}.glb");
    if !npz.is_file() || KIEU.iter().any(|id| !goc.join(tep(id)).is_file()) {
        eprintln!("bỏ qua: thiếu Antonia / GLB glb_khop");
        return;
    }
    let s: String = KIEU.iter().map(|id| format!("[[toc]]\nid = \"{id}\"\nten = \"{id}\"\ntep = \"{}\"\n\n", tep(id))).collect();
    let ncm = xuong_nguon::doc_ncm::nap(&npz).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().expect("kênh danh mục").write().unwrap() = toc_tep::doc(&s).expect("danh mục tạm");

    let mut yeu: Vec<(&str, Weak<AnhToc>)> = vec![];
    let mut luoi_dau = vec![];
    for id in KIEU {
        let l = k.dung(id, &nv).unwrap_or_else(|e| panic!("{id}: {e}"));
        luoi_dau.push(l[0].vi_tri.clone());
        let anh = k.anh(id);
        println!("{id}: ảnh {}", anh.is_some());
        if let Some(a) = &anh {
            yeu.push((id, Arc::downgrade(a)));
        }
        drop(anh);
        let song: Vec<&str> = yeu.iter().filter(|(_, w)| w.upgrade().is_some()).map(|y| y.0).collect();
        println!("  ảnh còn sống: {song:?}");
        assert!(song.len() <= 3, "{id}: giữ quá trần: {song:?}");
    }
    assert!(!yeu.is_empty(), "GLB thử phải kèm ảnh màu để kiểm giải phóng");
    // 2 kiểu đầu đã bị đẩy khỏi trần: ảnh phải được giải phóng, `anh` trả None
    for id in &KIEU[..2] {
        assert!(k.anh(id).is_none(), "{id}: ảnh vẫn nằm trong kho");
        if let Some((_, w)) = yeu.iter().find(|y| y.0 == *id) {
            assert!(w.upgrade().is_none(), "{id}: ảnh chưa được giải phóng");
        }
    }
    // dựng lại kiểu đã bị bỏ: lưới trùng từng bit lần đầu
    for (i, id) in KIEU[..2].iter().enumerate() {
        let l = k.dung(id, &nv).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert!(l[0].vi_tri == luoi_dau[i], "{id}: dựng lại phải trùng từng bit");
    }
}
