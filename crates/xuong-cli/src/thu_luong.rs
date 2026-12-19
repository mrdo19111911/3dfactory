//! Test cho `xuong luong` với plugin giả.
//!
//! CHÚ Ý: trừ `file_luong_khong_co`, các test ở đây cần thân của crate `xuong-luong` (`doc_luong`, `kiem_luong`,
//! `chay_luong`). Khi crate đó còn là khung trả "chưa làm" thì chúng HỎNG — đó là điều mong đợi, không phải lỗi CLI.

use std::fs;
use std::path::Path;

use xuong_loi::Loi;

use crate::doi_so::{phan_tich, Lenh};
use crate::in_ra::Ra;
use crate::lenh_luong;
use crate::thu_chay::{kho_gia, nhap};

const LUONG: &str = r#"
ten = "thu"
mo_ta = "tạo rồi nối"
xem = ["cuoi.tep"]

[bien]
loi_chao = "glTF-xin"

[[buoc]]
id = "dau"
dung = "gia.tao"
ra = { tep = "a.txt" }
tham_so = { noi_dung = "${loi_chao}" }

[[buoc]]
id = "cuoi"
dung = "gia.noi"
vao = { a = "${dau.tep}" }
ra = { tep = "b.txt" }
tham_so = { duoi = "?" }
"#;

/// Chạy `xuong luong ...` trong thư mục `d`, viewer là `d/viewer`.
fn luong(d: &Path, dong: &[&str]) -> Result<Ra, Loi> {
    let Lenh::Luong(ds) = phan_tich(&dong.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap().lenh else { panic!() };
    let viewer = || Ok(d.join("viewer"));
    let mo = |_: &Path| -> Result<std::path::PathBuf, String> { panic!("test này không được mở cửa sổ") };
    lenh_luong::thuc_hien(&kho_gia(d), &ds, d, &viewer, &mo)
}

/// Như `luong` nhưng có hàm mở cửa sổ giả: ghi lại file được yêu cầu mở, trả về `tra`.
fn luong_cua_so(d: &Path, dong: &[&str], tra: Result<&str, &str>) -> (Ra, Vec<std::path::PathBuf>) {
    let Lenh::Luong(ds) = phan_tich(&dong.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap().lenh else { panic!() };
    let viewer = || Ok(d.join("viewer"));
    let da_goi = std::cell::RefCell::new(Vec::new());
    let mo = |tep: &Path| {
        da_goi.borrow_mut().push(tep.to_path_buf());
        tra.map(Into::into).map_err(Into::into)
    };
    let ra = lenh_luong::thuc_hien(&kho_gia(d), &ds, d, &viewer, &mo).unwrap();
    (ra, da_goi.into_inner())
}

fn chuan_bi(ten: &str) -> std::path::PathBuf {
    let d = nhap(ten);
    fs::create_dir_all(d.join("luong")).unwrap();
    fs::create_dir_all(d.join("viewer")).unwrap();
    fs::write(d.join("luong").join("thu.toml"), LUONG).unwrap();
    d
}

#[test]
fn file_luong_khong_co() {
    let d = nhap("luong_khong_co");
    assert!(matches!(luong(&d, &["luong", "khong_co.toml"]), Err(Loi::KhongThay(_))));
}

#[test]
fn cho_xuong_luong_chay_roi_nho() {
    let d = chuan_bi("luong_chay");
    let ra = luong(&d, &["luong", "luong/thu.toml"]).unwrap();
    // mặc định: <thư mục file luồng>/ra/<tên luồng>
    let kq = d.join("luong").join("ra").join("thu");
    assert_eq!(fs::read_to_string(kq.join("b.txt")).unwrap(), "glTF-xin?");
    assert!(ra.van_ban.contains("dau") && ra.van_ban.contains("gia.noi") && ra.van_ban.contains("b.txt"), "{}", ra.van_ban);
    assert!(!ra.van_ban.contains("(nhớ)"), "{}", ra.van_ban);
    assert_eq!(ra.json["buoc"].as_array().unwrap().len(), 2);
    assert!(ra.json["xem"].is_null(), "không có --xem thì không đưa lên trang xem");
    assert!(!d.join("viewer").join("song").exists());

    // chạy lại: lấy từ bộ nhớ đệm
    let lan_2 = luong(&d, &["luong", "luong/thu.toml"]).unwrap();
    assert_eq!(lan_2.van_ban.matches("(nhớ)").count(), 2, "{}", lan_2.van_ban);
    // --khong-nho: chạy lại hết
    let lan_3 = luong(&d, &["luong", "luong/thu.toml", "--khong-nho"]).unwrap();
    assert!(!lan_3.van_ban.contains("(nhớ)"), "{}", lan_3.van_ban);
}

#[test]
fn cho_xuong_luong_bien_va_thu_muc_ra() {
    let d = chuan_bi("luong_bien");
    luong(&d, &["luong", "luong/thu.toml", "--ra", "cho_khac", "--bien", "loi_chao=chao"]).unwrap();
    assert_eq!(fs::read_to_string(d.join("cho_khac").join("b.txt")).unwrap(), "chao?");
    assert!(!d.join("luong").join("ra").exists());
}

#[test]
fn cho_xuong_luong_kiem_khong_chay() {
    let d = chuan_bi("luong_kiem");
    let ra = luong(&d, &["luong", "luong/thu.toml", "--kiem"]).unwrap();
    assert_eq!(ra.json["thu_tu"], serde_json::json!(["dau", "cuoi"]));
    assert!(ra.van_ban.contains("dau → cuoi"), "{}", ra.van_ban);
    assert!(!d.join("luong").join("ra").exists(), "--kiem không được chạy bước nào");
}

#[test]
fn cho_xuong_luong_xem_muc_cuoi() {
    let d = chuan_bi("luong_xem");
    let ra = luong(&d, &["luong", "luong/thu.toml", "--xem"]).unwrap();
    let dich = d.join("viewer").join("song").join("hien_tai.glb");
    assert_eq!(fs::read_to_string(&dich).unwrap(), "glTF-xin?");
    assert_eq!(ra.json["xem"], dich.display().to_string());
    let tin: serde_json::Value = serde_json::from_str(&fs::read_to_string(d.join("viewer/song/hien_tai.json")).unwrap()).unwrap();
    assert_eq!(tin["ghi_chu"], "thu — tạo rồi nối");

    // luồng không khai `xem` → chỉ báo, không lỗi
    fs::write(d.join("luong").join("khong_xem.toml"), LUONG.replace("xem = [\"cuoi.tep\"]", "").replace("\"thu\"", "\"khong_xem\"")).unwrap();
    let ra = luong(&d, &["luong", "luong/khong_xem.toml", "--xem"]).unwrap();
    assert!(ra.van_ban.contains("không khai mục `xem`"), "{}", ra.van_ban);
    assert!(ra.json["xem"].is_null());
}

#[test]
fn cho_xuong_luong_cua_so() {
    let d = chuan_bi("luong_cua_so");
    let kq = d.join("luong").join("ra").join("thu").join("b.txt");
    // mở được: gọi đúng một lần với file kết quả (không cần --xem, không đụng trang xem)
    let (ra, da_goi) = luong_cua_so(&d, &["luong", "luong/thu.toml", "--cua-so"], Ok("xuong-xem.exe"));
    assert_eq!(da_goi, vec![kq.clone()]);
    assert!(ra.van_ban.contains("đã mở cửa sổ xem: xuong-xem.exe"), "{}", ra.van_ban);
    assert_eq!(ra.json["cua_so"], kq.display().to_string());
    assert!(ra.json["xem"].is_null() && !d.join("viewer").join("song").exists());

    // không mở được (thiếu exe…): vẫn thành công, chỉ in lời báo
    let (ra, da_goi) = luong_cua_so(&d, &["luong", "luong/thu.toml", "--cua-so"], Err("chưa có chương trình xem"));
    assert_eq!(da_goi.len(), 1);
    assert!(ra.van_ban.contains("chưa có chương trình xem"), "{}", ra.van_ban);
    assert!(ra.json["cua_so"].is_null());

    // --kiem không chạy nên không mở; luồng không khai `xem` thì chỉ báo
    let (_, da_goi) = luong_cua_so(&d, &["luong", "luong/thu.toml", "--cua-so", "--kiem"], Ok("x"));
    assert!(da_goi.is_empty());
    fs::write(d.join("luong").join("khong_xem.toml"), LUONG.replace("xem = [\"cuoi.tep\"]", "").replace("\"thu\"", "\"khong_xem\"")).unwrap();
    let (ra, da_goi) = luong_cua_so(&d, &["luong", "luong/khong_xem.toml", "--cua-so"], Ok("x"));
    assert!(da_goi.is_empty() && ra.json["cua_so"].is_null());
    assert!(ra.van_ban.contains("không mở cửa sổ xem"), "{}", ra.van_ban);
}
