//! Ghi PNG của dãy quay (XEM-7.2): mã hoá + ghi trên các luồng phụ, hàng đợi có giới hạn (không ngốn RAM khi
//! GPU vẽ nhanh hơn CPU nén). Mỗi file mở bằng `create_new` → không bao giờ ghi đè file đã có.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crate::kieu::AnhRgba8;

type Viec = (AnhRgba8, PathBuf);

/// Số luồng ghi mặc định: số nhân − 1, trong khoảng 1..=4.
pub fn so_luong_ghi_mac_dinh() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(1)).clamp(1, 4)
}

/// Mã hoá PNG rồi ghi vào file MỚI (đã có file → lỗi, không ghi đè).
pub fn ghi_png_moi(a: &AnhRgba8, duong: &Path) -> Result<(), String> {
    let tep = xuong_anh::png::ghi_png(a).map_err(|e| format!("quay: không mã hoá được PNG: {e:?}"))?;
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(duong).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            format!("quay: {} đã có — không ghi đè", duong.display())
        } else {
            format!("quay: không tạo được {}: {e}", duong.display())
        }
    })?;
    f.write_all(&tep).map_err(|e| format!("quay: không ghi được {}: {e}", duong.display()))
}

/// Bộ ghi: 0 luồng = ghi ngay trên luồng gọi.
pub struct BoGhi {
    gui: Option<SyncSender<Viec>>,
    luong: Vec<JoinHandle<Result<(), String>>>,
}

fn chay_luong(nhan: Arc<Mutex<Receiver<Viec>>>) -> Result<(), String> {
    let mut loi = None;
    loop {
        // khoá chỉ giữ trong lúc nhận; nhiễm độc (luồng khác panic) vẫn nhận tiếp được
        let viec = nhan.lock().unwrap_or_else(|e| e.into_inner()).recv();
        let Ok((a, duong)) = viec else { break };
        // lỗi: nhớ lỗi đầu, vẫn rút tiếp hàng đợi để bên gửi không bị kẹt
        if let Err(e) = ghi_png_moi(&a, &duong) {
            loi.get_or_insert(e);
        }
    }
    loi.map_or(Ok(()), Err)
}

impl BoGhi {
    pub fn moi(so_luong: usize) -> Self {
        if so_luong == 0 {
            return BoGhi { gui: None, luong: Vec::new() };
        }
        let (gui, nhan) = sync_channel::<Viec>(so_luong * 2);
        let nhan = Arc::new(Mutex::new(nhan));
        let luong = (0..so_luong)
            .map(|i| {
                let nhan = Arc::clone(&nhan);
                std::thread::Builder::new().name(format!("quay_ghi_{i}")).spawn(move || chay_luong(nhan)).expect("tạo luồng ghi PNG")
            })
            .collect();
        BoGhi { gui: Some(gui), luong }
    }

    /// Đưa một ảnh vào hàng ghi (hàng đầy thì chờ).
    pub fn ghi(&mut self, a: AnhRgba8, duong: PathBuf) -> Result<(), String> {
        match &self.gui {
            None => ghi_png_moi(&a, &duong),
            Some(g) => g.send((a, duong)).map_err(|_| "quay: các luồng ghi PNG đã dừng".to_string()),
        }
    }

    /// Chờ ghi xong mọi ảnh; trả lỗi đầu tiên nếu có.
    pub fn xong(mut self) -> Result<(), String> {
        self.dung()
    }

    fn dung(&mut self) -> Result<(), String> {
        self.gui.take();
        let mut kq = Ok(());
        for l in self.luong.drain(..) {
            let r = l.join().unwrap_or_else(|_| Err("quay: luồng ghi PNG bị panic".into()));
            if kq.is_ok() {
                kq = r;
            }
        }
        kq
    }
}

impl Drop for BoGhi {
    fn drop(&mut self) {
        // bỏ giữa chừng (lỗi vẽ): vẫn chờ ghi nốt các ảnh đã nhận, không bỏ luồng mồ côi
        let _ = self.dung();
    }
}
