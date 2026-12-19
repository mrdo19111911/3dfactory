//! KIEM-1.9: chạy cổng giả thật (cmd /C), hết giờ, lệnh không có, thiếu DO, biên ngưỡng, JSON, lọc,
//! thư mục cổng trống. File tạm nằm trong `temp_dir()` và được dọn (chỉ file do test tạo).

use std::path::{Path, PathBuf};
use std::time::Instant;

use xuong_kiem::kieu::{CachDoc, Cong, LocCong, TrangThai};
use xuong_kiem::{bang, cong, gia};

fn goc() -> PathBuf {
    std::env::temp_dir()
}

fn cong_cmd(id: &str, lenh: &str, doc: CachDoc) -> Cong {
    Cong { id: id.into(), ten: String::new(), mo_ta: String::new(), lenh: vec!["cmd".into(), "/C".into(), lenh.into()], doc, qua_gio_giay: 30, thu_muc: None, env: Vec::new(), tang: Default::default() }
}

fn do_so(ten: &str, toi_da: Option<f64>, toi_thieu: Option<f64>) -> CachDoc {
    CachDoc::DoSo { ten: ten.into(), toi_da, toi_thieu }
}

/// Thư mục tạm riêng: `<temp>/xuong_kiem_cong_<pid>_<ten>/kiem/cong/`.
struct ThuMucTam(PathBuf);

impl ThuMucTam {
    fn moi(ten: &str) -> Self {
        let g = std::env::temp_dir().join(format!("xuong_kiem_cong_{}_{ten}", std::process::id()));
        std::fs::create_dir_all(g.join("kiem").join("cong")).unwrap();
        ThuMucTam(g)
    }
    fn cong(&self) -> PathBuf {
        self.0.join("kiem").join("cong")
    }
    fn ghi(&self, ten: &str, noi_dung: &str) {
        std::fs::write(self.cong().join(ten), noi_dung).unwrap();
    }
}

impl Drop for ThuMucTam {
    fn drop(&mut self) {
        // Chỉ xoá file .toml do test ghi và các thư mục rỗng do test tạo.
        if let Ok(ds) = std::fs::read_dir(self.cong()) {
            for m in ds.flatten() {
                let _ = std::fs::remove_file(m.path());
            }
        }
        let _ = std::fs::remove_dir(self.cong());
        let _ = std::fs::remove_dir(self.0.join("kiem"));
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[test]
fn bon_cong_gia_ba_dat_mot_truot() {
    let kq = cong::chay_tat_ca(&[gia::cong_gia()],&LocCong::default(), &goc());
    let tt: Vec<_> = kq.iter().map(|k| k.trang_thai).collect();
    assert_eq!(tt, [TrangThai::Dat, TrangThai::Dat, TrangThai::Dat, TrangThai::Truot]);
    assert_eq!(kq[1].do_duoc, Some(1.0));
    assert_eq!(kq[2].do_duoc, Some(0.75));
    assert!(kq.iter().all(|k| k.mien == "gia"));
    let b = bang::in_bang(&kq);
    assert!(b.contains("Tổng 4 cổng: 3 ĐẠT, 1 TRƯỢT, 0 BỎ QUA, 0 LỖI CHẠY"), "{b}");
    assert_eq!(bang::ma_thoat(&kq), 1);
    let v: serde_json::Value = serde_json::from_str(&bang::json(&kq)).unwrap();
    let mang = v.as_array().unwrap();
    assert_eq!(mang.len(), 4);
    assert_eq!(mang[3]["trang_thai"], "truot");
    assert_eq!(mang[0]["trang_thai"], "dat");
    assert_eq!(mang[2]["nguong"], "0.5 ≤ y ≤ 1");
}

#[test]
fn het_gio_la_loi_chay_trong_3_giay() {
    let bat_dau = Instant::now();
    let kq = cong::chay(&gia::cong_het_gio(), &goc());
    let s = bat_dau.elapsed().as_secs_f64();
    assert_eq!(kq.trang_thai, TrangThai::LoiChay);
    assert!(kq.ghi_chu.contains("hết giờ"), "{}", kq.ghi_chu);
    assert!(s <= 3.0, "mất {s} s");
}

#[test]
fn het_gio_sau_khi_in_do_van_la_loi_chay() {
    // Ca tái hiện của agent kiểm: in `DO x=1` rồi treo → phải LoiChay, không được ĐẠT.
    let mut c = cong_cmd("H", "echo DO x=1 & ping -n 30 127.0.0.1 >NUL", do_so("x", Some(2.0), None));
    c.qua_gio_giay = 1;
    let bat_dau = Instant::now();
    let kq = cong::chay(&c, &goc());
    assert_eq!(kq.trang_thai, TrangThai::LoiChay, "{}", kq.ghi_chu);
    assert!(kq.ghi_chu.contains("hết giờ"), "{}", kq.ghi_chu);
    assert!(bat_dau.elapsed().as_secs_f64() <= 3.0);
    assert_eq!(bang::ma_thoat(&[kq]), 1);
}

#[test]
fn do_ma_thoat_khac_0_khong_dat() {
    let c = cong_cmd("E", "echo DO x=1 & exit 3", do_so("x", Some(2.0), None));
    let kq = cong::chay(&c, &goc());
    assert_eq!((kq.trang_thai, kq.do_duoc), (TrangThai::LoiChay, Some(1.0)));
    assert!(kq.ghi_chu.contains("mã 3"), "{}", kq.ghi_chu);
    assert_eq!(cong::danh_gia(&c, Some(3), "DO x=1").0, TrangThai::LoiChay);
    assert_eq!(cong::danh_gia(&c, None, "DO x=1").0, TrangThai::LoiChay);
    assert_eq!(cong::danh_gia(&c, Some(0), "DO x=1").0, TrangThai::Dat);
}

#[test]
fn khong_co_cong_nao_la_ma_khac_0() {
    let loc = LocCong { mien: Some("khong_co".into()), muc: None };
    let kq = cong::chay_tat_ca(&[gia::cong_gia()], &loc, &goc());
    assert!(kq.is_empty());
    assert_eq!(bang::ma_thoat(&kq), 1);
    assert!(bang::in_bang(&kq).contains("CẢNH BÁO: 0 cổng"));
    // Qua bin thật: thư mục cổng trống, và bộ lọc không khớp.
    let tam = ThuMucTam::moi("rong");
    let bin = |them: &[&str]| {
        let mut l = std::process::Command::new(env!("CARGO_BIN_EXE_xuong-kiem"));
        l.arg("cong").arg("--goc").arg(&tam.0).args(them);
        let ra = l.output().unwrap();
        (ra.status.code(), String::from_utf8_lossy(&ra.stdout).into_owned())
    };
    let (ma, ra) = bin(&[]);
    assert_eq!(ma, Some(1));
    assert!(ra.contains("CẢNH BÁO: 0 cổng"), "{ra}");
    tam.ghi("gia.toml", gia::TOML_CONG_GIA);
    assert_eq!(bin(&["--muc", "KHONG-1.1"]).0, Some(1));
    assert_eq!(bin(&["--muc", "GIA-1"]).0, Some(0));
}

#[test]
fn lenh_khong_ton_tai_va_thieu_do() {
    let mut c = cong_cmd("X", "", CachDoc::MaThoat);
    c.lenh = vec!["khong_co_lenh_nay_xyz".into()];
    let kq = cong::chay(&c, &goc());
    assert_eq!(kq.trang_thai, TrangThai::LoiChay);
    assert!(kq.ghi_chu.contains("không chạy được"), "{}", kq.ghi_chu);
    let mut c2 = cong_cmd("Y", "exit 0", CachDoc::MaThoat);
    c2.thu_muc = Some("khong_co_thu_muc_xyz".into());
    assert_eq!(cong::chay(&c2, &goc()).trang_thai, TrangThai::LoiChay);
    // Chốt: thiếu dòng DO → LoiChay.
    let kq3 = cong::chay(&cong_cmd("Z", "echo khong co so", do_so("x", Some(1.0), None)), &goc());
    assert_eq!(kq3.trang_thai, TrangThai::LoiChay);
    assert!(kq3.ghi_chu.contains("DO x="), "{}", kq3.ghi_chu);
    // DO in ra stderr cũng đọc được.
    let kq4 = cong::chay(&cong_cmd("W", "echo DO x=0.5 1>&2", do_so("x", Some(1.0), None)), &goc());
    assert_eq!((kq4.trang_thai, kq4.do_duoc), (TrangThai::Dat, Some(0.5)));
}

#[test]
fn bien_nguong_bang_can_la_dat() {
    let c = |toi_da, toi_thieu| cong_cmd("B", "", do_so("x", toi_da, toi_thieu));
    let dg = |c: &Cong, s: &str| cong::danh_gia(c, Some(0), s).0;
    assert_eq!(dg(&c(Some(2.0), None), "DO x=2"), TrangThai::Dat);
    assert_eq!(dg(&c(None, Some(0.5)), "DO x=0.5"), TrangThai::Dat);
    assert_eq!(dg(&c(Some(2.0), Some(0.5)), "DO x=2.0001"), TrangThai::Truot);
    assert_eq!(dg(&c(Some(2.0), Some(0.5)), "DO x=0.4999"), TrangThai::Truot);
    assert_eq!(dg(&c(None, None), "DO x=1e9"), TrangThai::Dat);
    assert_eq!(dg(&c(Some(2.0), None), "DO x=5\nDO x=1"), TrangThai::Dat);
    let ma = cong_cmd("M", "", CachDoc::MaThoat);
    assert_eq!(cong::danh_gia(&ma, None, "").0, TrangThai::LoiChay);
    assert_eq!(cong::chuoi_nguong(&c(Some(2.0), None)), "x ≤ 2");
    assert_eq!(cong::chuoi_nguong(&c(None, Some(0.5))), "0.5 ≤ x");
    assert_eq!(cong::chuoi_nguong(&ma), "mã thoát 0");
}

#[test]
fn doc_thu_muc_va_loc() {
    assert!(cong::doc_thu_muc(Path::new("khong_co_thu_muc_xyz")).unwrap().is_empty());
    let tam = ThuMucTam::moi("loc");
    assert!(cong::doc_thu_muc(&tam.cong()).unwrap().is_empty());
    tam.ghi("gia.toml", gia::TOML_CONG_GIA);
    tam.ghi("kiem.toml", "[[cong]]\nid = \"KIEM-1.9\"\nlenh = [\"cmd\", \"/C\", \"exit 0\"]\ndoc = \"ma_thoat\"\n");
    tam.ghi("_bo.toml", "rác không phải toml");
    tam.ghi("ghi_chu.txt", "bỏ qua");
    let tep = cong::doc_thu_muc(&tam.cong()).unwrap();
    assert_eq!(tep.iter().map(|t| t.mien.as_str()).collect::<Vec<_>>(), ["gia", "kiem"]);
    let loc = |mien: Option<&str>, muc: Option<&str>| LocCong { mien: mien.map(String::from), muc: muc.map(String::from) };
    let id = |l: LocCong| cong::chay_tat_ca(&tep, &l, &tam.0).into_iter().map(|k| k.id).collect::<Vec<_>>();
    assert_eq!(id(loc(Some("kiem"), None)), ["KIEM-1.9"]);
    assert_eq!(id(loc(None, Some("GIA-2"))), ["GIA-2"]);
    assert_eq!(id(loc(None, Some("GIA-"))).len(), 4);
    assert!(id(loc(Some("gia"), Some("KIEM-1.9"))).is_empty());
    assert_eq!(id(loc(None, None)).len(), 5);
    tam.ghi("hong.toml", "[[cong]]\nid = 1\n");
    assert!(cong::doc_thu_muc(&tam.cong()).is_err());
}

#[test]
fn tang_doc_toml_loc_va_json() {
    let t = ThuMucTam::moi("tang");
    t.ghi(
        "t.toml",
        "[[cong]]\nid = \"T-1\"\nlenh = [\"cmd\", \"/C\", \"exit 0\"]\ndoc = \"ma_thoat\"\n\n[[cong]]\nid = \"T-2\"\ntang = \"cham\"\nlenh = [\"cmd\", \"/C\", \"exit 0\"]\ndoc = \"ma_thoat\"\n",
    );
    let tep = cong::doc_thu_muc(&t.cong()).unwrap();
    assert_eq!([tep[0].cong[0].tang, tep[0].cong[1].tang], [xuong_kiem::kieu::Tang::Nhanh, xuong_kiem::kieu::Tang::Cham]);
    let ids = |ts: &str| -> Vec<String> {
        let l = cong::loc_tang(cong::doc_thu_muc(&t.cong()).unwrap(), ts).unwrap();
        l.iter().flat_map(|x| x.cong.iter().map(|c| c.id.clone())).collect()
    };
    assert_eq!(ids("nhanh"), ["T-1"]);
    assert_eq!(ids("cham"), ["T-2"]);
    assert_eq!(ids("tat-ca"), ["T-1", "T-2"]);
    assert!(cong::loc_tang(tep, "xyz").is_err());
    let kq = cong::chay_tat_ca(&cong::doc_thu_muc(&t.cong()).unwrap(), &LocCong::default(), &t.0);
    assert!(bang::json(&kq).contains("\"tang\": \"cham\""));
    t.ghi("t.toml", "[[cong]]\nid = \"T-1\"\ntang = \"lac\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\n");
    assert!(cong::doc_thu_muc(&t.cong()).is_err());
}
