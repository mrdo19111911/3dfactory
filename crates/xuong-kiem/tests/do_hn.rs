//! Test KIEM-1.7 (đo hiệu năng): thống kê, mốc, chạy lệnh giả, JSON, đọc file TOML.

use std::path::{Path, PathBuf};

use xuong_kiem::do_hn::{dat_moc, do_lenh, doc_tep, json, thong_ke};
use xuong_kiem::kieu::{nguong::TI_LE_MOC, BaiDo, KetQuaDo, LoiKiem};

fn gan(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12
}

fn bai(lenh: &[&str], khoi_dong: u32, so_lan: u32, moc: Option<f64>) -> BaiDo {
    BaiDo { ten: "thu".into(), lenh: lenh.iter().map(|s| s.to_string()).collect(), khoi_dong, so_lan, moc, thu_muc: None }
}

/// File tạm riêng của test này; tự xoá khi ra khỏi phạm vi.
struct TepTam(PathBuf);

impl TepTam {
    fn moi(ten: &str, noi_dung: &str) -> Self {
        let p = std::env::temp_dir().join(format!("xuong_kiem_do_hn_{}_{ten}.toml", std::process::id()));
        std::fs::write(&p, noi_dung).unwrap();
        TepTam(p)
    }
}

impl Drop for TepTam {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn thong_ke_5_bo_so() {
    // (mẫu, trung vị, p90) — p90 = x_k, k = ⌈0,9·n⌉.
    let bo: [(&[f64], f64, f64); 5] = [
        (&[7.25], 7.25, 7.25),
        (&[3.0, 1.0, 2.0], 2.0, 3.0),
        (&[4.0, 1.0, 3.0, 2.0], 2.5, 4.0),
        (&[0.5, 0.1, 0.4, 0.2, 0.3], 0.3, 0.5),
        (&[10.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0], 5.5, 9.0),
    ];
    for (mau, tv, p90) in bo {
        let (a, b) = thong_ke(mau);
        assert!(gan(a, tv) && gan(b, p90), "{mau:?} → ({a}, {b}), mong ({tv}, {p90})");
    }
    let (a, b) = thong_ke(&[]);
    assert!(a.is_nan() && b.is_nan());
}

#[test]
fn dat_moc_o_bien() {
    assert!(dat_moc(123.0, None));
    for m in [0.37, 1.0, 10.0, 250.0] {
        assert!(dat_moc(TI_LE_MOC * m, Some(m)), "đúng 1,2× phải đạt (m={m})");
        assert!(!dat_moc(1.2001 * m, Some(m)), "1,2001× phải trượt (m={m})");
        assert!(dat_moc(m, Some(m)));
    }
    assert!(!dat_moc(f64::NAN, Some(1.0)));
}

#[cfg(windows)]
#[test]
fn do_lenh_dung_so_tu_bao_ms() {
    let kq = do_lenh(&bai(&["cmd", "/C", "echo DO ms=12.5"], 1, 3, Some(0.01)), Path::new(".")).unwrap();
    assert!(gan(kq.trung_vi, 0.0125) && gan(kq.p90, 0.0125), "{kq:?}");
    assert_eq!(kq.so_lan, 3);
    assert!(!kq.dat, "0,0125 s > 1,2 × 0,01 s phải trượt");
    let kq = do_lenh(&bai(&["cmd", "/C", "echo DO giay=2"], 0, 1, Some(2.0)), Path::new(".")).unwrap();
    assert!(gan(kq.trung_vi, 2.0) && kq.dat);
}

#[cfg(windows)]
#[test]
fn do_lenh_thoi_gian_tuong() {
    // `ping -n 2` chờ ~1 s giữa hai gói.
    let kq = do_lenh(&bai(&["ping", "-n", "2", "127.0.0.1"], 0, 2, None), Path::new(".")).unwrap();
    assert!(kq.trung_vi > 0.7 && kq.trung_vi < 5.0, "trung vị {} s", kq.trung_vi);
    assert!(kq.p90 >= kq.trung_vi && kq.dat);
}

#[cfg(windows)]
#[test]
fn do_lenh_loi() {
    let g = Path::new(".");
    assert!(matches!(do_lenh(&bai(&["cmd", "/C", "exit 3"], 0, 1, None), g), Err(LoiKiem::ChayLenh(_))));
    assert!(matches!(do_lenh(&bai(&["cmd", "/C", "exit 3"], 1, 1, None), g), Err(LoiKiem::ChayLenh(_))));
    assert!(matches!(do_lenh(&bai(&["khong_co_chuong_trinh_nay_xyz"], 0, 1, None), g), Err(LoiKiem::ChayLenh(_))));
    assert!(matches!(do_lenh(&bai(&["cmd"], 0, 0, None), g), Err(LoiKiem::ThamSo(_))));
    assert!(matches!(do_lenh(&bai(&[], 0, 1, None), g), Err(LoiKiem::ThamSo(_))));
}

#[test]
fn json_parse_lai_duoc() {
    let kq = KetQuaDo { trung_vi: 0.0125, p90: 0.02, so_lan: 5, moc: Some(0.01), dat: false };
    let v: serde_json::Value = serde_json::from_str(&json("bài \"x\"", &kq)).unwrap();
    assert_eq!(v["ten"], "bài \"x\"");
    assert_eq!(v["trung_vi"].as_f64(), Some(0.0125));
    assert_eq!(v["p90"].as_f64(), Some(0.02));
    assert_eq!(v["so_lan"].as_u64(), Some(5));
    assert_eq!(v["moc"].as_f64(), Some(0.01));
    assert_eq!(v["dat"], false);
    let kq = KetQuaDo { trung_vi: f64::NAN, p90: f64::NAN, so_lan: 1, moc: None, dat: true };
    let v: serde_json::Value = serde_json::from_str(&json("t", &kq)).unwrap();
    assert!(v["moc"].is_null() && v["trung_vi"].is_null());
}

#[test]
fn doc_tep_hai_bai() {
    let t = TepTam::moi(
        "dung",
        r#"
[[bai]]
ten = "a"
lenh = ["cmd", "/C", "echo DO ms=1"]

[[bai]]
ten = "b"
lenh = ["x"]
khoi_dong = 0
so_lan = 9
moc = 1.5
thu_muc = "crates"
"#,
    );
    let ds = doc_tep(&t.0).unwrap();
    assert_eq!(ds.len(), 2);
    assert_eq!((ds[0].khoi_dong, ds[0].so_lan, ds[0].moc, ds[0].thu_muc.clone()), (1, 5, None, None));
    assert_eq!(ds[1], BaiDo { ten: "b".into(), lenh: vec!["x".into()], khoi_dong: 0, so_lan: 9, moc: Some(1.5), thu_muc: Some("crates".into()) });
}

#[test]
fn doc_tep_bat_file_sai() {
    let sai = [
        ("truong_la", "[[bai]]\nten = \"a\"\nlenh = [\"x\"]\nso_lan_sai = 3\n"),
        ("lenh_rong", "[[bai]]\nten = \"a\"\nlenh = []\n"),
        ("so_lan_0", "[[bai]]\nten = \"a\"\nlenh = [\"x\"]\nso_lan = 0\n"),
        ("khong_bai", "# trống\n"),
        ("toml_hong", "[[bai]\nten = \n"),
    ];
    for (ten, nd) in sai {
        let t = TepTam::moi(ten, nd);
        assert!(matches!(doc_tep(&t.0), Err(LoiKiem::DinhDang { .. })), "{ten} phải là DinhDang");
    }
    assert!(matches!(doc_tep(Path::new("khong_co_tep_nay.toml")), Err(LoiKiem::Io { .. })));
}
