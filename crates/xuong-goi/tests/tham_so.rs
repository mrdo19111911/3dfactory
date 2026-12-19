//! Test `[[tham_so]]`: tách khỏi gói (trùng bit với tệp không có khối), luật lỗi, ghi đè `lay_voi`, nạp nóng.
//! Kiểu giả giống gói đèn, `deny_unknown_fields`, hàm đọc có kiểm khoảng.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use xuong_goi::{doc_toml, Kho, KieuThamSo, ThamSo, ThayDoi, THAM_SO_TOI_DA};

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Den {
    huong: Vec<f32>,
    cuong_do: f32,
    bong: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Goi {
    ten: String,
    moi_truong: f32,
    so_lon: i64,
    #[serde(default)]
    song: Vec<f32>,
    den: Vec<Den>,
}

fn doc_goi(_ma: &str, nd: &str) -> Result<Goi, String> {
    let g: Goi = doc_toml(nd)?;
    if !(0.0..=2.0).contains(&g.moi_truong) {
        return Err("moi_truong ngoài [0, 2]".to_string());
    }
    if !(1..=50).contains(&g.so_lon) {
        return Err("so_lon ngoài [1, 50]".to_string());
    }
    Ok(g)
}

/// Mọi số thực của gói, dạng bit: so trùng từng bit.
fn bit(g: &Goi) -> Vec<u32> {
    let mut v = vec![g.moi_truong.to_bits()];
    v.extend(g.song.iter().map(|x| x.to_bits()));
    for d in &g.den {
        v.extend(d.huong.iter().map(|x| x.to_bits()));
        v.push(d.cuong_do.to_bits());
    }
    v
}

const THAN: &str = r#"ten = "1 đèn"
moi_truong = 0.6666667
so_lon = 12
song = [0.1, 1.3333334, 2.0]

[[den]]
huong = [-0.4, -1.0, -0.6]
cuong_do = 1.3333334
bong = true

[[den]]
huong = [0.3, 0.7, 0.123456789]
cuong_do = 0.6666667
bong = false
"#;

const KHOI: &str = r#"
[[tham_so]]
khoa = "moi_truong"
ten = "Sáng nền"
min = 0.0
max = 2.0
buoc = 0.05

[[tham_so]]
khoa = "so_lon"
ten = "Số lọn"
min = 1
max = 50

[[tham_so]]
khoa = "song.0"
ten = "Gợn sóng"
min = 0.0
max = 1.0

[[tham_so]]
khoa = "den.0.bong"
ten = "Đổ bóng"

[[tham_so]]
khoa = "den.1.cuong_do"
ten = "Đèn phụ"
min = 0.0
max = 3.0
"#;

fn kho(nd: &str) -> Kho<Goi> {
    Kho::tu_noi_dung(&[("g", nd)], doc_goi)
}

fn day_du() -> String {
    format!("{THAN}{KHOI}")
}

/// Lỗi khi mở gói nhúng `nd` (một dòng `noi_dung`).
fn loi(nd: &str) -> String {
    let (k, ra) = Kho::mo("anh_sang", &[("g", nd)], None, doc_goi);
    assert!(k.lay("g").is_none(), "gói phải hỏng");
    match ra.as_slice() {
        [ThayDoi::Loi { noi_dung, .. }] => noi_dung.clone(),
        khac => panic!("cần đúng một lỗi, có {khac:?}"),
    }
}

/// Lỗi của THAN + một khối `[[tham_so]]` thêm.
fn loi_khoi(khoi: &str) -> String {
    loi(&format!("{THAN}\n[[tham_so]]\n{khoi}"))
}

#[test]
fn co_khoi_trung_bit_voi_tep_khong_khoi() {
    let k0 = kho(THAN);
    let k1 = kho(&day_du());
    let (a, b) = (k0.lay("g").unwrap(), k1.lay("g").unwrap());
    assert_eq!(a, b);
    assert_eq!(bit(a), bit(b));
    assert_eq!(a.so_lon, 12);
    assert_eq!(a.moi_truong.to_bits(), 0.6666667f32.to_bits());
    assert!(k0.tham_so("g").is_empty());
    assert!(k1.tham_so("nao").is_empty());
}

#[test]
fn tham_so_doc_dung() {
    let k = kho(&day_du());
    let ds = k.tham_so("g");
    assert_eq!(ds.len(), 5);
    let so = |min, max, buoc, nguyen| KieuThamSo::So { min, max, buoc, nguyen };
    assert_eq!(
        ds[0],
        ThamSo { khoa: "moi_truong".into(), ten: "Sáng nền".into(), kieu: so(0.0, 2.0, Some(0.05), false), mac_dinh: 0.6666667 }
    );
    assert_eq!(ds[1].kieu, so(1.0, 50.0, None, true));
    assert_eq!(ds[1].mac_dinh, 12.0);
    assert_eq!(ds[2].mac_dinh, 0.1);
    assert_eq!((ds[3].kieu, ds[3].mac_dinh), (KieuThamSo::BatTat, 1.0));
    assert_eq!(ds[4].mac_dinh.to_bits(), 0.6666667f32.to_bits());
}

#[test]
fn luat_loi_moi_loai_mot_ca() {
    let ca: Vec<(String, &str)> = vec![
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = 0.0\nmax = 1.0\nla = 1"), "tham số `moi_truong`: khoá lạ `la`"),
        (loi_khoi("ten = \"a\""), "thiếu khoá `khoa`"),
        (loi_khoi("khoa = \"moi_truong\"\nmin = 0.0\nmax = 1.0"), "tham số `moi_truong`: thiếu khoá `ten`"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"\"\nmin = 0.0\nmax = 1.0"), "tham số `moi_truong`: khoá `ten` phải có"),
        (loi_khoi("khoa = \"nao\"\nten = \"a\"\nmin = 0.0\nmax = 1.0"), "tham số `nao`: không dẫn tới"),
        (loi_khoi("khoa = \"ten\"\nten = \"a\""), "tham số `ten`: không dẫn tới"),
        (loi_khoi("khoa = \"den.5.cuong_do\"\nten = \"a\"\nmin = 0.0\nmax = 1.0"), "tham số `den.5.cuong_do`: không dẫn tới"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = 0.0"), "tham số `moi_truong`: khoá số phải có cả `min` và `max`"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = -inf\nmax = 1.0"), "tham số `moi_truong`: `min` / `max` phải là số hữu hạn"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = 1.0\nmax = 1.0"), "tham số `moi_truong`: `min` (1) phải nhỏ hơn"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = 0.7\nmax = 1.0"), "tham số `moi_truong`: giá trị trong tệp"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = 0.0\nmax = 1.0\nbuoc = 0"), "tham số `moi_truong`: `buoc` phải"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = 0.0\nmax = 1.0\nbuoc = nan"), "tham số `moi_truong`: `buoc` phải"),
        (loi_khoi("khoa = \"so_lon\"\nten = \"a\"\nmin = 1.5\nmax = 20"), "tham số `so_lon`: khoá là số nguyên nên"),
        (loi_khoi("khoa = \"den.0.bong\"\nten = \"a\"\nmax = 1"), "tham số `den.0.bong`: khoá bật-tắt không được có"),
        (loi_khoi("khoa = \"moi_truong\"\nten = \"a\"\nmin = 0.0\nmax = 3.0"), "tham số `moi_truong`: khoảng ngoài mức cho phép: moi_truong ngoài [0, 2]"),
        (loi_khoi("khoa = \"so_lon\"\nten = \"a\"\nmin = 0\nmax = 20"), "tham số `so_lon`: khoảng ngoài mức cho phép: so_lon ngoài [1, 50]"),
        (loi_khoi("khoa = \"moi_truong\"\nten = 3\nmin = 0.0\nmax = 1.0"), "tham số `moi_truong`: `ten` phải là chuỗi"),
        (loi(&format!("tham_so = 3\n{THAN}")), "khoá `tham_so` phải là mảng bảng"),
    ];
    for (thay, can) in &ca {
        assert!(thay.contains(can), "cần `{can}`, có `{thay}`");
    }
    let hai = "\n[[tham_so]]\nkhoa = \"moi_truong\"\nten = \"a\"\nmin = 0.0\nmax = 1.0\n";
    let trung = loi(&format!("{THAN}{hai}{hai}"));
    assert_eq!(trung, "tham số `moi_truong`: trùng `khoa`");
    let qua = loi(&format!("{THAN}{}", hai.repeat(THAM_SO_TOI_DA + 1)));
    assert_eq!(qua, format!("quá {THAM_SO_TOI_DA} khối [[tham_so]] (đang {})", THAM_SO_TOI_DA + 1));
}

#[test]
fn loi_cu_phap_va_loi_doc_giu_nguyen() {
    // có chữ `tham_so` nhưng không phải TOML hợp lệ: lời báo y như hàm đọc tự báo
    let hong = format!("{THAN}\n[[tham_so]]\nkhoa = ");
    assert_eq!(loi(&hong), doc_goi("g", &hong).unwrap_err());
    // tệp không có khối: lời báo của hàm đọc nguyên văn (kể cả số dòng)
    let sai = THAN.replace("so_lon = 12", "so_lon = 99");
    assert_eq!(loi(&sai), "so_lon ngoài [1, 50]");
    let la = format!("{THAN}la = 1\n");
    assert_eq!(loi(&la), doc_goi("g", &la).unwrap_err());
}

fn voi(k: &Kho<Goi>, ds: &[(&str, f32)]) -> Goi {
    let m: BTreeMap<String, f32> = ds.iter().map(|(a, b)| (a.to_string(), *b)).collect();
    k.lay_voi("g", &m).unwrap().unwrap()
}

#[test]
fn lay_voi_ghi_de() {
    let k = kho(&day_du());
    let goc = k.lay("g").unwrap().clone();
    assert_eq!(voi(&k, &[]), goc);
    assert_eq!(bit(&voi(&k, &[("la", 1.0), ("ten", 1.0), ("moi_truong", f32::NAN), ("song.0", f32::INFINITY)])), bit(&goc));
    let g = voi(&k, &[("moi_truong", 9.0), ("song.0", 0.25), ("den.1.cuong_do", -1.0), ("so_lon", 7.6), ("den.0.bong", 0.4)]);
    assert_eq!(g.moi_truong, 2.0, "kẹp max");
    assert_eq!(g.song, vec![0.25, 1.3333334, 2.0]);
    assert_eq!(g.den[1].cuong_do, 0.0, "kẹp min");
    assert_eq!(g.so_lon, 8, "làm tròn, ghi lại số nguyên");
    assert!(!g.den[0].bong);
    let mut can = goc.clone();
    (can.moi_truong, can.song[0], can.den[1].cuong_do, can.so_lon, can.den[0].bong) = (2.0, 0.25, 0.0, 8, false);
    assert_eq!(bit(&g), bit(&can), "các số không ghi đè giữ nguyên bit");
    assert_eq!(g, can);
    assert!(voi(&k, &[("den.0.bong", 0.5)]).den[0].bong);
    assert_eq!(voi(&k, &[("so_lon", 0.0)]).so_lon, 1);
    // gói không khai, mã không có
    let k0 = kho(THAN);
    assert_eq!(voi(&k0, &[("moi_truong", 1.0)]), *k0.lay("g").unwrap());
    assert!(k0.lay_voi("nao", &BTreeMap::new()).is_none());
}

/// Thư mục tạm xoá khi xong.
struct Tam(PathBuf);
impl Drop for Tam {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn nap_nong_hong_giu_ban_tot_va_tham_so() {
    let t = Tam(std::env::temp_dir().join(format!("xuong_goi_tham_so_{}", std::process::id())));
    let _ = fs::remove_dir_all(&t.0);
    let d = t.0.join("an").join("g");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("goi.toml"), day_du()).unwrap();
    let (mut k, ra) = Kho::mo("an", &[], Some(&t.0), doc_goi);
    assert!(ra.is_empty(), "{ra:?}");
    let (tot, ts) = (k.lay("g").unwrap().clone(), k.tham_so("g").to_vec());
    assert_eq!(ts.len(), 5);
    let hong = format!("{}\n[[tham_so]]\nkhoa = \"moi_truong\"\nten = \"x\"\nmin = 0.0\nmax = 9.0\n", day_du());
    fs::write(d.join("goi.toml"), hong).unwrap();
    assert!(k.xem_lai().is_empty(), "nghi hỏng: chưa báo");
    let ra = k.xem_lai();
    assert!(matches!(ra.as_slice(), [ThayDoi::Loi { noi_dung, .. }] if noi_dung.contains("`moi_truong`")), "{ra:?}");
    assert_eq!(k.lay("g"), Some(&tot));
    assert_eq!(k.tham_so("g"), ts.as_slice());
    assert_eq!(voi(&k, &[("so_lon", 3.0)]).so_lon, 3, "ghi đè vẫn trên bản tốt");
}

#[test]
fn chu_tham_so_khong_phai_khoa_goc_di_duong_nguyen_van() {
    // chú thích, chuỗi: không có khoá `tham_so` ở gốc ⇒ `doc` nhận nguyên văn (dữ liệu y như, không tham số)
    for nd in [format!("# tham_so\n{THAN}"), THAN.replace("\"1 đèn\"", "\"tham_so\"")] {
        let k = kho(&nd);
        assert_eq!(k.lay("g"), Some(&doc_goi("g", &nd).unwrap()), "{nd}");
        assert!(k.tham_so("g").is_empty());
    }
    // lỗi (bảng con có khoá `tham_so`, lỗi hàm đọc, lỗi cú pháp): lời báo y như hàm đọc tự báo, kể cả số dòng
    let sai = THAN.replace("so_lon = 12", "so_lon = 99");
    for nd in [format!("{THAN}tham_so = 1\n"), format!("# tham_so\n{sai}"), format!("# tham_so\n{THAN}la = = 1\n")] {
        assert_eq!(loi(&nd), doc_goi("g", &nd).unwrap_err(), "{nd}");
    }
}

#[test]
fn chi_so_co_so_0_dau_thua_la_loi() {
    for khoa in ["song.00", "song.01", "den.00.cuong_do"] {
        let l = loi_khoi(&format!("khoa = \"{khoa}\"\nten = \"a\"\nmin = 0.0\nmax = 3.0"));
        assert!(l.contains(&format!("tham số `{khoa}`: không dẫn tới")), "{l}");
    }
    assert_eq!(kho(&format!("{THAN}\n[[tham_so]]\nkhoa = \"song.0\"\nten = \"a\"\nmin = 0.0\nmax = 1.0\n")).tham_so("g").len(), 1);
}

#[test]
fn tham_so_kep() {
    let so = ThamSo { khoa: "x".into(), ten: "x".into(), kieu: KieuThamSo::So { min: 20.0, max: 600.0, buoc: Some(10.0), nguyen: true }, mac_dinh: 400.0 };
    assert_eq!([1000.0, 5.0, 33.6].map(|v| so.kep(v)), [Some(600.0), Some(20.0), Some(34.0)]);
    assert_eq!((so.kep(f32::NAN), so.kep(f32::INFINITY), so.kep(f32::NEG_INFINITY)), (None, None, None));
    let thuc = ThamSo { kieu: KieuThamSo::So { min: 0.0, max: 1.0, buoc: None, nguyen: false }, ..so.clone() };
    assert_eq!([0.123, 7.0, -1.0].map(|v| thuc.kep(v)), [Some(0.123), Some(1.0), Some(0.0)]);
    let bt = ThamSo { kieu: KieuThamSo::BatTat, ..so };
    assert_eq!([0.7, 0.5, 0.2, -3.0].map(|v| bt.kep(v)), [Some(1.0), Some(1.0), Some(0.0), Some(0.0)]);
}
