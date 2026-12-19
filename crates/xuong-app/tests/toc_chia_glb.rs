//! Cổng (x) G-10 R7: Antonia mang một kiểu tóc có CHIA (`mh_culturalibre_hair_18`) → GLB → đọc lại: số đỉnh tóc = gốc + thêm,
//! trọng số da mỗi đỉnh tổng = 1, mở lại được trong app. Chạy:
//! `cargo test --offline --profile thu -p xuong-app --test toc_chia_glb -- --ignored --nocapture`
mod chung_day_mat;
use std::time::Duration;
use xuong_app::ghep::{goc_du_an, toc_tep};
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::kieu_ghep::KhoToc;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_toc::nguon_toc::the_tu_nhom;

const ID: &str = "mh_culturalibre_hair_18";

/// Antonia (có / không tóc `ID`) → GLB → (số đỉnh tóc trong app, số đỉnh GLB, lỗi trọng số).
fn xuat(toc: bool) -> (usize, usize, Vec<String>) {
    let goc = goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    // danh mục tóc tệp như `dung_app` (kiểu `mh_*` có đầu mẫu ⇒ đi đường G-9 + R7)
    let p_dm = toc_tep::duong(&goc).expect("danh mục");
    let (mut bang, loi) = toc_tep::doc_tep(&p_dm);
    assert!(loi.is_none(), "{loi:?}");
    bang.chan_toc = xuong_app::ghep::chan_toc::doc_tep(&xuong_app::ghep::chan_toc::duong(&p_dm)).0;
    *n.toc.tep().expect("kênh danh mục").write().unwrap() = bang;
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.thu_muc_xuat = Some(std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("toc_chia_glb").join(if toc { "co" } else { "khong" }));
    let han = Duration::from_secs(900);
    u.xu_ly(&[]);
    assert!(u.cho_tinh_xong(han));
    if toc {
        let ds: Vec<String> = u.xem.chon_toc.kieu.iter().map(|k| k.id.clone()).collect();
        let id = ds.iter().find(|i| i.contains(ID.trim_start_matches("mh_"))).unwrap_or_else(|| panic!("danh mục không có {ID}: {ds:?}"));
        u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(id.clone()) }]);
        assert!(u.cho_tinh_xong(han), "{:?}", u.nhat_ky.xem());
    }
    let n_toc = if toc { u.kho[&TangId::Toc].luoi.iter().map(|l| l.vi_tri.len()).sum() } else { 0 };
    assert!(!toc || n_toc > 0, "app không mang tóc: {:?}", u.nhat_ky.xem());
    let tep = u.xuat_dang(DangXuat::Glb).expect("xuất GLB");
    let nv = xuong_glb::kieu::doc_tep(&tep).expect("đọc lại GLB").nhan_vat;
    let mut loi = Vec::new();
    if let Some(da) = &nv.da {
        if let Err(e) = da.kiem(nv.dinh.len(), nv.khung.xuong.len()) {
            loi.push(format!("da.kiem: {e:?}"));
        }
        for i in 0..nv.dinh.len() {
            let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize);
            let s: f32 = da.trong_so[a..b].iter().sum();
            if a == b || (s - 1.0).abs() > 1e-4 {
                loi.push(format!("đỉnh {i}: {} ô, tổng {s}", b - a));
            }
        }
    } else {
        loi.push("GLB không có da".into());
    }
    let mut m = UngDungXuong::moi_ghep(xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &goc).expect("mở lại"), None);
    m.xu_ly(&[]);
    assert!(m.cho_tinh_xong(han), "mở lại");
    (n_toc, nv.dinh.len(), loi)
}

#[test]
#[ignore = "cần Antonia + tóc thật"]
fn toc_chia_xuat_glb() {
    let mut b = chung_day_mat::chuan_bi();
    let tep = b.ds.iter().find(|(i, _)| i == ID).expect("có kiểu").1.clone();
    let goc = the_tu_nhom(&xuong_glb::kieu::doc_tep(&b.goc.join(&tep)).unwrap().nhan_vat, |_| true).luoi.dinh.len();
    b.k.dung(ID, &b.nv).expect("dựng");
    let sau = b.k.da_dat(ID).unwrap().dinh.len();
    let (n_app, n_co, loi_co) = xuat(true);
    let (_, n_khong, loi_khong) = xuat(false);
    println!("(x) {ID}: gốc {goc}, sau chia {sau} (thêm {}), app {n_app}, GLB có tóc {n_co} − không tóc {n_khong} = {}", sau - goc, n_co - n_khong);
    println!("lỗi trọng số: có tóc {} (đầu: {:?}), không tóc {}", loi_co.len(), loi_co.iter().take(5).collect::<Vec<_>>(), loi_khong.len());
    assert!(sau > goc, "kiểu thử phải có chia");
    // app thật có thể khác `KhoTocThat` của test ở bước khớp tai (đỉnh mắt) ⇒ chỉ đòi có chia và GLB = lưới app vẽ
    assert!(n_app > goc, "app phải vẽ lưới đã chia (app {n_app}, gốc {goc}, test {sau})");
    assert_eq!(n_co - n_khong, n_app, "GLB: số đỉnh tóc = lưới đã chia của app");
    assert!(loi_co.is_empty(), "trọng số: {:?}", &loi_co[..loi_co.len().min(10)]);
}
