//! Bộ đo (XEM-8.1): khung/giây, ms gắn da (ứng dụng tự báo), ms ghi GPU, ms vẽ; MỘT dòng tóm tắt lúc thoát.
//! Phần thống kê thuần (không GPU, không cấp phát mỗi khung): `ThongKe`, `BoDo`, `doc_dong`.
//!
//! Nghĩa từng số (đều là thời gian CPU đo bằng `Instant` — trên Windows là QueryPerformanceCounter, độ phân giải
//! ~0,1 µs):
//! - gắn da: ms mỗi lần ứng dụng báo qua `bao_gan_da` (gọi được từ mọi luồng); không báo → 0 (0 lần).
//! - ghi GPU: ms mỗi khung cho mọi lời ghi bộ đệm lưới (`KhoLuoi`) + đưa cảnh lên GPU (`BoVeGpu::cap_nhat`).
//! - vẽ: ms mỗi khung từ lúc ghi lệnh vẽ cảnh + egui tới khi nộp lệnh xong (không gồm chờ mặt vẽ/vsync).
//!
//! Số ms trong dòng tóm tắt là số ỔN ĐỊNH (`DoOnDinh`), không phải trung bình thô: các số này chỉ cỡ 0,02–0,7 ms
//! nên vài khung giật (hệ điều hành, biên dịch ống dẫn lúc đầu) kéo trung bình lệch hàng chục %. Cách tính:
//! bỏ `GIAY_KHOI_DONG` giây đầu (chỉ khi đo thật qua `het_khung`), gom `KHUNG_MOI_CUA_SO` khung thành một cửa sổ
//! (trung bình trong cửa sổ — gom nhiều khung cho bớt hạt đồng hồ), rồi lấy TRUNG VỊ các cửa sổ (cửa sổ dính khung
//! giật bị loại). Trung bình thô vẫn giữ trong `ThongKe` (`gan_da`, `ghi_gpu`, `ve`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

pub use crate::do_on_dinh::DoOnDinh;

/// Số khung mỗi cửa sổ đo ổn định.
pub const KHUNG_MOI_CUA_SO: u32 = 20;
/// Giây đầu bỏ qua khi đo thật (khởi động: dịch ống dẫn, tải lưới, nạp bộ đệm hệ điều hành).
pub const GIAY_KHOI_DONG: f64 = 1.0;

/// Tổng ns và số lần gắn da ứng dụng đã báo, chưa được bộ đo nhận.
static GAN_DA_NS: AtomicU64 = AtomicU64::new(0);
static GAN_DA_LAN: AtomicU64 = AtomicU64::new(0);

/// Ứng dụng báo một lần gắn da mất `ms` mili giây (luồng nào cũng được, không khoá).
pub fn bao_gan_da(ms: f64) {
    GAN_DA_NS.fetch_add((ms.max(0.0) * 1e6) as u64, Ordering::Relaxed);
    GAN_DA_LAN.fetch_add(1, Ordering::Relaxed);
}

/// Lấy (và đặt lại) phần gắn da đã báo từ lần lấy trước: (ms tổng, số lần).
fn lay_gan_da() -> (f64, u64) {
    let lan = GAN_DA_LAN.swap(0, Ordering::Relaxed);
    let ns = GAN_DA_NS.swap(0, Ordering::Relaxed);
    (ns as f64 / 1e6, lan)
}

/// Thống kê một đại lượng: tổng, số mẫu, lớn nhất.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThongKe {
    pub tong: f64,
    pub so: u64,
    pub lon_nhat: f64,
}

impl ThongKe {
    /// Thêm `n` mẫu có tổng `tong` (n = 1: một mẫu).
    pub fn them_n(&mut self, tong: f64, n: u64) {
        if n == 0 {
            return;
        }
        self.tong += tong;
        self.so += n;
        self.lon_nhat = self.lon_nhat.max(tong / n as f64);
    }

    pub fn them(&mut self, x: f64) {
        self.them_n(x, 1);
    }

    pub fn trung_binh(&self) -> f64 {
        if self.so == 0 { 0.0 } else { self.tong / self.so as f64 }
    }
}

/// Bộ đo cả phiên chạy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoDo {
    pub so_khung: u64,
    /// Giây thật từ khung đầu tới khung cuối.
    pub giay: f64,
    pub gan_da: ThongKe,
    pub ghi_gpu: ThongKe,
    pub ve: ThongKe,
    /// Tổng byte lưới đã ghi lên GPU.
    pub byte: u64,
    /// Số đo ổn định (sau khởi động, trung vị theo cửa sổ) — dùng cho dòng tóm tắt.
    pub on_dinh: DoOnDinh,
    /// Lúc gọi `het_khung` lần đầu (mốc tính khởi động).
    pub luc_dau: Option<Instant>,
}

impl BoDo {
    /// Ghi nhận một khung đã xong: ms ghi GPU, ms vẽ, byte lưới; tự lấy phần gắn da ứng dụng đã báo.
    /// Khung trong `GIAY_KHOI_DONG` giây đầu vẫn vào trung bình thô nhưng không vào số đo ổn định.
    pub fn het_khung(&mut self, ms_ghi_gpu: f64, ms_ve: f64, byte: u64) {
        let (ms, lan) = lay_gan_da();
        let bay_gio = Instant::now();
        let khoi_dong = bay_gio.duration_since(*self.luc_dau.get_or_insert(bay_gio)).as_secs_f64() < GIAY_KHOI_DONG;
        self.ghi_tho(ms_ghi_gpu, ms_ve, byte, ms, lan);
        if !khoi_dong {
            self.on_dinh.them(ms_ghi_gpu, ms_ve, ms, lan);
        }
    }

    /// Như `het_khung` nhưng gắn da truyền thẳng (thuần, cho test; không có giai đoạn khởi động).
    pub fn ghi_khung(&mut self, ms_ghi_gpu: f64, ms_ve: f64, byte: u64, ms_gan_da: f64, lan_gan_da: u64) {
        self.ghi_tho(ms_ghi_gpu, ms_ve, byte, ms_gan_da, lan_gan_da);
        self.on_dinh.them(ms_ghi_gpu, ms_ve, ms_gan_da, lan_gan_da);
    }

    fn ghi_tho(&mut self, ms_ghi_gpu: f64, ms_ve: f64, byte: u64, ms_gan_da: f64, lan_gan_da: u64) {
        self.so_khung += 1;
        self.ghi_gpu.them(ms_ghi_gpu);
        self.ve.them(ms_ve);
        self.gan_da.them_n(ms_gan_da, lan_gan_da);
        self.byte += byte;
    }

    pub fn khung_giay(&self) -> f64 {
        self.so_khung as f64 / self.giay.max(1e-6)
    }

    /// [ms gắn da, ms ghi GPU, ms vẽ] cho dòng tóm tắt: số ổn định; chưa có (chạy chưa hết khởi động) → trung bình thô.
    pub fn so_ms(&self) -> [f64; 3] {
        self.on_dinh.trung_vi().unwrap_or([self.gan_da.trung_binh(), self.ghi_gpu.trung_binh(), self.ve.trung_binh()])
    }

    /// Dòng tóm tắt RIÊNG cho lần chạy tắt vsync (đọc bằng `doc_dong_khong_vsync`): cùng 4 số (trung vị) + số NHỎ
    /// NHẤT các cửa sổ và số cửa sổ — chuẩn bị đo ít nhiễu hơn (XEM-8.1 còn "trượt"; chưa đổi tiêu chí).
    pub fn dong_khong_vsync(&self, ten_card: &str) -> String {
        let [gan_da, ghi_gpu, ve] = self.so_ms();
        let [_, ghi_min, ve_min] = self.on_dinh.nho_nhat().unwrap_or([gan_da, ghi_gpu, ve]);
        format!(
            "{DAU_KHONG_VSYNC} {} khung / {:.2} s = {:.1} khung/giây · gắn da {:.3} ms ({} lần) · ghi GPU {:.3} ms (nhỏ nhất {:.3}) · vẽ {:.3} ms (nhỏ nhất {:.3}) · {} cửa sổ {} khung · {}",
            self.so_khung,
            self.giay,
            self.khung_giay(),
            gan_da,
            self.gan_da.so,
            ghi_gpu,
            ghi_min,
            ve,
            ve_min,
            self.on_dinh.so_cua_so(),
            KHUNG_MOI_CUA_SO,
            ten_card
        )
    }

    /// Dòng tóm tắt (đọc lại được bằng `doc_dong`).
    pub fn dong_tom_tat(&self, ten_card: &str) -> String {
        let [gan_da, ghi_gpu, ve] = self.so_ms();
        format!(
            "xuong-ve: đo — {} khung / {:.2} s = {:.1} khung/giây · gắn da {:.3} ms ({} lần) · ghi GPU {:.3} ms · vẽ {:.3} ms · ghi lưới {} byte · {}",
            self.so_khung,
            self.giay,
            self.khung_giay(),
            gan_da,
            self.gan_da.so,
            ghi_gpu,
            ve,
            self.byte,
            ten_card
        )
    }
}

/// Đầu dòng tóm tắt RIÊNG của lần chạy tắt vsync (`dong_khong_vsync`) — khác đầu `xuong-ve: đo —` nên bộ đọc log
/// cũ (kiem_xem_8_1) không lẫn hai loại.
pub const DAU_KHONG_VSYNC: &str = "xuong-ve: đo không-vsync —";

/// Đọc 4 số chính từ dòng `dong_tom_tat`: [khung/giây, ms gắn da, ms ghi GPU, ms vẽ].
pub fn doc_dong(dong: &str) -> Option<[f64; 4]> {
    let so_truoc = |moc: &str| -> Option<f64> {
        let dau = dong.find(moc)?;
        dong[..dau].trim_end().rsplit(' ').next()?.parse().ok()
    };
    let so_sau = |moc: &str| -> Option<f64> {
        let sau = &dong[dong.find(moc)? + moc.len()..];
        sau.trim_start().split(' ').next()?.parse().ok()
    };
    Some([so_truoc(" khung/giây")?, so_sau("gắn da")?, so_sau("ghi GPU")?, so_sau("vẽ")?])
}

/// Đọc dòng `dong_khong_vsync`: [khung/giây, ms gắn da, ms ghi GPU, ms vẽ] (trung vị); dòng khác loại → None.
pub fn doc_dong_khong_vsync(dong: &str) -> Option<[f64; 4]> {
    dong.trim_start().starts_with(DAU_KHONG_VSYNC).then(|| doc_dong(dong)).flatten()
}

/// Sai lệch tương đối |a − b| / max(|a|, |b|) (0 nếu cả hai bằng 0).
pub fn sai_lech(a: f64, b: f64) -> f64 {
    let m = a.abs().max(b.abs());
    if m == 0.0 { 0.0 } else { (a - b).abs() / m }
}

#[cfg(test)]
#[path = "bo_do_thu.rs"]
mod thu;
