//! Đưa một file GLB lên trang xem sống (`viewer/xem_song.html`) — bản Rust của `viewer/dua_len.py`.
//!
//! Chép vào `<viewer>/song/<kênh>.glb` và ghi `<kênh>.json`; trang xem dò file json mỗi giây, dấu `luc` đổi thì
//! nó tự nạp lại. File nguồn không bị đụng tới.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use xuong_loi::Loi;

use crate::doi_so::DsXem;
use crate::in_ra::{duong, Ra};
use crate::kho::tuyet_doi;

/// Tên kênh chỉ gồm `[A-Za-z0-9_-]`, không rỗng.
fn kenh_hop_le(kenh: &str) -> bool {
    !kenh.is_empty() && kenh.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// 4 byte đầu của file có phải `glTF` không.
fn la_glb(tep: &Path) -> Result<bool, Loi> {
    let mut f = fs::File::open(tep).map_err(|e| Loi::KhongThay(format!("không mở được {}: {e}", tep.display())))?;
    let mut dau = [0u8; 4];
    Ok(f.read_exact(&mut dau).is_ok() && &dau == b"glTF")
}

/// Chép `tep` (đường dẫn tuyệt đối) thành `<viewer>/song/<kenh>.glb` (ghi file tạm rồi đổi tên) và cập nhật
/// `<kenh>.json`. `ten` rỗng thì lấy tên file. Trả về đường dẫn đích.
pub fn dua_len(viewer: &Path, tep: &Path, ghi_chu: &str, kenh: &str, ten: &str) -> Result<PathBuf, Loi> {
    if !kenh_hop_le(kenh) {
        return Err(Loi::YeuCauSai(format!("tên kênh không hợp lệ: `{kenh}` (chỉ chữ, số, _ và -)")));
    }
    if !la_glb(tep)? {
        return Err(Loi::YeuCauSai(format!("{} không phải file GLB (trang xem chỉ đọc GLB)", tep.display())));
    }
    let song = viewer.join("song");
    fs::create_dir_all(&song)?;
    let dich = song.join(format!("{kenh}.glb"));
    let tam = song.join(format!("{kenh}.glb.dang_ghi"));
    fs::copy(tep, &tam)?;
    fs::rename(&tam, &dich)?;

    let luc = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let ten_tep = tep.file_name().map(|t| t.to_string_lossy().into_owned()).unwrap_or_default();
    let tin = json!({
        "luc": format!("{luc:.3}"),
        "ten": if ten.is_empty() { ten_tep.as_str() } else { ten },
        "nguon": duong(tep),
        "ghi_chu": ghi_chu,
        "co_byte": fs::metadata(&dich)?.len(),
    });
    let tin_dich = song.join(format!("{kenh}.json"));
    let tin_tam = song.join(format!("{kenh}.json.dang_ghi"));
    fs::write(&tin_tam, tin.to_string())?;
    fs::rename(&tin_tam, &tin_dich)?;
    Ok(dich)
}

/// Lệnh `xuong xem`.
pub fn thuc_hien(ds: &DsXem, viewer: &Path, hien_tai: &Path) -> Result<Ra, Loi> {
    let tep = tuyet_doi(hien_tai, &ds.tep);
    let dich = dua_len(viewer, &tep, &ds.ghi_chu, &ds.kenh, &ds.ten)?;
    Ok(Ra {
        van_ban: format!("đã đưa lên trang xem (kênh {}): {}", ds.kenh, dich.display()),
        json: json!({ "dich": duong(&dich), "kenh": ds.kenh, "nguon": duong(&tep) }),
    })
}

#[cfg(test)]
mod thu {
    use super::*;

    fn nhap(ten: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xuong_cli_xem_{ten}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("viewer")).unwrap();
        d
    }

    #[test]
    fn chep_va_ghi_tin() {
        let d = nhap("ok");
        let tep = d.join("ghế.glb");
        fs::write(&tep, b"glTF\x02\x00\x00\x00than").unwrap();
        let dich = dua_len(&d.join("viewer"), &tep, "ghế thử \"1\"", "kenh-2_a", "").unwrap();
        assert_eq!(dich, d.join("viewer").join("song").join("kenh-2_a.glb"));
        assert_eq!(fs::read(&dich).unwrap(), fs::read(&tep).unwrap());
        let chu = fs::read_to_string(d.join("viewer").join("song").join("kenh-2_a.json")).unwrap();
        assert!(chu.contains("ghế thử"), "tiếng Việt phải giữ nguyên, không thành \\u: {chu}");
        let tin: serde_json::Value = serde_json::from_str(&chu).unwrap();
        assert_eq!(tin["ten"], "ghế.glb");
        assert_eq!(tin["ghi_chu"], "ghế thử \"1\"");
        assert_eq!(tin["co_byte"], 12);
        assert_eq!(tin["nguon"], duong(&tep));
        let luc = tin["luc"].as_str().unwrap();
        assert_eq!(luc.split_once('.').unwrap().1.len(), 3, "luc phải có 3 chữ số thập phân: {luc}");
        assert!(luc.parse::<f64>().unwrap() > 1.0e9);
        // không để lại file tạm
        let con_tam = fs::read_dir(d.join("viewer").join("song")).unwrap().flatten().any(|m| m.path().extension().is_some_and(|e| e == "dang_ghi"));
        assert!(!con_tam);
    }

    #[test]
    fn lenh_xem_dung_ten_va_duong_tuong_doi() {
        let d = nhap("lenh");
        fs::write(d.join("a.glb"), b"glTFxxxx").unwrap();
        let ds = DsXem { tep: "a.glb".into(), ghi_chu: String::new(), kenh: "hien_tai".into(), ten: "Ghế A".into() };
        let ra = thuc_hien(&ds, &d.join("viewer"), &d).unwrap();
        assert!(ra.van_ban.contains("hien_tai.glb"));
        let tin: serde_json::Value = serde_json::from_str(&fs::read_to_string(d.join("viewer/song/hien_tai.json")).unwrap()).unwrap();
        assert_eq!(tin["ten"], "Ghế A");
        assert_eq!(tin["nguon"], duong(&d.join("a.glb")));
    }

    #[test]
    fn tu_choi_khong_phai_glb() {
        let d = nhap("khong_glb");
        fs::write(d.join("a.glb"), b"gl").unwrap();
        fs::write(d.join("b.glb"), b"{\"asset\":1}").unwrap();
        for t in ["a.glb", "b.glb"] {
            assert!(matches!(dua_len(&d.join("viewer"), &d.join(t), "", "hien_tai", ""), Err(Loi::YeuCauSai(_))));
        }
        assert!(matches!(dua_len(&d.join("viewer"), &d.join("khong_co.glb"), "", "hien_tai", ""), Err(Loi::KhongThay(_))));
        assert!(!d.join("viewer").join("song").exists(), "bị từ chối thì không được ghi gì");
    }

    #[test]
    fn tu_choi_ten_kenh_xau() {
        let d = nhap("kenh");
        fs::write(d.join("a.glb"), b"glTFxxxx").unwrap();
        for kenh in ["", "../x", "a b", "a/b", "a.b", "kênh"] {
            let kq = dua_len(&d.join("viewer"), &d.join("a.glb"), "", kenh, "");
            assert!(matches!(kq, Err(Loi::YeuCauSai(_))), "kênh `{kenh}` phải bị từ chối");
        }
        assert!(!d.join("viewer").join("song").exists());
    }
}
