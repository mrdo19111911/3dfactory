//! Test cho `chay`, `plugin`, `lenh` với plugin giả — gọi thẳng hàm lõi, không spawn exe.

use std::fs;
use std::path::{Path, PathBuf};

use xuong_loi::{KhoPlugin, Loi};

use crate::doi_so::{phan_tich, DsChay, Lenh};
use crate::in_ra::Ra;
use crate::ung_dung::ma_thoat;
use crate::{kho, lenh_chay, lenh_liet_ke};

pub fn nhap(ten: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xuong_cli_{ten}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// Kho chỉ có plugin giả (thư mục plugins không tồn tại).
pub fn kho_gia(d: &Path) -> KhoPlugin {
    kho::dung_kho(&d.join("khong_co_plugins")).unwrap().0
}

fn ds_chay(dong: &[&str]) -> DsChay {
    match phan_tich(&dong.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap().lenh {
        Lenh::Chay(c) => c,
        khac => panic!("không phải lệnh chay: {khac:?}"),
    }
}

/// Chạy `xuong chay ...` trong thư mục `d`, viewer là `d/viewer`.
fn chay(d: &Path, dong: &[&str]) -> Result<Ra, Loi> {
    let viewer = || Ok(d.join("viewer"));
    lenh_chay::thuc_hien(&kho_gia(d), &ds_chay(dong), d, &viewer)
}

#[test]
fn tao_ghi_vao_cho_mac_dinh() {
    let d = nhap("tao");
    let ra = chay(&d, &["chay", "gia.tao", "--ts", "noi_dung=xin chào"]).unwrap();
    let tep = d.join("xuong_ra").join("gia_tao_tep.txt");
    assert_eq!(fs::read_to_string(&tep).unwrap(), "xin chào");
    assert!(d.join("xuong_ra").join("_nhap").join("gia_tao").is_dir());
    assert!(ra.van_ban.contains("gia.tao") && ra.van_ban.contains("gia_tao_tep.txt") && ra.van_ban.contains("byte"), "{}", ra.van_ban);
    assert_eq!(ra.json["ra"]["tep"], tep.display().to_string());
    assert_eq!(ra.json["van_ban"], "9 byte");
    assert!(ra.json["xem"].is_null());
    assert!(!ra.json.to_string().contains('\n'), "JSON phải nằm trên một dòng");
}

#[test]
fn noi_duong_tuong_doi_va_ts_tep() {
    let d = nhap("noi");
    fs::create_dir_all(d.join("vao")).unwrap();
    fs::write(d.join("vao").join("a.txt"), "một ").unwrap();
    fs::write(d.join("b.txt"), "hai").unwrap();
    fs::write(d.join("duoi.txt"), " ba\nbốn").unwrap();
    let b_tuyet_doi = d.join("b.txt").display().to_string();
    chay(&d, &["chay", "gia.noi", "--vao", "a=vao/a.txt", "--vao", &format!("b={b_tuyet_doi}"), "--ra", "tep=sau/hon/kq.txt",
               "--ts-tep", "duoi=duoi.txt"]).unwrap();
    assert_eq!(fs::read_to_string(d.join("sau").join("hon").join("kq.txt")).unwrap(), "một hai ba\nbốn");
    // cổng tuỳ chọn bỏ được, tham số lấy mặc định
    chay(&d, &["chay", "gia.noi", "--vao", "a=vao/a.txt"]).unwrap();
    assert_eq!(fs::read_to_string(d.join("xuong_ra").join("gia_noi_tep.txt")).unwrap(), "một !");
}

#[test]
fn yeu_cau_sai_thi_khong_tao_gi() {
    let d = nhap("sai");
    let ma = |dong: &[&str]| ma_thoat(&chay(&d, dong).unwrap_err());
    assert!(matches!(chay(&d, &["chay", "gia.tao"]), Err(Loi::YeuCauSai(_))), "thiếu tham số bắt buộc");
    assert!(matches!(chay(&d, &["chay", "gia.tao", "--ts", "la=1", "--ts", "noi_dung=x"]), Err(Loi::YeuCauSai(_))));
    assert!(matches!(chay(&d, &["chay", "gia.tao", "--ts", "noi_dung=x", "--ra", "la=x.txt"]), Err(Loi::YeuCauSai(_))));
    assert!(matches!(chay(&d, &["chay", "gia.noi"]), Err(Loi::YeuCauSai(_))), "thiếu cổng vào");
    assert!(matches!(chay(&d, &["chay", "gia.noi", "--vao", "a=khong_co.txt"]), Err(Loi::KhongThay(_))));
    assert!(matches!(chay(&d, &["chay", "gia.tao", "--ts-tep", "noi_dung=khong_co.txt"]), Err(Loi::KhongThay(_))));
    assert!(matches!(chay(&d, &["chay", "gia.tao", "--ts", "noi_dung=x", "--xem", "la"]), Err(Loi::YeuCauSai(_))));
    assert_eq!(ma(&["chay", "khong_co.x"]), 2);
    assert_eq!(ma(&["chay", "gia.khong_co"]), 2);
    assert_eq!(ma(&["chay", "sai_dang"]), 2);
    assert!(!d.join("xuong_ra").exists(), "yêu cầu sai thì không được tạo thư mục nào");
    assert_eq!(ma(&["chay", "gia.hong"]), 1, "plugin chạy lỗi → mã thoát 1");
}

#[test]
fn xem_cong_ra() {
    let d = nhap("chay_xem");
    fs::create_dir_all(d.join("viewer")).unwrap();
    // file chữ bắt đầu bằng `glTF` đủ để qua cửa kiểm 4 byte đầu
    let ra = chay(&d, &["chay", "gia.tao", "--ts", "noi_dung=glTF-gia", "--xem", "tep"]).unwrap();
    let dich = d.join("viewer").join("song").join("hien_tai.glb");
    assert_eq!(fs::read_to_string(&dich).unwrap(), "glTF-gia");
    assert_eq!(ra.json["xem"], dich.display().to_string());
    let tin: serde_json::Value = serde_json::from_str(&fs::read_to_string(d.join("viewer/song/hien_tai.json")).unwrap()).unwrap();
    assert_eq!(tin["ghi_chu"], "gia.tao");
    // file ra không phải GLB → từ chối đưa lên
    assert!(matches!(chay(&d, &["chay", "gia.tao", "--ts", "noi_dung=chu thuong", "--xem", "tep"]), Err(Loi::YeuCauSai(_))));
}

#[test]
fn liet_ke_plugin() {
    let d = nhap("liet_ke");
    let ra = lenh_liet_ke::liet_ke(&kho_gia(&d));
    for can in ["gia — plugin giả", "tao", "noi", "hong", "nối a + b + đuôi"] {
        assert!(ra.van_ban.contains(can), "thiếu `{can}` trong:\n{}", ra.van_ban);
    }
    assert_eq!(ra.json[0]["ten"], "gia");
    assert_eq!(ra.json[0]["lenh"].as_array().unwrap().len(), 3);
}

#[test]
fn chi_tiet_lenh() {
    let d = nhap("chi_tiet");
    let kho = kho_gia(&d);
    let ra = lenh_liet_ke::chi_tiet(&kho, "gia", Some("noi")).unwrap();
    for can in ["gia.noi", "a (txt)", "b (txt, tuỳ chọn)", "tep (txt)", "duoi = \"!\""] {
        assert!(ra.van_ban.contains(can), "thiếu `{can}` trong:\n{}", ra.van_ban);
    }
    assert!(!ra.van_ban.contains("gia.tao"));
    assert_eq!(ra.json["lenh"]["vao"][1]["tuy_chon"], true);
    assert_eq!(ra.json["lenh"]["tham_so"]["duoi"], "!");

    let ca = lenh_liet_ke::chi_tiet(&kho, "gia", None).unwrap();
    assert!(ca.van_ban.contains("gia.tao") && ca.van_ban.contains("noi_dung (bắt buộc)") && ca.van_ban.contains("gia.hong"));
    assert!(matches!(lenh_liet_ke::chi_tiet(&kho, "gia", Some("la")), Err(Loi::KhongThay(_))));
    assert!(matches!(lenh_liet_ke::chi_tiet(&kho, "la", None), Err(Loi::KhongThay(_))));
}
