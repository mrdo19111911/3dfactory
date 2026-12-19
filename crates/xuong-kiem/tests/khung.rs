//! KIEM-1.2: khung crate — dữ liệu giả dựng được, TOML giả parse đúng, bin không tham số in trợ giúp + mã 2.
//! (Test "thân giả không panic" nằm trong từng module; agent điền module thay bằng test thật.)

use std::process::Command;

use xuong_kiem::kieu::{CachDoc, KetLuan, LoiKiem};
use xuong_kiem::{doc_toml, gia};

#[test]
fn gia_dung_duoc() {
    let t = gia::cong_gia();
    assert_eq!(t.cong.len(), 4);
    assert_eq!(gia::cong_het_gio().qua_gio_giay, 1);
    let tep = gia::tep_rust_gia();
    assert_eq!(tep.len(), 6);
    assert_eq!(tep[0].noi_dung.lines().count(), 310);
    assert_eq!(tep[1].noi_dung.lines().count(), 250);
    let ham = &tep[2].noi_dung;
    let tu = ham.lines().position(|d| d.starts_with("pub fn dai")).unwrap();
    assert_eq!(ham.lines().count() - tu, 120);
    let bb = gia::bien_ban_gia();
    assert_eq!(bb.len(), 2);
    assert_eq!(bb[0].ket_luan, KetLuan::Dat);
    assert_eq!(bb[1].ket_luan, KetLuan::Truot);
    assert_eq!(bb[1].ly_do, "mã thoát 1; cần sửa lệnh");
}

#[test]
fn toml_gia_parse_thanh_tep_cong() {
    let t = doc_toml::tep_cong(gia::TOML_CONG_GIA, "gia").unwrap();
    assert_eq!(t, gia::cong_gia());
    assert!(matches!(t.cong[2].doc, CachDoc::DoSo { ref ten, toi_da: Some(_), toi_thieu: Some(_) } if ten == "y"));
    let mac_dinh = doc_toml::tep_cong("[[cong]]\nid = \"A\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\n", "m").unwrap();
    assert_eq!(mac_dinh.cong[0].qua_gio_giay, doc_toml::QUA_GIO_MAC_DINH);
}

#[test]
fn toml_sai_bao_loi() {
    let sai = [
        "[[cong]]\nid = \"A\"\nlenh = []\ndoc = \"ma_thoat\"\n",
        "[[cong]]\nid = \"A\"\nlenh = [\"x\"]\ndoc = \"DO\"\n",
        "[[cong]]\nid = \"A\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\ntoi_da = 1.0\n",
        "[[cong]]\nid = \"A\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\n[[cong]]\nid = \"A\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\n",
        "[[cong]]\nid = \"A\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\nla = 1\n",
    ];
    for s in sai {
        assert!(matches!(doc_toml::tep_cong(s, "m"), Err(LoiKiem::DinhDang { .. })), "phải lỗi: {s}");
    }
    assert!(doc_toml::bien_ban("id = \"A\"\nket_luan = \"co\"\n", "x").is_err());
    assert_eq!(LoiKiem::ChuaLam("KIEM-1.9").to_string(), "chưa làm (KIEM-1.9)");
}

#[test]
fn bin_khong_tham_so_in_tro_giup_ma_2() {
    let ra = Command::new(env!("CARGO_BIN_EXE_xuong-kiem")).output().unwrap();
    assert_eq!(ra.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&ra.stdout).contains("Dùng: xuong-kiem"));
}
