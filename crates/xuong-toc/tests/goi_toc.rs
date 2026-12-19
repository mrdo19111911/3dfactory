//! Gói kiểu tóc: 5 gói mặc định trùng từng bit với bảng cũ (chép đóng băng ở đây), khoảng số, khoá lạ, lỗi một dòng.
use std::path::Path;
use xuong_toc::goi::{doc, GoiToc, MAC_DINH};
use xuong_toc::sinh_kieu::KieuSinh;

// Mốc đóng băng: chép từ bảng KIEU_SINH cũ (bảng đó đã gỡ). Mã và tên kiểm riêng.
const NEN: KieuSinh = KieuSinh { so_lon: 400, so_doan: 14, y_ngon: 0.0, lech_ngon: 0.04, rong: 0.021, ngoi: Some(0.0), phong: 0.012, song: [0.0, 0.1, 0.3], cup: 0.0, mai: 0.0, y_mai: 0.6, bui: [0.0, 0.0], mau: [0.045, 0.026, 0.016] };
const MOC: [(&str, &str, KieuSinh); 5] = [
    ("sinh_ngang_cam", "Ngắn ngang cằm", KieuSinh { y_ngon: -0.04, lech_ngon: 0.03, phong: 0.014, cup: 0.8, ngoi: Some(0.018), ..NEN }),
    ("sinh_mai_ngang", "Ngang vai, mái trước", KieuSinh { y_ngon: -0.28, lech_ngon: 0.05, phong: 0.013, cup: 0.35, mai: 40.0, y_mai: 0.6, mau: [0.07, 0.035, 0.018], ..NEN }),
    ("sinh_dai_thang", "Dài thẳng, rẽ ngôi", KieuSinh { y_ngon: -1.35, lech_ngon: 0.1, so_doan: 20, phong: 0.010, ..NEN }),
    ("sinh_dai_song", "Dài gợn sóng", KieuSinh { y_ngon: -1.1, lech_ngon: 0.14, so_lon: 320, so_doan: 28, rong: 0.025, phong: 0.018, song: [0.013, 0.15, 0.15], ngoi: Some(-0.018), mau: [0.11, 0.05, 0.022], ..NEN }),
    ("sinh_bui_cao", "Búi cao", KieuSinh { ngoi: None, phong: 0.007, bui: [62.0, 0.036], so_doan: 12, ..NEN }),
];

fn bits(k: &KieuSinh) -> Vec<u32> {
    let mut v: Vec<f32> = vec![k.y_ngon, k.lech_ngon, k.rong, k.phong, k.cup, k.mai, k.y_mai];
    v.extend(k.song.iter().chain(&k.bui).chain(&k.mau));
    v.extend(k.ngoi);
    v.into_iter().map(f32::to_bits).collect()
}

fn thu(dong: &str) -> Result<GoiToc, String> {
    doc("x", &format!("ten = \"a\"\n{dong}\n"))
}

#[test]
fn mac_dinh_trung_moc_kieu_sinh() {
    let goi: Vec<GoiToc> = MAC_DINH.iter().map(|(m, nd)| doc(m, nd).unwrap_or_else(|e| panic!("{m}: {e}"))).collect();
    for (((ma, ten, moc), g), (ma_goi, _)) in MOC.iter().zip(&goi).zip(&MAC_DINH) {
        assert_eq!(ma, ma_goi);
        assert_eq!(*ten, g.ten, "{ma}: tên");
        let k = &g.kieu;
        assert_eq!((k.so_lon, k.so_doan, k.ngoi.is_some()), (moc.so_lon, moc.so_doan, moc.ngoi.is_some()), "{ma}");
        assert_eq!(bits(k), bits(moc), "{ma}: số phải trùng từng bit");
    }
    let mut thu_tu: Vec<_> = goi.iter().map(|g| g.thu_tu.expect("có thu_tu")).collect();
    assert_eq!(thu_tu, [1, 2, 3, 4, 5]);
    thu_tu.sort();
    assert_eq!(thu_tu, [1, 2, 3, 4, 5]);
}

#[test]
fn khoang_so() {
    // (mẫu dòng với {}, dưới khoảng, đầu dưới, đầu trên, trên khoảng)
    let ca: [(&str, &str, &str, &str, &str); 16] = [
        ("so_lon = {}", "0", "1", "1000", "1001"),
        ("so_doan = {}", "1", "2", "40", "41"),
        ("y_ngon = {}", "-2.01", "-2.0", "1.0", "1.01"),
        ("lech_ngon = {}", "-0.01", "0", "0.5", "0.51"),
        ("rong = {}", "0.0009", "0.001", "0.1", "0.11"),
        ("ngoi = {}", "-0.11", "-0.1", "0.1", "0.11"),
        ("phong = {}", "-0.01", "0", "0.1", "0.11"),
        ("cup = {}", "-0.1", "0", "1", "1.1"),
        ("mai = {}", "-1.0", "0", "90", "90.5"),
        ("y_mai = {}", "-0.1", "0", "1", "1.1"),
        ("song = [{}, 0.1, 0.3]", "-0.01", "0", "0.1", "0.11"),
        ("song = [0.0, {}, 0.3]", "0.009", "0.01", "1.0", "1.1"),
        ("song = [0.0, 0.1, {}]", "-0.1", "0", "1", "1.1"),
        ("bui = [{}, 0.0]", "-1.0", "0", "90", "91"),
        ("bui = [0.0, {}]", "-0.01", "0", "0.1", "0.11"),
        ("mau = [0.1, {}, 0.1]", "-0.1", "0", "1", "1.1"),
    ];
    for (mau, duoi, thap, cao, tren) in ca {
        let dong = |v: &str| mau.replace("{}", v);
        for v in [duoi, tren] {
            let e = thu(&dong(v)).expect_err(&dong(v));
            assert!(e.contains("khoảng") && !e.contains('\n'), "{e}");
        }
        for v in [thap, cao] {
            thu(&dong(v)).unwrap_or_else(|e| panic!("{}: {e}", dong(v)));
        }
    }
    // hai phần tử còn lại của mảng cũng được kiểm; mau đủ 3 phần tử
    assert!(thu("mau = [1.1, 0.1, 0.1]").is_err() && thu("mau = [0.1, 0.1, 1.1]").is_err());
    assert!(thu("bui = [0.0, 0.0, 0.0]").is_err() && thu("bui = [0.0]").is_err() && thu("mau = [0.1, 0.1]").is_err() && thu("song = [0.0, 0.1, 0.3, 0.0]").is_err(), "sai số phần tử");
}

#[test]
fn khong_huu_han_bi_tu_choi() {
    for v in ["nan", "inf", "-inf"] {
        for mau in ["y_ngon = {}", "phong = {}", "ngoi = {}", "song = [{}, 0.1, 0.3]", "mau = [0.1, 0.1, {}]", "bui = [{}, 0.0]"] {
            let d = mau.replace("{}", v);
            assert!(thu(&d).is_err(), "{d} phải bị từ chối");
        }
    }
}

#[test]
fn khoa_la_la_loi() {
    assert!(thu("mau_toc = 1").is_err());
    assert!(thu("so_lon = 400\nlalala = true").is_err());
}

#[test]
fn thieu_ten_la_loi() {
    assert!(doc("x", "so_lon = 400\n").is_err());
    assert!(doc("x", "").is_err());
}

#[test]
fn ten_qua_dai() {
    let (ok, dai) = ("ế".repeat(40), "ế".repeat(41));
    assert!(doc("x", &format!("ten = \"{ok}\"")).is_ok(), "40 ký tự (không phải byte) được nhận");
    assert!(doc("x", &format!("ten = \"{dai}\"")).is_err());
    assert!(doc("x", "ten = \"\"").is_err());
}

#[test]
fn ten_toan_dau_cach_la_loi() {
    let e = doc("x", "ten = \"  \"").expect_err("tên toàn dấu cách coi là rỗng");
    assert!(e.contains("`ten`") && !e.contains('\n'), "{e}");
}

#[test]
fn re_ngoi_va_ngoi() {
    assert_eq!(thu("").unwrap().kieu.ngoi, Some(0.0));
    assert_eq!(thu("re_ngoi = true\nngoi = 0.02").unwrap().kieu.ngoi, Some(0.02));
    assert_eq!(thu("re_ngoi = false").unwrap().kieu.ngoi, None);
    let e = thu("re_ngoi = false\nngoi = 0.02").expect_err("tổ hợp vô nghĩa");
    assert!(e.contains("ngoi"), "{e}");
}

#[test]
fn danh_sach_nhung_khop_thu_muc() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("goi_mac_dinh").join("toc");
    let mut thay = 0;
    for e in std::fs::read_dir(&goc).expect("thư mục gói mặc định") {
        let e = e.unwrap();
        if !e.file_type().unwrap().is_dir() {
            continue;
        }
        let ma = e.file_name().to_string_lossy().into_owned();
        let nd = std::fs::read_to_string(e.path().join("goi.toml")).expect("goi.toml");
        let (_, nhung) = MAC_DINH.iter().find(|(m, _)| *m == ma).unwrap_or_else(|| panic!("{ma}: thư mục không có trong MAC_DINH"));
        assert_eq!(nd.replace("\r\n", "\n"), nhung.replace("\r\n", "\n"), "{ma}: nội dung lệch");
        thay += 1;
    }
    assert_eq!(thay, MAC_DINH.len(), "MAC_DINH có mã không có thư mục");
}
