//! Hộp chọn tệp của hệ điều hành (G1): luồng riêng chạy `powershell -NoProfile -STA -Command -` (OpenFileDialog /
//! SaveFileDialog của System.Windows.Forms), không thêm crate, không `unsafe`. Không bao giờ chặn luồng giao diện:
//! kết quả về qua kênh. Cửa sổ thử ẩn (`XUONG_XEM_AN_CUA_SO`) hay ngoài màn hình (`XUONG_XEM_NGOAI_MAN_HINH`) không bật hộp: trả đường dẫn của biến `XUONG_HOP_TEP`
//! nếu đặt, không thì `Ok(None)`.
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};

/// Loại hộp thoại.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HopTep {
    /// Mở tệp (.xuong.json / .npz / .glb / .vrm).
    Mo,
    /// Lưu tệp: tên gợi ý + đuôi (không dấu chấm).
    Luu { ten_goi_y: String, duoi: &'static str },
}

/// Mở hộp thoại ở luồng riêng. Kênh nhận MỘT kết quả: `Ok(Some(đường))`, `Ok(None)` = huỷ, `Err` = không mở được hộp.
pub fn hoi(h: HopTep) -> Receiver<Result<Option<PathBuf>, String>> {
    let (tx, rx) = channel();
    if std::env::var_os("XUONG_XEM_AN_CUA_SO").is_some() || xuong_ve::cua_so::ngoai_man_hinh() {
        let _ = tx.send(Ok(std::env::var_os("XUONG_HOP_TEP").map(PathBuf::from)));
        return rx;
    }
    let tx2 = tx.clone();
    let mo = std::thread::Builder::new().name("xuong-hop-tep".into()).spawn(move || {
        let _ = tx.send(chay_hop(&h));
    });
    if mo.is_err() {
        let _ = tx2.send(Err("không mở được luồng cho hộp chọn tệp".into()));
    }
    rx
}

/// Kịch bản PowerShell (một lệnh một dòng, vì đọc từ stdin). Tên gợi ý đi qua biến môi trường để khỏi lo ký tự lạ.
fn kich_ban(h: &HopTep) -> String {
    let (hop, loc) = match h {
        HopTep::Mo => ("OpenFileDialog", "Tep ho tro (*.npz;*.xuong.json;*.glb;*.vrm)|*.npz;*.xuong.json;*.glb;*.vrm|Tat ca|*.*".to_string()),
        HopTep::Luu { duoi, .. } => ("SaveFileDialog", format!("Tep .{duoi}|*.{duoi}")),
    };
    let ten = if matches!(h, HopTep::Luu { .. }) { "$d.FileName=$env:XUONG_TEN;$d.OverwritePrompt=$true;$d.AddExtension=$true;$d.DefaultExt=$env:XUONG_DUOI" } else { "" };
    [
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8".to_string(),
        "Add-Type -AssemblyName System.Windows.Forms".to_string(),
        "$f=New-Object Windows.Forms.Form;$f.TopMost=$true;$f.ShowInTaskbar=$false;$f.StartPosition='CenterScreen';$f.Size=New-Object Drawing.Size(1,1);$f.Show()".to_string(),
        format!("$d=New-Object Windows.Forms.{hop};$d.Filter='{loc}'"),
        ten.to_string(),
        "if($d.ShowDialog($f) -eq 'OK'){[Console]::Out.Write($d.FileName)}".to_string(),
        "$f.Close()".to_string(),
        "exit".to_string(),
    ]
    .join("\n")
}

#[cfg(windows)]
fn chay_hop(h: &HopTep) -> Result<Option<PathBuf>, String> {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let (ten, duoi) = match h {
        HopTep::Luu { ten_goi_y, duoi } => (ten_goi_y.as_str(), *duoi),
        HopTep::Mo => ("", ""),
    };
    let mut con = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", "-"])
        .env("XUONG_TEN", ten)
        .env("XUONG_DUOI", duoi)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("không mở được hộp chọn tệp (PowerShell): {e}"))?;
    if let Some(mut vao) = con.stdin.take() {
        vao.write_all(kich_ban(h).as_bytes()).map_err(|e| format!("không gửi được lệnh cho hộp chọn tệp: {e}"))?;
    }
    let ra = con.wait_with_output().map_err(|e| format!("hộp chọn tệp lỗi: {e}"))?;
    let s = String::from_utf8_lossy(&ra.stdout);
    let s = s.trim_matches(|c: char| c == '\u{feff}' || c.is_whitespace());
    Ok((!s.is_empty()).then(|| PathBuf::from(s)))
}

#[cfg(not(windows))]
fn chay_hop(_h: &HopTep) -> Result<Option<PathBuf>, String> {
    Err("hộp chọn tệp chỉ có trên Windows; hãy kéo thả tệp vào cửa sổ".into())
}
