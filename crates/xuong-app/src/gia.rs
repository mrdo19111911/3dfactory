//! Tầng giả cho test đồ thị tầng / thợ / không sập: ngủ `ms` mili-giây, trả lưới ống nhỏ, ĐẾM số lần gọi
//! (đọc từ ngoài qua `Arc<AtomicUsize>`), có công tắc "panic" (cho GD-6.1), công tắc "hỏng" (trả `Err`) và đổi
//! thời gian ngủ lúc đang chạy (cho thợ nền GD-2.2). Bản sao (`clone`) dùng CHUNG các công tắc + bộ đếm.
//! Tầng `Xuong`/`Dong` giả còn trả 20 đoạn xương có tên (`gia_xuong.rs`, GD-7.2).
use crate::kieu::{DuAn, KetQuaTang, LoiApp, LuoiVe, MayTang, TangId};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use xuong_kieu::kieu::Vec3;

#[derive(Clone, Debug)]
pub struct TangGia {
    pub tang: TangId,
    /// Thời gian ngủ mỗi lần tính (ms); đổi được lúc chạy bằng `dat_ms`.
    pub ms: Arc<AtomicU64>,
    /// Số lần `tinh` đã được gọi (kể cả lần panic).
    pub dem: Arc<AtomicUsize>,
    /// Bật → `tinh` panic.
    pub panic: Arc<AtomicBool>,
    /// Bật → `tinh` trả `Err(LoiApp::Tang)` (sau khi ngủ, có đếm lần).
    pub hong: Arc<AtomicBool>,
}

/// Tầng giả `Than` ngủ `ms` mili-giây.
pub fn tang_gia(ms: u64) -> TangGia {
    tang_gia_cho(TangId::Than, ms)
}

/// Tầng giả cho tầng `tang`.
pub fn tang_gia_cho(tang: TangId, ms: u64) -> TangGia {
    TangGia { tang, ms: Arc::new(AtomicU64::new(ms)), dem: Arc::default(), panic: Arc::default(), hong: Arc::default() }
}

/// Một tầng giả cho MỖI `TangId` (thứ tự tính).
pub fn bo_tang_gia(ms: u64) -> Vec<TangGia> {
    TangId::TAT_CA.iter().map(|&t| tang_gia_cho(t, ms)).collect()
}

impl TangGia {
    /// Số lần đã gọi.
    pub fn so_lan(&self) -> usize {
        self.dem.load(Ordering::SeqCst)
    }

    pub fn dat_panic(&self, bat: bool) {
        self.panic.store(bat, Ordering::SeqCst);
    }

    /// Bật/tắt trả lỗi.
    pub fn dat_hong(&self, bat: bool) {
        self.hong.store(bat, Ordering::SeqCst);
    }

    /// Đổi thời gian ngủ (ms) cho các lần tính sau.
    pub fn dat_ms(&self, ms: u64) {
        self.ms.store(ms, Ordering::SeqCst);
    }
}

impl MayTang for TangGia {
    fn tang(&self) -> TangId {
        self.tang
    }

    fn tinh(&mut self, du_an: &DuAn, _vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        self.dem.fetch_add(1, Ordering::SeqCst);
        let ms = self.ms.load(Ordering::SeqCst);
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(ms));
        }
        if self.panic.load(Ordering::SeqCst) {
            panic!("tầng giả {:?} panic (thử GD-6.1)", self.tang);
        }
        if self.hong.load(Ordering::SeqCst) {
            return Err(LoiApp::Tang { tang: self.tang, noi_dung: "tầng giả hỏng (công tắc)".into() });
        }
        let cao = 1.0 + du_an.than.values().sum::<f32>() * 0.1;
        let mut kq = KetQuaTang { tang: Some(self.tang), luoi: vec![luoi_ong(8, cao, 0.1)], ..Default::default() };
        // tầng khung xương / tư thế giả kèm 20 đoạn xương có tên (GD-7.2)
        match self.tang {
            TangId::Xuong => (kq.doan, kq.ten_doan) = (crate::gia_xuong::doan_nghi(), crate::gia_xuong::ten_xuong_gia()),
            TangId::Dong => (kq.doan, kq.ten_doan) = crate::gia_xuong::doan_tu_the(du_an),
            _ => {}
        }
        Ok(kq)
    }
}

/// Ống trụ `n` cạnh, cao `cao`, bán kính `r` (không nắp), trục y, đáy ở y = 0.
pub fn luoi_ong(n: u32, cao: f32, r: f32) -> LuoiVe {
    let n = n.max(3);
    let mut vi_tri = Vec::with_capacity(2 * n as usize);
    let mut phap = Vec::with_capacity(2 * n as usize);
    for k in 0..n {
        let g = k as f32 / n as f32 * std::f32::consts::TAU;
        let p = Vec3::new(g.cos(), 0.0, g.sin());
        for y in [0.0, cao] {
            vi_tri.push(p * r + Vec3::Y * y);
            phap.push(p);
        }
    }
    let mut tam = Vec::with_capacity(2 * n as usize);
    for k in 0..n {
        let (a, b) = (2 * k, 2 * ((k + 1) % n));
        tam.push([a, a + 1, b]);
        tam.push([b, a + 1, b + 1]);
    }
    LuoiVe { vi_tri, phap, uv: None, tam, dong: false }
}
