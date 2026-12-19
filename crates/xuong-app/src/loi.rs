//! Không sập (GD-6.1): `catch_unwind` quanh từng tầng; lỗi → nơi gọi giữ kết quả cũ + dòng trên bảng lỗi;
//! hook panic ghi `xuong.log`.
//!
//! - `chay_an_toan`: panic trong `f` → `LoiApp::Panic { tang, noi_dung }` (thông điệp panic), không lan ra ngoài.
//!   Luồng nền `tho` bọc MỖI tầng bằng hàm này nên luồng sống tiếp sau panic.
//! - `cai_hook_panic(duong_log)`: hook chỉ CÀI MỘT LẦN cho cả tiến trình (`Once`); gọi lại chỉ đổi tệp log.
//!   Mỗi panic (mọi luồng, kể cả panic bị `catch_unwind` bắt) ghi ĐÚNG MỘT dòng vào log (khoá chung → dòng không
//!   xen nhau giữa các luồng), rồi gọi hook cũ → thông điệp vẫn ra stderr như bình thường (không nuốt).
//! - `NhatKy`: danh sách lỗi cho bảng lỗi; lỗi trùng (cùng tầng + nội dung) gộp thành một dòng tăng `lan`, dòng
//!   vừa lặp chuyển xuống cuối; giữ tối đa `TOI_DA_DONG` dòng. Ghi kèm vào tệp `duong` (nếu có) — TRỪ
//!   `LoiApp::Panic` vì panic đã được hook ghi (tránh 2 dòng cho 1 panic).
use crate::kieu::{LoiApp, TangId};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, Once};
use std::time::{SystemTime, UNIX_EPOCH};
use xuong_bang::kieu::{DongLoi, XemBaoLoi};

/// Số dòng tối đa của bảng lỗi (dòng cũ nhất bị bỏ).
pub const TOI_DA_DONG: usize = 200;

/// Chạy `f` cho tầng `tang`; panic → `LoiApp::Panic { tang, .. }`.
pub fn chay_an_toan<T>(tang: TangId, f: impl FnOnce() -> Result<T, LoiApp>) -> Result<T, LoiApp> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| Err(LoiApp::Panic { tang, noi_dung: thong_diep(p.as_ref()) }))
}

/// Thông điệp của một panic (`&str` hoặc `String`; kiểu khác → mô tả chung).
pub fn thong_diep(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic không có thông điệp chữ".into())
}

/// Tệp log hiện hành của hook (khoá này cũng tuần tự hoá việc ghi).
static LOG: Mutex<Option<PathBuf>> = Mutex::new(None);
static CAI: Once = Once::new();

/// Cài hook panic ghi vào `duong_log` (giữ và gọi hook cũ). Cài một lần; gọi lại chỉ đổi tệp log.
pub fn cai_hook_panic(duong_log: &Path) {
    *LOG.lock().unwrap_or_else(|e| e.into_inner()) = Some(duong_log.to_path_buf());
    CAI.call_once(|| {
        let cu = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            ghi_log_panic(info);
            cu(info);
        }));
    });
}

/// Dòng log cho một panic: luồng, vị trí, thông điệp.
fn ghi_log_panic(info: &PanicHookInfo<'_>) {
    let luong = std::thread::current();
    let vi_tri = info.location().map_or_else(|| "?".into(), |l| format!("{}:{}", l.file(), l.line()));
    let nd = format!("luồng '{}' tại {vi_tri}: {}", luong.name().unwrap_or("?"), thong_diep(info.payload()));
    xuong_nhat_ky::buoc!("loi", "PANIC {nd}"); // bản sao trong nhật ký từng bước
    let khoa = LOG.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = khoa.as_deref() {
        let _ = ghi_dong(p, "PANIC", &nd);
    }
}

/// Thêm MỘT dòng `<giây unix>.<ms> <loai> <nội dung>` vào `duong` (xuống dòng trong nội dung → ` ⏎ `).
/// Một lần `write_all` ở chế độ nối → dòng không bị cắt ngang khi nhiều nơi cùng ghi.
pub fn ghi_dong(duong: &Path, loai: &str, noi_dung: &str) -> std::io::Result<()> {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let mot_dong = noi_dung.replace("\r\n", " ⏎ ").replace(['\n', '\r'], " ⏎ ");
    let dong = format!("{}.{:03} {loai} {mot_dong}\n", t.as_secs(), t.subsec_millis());
    std::fs::OpenOptions::new().create(true).append(true).open(duong)?.write_all(dong.as_bytes())
}

/// Nhật ký lỗi của phiên: gộp lỗi lặp, đưa ra bảng lỗi.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NhatKy {
    /// Tệp log (None = chỉ giữ trong bộ nhớ).
    pub duong: Option<PathBuf>,
    dong: Vec<DongLoi>,
    tong: usize,
}

impl NhatKy {
    pub fn moi(duong: Option<PathBuf>) -> Self {
        NhatKy { duong, dong: Vec::new(), tong: 0 }
    }

    /// Ghi một lỗi: gộp với dòng trùng (tầng + nội dung), ghi tệp log (trừ panic — hook đã ghi).
    pub fn ghi(&mut self, loi: &LoiApp) {
        self.tong += 1;
        let tang = match loi {
            LoiApp::Tang { tang, .. } | LoiApp::Panic { tang, .. } => Some(*tang),
            _ => None,
        };
        let noi_dung = loi.to_string();
        if xuong_nhat_ky::dang_bat() {
            // bản sao: lỗi lặp y hệt → một dòng + một dòng đếm (`xuong.log` giữ nguyên như cũ)
            xuong_nhat_ky::buoc_gon("loi", "loi", Some(&noi_dung), format_args!("{noi_dung}"));
        }
        if let (Some(p), false) = (&self.duong, matches!(loi, LoiApp::Panic { .. })) {
            let _ = ghi_dong(p, "LOI", &noi_dung);
        }
        let dong = match self.dong.iter().position(|d| d.tang == tang && d.noi_dung == noi_dung) {
            Some(i) => {
                let mut d = self.dong.remove(i);
                d.lan = d.lan.saturating_add(1);
                d
            }
            None => DongLoi { tang, noi_dung, lan: 1 },
        };
        self.dong.push(dong);
        if self.dong.len() > TOI_DA_DONG {
            self.dong.remove(0);
        }
    }

    /// Số lỗi đã ghi (kể cả lần lặp đã gộp), từ lần `xoa` gần nhất.
    pub fn so_loi(&self) -> usize {
        self.tong
    }

    /// Dữ liệu cho bảng lỗi (cũ → mới).
    pub fn xem(&self) -> XemBaoLoi {
        XemBaoLoi { loi: self.dong.clone() }
    }

    /// Xoá danh sách lỗi (lệnh `LenhXem::XoaLoi`).
    pub fn xoa(&mut self) {
        self.dong.clear();
        self.tong = 0;
    }
}
