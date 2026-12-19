//! KIEM-1.9 (phần phụ của `cong.rs`, nạp bằng `#[path]`): chạy một lệnh có hạn giờ bằng std.
//! Hạn giờ: `Child::try_wait` + ngủ ngắn; quá giờ thì giết cả cây tiến trình
//! (Windows: `taskkill /T /F /PID`, rồi `Child::kill` dự phòng). stdout/stderr đọc bằng luồng riêng
//! để ống đầy không làm treo lệnh; tiến trình cháu còn giữ ống thì chỉ chờ thêm tối đa 1 s.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Kết quả chạy lệnh.
pub struct DaChay {
    /// `None` = bị giết / không có mã thoát.
    pub ma: Option<i32>,
    pub het_gio: bool,
    /// stdout rồi stderr.
    pub dau_ra: String,
    /// Riêng stderr (để lưu vết lỗi).
    pub loi_ra: String,
    /// Riêng stdout.
    pub chuan_ra: String,
}

/// Giết cả cây tiến trình (Windows: `taskkill /T /F`), rồi `kill` thường làm dự phòng.
fn giet_cay(con: &mut Child) {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &con.id().to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = con.kill();
    let _ = con.wait();
}

/// Đọc một ống trong luồng riêng, gửi toàn bộ byte về `tx` khi ống đóng.
fn doc_ong(ong: Option<impl Read + Send + 'static>, tx: mpsc::Sender<(usize, Vec<u8>)>, so: usize) {
    if let Some(mut o) = ong {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = o.read_to_end(&mut b);
            let _ = tx.send((so, b));
        });
    }
}

/// Chạy `lenh` (không rỗng) trong `thu_muc` với biến môi trường thêm `env`, chờ tối đa `qua_gio_giay`. Lỗi spawn/chờ → `Err(ghi chú)`.
pub fn chay_lenh(lenh: &[String], thu_muc: &Path, qua_gio_giay: u32, env: &[(String, String)]) -> Result<DaChay, String> {
    let mut con = Command::new(&lenh[0])
        .args(&lenh[1..])
        .envs(env.iter().map(|(k, v)| (k, v)))
        .current_dir(thu_muc)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("không chạy được '{}': {e}", lenh[0]))?;
    let (tx, rx) = mpsc::channel();
    doc_ong(con.stdout.take(), tx.clone(), 0);
    doc_ong(con.stderr.take(), tx, 1);
    let han = Instant::now() + Duration::from_secs(u64::from(qua_gio_giay));
    let (ma, het_gio) = loop {
        match con.try_wait() {
            Ok(Some(st)) => break (st.code(), false),
            Ok(None) if Instant::now() >= han => {
                giet_cay(&mut con);
                break (None, true);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => {
                giet_cay(&mut con);
                return Err(format!("lỗi chờ tiến trình: {e}"));
            }
        }
    };
    let mut ong = [Vec::new(), Vec::new()];
    let cuoi = Instant::now() + Duration::from_secs(1);
    for _ in 0..2 {
        match rx.recv_timeout(cuoi.saturating_duration_since(Instant::now())) {
            Ok((so, b)) => ong[so] = b,
            Err(_) => break,
        }
    }
    let dau_ra = format!("{}\n{}", String::from_utf8_lossy(&ong[0]), String::from_utf8_lossy(&ong[1]));
    let loi_ra = String::from_utf8_lossy(&ong[1]).into_owned();
    let chuan_ra = String::from_utf8_lossy(&ong[0]).into_owned();
    Ok(DaChay { ma, het_gio, dau_ra, loi_ra, chuan_ra })
}
