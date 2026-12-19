//! Test kho gói: dữ liệu giả `so=<số nguyên>`; thư mục tạm riêng cho từng test.
use std::fs::{self, File};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};
use xuong_goi::{ma_hop_le, tim_goc, DauTep, Kho, ThayDoi, TOI_DA_BYTE};

fn doc_so(_ma: &str, nd: &str) -> Result<i32, String> {
    nd.trim().strip_prefix("so=").and_then(|s| s.parse().ok()).ok_or_else(|| "không phải so=<số>".to_string())
}

/// Thư mục tạm xoá khi xong (kể cả khi test hỏng).
struct Tam(PathBuf);
impl Tam {
    fn moi(ten: &str) -> Tam {
        let d = std::env::temp_dir().join(format!("xuong_goi_test_{}_{}", std::process::id(), ten));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Tam(d)
    }
    /// Ghi `<goc>/an/<ma>/goi.toml`.
    fn ghi(&self, ma: &str, nd: impl AsRef<[u8]>) {
        let d = self.0.join("an").join(ma);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("goi.toml"), nd).unwrap();
    }
    fn tep(&self, ma: &str) -> PathBuf {
        self.0.join("an").join(ma).join("goi.toml")
    }
}
impl Drop for Tam {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn mo(t: &Tam, nhung: &[(&str, &str)]) -> (Kho<i32>, Vec<ThayDoi>) {
    Kho::mo("an", nhung, Some(&t.0), doc_so)
}

fn la_loi(t: &ThayDoi) -> bool {
    matches!(t, ThayDoi::Loi { .. })
}

#[test]
fn chi_goi_nhung() {
    let (mut k, loi) = Kho::<i32>::mo("an", &[("a", "so=1"), ("b", "so=2")], None, doc_so);
    assert!(loi.is_empty());
    assert_eq!((k.lay("a"), k.lay("b"), k.lay("c")), (Some(&1), Some(&2), None));
    assert!(k.xem_lai().is_empty());
}

#[test]
fn goi_dia_thay_nhung_va_hien_lai() {
    let t = Tam::moi("thay_nhung");
    t.ghi("a", "so=10");
    let (mut k, loi) = mo(&t, &[("a", "so=1")]);
    assert!(loi.is_empty());
    assert_eq!(k.lay("a"), Some(&10));
    fs::remove_file(t.tep("a")).unwrap();
    assert!(k.xem_lai().is_empty(), "vắng một nhịp: chưa tính là xoá");
    assert_eq!(k.lay("a"), Some(&10));
    assert_eq!(k.xem_lai(), vec![ThayDoi::Sua("a".into())]);
    assert_eq!(k.lay("a"), Some(&1));
    assert!(k.xem_lai().is_empty());
}

#[test]
fn goi_dia_hong_luc_mo() {
    let t = Tam::moi("hong_luc_mo");
    t.ghi("a", "rac");
    let (mut k, loi) = mo(&t, &[("a", "so=1")]);
    assert_eq!(loi.len(), 1);
    match &loi[0] {
        ThayDoi::Loi { duong, .. } => assert_eq!(duong, &t.tep("a")),
        x => panic!("{x:?}"),
    }
    assert_eq!(k.lay("a"), Some(&1));
    for _ in 0..3 {
        assert!(k.xem_lai().is_empty());
    }
}

static DEM4: AtomicUsize = AtomicUsize::new(0);
fn doc_dem4(ma: &str, nd: &str) -> Result<i32, String> {
    DEM4.fetch_add(1, Ordering::SeqCst);
    doc_so(ma, nd)
}

#[test]
fn khong_doi_thi_khong_doc_lai() {
    let t = Tam::moi("khong_doi");
    t.ghi("a", "so=1");
    t.ghi("b", "hong");
    let (mut k, _) = Kho::mo("an", &[], Some(&t.0), doc_dem4);
    let n = DEM4.load(Ordering::SeqCst);
    for _ in 0..5 {
        assert!(k.xem_lai().is_empty());
    }
    assert_eq!(DEM4.load(Ordering::SeqCst), n);
}

#[test]
fn cho_mot_nhip() {
    let t = Tam::moi("cho_nhip");
    t.ghi("a", "so=1");
    let (mut k, _) = mo(&t, &[]);
    // (a) ghi hỏng: nhịp 1 rỗng, nhịp 2 một Loi, nhịp 3 rỗng
    t.ghi("a", "hong!!");
    assert!(k.xem_lai().is_empty());
    assert_eq!(k.lay("a"), Some(&1));
    let r = k.xem_lai();
    assert!(r.len() == 1 && la_loi(&r[0]));
    assert!(k.xem_lai().is_empty());
    assert_eq!(k.lay("a"), Some(&1));
    // (b) ghi hỏng rồi sửa lành trước nhịp 2: không Loi, có Sua
    t.ghi("a", "so=7");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Sua("a".into())]);
    t.ghi("a", "hong hong");
    assert!(k.xem_lai().is_empty());
    t.ghi("a", "so=300");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Sua("a".into())]);
    assert_eq!(k.lay("a"), Some(&300));
}

#[test]
fn loi_luc_mo_nhieu_kieu() {
    let t = Tam::moi("loi_kieu");
    t.ghi("Sai-Ten", "so=1");
    t.ghi("lon", vec![b'a'; TOI_DA_BYTE as usize + 1]);
    t.ghi("utf", [0xffu8, 0xfe, 0xfd]);
    fs::create_dir_all(t.0.join("an").join("chua")).unwrap();
    t.ghi("tot", "so=5");
    fs::write(t.0.join("an").join("tep_le.txt"), "x").unwrap();
    let (mut k, loi) = mo(&t, &[]);
    assert_eq!(loi.len(), 3, "{loi:?}");
    assert!(loi.iter().all(la_loi));
    assert_eq!(k.lay("tot"), Some(&5));
    assert!(k.xem_lai().is_empty());
}

#[test]
fn goi_moi_luc_chay() {
    let t = Tam::moi("moi_luc_chay");
    let (mut k, _) = mo(&t, &[]);
    assert!(k.xem_lai().is_empty());
    t.ghi("m", "so=4");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Them("m".into())]);
    assert_eq!(k.lay("m"), Some(&4));
    fs::remove_dir_all(t.0.join("an").join("m")).unwrap();
    assert!(k.xem_lai().is_empty(), "vắng một nhịp: chưa mất");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Mat("m".into())]);
    assert_eq!(k.lay("m"), None);
}

#[test]
fn goi_moi_hong_tu_dau() {
    let t = Tam::moi("moi_hong");
    let (mut k, _) = mo(&t, &[]);
    t.ghi("m", "rac");
    assert!(k.xem_lai().is_empty());
    let r = k.xem_lai();
    assert!(r.len() == 1 && la_loi(&r[0]));
    assert!(k.xem_lai().is_empty());
    t.ghi("m", "so=12");
    assert_eq!(k.xem_lai(), vec![ThayDoi::Them("m".into())]);
    // gói hỏng chưa từng đọc được mà biến mất: không trả gì
    t.ghi("h", "rac");
    k.xem_lai();
    k.xem_lai();
    fs::remove_file(t.tep("h")).unwrap();
    assert!(k.xem_lai().is_empty());
    assert!(k.xem_lai().is_empty());
}

#[test]
fn ds_xep_theo_thu_tu() {
    let ds = [("b", "so=2"), ("a", "so=2"), ("c", "so=1"), ("z", "so=-5"), ("y", "so=-1")];
    let k = Kho::tu_noi_dung(&ds, doc_so);
    let ma: Vec<&str> = k.ds_xep(|x| if *x < 0 { None } else { Some(*x) }).iter().map(|(m, _)| *m).collect();
    assert_eq!(ma, ["c", "a", "b", "y", "z"]);
}

#[test]
fn tim_goc_bon_nhanh() {
    let t = Tam::moi("tim_goc");
    let (g, l) = tim_goc(Some(&t.0), None);
    assert_eq!((g, l), (Some(t.0.clone()), None));
    let khong = t.0.join("khong_co");
    let (g, l) = tim_goc(Some(&khong), Some(&t.0));
    assert_eq!(g, None);
    assert!(matches!(l, Some(ThayDoi::Loi { duong, .. }) if duong == khong));
    assert_eq!(tim_goc(None, Some(&t.0)), (None, None));
    let goi = t.0.join("xuong").join("goi");
    fs::create_dir_all(&goi).unwrap();
    assert_eq!(tim_goc(None, Some(&t.0)), (Some(goi), None));
    assert_eq!(tim_goc(None, None), (None, None));
}

#[test]
fn ma_hop_le_cac_ca() {
    for ok in ["a", "toc_01", "9"] {
        assert!(ma_hop_le(ok), "{ok}");
    }
    for sai in ["", "Toc", "a-b", "a b", "é"] {
        assert!(!ma_hop_le(sai), "{sai}");
    }
}

#[test]
fn dau_tep_co_va_gio() {
    let t = Tam::moi("dau_tep");
    t.ghi("a", "so=1");
    let d1 = DauTep::cua(&t.tep("a")).unwrap();
    assert_eq!(d1.co(), 4);
    assert!(DauTep::cua(&t.0.join("an")).is_none());
    assert!(DauTep::cua(&t.tep("khong")).is_none());
    let f = File::options().write(true).open(t.tep("a")).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(5)).unwrap();
    assert_ne!(DauTep::cua(&t.tep("a")).unwrap(), d1);
}

#[test]
#[ignore]
fn do_xem_lai_khong_doi() {
    let t = Tam::moi("do");
    for i in 0..20 {
        t.ghi(&format!("g{i}"), "so=1");
    }
    let (mut k, _) = mo(&t, &[]);
    let bd = std::time::Instant::now();
    for _ in 0..1000 {
        assert!(k.xem_lai().is_empty());
    }
    println!("xem_lai trung bình: {:.1} micro giây/lần", bd.elapsed().as_secs_f64() * 1e6 / 1000.0);
}

