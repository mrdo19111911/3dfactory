//! Chạy một tiến trình con có giới hạn giờ, đọc stdout/stderr bằng luồng riêng để không kẹt ống.

use std::io::{self, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Thứ thu được sau khi tiến trình dừng (tự thoát hoặc bị giết).
pub(crate) struct DauRa {
    /// mã thoát; `None` nếu bị giết / không có mã
    pub ma: Option<i32>,
    pub qua_gio: bool,
    /// bị giết vì cờ huỷ bật
    pub huy: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Sau khi tiến trình dừng, chờ thêm chừng này cho luồng đọc ống xong (tiến trình cháu có thể còn giữ ống).
const CHO_ONG: Duration = Duration::from_secs(2);
const NHIP: Duration = Duration::from_millis(15);

/// Chạy `lenh` tới khi xong, quá `qua_gio` hoặc cờ `huy` bật (cờ bật sẵn thì không khởi động).
/// Lỗi `io` chỉ xảy ra khi KHÔNG khởi động được tiến trình.
pub(crate) fn chay(lenh: &mut Command, qua_gio: Duration, huy: &AtomicBool) -> io::Result<DauRa> {
    if huy.load(Ordering::Relaxed) {
        return Ok(DauRa { ma: None, qua_gio: false, huy: true, stdout: Vec::new(), stderr: Vec::new() });
    }
    let mut con = lenh.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let t0 = Instant::now();
    let ra = doc_ong(con.stdout.take().expect("stdout đã đặt piped"));
    let loi = doc_ong(con.stderr.take().expect("stderr đã đặt piped"));
    let (ma, het_gio, bi_huy) = loop {
        match con.try_wait() {
            Ok(Some(tt)) => break (tt.code(), false, false),
            Ok(None) if huy.load(Ordering::Relaxed) => {
                giet(&mut con);
                break (None, false, true);
            }
            Ok(None) if t0.elapsed() >= qua_gio => {
                giet(&mut con);
                break (None, true, false);
            }
            Ok(None) => thread::sleep(NHIP),
            Err(_) => {
                giet(&mut con);
                break (None, false, false);
            }
        }
    };
    let han = Instant::now() + CHO_ONG;
    Ok(DauRa { ma, qua_gio: het_gio, huy: bi_huy, stdout: ra.lay(han), stderr: loi.lay(han) })
}

/// Bộ đệm của một ống, do một luồng riêng đổ vào.
struct Ong {
    dem: Arc<Mutex<Vec<u8>>>,
    xong: Receiver<()>,
}

impl Ong {
    /// Lấy những gì đã đọc được; chờ luồng đọc tới `han` là cùng.
    fn lay(self, han: Instant) -> Vec<u8> {
        let _ = self.xong.recv_timeout(han.saturating_duration_since(Instant::now()));
        std::mem::take(&mut *self.dem.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

fn doc_ong<R: Read + Send + 'static>(mut ong: R) -> Ong {
    let dem = Arc::new(Mutex::new(Vec::new()));
    let (gui, xong) = mpsc::channel();
    let dem2 = Arc::clone(&dem);
    thread::spawn(move || {
        let mut khoi = [0u8; 8192];
        loop {
            match ong.read(&mut khoi) {
                Ok(0) => break,
                Ok(n) => dem2.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&khoi[..n]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let _ = gui.send(());
    });
    Ong { dem, xong }
}

/// Giết tiến trình con. Trên Windows giết cả cây con cháu (vd `python` mở tiến trình khác) bằng `taskkill /T`.
fn giet(con: &mut Child) {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &con.id().to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = con.kill();
    let _ = con.wait();
}

/// `n` ký tự cuối của `s`, cắt đúng ranh ký tự UTF-8.
pub(crate) fn duoi(s: &str, n: usize) -> &str {
    match s.char_indices().rev().nth(n.saturating_sub(1)) {
        Some((i, _)) if n > 0 => &s[i..],
        _ if n == 0 => "",
        _ => s,
    }
}

#[cfg(test)]
mod thu {
    use super::duoi;

    #[test]
    fn duoi_cat_theo_ky_tu() {
        assert_eq!(duoi("xưởng", 2), "ng");
        assert_eq!(duoi("xưởng", 4), "ưởng");
        assert_eq!(duoi("xưởng", 5), "xưởng");
        assert_eq!(duoi("xưởng", 99), "xưởng");
        assert_eq!(duoi("xưởng", 0), "");
        assert_eq!(duoi("", 3), "");
    }
}
