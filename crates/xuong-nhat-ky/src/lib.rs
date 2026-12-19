//! Nhật ký từng bước của app (hợp đồng `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_NHAT_KY.md`, N-1…N-6).
//!
//! - `mo(thu_muc)` một lần ở `main`: tạo `buoc_<epoch giây>_<pid>.log`. Tắt bằng `XUONG_NHAT_KY=0`.
//! - `buoc!("nhom", "…{}", x)` ở bất kỳ luồng nào. Chưa `mo` (hoặc đã tắt) → không làm gì, không dựng chuỗi.
//! - Chuỗi được dựng XONG rồi mới khoá sổ; mỗi dòng đẩy xuống đĩa ngay (app bị tắt ngang vẫn còn log).
mod so_ghi;

pub use so_ghi::{bo_so, ngay_gio_utc, SoGhi, TaoTiep, NGUONG_MAC_DINH};

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static SO: OnceLock<Mutex<SoGhi<File>>> = OnceLock::new();

/// Mở tệp log của lượt chạy trong `thu_muc`. `None` = tắt (`XUONG_NHAT_KY=0`) hoặc không tạo được tệp.
/// Gọi lại sau khi đã mở → trả đường tệp đang ghi (không mở tệp mới).
pub fn mo(thu_muc: &Path) -> Option<PathBuf> {
    if std::env::var_os("XUONG_NHAT_KY").is_some_and(|v| v == "0") {
        return None;
    }
    if SO.get().is_some() {
        return duong();
    }
    std::fs::create_dir_all(thu_muc).ok()?;
    let goc = format!("buoc_{}_{}", giay_unix(), std::process::id());
    let dau = thu_muc.join(format!("{goc}.log"));
    let tep = mo_noi(&dau).ok()?;
    let thu_muc = thu_muc.to_path_buf();
    let tao_tiep: TaoTiep<File> = Box::new(move |phan| {
        let p = thu_muc.join(format!("{goc}_p{phan}.log"));
        Ok((mo_noi(&p)?, p.display().to_string()))
    });
    let so = SoGhi::moi(tep, dau.display().to_string(), NGUONG_MAC_DINH, Some(tao_tiep));
    let _ = SO.set(Mutex::new(so));
    duong()
}

/// Ghi một dòng vào nhật ký toàn cục. Chưa `mo` → không làm gì.
pub fn buoc(nhom: &str, noi_dung: std::fmt::Arguments<'_>) {
    let Some(so) = SO.get() else { return };
    let nd = noi_dung.to_string();
    so.lock().unwrap_or_else(|e| e.into_inner()).ghi_moc(nhom, &nd);
}

/// Ghi gọn (xem `SoGhi::ghi_gon`): `khoa = None` → khoá = nội dung đã bỏ chữ số (`bo_so`).
pub fn buoc_gon(luong: &str, nhom: &str, khoa: Option<&str>, noi_dung: std::fmt::Arguments<'_>) {
    let Some(so) = SO.get() else { return };
    let nd = noi_dung.to_string();
    let k = khoa.map_or_else(|| bo_so(&nd), str::to_string);
    so.lock().unwrap_or_else(|e| e.into_inner()).ghi_gon(luong, nhom, &k, &nd);
}

/// `buoc!("lenh", "DatTach cu={:?} moi={:?}", cu, moi)`.
#[macro_export]
macro_rules! buoc {
    ($nhom:expr, $($t:tt)*) => {
        $crate::buoc($nhom, ::std::format_args!($($t)*))
    };
}

/// Đường tệp đang ghi (đổi khi sang phần kế). `None` = chưa mở / tắt.
pub fn duong() -> Option<PathBuf> {
    SO.get().map(|so| PathBuf::from(so.lock().unwrap_or_else(|e| e.into_inner()).ten()))
}

/// Nhật ký đang mở (để nơi gọi bỏ qua việc dựng dữ liệu tốn công khi tắt).
pub fn dang_bat() -> bool {
    SO.get().is_some()
}

/// Ghi ra mọi số đếm còn chờ (gọi lúc thoát để không mất số đếm cuối).
pub fn xa_lap() {
    if let Some(so) = SO.get() {
        so.lock().unwrap_or_else(|e| e.into_inner()).xa_het();
    }
}

fn mo_noi(p: &Path) -> std::io::Result<File> {
    OpenOptions::new().create(true).append(true).open(p)
}

fn giay_unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs())
}
