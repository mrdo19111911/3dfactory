//! Gói bộ đồ lúc app đang chạy (`src/goi/bo_do.rs` + `ghep/vai_that.rs`): danh sách = mọi gói `do/` (không lọc theo
//! tệp may sẵn, K8). Thân giả + kho đồ thật cho danh sách; `#[ignore]`: thân Antonia + `do_mac` thật cho luật nhận thân.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xuong_app::ghep::vai_that::KhoVaiThat;
use xuong_app::kieu_ghep::{KhoVai, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung};
use xuong_nguon::{doc_ncm, kieu::MayHinh};

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_goi_do_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ghi(goc: &Path, ma: &str, nd: &str) {
    let d = goc.join("do").join(ma);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("goi.toml"), nd).unwrap();
}

fn app_voi(goc: &Path) -> UngDungXuong {
    let mut n = NguonGhep::gia();
    n.vai = Box::new(KhoVaiThat::moi(PathBuf::from(r"Z:\khong\ton\tai")));
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.dat_goc_goi(Some(goc.to_path_buf()));
    u
}

fn ma_ten(u: &UngDungXuong) -> Vec<(String, String)> {
    u.xem.chon_do.mon.iter().map(|m| (m.id.clone(), m.ten.clone())).collect()
}

fn cap(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

#[test]
fn mac_dinh_trung_moc_them_goi_3() {
    let goc = thu_muc("them");
    let mut u = app_voi(&goc);
    let moc = [("do_chien", "Đồ chiến"), ("bo_cong_so", "Bộ công sở")];
    assert_eq!(ma_ten(&u), cap(&moc));
    assert_eq!(KhoVaiThat::moi(PathBuf::new()).danh_muc().len(), 2, "kho đứng riêng: 2 gói nhúng");
    ghi(&goc, "vay_thu", "ten = \"Váy thử\"\nthu_tu = 3\n");
    u.nhip_goi(false);
    assert_eq!(ma_ten(&u), cap(&[moc[0], moc[1], ("vay_thu", "Váy thử")]), "không lọc theo tệp may sẵn");
    assert_eq!(u.nhat_ky.so_loi(), 0);
    std::fs::remove_dir_all(&goc).ok();
}

/// K8: danh sách có một bộ thiếu tệp may sẵn → không nhận thân GLB (`than_antonia` = None); 2 bộ mặc định vẫn mặc được.
#[test]
#[ignore = "cần thân Antonia + quan_ao + do_mac thật"]
fn bo_thieu_tep_may_thi_khong_nhan_than() {
    let goc = xuong_app::ghep::goc_du_an();
    let nv = doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc)).expect("npz");
    let a = MayHinh::moi(Arc::new(nv)).dung_nhan_vat(&TuyChonDung::default()).expect("dựng");
    let mut k = KhoVaiThat::tu_tep(goc.clone());
    let ds = k.goi().expect("kho thật theo gói");
    ds.write().unwrap().push(("vay_thu".into(), "Váy thử".into()));
    assert!(k.than_antonia(&a).is_none(), "thiếu tệp may sẵn của vay_thu: không nhận thân");
    for id in ["do_chien", "bo_cong_so"] {
        let l = k.mac(id, &a, &a.dinh, false).unwrap_or_else(|e| panic!("mặc {id}: {e}"));
        assert!(!l.vi_tri.is_empty(), "{id}: lưới rỗng");
    }
    let mut k2 = KhoVaiThat::tu_tep(goc);
    assert!(k2.than_antonia(&a).is_some(), "chỉ 2 bộ mặc định (đủ tệp): nhận thân");
}
