//! Dựng dòng nhật ký từng bước (`xuong_nhat_ky`, hợp đồng `GIAO_DIEN_NHAT_KY.md`) cho app. Nhật ký tắt (`dang_bat()` =
//! false, mọi test cũ) → mọi hàm trả ngay, không dựng chuỗi, không đổi gì của app.
//!
//! Việc phát liên tục (kéo thanh, mỗi lượt khi phát clip / mắt sống, lỗi tầng lặp) đi qua `buoc_gon`: dòng đầu ghi,
//! các lần sau cùng khoá chỉ đếm, khi khoá đổi ghi một dòng `… ×N lần nữa như trên, lần cuối: …`.
//! - `DOT` = số "đợt gửi" (tăng khi khoá gửi đổi: lệnh khác, lý do khác) → kết quả tầng của đợt mới luôn có dòng riêng.
use crate::kieu::{KetQuaTang, Lenh, LoiApp, LuoiVe, TangId};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use xuong_nhat_ky::{bo_so, buoc, buoc_gon, dang_bat};

/// Biến môi trường đổi thư mục nhật ký (kịch bản thử ẩn).
pub const BIEN_THU_MUC: &str = "XUONG_NHAT_KY_THU_MUC";

/// Lý do bẩn đang chờ gửi (gom từ nơi đánh dấu bẩn, lấy ra ở `gui`); `true` = lý do định kỳ (mỗi khung: phát clip,
/// mắt sống) — không vào khoá gọn, để chuỗi khung lặp gọn thành một dòng đếm.
static LY_DO: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());
/// Khoá của dòng gửi gần nhất + số đợt.
static GUI: Mutex<String> = Mutex::new(String::new());
static DOT: AtomicU64 = AtomicU64::new(0);

/// Debug cắt còn ≤ 300 ký tự (chỉ dựng khi được in).
pub struct Gon<'a, T: fmt::Debug + ?Sized>(pub &'a T);

impl<T: fmt::Debug + ?Sized> fmt::Display for Gon<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = format!("{:?}", self.0);
        match s.char_indices().nth(300) {
            Some((i, _)) => write!(f, "{}…", &s[..i]),
            None => f.write_str(&s),
        }
    }
}

/// Mở nhật ký (một lần, ở `main`): `XUONG_NHAT_KY_THU_MUC` hoặc `<thư mục xuong.log>/nhat_ky`; rồi dòng `mo_app`.
pub fn mo_app(duong_log: &Path) {
    let bien = std::env::var_os(BIEN_THU_MUC).filter(|v| !v.is_empty()).map(PathBuf::from);
    let thu_muc = bien.unwrap_or_else(|| duong_log.parent().map_or_else(std::env::temp_dir, Path::to_path_buf).join("nhat_ky"));
    let Some(p) = xuong_nhat_ky::mo(&thu_muc) else { return };
    let exe = std::env::current_exe().map_or_else(|_| "?".into(), |e| e.display().to_string());
    let doi: Vec<String> = std::env::args().skip(1).collect();
    let cwd = std::env::current_dir().map_or_else(|_| "?".into(), |d| d.display().to_string());
    let xuong: Vec<String> = std::env::vars_os()
        .filter(|(k, _)| k.to_string_lossy().starts_with("XUONG_"))
        .map(|(k, v)| format!("{}={}", k.to_string_lossy(), v.to_string_lossy()))
        .collect();
    buoc!("mo_app", "exe={exe} pid={} đối số={doi:?} thư mục làm việc={cwd}", std::process::id());
    buoc!("mo_app", "nhật ký={} xuong.log={} biến XUONG_*: {xuong:?}", p.display(), duong_log.display());
}

/// Dòng `mo_app` thứ ba: tên app, biểu tượng cửa sổ, có gắn được console của tiến trình cha không (X-6).
pub fn ghi_cua_so(console_cha: bool) {
    buoc!("mo_app", "tên app={} biểu tượng cửa sổ={}x{} console cha={}", crate::TEN_APP, 64, 64, if console_cha { "gắn được" } else { "không (chạy ngoài terminal hoặc không phải Windows)" });
}

/// Ghi một lý do làm tầng bẩn (gửi kèm ở lần gửi thợ kế tiếp). Gọi được mỗi khung: chỉ đẩy chuỗi, không ghi dòng.
pub fn ly_do(f: impl FnOnce() -> String) {
    day_ly_do(f, false);
}

/// Như `ly_do` cho việc định kỳ mỗi khung (phát clip, mắt sống).
pub fn ly_do_lap(f: impl FnOnce() -> String) {
    day_ly_do(f, true);
}

fn day_ly_do(f: impl FnOnce() -> String, lap: bool) {
    if !dang_bat() {
        return;
    }
    let s = (f(), lap);
    let mut v = LY_DO.lock().unwrap_or_else(|e| e.into_inner());
    if !v.contains(&s) {
        v.push(s);
    }
}

/// Bỏ các lý do đang chờ (gọi khi không có thế hệ mới để gửi: lý do đó không làm tầng nào bẩn).
pub fn bo_ly_do_cu() {
    if dang_bat() {
        LY_DO.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

/// Tên ngắn của lệnh làm lý do (Debug ≤ 80 ký tự).
pub fn ten_lenh(l: &Lenh) -> String {
    let s = format!("{l:?}");
    s.char_indices().nth(80).map_or(s.clone(), |(i, _)| format!("{}…", &s[..i]))
}

/// Dòng gửi thợ: thế hệ, tầng bẩn, lý do (`ly_do` đã gom + tầng gửi lại vì đang lỗi). Khoá gọn = lý do không định kỳ
/// (bỏ chữ số) + tầng gửi lại vì lỗi: khung lặp (chỉ lý do định kỳ / gửi lại lỗi) gọn thành dòng đếm.
pub fn gui(g: u64, ban: &[TangId], gui_lai_loi: &[TangId]) {
    if !dang_bat() {
        return;
    }
    let mut ly = std::mem::take(&mut *LY_DO.lock().unwrap_or_else(|e| e.into_inner()));
    if !gui_lai_loi.is_empty() {
        ly.push((format!("gửi lại vì đang lỗi {gui_lai_loi:?}"), false));
    }
    if ly.is_empty() {
        ly.push(("không có lý do mới (lượt chờ rảnh / lượt đầu)".into(), false));
    }
    let tat_ca: Vec<&str> = ly.iter().map(|(s, _)| s.as_str()).collect();
    let nd = format!("gửi thế hệ {g}: tầng {ban:?}; lý do: {}", tat_ca.join("; "));
    let chinh: Vec<&str> = ly.iter().filter(|(_, lap)| !lap).map(|(s, _)| s.as_str()).collect();
    let khoa = bo_so(&format!("gửi: {}", if chinh.is_empty() { "định kỳ".into() } else { chinh.join("; ") }));
    {
        let mut k = GUI.lock().unwrap_or_else(|e| e.into_inner());
        if *k != khoa {
            k.clone_from(&khoa);
            DOT.fetch_add(1, Ordering::Relaxed);
        }
    }
    buoc_gon("gui", "tang", Some(&khoa), format_args!("{nd}"));
}

/// (số lưới, đỉnh, tam giác).
pub fn dem_luoi(luoi: &[LuoiVe]) -> (usize, usize, usize) {
    (luoi.len(), luoi.iter().map(|l| l.vi_tri.len()).sum(), luoi.iter().map(|l| l.tam.len()).sum())
}

/// Dòng nhận kết quả một tầng (luồng nền): thế hệ, ms, số lưới / đỉnh / tam giác, hoặc lỗi nguyên văn.
pub fn nhan(t: TangId, g: u64, ms: f64, kq: &Result<Option<KetQuaTang>, LoiApp>) {
    if !dang_bat() {
        return;
    }
    let nd = match kq {
        Ok(None) => format!("nhận {t:?} thế hệ {g}: {ms:.1} ms, tầng không có máy"),
        Ok(Some(k)) => {
            let (l, d, tg) = dem_luoi(&k.luoi);
            format!("nhận {t:?} thế hệ {g}: {ms:.1} ms, {l} lưới, {d} đỉnh, {tg} tam giác, {} ghi chú", k.ghi_chu.len())
        }
        Err(e) => format!("nhận {t:?} thế hệ {g}: LỖI sau {ms:.1} ms: {e}"),
    };
    pha(&format!("nhan:{t:?}"), &nd);
}

/// Dòng pha con / kết quả trong một đợt gửi: cùng đợt + cùng nội dung (bỏ chữ số) → gọn thành dòng đếm.
pub fn pha(luong: &str, nd: &str) {
    if !dang_bat() {
        return;
    }
    let khoa = format!("{}|{}", DOT.load(Ordering::Relaxed), bo_so(nd));
    buoc_gon(luong, "tang", Some(&khoa), format_args!("{nd}"));
}

/// Lệnh sửa dự án (đã áp). Đang kéo → khoá bỏ chữ số (dòng đầu + dòng giá trị cuối); không kéo → mỗi lệnh một dòng.
pub fn lenh(l: &Lenh, doi: bool, dang_keo: bool) {
    if !dang_bat() {
        return;
    }
    let nd = format!("{}{}", Gon(l), if doi { "" } else { " (không đổi dự án)" });
    let khoa = if dang_keo { bo_so(&nd) } else { nd.clone() };
    buoc_gon("lenh", "lenh", Some(&khoa), format_args!("{nd}"));
}

/// Bắt đầu / kết thúc kéo (dòng giá trị cuối của lần kéo được ghi ngay trước dòng nhả).
pub fn keo(bat_dau: bool, so_buoc_lui: usize) {
    let ten = if bat_dau { "BatDauKeo (bắt đầu kéo)" } else { "KetThucKeo (nhả)" };
    buoc_gon("lenh", "lenh", Some(ten), format_args!("{ten}; {so_buoc_lui} bước hoàn tác"));
}

/// Lệnh giao diện (`LenhXem`, `Phat`): khoá bỏ chữ số → kéo liên tục ra dòng đầu + dòng giá trị cuối.
pub fn xem(x: &dyn fmt::Debug) {
    if dang_bat() {
        buoc_gon("xem", "xem", None, format_args!("{}", Gon(x)));
    }
}

/// Kích thước tệp (byte), không có → 0.
pub fn co_tep(p: &Path) -> u64 {
    std::fs::metadata(p).map_or(0, |m| m.len())
}

/// `n` dòng cuối của `s` (nối bằng ` | `).
pub fn dong_cuoi(s: &str, n: usize) -> String {
    let d: Vec<&str> = s.lines().collect();
    d[d.len().saturating_sub(n)..].join(" | ")
}
