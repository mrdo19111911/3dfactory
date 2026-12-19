//! KIEM-1.6 — chụp ảnh một GLB bằng `xuong-xem.exe` (biến môi trường `XUONG_XEM_*`, KIEN_TRUC §5 #9),
//! và so thư mục ảnh mới với ảnh chuẩn (dùng `xuong_anh`).
//! Tiêu chuẩn pass KIEM-1.6: chụp 2 lần cùng GLB: ≤ 0,1 % px lệch, PSNR ≥ 40 dB; ≤ 10 s/ảnh.
//! Phần độc lập (biến môi trường, tìm exe, so ảnh, ngưỡng, hạn giờ) có test bằng exe giả + ảnh giả.
//! Phần cần `xuong-xem.exe` chạy thật (2 lần chụp thật, ≤ 10 s/ảnh): [`chup_hai_lan`] + test `#[ignore]` —
//! CHỜ miền XEM giao exe có chế độ chụp tất định (XEM-1.1); chưa đo.

use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use crate::cong::chay_lenh_han;
use crate::kieu::{nguong, KetQuaAnh, LoiKiem, TuyChonChup};

/// Ngưỡng chụp lặp (KIEM-1.6): ≤ 0,1 % điểm lệch và PSNR ≥ 40 dB.
pub const TI_LE_HAI_LAN: f64 = 0.001;
pub const PSNR_HAI_LAN_DB: f64 = 40.0;

fn loi_anh(e: xuong_anh::kieu::LoiAnh) -> LoiKiem {
    LoiKiem::ChayLenh(format!("ảnh: {e}"))
}

/// Biến môi trường cho một lần chụp tất định (chế độ XEM-1.1): `XUONG_XEM_CHUP=<ra_anh>`, `XUONG_XEM_GOC`,
/// `XUONG_XEM_CO=<rong>x<cao>`, `XUONG_XEM_GIAY=<giây>`, `XUONG_XEM_AN_BANG=1` (khi `an_bang`), `XUONG_XEM_DT=1/60` và
/// `XUONG_XEM_THOAT_SAU=10k` (đúng 10 khung giả lập → hai lần chạy ra cùng ảnh), `XUONG_XEM_AN_CUA_SO=1`,
/// `XUONG_XEM_KHONG_VSYNC=1`.
pub fn bien_moi_truong(ra_anh: &Path, tc: &TuyChonChup) -> Vec<(String, String)> {
    let goc = match tc.goc {
        crate::kieu::GocChup::Truoc => "truoc",
        crate::kieu::GocChup::Ben => "ben",
        crate::kieu::GocChup::Sau => "sau",
    };
    let mut v: Vec<(&str, String)> = vec![
        ("XUONG_XEM_CHUP", ra_anh.to_string_lossy().into_owned()),
        ("XUONG_XEM_GOC", goc.into()),
        ("XUONG_XEM_CO", format!("{}x{}", tc.rong, tc.cao)),
        ("XUONG_XEM_GIAY", format!("{}", tc.giay)),
        ("XUONG_XEM_DT", "1/60".into()),
        ("XUONG_XEM_THOAT_SAU", "10k".into()),
        ("XUONG_XEM_AN_CUA_SO", "1".into()),
        ("XUONG_XEM_KHONG_VSYNC", "1".into()),
    ];
    if tc.an_bang {
        v.push(("XUONG_XEM_AN_BANG", "1".into()));
    }
    v.into_iter().map(|(k, x)| (k.to_string(), x)).collect()
}

/// Tìm exe: `tc.exe`, rồi biến `XUONG_XEM_EXE`, rồi `<goc>/target/release/xuong-xem.exe`,
/// `<goc>/target/debug/xuong-xem.exe`. Chỉ nhận file có thật; không thấy → `None`.
pub fn tim_exe(goc: &Path, tc: &TuyChonChup) -> Option<PathBuf> {
    let ung_vien = tc
        .exe
        .iter()
        .cloned()
        .chain(std::env::var_os("XUONG_XEM_EXE").map(PathBuf::from))
        .chain(["release", "debug"].iter().map(|p| goc.join("target").join(p).join("xuong-xem.exe")));
    ung_vien.into_iter().find(|p| p.is_file())
}

/// Chạy `xuong-xem.exe <glb>` với biến môi trường trên, chờ tối đa `qua_gio_giay`, rồi kiểm `ra_anh`
/// đã được GHI trong lần chạy này (không nhận ảnh cũ còn sót). Thiếu exe → `LoiKiem::ChayLenh`; hết giờ →
/// `ChayLenh("hết giờ …")`; mã thoát ≠ 0 hoặc không ra ảnh → `ChayLenh`. Trả số giây đã chạy.
pub fn chup_do_giay(glb: &Path, ra_anh: &Path, tc: &TuyChonChup) -> Result<f64, LoiKiem> {
    let goc = std::env::var_os("XUONG_GOC").map(PathBuf::from).unwrap_or_else(|| ".".into());
    let exe = tim_exe(&goc, tc).ok_or_else(|| LoiKiem::ChayLenh("không thấy xuong-xem.exe (đặt tc.exe / XUONG_XEM_EXE / build xuong-xem)".into()))?;
    let lenh = [exe.to_string_lossy().into_owned(), glb.to_string_lossy().into_owned()];
    let truoc = SystemTime::now();
    let bat_dau = Instant::now();
    let da = chay_lenh_han(&lenh, Path::new("."), tc.qua_gio_giay, &bien_moi_truong(ra_anh, tc)).map_err(LoiKiem::ChayLenh)?;
    let giay = bat_dau.elapsed().as_secs_f64();
    if da.het_gio {
        return Err(LoiKiem::ChayLenh(format!("hết giờ ({} s) khi chụp {}", tc.qua_gio_giay, glb.display())));
    }
    if da.ma != Some(0) {
        let duoi: String = da.dau_ra.trim().lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ");
        return Err(LoiKiem::ChayLenh(format!("xuong-xem thoát mã {:?}: {duoi}", da.ma)));
    }
    // Giờ file của Windows thô hơn đồng hồ chính xác tới ~16 ms → chừa 100 ms; ảnh cũ hơn mức đó không được nhận.
    let moi = std::fs::metadata(ra_anh).and_then(|m| m.modified()).is_ok_and(|t| t + std::time::Duration::from_millis(100) >= truoc);
    if !moi {
        return Err(LoiKiem::ChayLenh(format!("xuong-xem không ghi ảnh '{}'", ra_anh.display())));
    }
    Ok(giay)
}

/// KIEM-1.6: như [`chup_do_giay`], bỏ số giây.
pub fn chup(glb: &Path, ra_anh: &Path, tc: &TuyChonChup) -> Result<(), LoiKiem> {
    chup_do_giay(glb, ra_anh, tc).map(|_| ())
}

/// So hai ảnh theo ngưỡng cho trước (kênh lệch > `KENH_LECH`/255 mới tính). Khác cỡ → không đạt (lệch 100 %, PSNR 0).
pub fn so_hai_anh(ten: &str, a: &Path, b: &Path, ti_le_toi_da: f64, psnr_toi_thieu: f64) -> Result<KetQuaAnh, LoiKiem> {
    let (x, y) = (xuong_anh::tep::doc_tep(a).map_err(loi_anh)?, xuong_anh::tep::doc_tep(b).map_err(loi_anh)?);
    Ok(match xuong_anh::so::so_anh(&x, &y, nguong::KENH_LECH) {
        Ok(s) => KetQuaAnh {
            ten: ten.to_string(),
            ti_le_lech: s.ti_le_lech,
            psnr_db: s.psnr_db,
            dat: s.ti_le_lech <= ti_le_toi_da && s.psnr_db >= psnr_toi_thieu,
        },
        Err(_) => KetQuaAnh { ten: ten.to_string(), ti_le_lech: 1.0, psnr_db: 0.0, dat: false },
    })
}

/// KIEM-1.6 / KIEM-3.1: so từng ảnh (png/bmp/ppm) trong `chuan` với ảnh cùng tên trong `moi`; đạt khi ≤ `TI_LE_DIEM_LECH`
/// và PSNR ≥ `PSNR_DB`. Ảnh chuẩn thiếu bên mới → dat=false. Sắp theo tên. `chuan` không có → `Io`.
pub fn so_thu_muc(chuan: &Path, moi: &Path) -> Result<Vec<KetQuaAnh>, LoiKiem> {
    let io = |loi| LoiKiem::Io { duong: chuan.to_path_buf(), loi };
    let mut ten: Vec<String> = Vec::new();
    for m in std::fs::read_dir(chuan).map_err(io)? {
        let p = m.map_err(io)?.path();
        if p.is_file() && xuong_anh::tep::dinh_dang(&p).is_ok() {
            ten.push(p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
        }
    }
    ten.sort();
    let mut ra = Vec::with_capacity(ten.len());
    for t in ten {
        let p_moi = moi.join(&t);
        ra.push(if p_moi.is_file() {
            so_hai_anh(&t, &chuan.join(&t), &p_moi, nguong::TI_LE_DIEM_LECH, nguong::PSNR_DB)?
        } else {
            KetQuaAnh { ten: t, ti_le_lech: 1.0, psnr_db: 0.0, dat: false }
        });
    }
    Ok(ra)
}

/// KIEM-1.6 (tiêu chuẩn pass): chụp `glb` hai lần vào `thu_muc` (`lan1.bmp`, `lan2.bmp`), so theo ngưỡng 0,1 % / 40 dB,
/// trả kết quả so và số giây lâu nhất của một lần chụp (đích ≤ 10 s). CẦN `xuong-xem.exe` thật — chưa chạy được khi chờ XEM.
pub fn chup_hai_lan(glb: &Path, thu_muc: &Path, tc: &TuyChonChup) -> Result<(KetQuaAnh, f64), LoiKiem> {
    std::fs::create_dir_all(thu_muc).map_err(|loi| LoiKiem::Io { duong: thu_muc.to_path_buf(), loi })?;
    let (a, b) = (thu_muc.join("lan1.bmp"), thu_muc.join("lan2.bmp"));
    let g1 = chup_do_giay(glb, &a, tc)?;
    let g2 = chup_do_giay(glb, &b, tc)?;
    Ok((so_hai_anh("lan1-lan2", &a, &b, TI_LE_HAI_LAN, PSNR_HAI_LAN_DB)?, g1.max(g2)))
}

#[cfg(test)]
#[path = "chup_thu.rs"]
mod thu;
