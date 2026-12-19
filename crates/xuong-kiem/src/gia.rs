//! Dữ liệu giả (KIEM-1.2) để mỗi module chạy + test độc lập: 4 cổng (3 đạt, 1 trượt) + 1 cổng hết giờ,
//! 6 file Rust giả cho `co_file`, 2 biên bản giả. Lệnh cổng dùng `cmd /C` (Windows, không cần cài gì).

use crate::doc_toml;
use crate::kieu::{BienBan, CachDoc, Cong, LoaiCo, Tang, TepCong};

/// TOML của 4 cổng giả (miền `gia`). Kỳ vọng: GIA-1, GIA-2, GIA-3 ĐẠT; GIA-4 TRƯỢT.
pub const TOML_CONG_GIA: &str = r#"
[[cong]]
id = "GIA-1"
mo_ta = "mã thoát 0 → đạt"
lenh = ["cmd", "/C", "exit 0"]
doc = "ma_thoat"
qua_gio_giay = 30

[[cong]]
id = "GIA-2"
mo_ta = "DO x=1, x ≤ 2 → đạt"
lenh = ["cmd", "/C", "echo DO x=1"]
doc = "DO x"
toi_da = 2.0
qua_gio_giay = 30

[[cong]]
id = "GIA-3"
mo_ta = "DO y=0.75, 0.5 ≤ y ≤ 1 → đạt"
lenh = ["cmd", "/C", "echo DO y=0.75"]
doc = "DO y"
toi_da = 1.0
toi_thieu = 0.5
qua_gio_giay = 30

[[cong]]
id = "GIA-4"
mo_ta = "mã thoát 1 → trượt"
lenh = ["cmd", "/C", "exit 1"]
doc = "ma_thoat"
qua_gio_giay = 30
"#;

/// 4 cổng giả (giống `TOML_CONG_GIA`, dựng thẳng trong code).
pub fn cong_gia() -> TepCong {
    let c = |id: &str, mo_ta: &str, lenh: &str, doc: CachDoc| Cong {
        id: id.into(),
        ten: String::new(),
        mo_ta: mo_ta.into(),
        lenh: vec!["cmd".into(), "/C".into(), lenh.into()],
        doc,
        qua_gio_giay: 30,
        thu_muc: None,
        env: Vec::new(),
        tang: Tang::Nhanh,
    };
    let so = |ten: &str, toi_da, toi_thieu| CachDoc::DoSo { ten: ten.into(), toi_da, toi_thieu };
    TepCong {
        mien: "gia".into(),
        cong: vec![
            c("GIA-1", "mã thoát 0 → đạt", "exit 0", CachDoc::MaThoat),
            c("GIA-2", "DO x=1, x ≤ 2 → đạt", "echo DO x=1", so("x", Some(2.0), None)),
            c("GIA-3", "DO y=0.75, 0.5 ≤ y ≤ 1 → đạt", "echo DO y=0.75", so("y", Some(1.0), Some(0.5))),
            c("GIA-4", "mã thoát 1 → trượt", "exit 1", CachDoc::MaThoat),
        ],
    }
}

/// Cổng chạy ~5 s nhưng hạn 1 s → phải ra `LoiChay` (KIEM-1.9 "hết giờ").
pub fn cong_het_gio() -> Cong {
    Cong {
        id: "GIA-5".into(),
        ten: String::new(),
        mo_ta: "hết giờ → lỗi chạy".into(),
        lenh: ["cmd", "/C", "ping -n 6 127.0.0.1 >NUL"].iter().map(|s| s.to_string()).collect(),
        doc: CachDoc::MaThoat,
        qua_gio_giay: 1,
        thu_muc: None,
        env: Vec::new(),
        tang: Tang::Nhanh,
    }
}

/// Một file Rust giả kèm vi phạm mong đợi (KIEM-1.8).
#[derive(Debug, Clone, PartialEq)]
pub struct TepGia {
    pub duong: String,
    pub noi_dung: String,
    /// Loại vi phạm `co_file::kiem_tep` phải báo (rỗng = sạch).
    pub mong_doi: Vec<LoaiCo>,
}

/// `n` dòng: dòng đầu `//!`, còn lại hàm một dòng.
fn nhieu_dong(n: usize) -> String {
    let mut s = String::from("//! tệp giả\n");
    for i in 1..n {
        s.push_str(&format!("pub fn f{i}() -> usize {{ {i} }}\n"));
    }
    s
}

/// Hàm `dai` dài đúng `n` dòng (gồm dòng `fn` và `}`).
fn ham_n_dong(n: usize) -> String {
    let mut s = String::from("//! hàm dài\npub fn dai() -> u64 {\n    let mut s = 0;\n");
    for i in 0..n - 4 {
        s.push_str(&format!("    s += {i};\n"));
    }
    s.push_str("    s\n}\n");
    s
}

/// 6 file giả: quá 300 dòng, 200–300 dòng, hàm > 100 dòng, lib.rs có logic, lib.rs sạch, file ngắn đúng.
pub fn tep_rust_gia() -> Vec<TepGia> {
    let t = |duong: &str, noi_dung: String, mong_doi: Vec<LoaiCo>| TepGia { duong: duong.into(), noi_dung, mong_doi };
    vec![
        t("gia/a/src/qua_dai.rs", nhieu_dong(310), vec![LoaiCo::QuaDong]),
        t("gia/a/src/gan_tran.rs", nhieu_dong(250), vec![LoaiCo::GanTranDong]),
        t("gia/a/src/ham_dai.rs", ham_n_dong(120), vec![LoaiCo::HamDai]),
        t("gia/b/src/lib.rs", "//! lib có logic\npub mod kieu;\npub fn tinh() -> i32 {\n    1 + 1\n}\n".into(), vec![LoaiCo::LibCoLogic]),
        t("gia/c/src/lib.rs", "//! lib sạch\n\npub mod gia;\npub mod kieu;\n\npub use kieu::*;\n".into(), vec![]),
        t("gia/c/src/ngan.rs", "//! file ngắn đúng\n\n/// Cộng.\npub fn cong(a: i32, b: i32) -> i32 {\n    a + b\n}\n".into(), vec![]),
    ]
}

/// TOML 2 biên bản giả: GIA-1 đạt, GIA-4 trượt.
pub const TOML_BIEN_BAN_GIA: [&str; 2] = [
    r#"
id = "GIA-1"
ket_luan = "dat"
so_do = { ma_thoat = 0 }
ly_do = "mã thoát 0"
ngay = "2026-12-10"
nguoi_kiem = "agent kiểm giả"
"#,
    r#"
id = "GIA-4"
ket_luan = "truot"
so_do = { ma_thoat = 1 }
ly_do = ["mã thoát 1", "cần sửa lệnh"]
ngay = "2026-12-10"
nguoi_kiem = "agent kiểm giả"
"#,
];

/// 2 biên bản giả đã phân tích (panic nếu TOML giả hỏng — chỉ dùng trong test).
pub fn bien_ban_gia() -> Vec<BienBan> {
    TOML_BIEN_BAN_GIA
        .iter()
        .enumerate()
        .map(|(i, s)| doc_toml::bien_ban(s, &format!("gia_{i}.toml")).expect("biên bản giả hợp lệ"))
        .collect()
}
