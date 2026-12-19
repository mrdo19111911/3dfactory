//! Đo trễ từ lúc lệnh vào (thế hệ đồ thị tăng) tới khung đầu tiên mà cảnh hiện trạng thái của thế hệ đó (GD-2.3).
//!
//! Cách đo:
//! - `bat_dau(g, lúc)`: thế hệ `g` vừa có (lệnh vào). Nhiều lệnh cùng thế hệ → giữ mốc SỚM nhất.
//! - `gui_kenh(g, kênh, lúc)`: app vừa gửi thợ thế hệ `g` với các kênh (tầng hiện lên cảnh) bẩn.
//! - `kenh_hien(k, r)`: cảnh vừa dựng kênh `k` bằng kết quả thế hệ `r`.
//! - `chot(lúc)`: thế hệ đã hiện trọn = min(lần gửi đầu chưa hiện của mọi kênh − 1, thế hệ gửi cuối) → mọi lệnh
//!   chờ có thế hệ ≤ mức đó thành một mẫu (ms).
//!   Xấp xỉ đã chốt: khi kênh hiện thế hệ r mà đã có lần gửi mới hơn, lần gửi chờ kế tiếp lấy = lần gửi MỚI NHẤT
//!   (đúng khi mỗi lúc chỉ một thế hệ đang tính — app gửi kiểu "rảnh mới gửi").
//! - Bộ đệm vòng cố định: `SO_MAU` mẫu, `SO_CHO` lệnh chờ (đầy → bỏ cái cũ nhất). `moi()` cấp sẵn → không cấp phát
//!   mỗi khung. Phân vị tính trên bản chép ở ngăn xếp (không cấp phát).
use crate::kieu::LoiApp;
use std::collections::VecDeque;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

/// Số mẫu trễ giữ lại (vòng).
pub const SO_MAU: usize = 1024;
/// Số lệnh chờ hiện tối đa.
pub const SO_CHO: usize = 256;
/// Số kênh (= số `TangId`).
pub const SO_KENH: usize = 9;

#[derive(Clone, Debug, Default)]
pub struct DoTre {
    /// (thế hệ, lúc lệnh vào), thế hệ tăng dần.
    cho: VecDeque<(u64, Instant)>,
    /// Mẫu trễ (ms), vòng: đầy thì ghi đè tại `ke`.
    mau_ms: Vec<f32>,
    ke: usize,
    tong: u64,
    /// Lần gửi đầu tiên chưa hiện của từng kênh.
    doi: [Option<u64>; SO_KENH],
    /// Lần gửi mới nhất của từng kênh.
    moi_nhat: [u64; SO_KENH],
    /// Thế hệ gửi thợ mới nhất.
    gui_cuoi: u64,
}

impl DoTre {
    pub fn moi() -> Self {
        DoTre { cho: VecDeque::with_capacity(SO_CHO), mau_ms: Vec::with_capacity(SO_MAU), ..Default::default() }
    }

    /// Lệnh của thế hệ `the_he` vừa vào lúc `luc` (thế hệ cũ hơn/bằng cái chờ cuối → bỏ qua).
    pub fn bat_dau(&mut self, the_he: u64, luc: Instant) {
        if self.cho.back().is_some_and(|c| c.0 >= the_he) {
            return;
        }
        if self.cho.len() == SO_CHO {
            self.cho.pop_front();
        }
        self.cho.push_back((the_he, luc));
    }

    /// Khung lúc `luc` đã hiện mọi thế hệ ≤ `the_he`: mỗi lệnh chờ như vậy thành một mẫu.
    pub fn hien(&mut self, the_he: u64, luc: Instant) {
        while let Some(&(g, t)) = self.cho.front() {
            if g > the_he {
                break;
            }
            self.cho.pop_front();
            self.them_mau(luc.saturating_duration_since(t).as_secs_f32() * 1e3);
        }
    }

    /// App gửi thợ thế hệ `the_he` với các kênh `kenh` (chỉ số `TangId`) cần hiện lại. Cũng ghi mốc lệnh vào.
    pub fn gui_kenh(&mut self, the_he: u64, kenh: impl IntoIterator<Item = usize>, luc: Instant) {
        self.bat_dau(the_he, luc);
        self.gui_cuoi = self.gui_cuoi.max(the_he);
        for k in kenh.into_iter().filter(|&k| k < SO_KENH) {
            self.doi[k].get_or_insert(the_he);
            self.moi_nhat[k] = self.moi_nhat[k].max(the_he);
        }
    }

    /// Cảnh vừa dựng kênh `k` bằng kết quả thế hệ `the_he`.
    pub fn kenh_hien(&mut self, k: usize, the_he: u64) {
        let Some(f) = self.doi.get(k).copied().flatten() else { return };
        if the_he >= f {
            self.doi[k] = (self.moi_nhat[k] > the_he).then_some(self.moi_nhat[k]);
        }
    }

    /// Chốt khung lúc `luc`: ghi mẫu cho mọi lệnh đã hiện trọn (xem đầu file).
    pub fn chot(&mut self, luc: Instant) {
        let dau = self.doi.iter().flatten().min().map_or(u64::MAX, |f| f.saturating_sub(1));
        self.hien(dau.min(self.gui_cuoi), luc);
    }

    fn them_mau(&mut self, ms: f32) {
        if self.mau_ms.len() < SO_MAU {
            self.mau_ms.push(ms);
        } else {
            self.mau_ms[self.ke] = ms;
            self.ke = (self.ke + 1) % SO_MAU;
        }
        self.tong += 1;
    }

    /// Số mẫu đang giữ (≤ `SO_MAU`).
    pub fn so_mau(&self) -> usize {
        self.mau_ms.len()
    }

    /// Tổng số mẫu đã đo từ đầu.
    pub fn tong_mau(&self) -> u64 {
        self.tong
    }

    /// Số lệnh đang chờ hiện.
    pub fn so_cho(&self) -> usize {
        self.cho.len()
    }

    /// Sức chứa bộ đệm mẫu (để kiểm không cấp phát thêm).
    pub fn suc_chua(&self) -> (usize, usize) {
        (self.mau_ms.capacity(), self.cho.capacity())
    }

    /// Phân vị `q` ∈ [0, 1] (kiểu "nearest-rank") của các mẫu đang giữ (ms); None nếu chưa có mẫu.
    pub fn phan_vi_ms(&self, q: f32) -> Option<f32> {
        let n = self.mau_ms.len();
        if n == 0 {
            return None;
        }
        let mut chep = [0f32; SO_MAU];
        chep[..n].copy_from_slice(&self.mau_ms);
        let k = ((q.clamp(0.0, 1.0) * n as f32).ceil() as usize).clamp(1, n) - 1;
        let (_, v, _) = chep[..n].select_nth_unstable_by(k, f32::total_cmp);
        Some(*v)
    }

    pub fn p50_ms(&self) -> Option<f32> {
        self.phan_vi_ms(0.50)
    }

    /// p95 trễ (ms); None nếu chưa có mẫu.
    pub fn p95_ms(&self) -> Option<f32> {
        self.phan_vi_ms(0.95)
    }

    pub fn p99_ms(&self) -> Option<f32> {
        self.phan_vi_ms(0.99)
    }

    /// Ghi NỐI một dòng tóm tắt (số mẫu, p50/p95/p99 ms) vào tệp log `duong` (tạo thư mục nếu thiếu).
    pub fn ghi_log(&self, duong: &Path) -> Result<(), LoiApp> {
        let loi = |e: std::io::Error| LoiApp::Tep { duong: duong.display().to_string(), noi_dung: e.to_string() };
        if let Some(cha) = duong.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(cha).map_err(loi)?;
        }
        let f = |v: Option<f32>| v.map_or("-".to_string(), |x| format!("{x:.2}"));
        let dong = format!(
            "tre: {} mau (tong {}), p50 {} ms, p95 {} ms, p99 {} ms\n",
            self.so_mau(),
            self.tong,
            f(self.p50_ms()),
            f(self.p95_ms()),
            f(self.p99_ms())
        );
        let mut tep = std::fs::OpenOptions::new().create(true).append(true).open(duong).map_err(loi)?;
        tep.write_all(dong.as_bytes()).map_err(loi)
    }
}
