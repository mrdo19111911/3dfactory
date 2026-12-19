//! Nhịp lấy mẫu đều của hoạt ảnh và các trần chống file hỏng (kiểm TRƯỚC khi cấp phát); kẹp mốc khi lấy mẫu.
use super::hoat::{GiaTri, Kenh};

/// Trần số khung một hoạt ảnh (≈ 55 phút ở 30 fps): vượt nghĩa là file hỏng (mốc lạc, bước cực nhỏ).
pub(crate) const TRAN_KHUNG: usize = 100_000;
/// Trần khung/giây suy từ bước mốc đều.
pub(crate) const TRAN_FPS: f64 = 1000.0;
/// Bước mốc trung bình (giây) phải LỚN HƠN số này, dù một hay nhiều kênh.
pub(crate) const BUOC_NHO_NHAT: f64 = 1e-6;
/// Trần tổng (số khung × số kênh) của CẢ FILE: bộ nhớ lấy mẫu tỉ lệ với số này (~12–16 byte mỗi ô).
pub(crate) const TRAN_KHUNG_KENH: usize = 20_000_000;
/// fps khi mốc không đều (hoặc bước đều cho fps không dùng được).
const FPS_MAC_DINH: f64 = 30.0;

/// Lưới thời gian đều: khung k ở thời điểm `dau + k / fps`.
pub(crate) struct Nhip {
    pub dau: f32,
    pub fps: f64,
    pub so_khung: usize,
}

impl Nhip {
    /// Thời điểm của từng khung, tính bằng f64 để khung rơi đúng vào mốc gốc khi mốc cách đều.
    pub fn thoi_diem(&self) -> Vec<f32> {
        (0..self.so_khung).map(|k| (self.dau as f64 + k as f64 / self.fps) as f32).collect()
    }
}

/// Mốc đã đều → fps = 1 / bước (làm tròn về số nguyên chỉ khi ≥ 1 khung/giây); không đều → 30 fps.
/// fps luôn hữu hạn và > 0 (mốc thưa, ví dụ cách 60 s, cho fps = 1/60 chứ không tròn về 0).
pub(crate) fn nhip(kenh: &[Kenh]) -> Result<Nhip, String> {
    let dau = kenh.iter().map(|k| k.moc[0]).fold(f32::INFINITY, f32::min);
    let cuoi = kenh.iter().map(|k| *k.moc.last().unwrap_or(&0.0)).fold(f32::NEG_INFINITY, f32::max);
    let buoc: Vec<f64> = kenh.iter().flat_map(|k| k.moc.windows(2).map(|c| c[1] as f64 - c[0] as f64)).collect();
    let mut fps = FPS_MAC_DINH;
    if !buoc.is_empty() {
        let tb = buoc.iter().sum::<f64>() / buoc.len() as f64;
        if !(tb > BUOC_NHO_NHAT) {
            return Err(format!("bước giữa các mốc quá nhỏ (trung bình {tb:.3e} s, phải > {BUOC_NHO_NHAT:e} s)"));
        }
        if buoc.iter().all(|d| (d - tb).abs() <= 1e-3 * tb + 1e-5) {
            fps = 1.0 / tb;
            if fps >= 1.0 && (fps - fps.round()).abs() < 0.02 {
                fps = fps.round();
            }
        }
    }
    if !(fps.is_finite() && fps > 0.0) {
        fps = FPS_MAC_DINH;
    }
    if fps > TRAN_FPS {
        return Err(format!("bước giữa các mốc quá nhỏ ({fps:.0} khung/giây, trần {TRAN_FPS})"));
    }
    let so = ((cuoi as f64 - dau as f64).max(0.0) * fps).round() + 1.0;
    if !(so <= TRAN_KHUNG as f64) {
        return Err(format!("cần {so:.0} khung (mốc từ {dau} s tới {cuoi} s, {fps:.2} khung/giây), vượt trần {TRAN_KHUNG} khung"));
    }
    Ok(Nhip { dau, fps, so_khung: so as usize })
}

/// Số "kênh" sẽ được lấy mẫu: kênh weights tính mỗi nút gạt một kênh.
pub(crate) fn so_kenh(kenh: &[Kenh]) -> usize {
    kenh.iter().map(|k| if let GiaTri::NutGat { so, .. } = &k.gt { *so } else { 1 }).fold(0usize, usize::saturating_add)
}

/// Hai mốc kẹp thời điểm `tg` và tỉ lệ nội suy giữa chúng. `tg` NaN hoặc trước mốc đầu → mốc đầu.
pub(crate) fn kep(moc: &[f32], buoc: bool, tg: f32) -> (usize, usize, f32) {
    let cuoi = moc.len().saturating_sub(1);
    if moc.is_empty() || !(tg > moc[0]) {
        return (0, 0, 0.0);
    }
    if tg >= moc[cuoi] {
        return (cuoi, cuoi, 0.0);
    }
    let b = moc.partition_point(|&x| x <= tg).min(cuoi);
    if b == 0 {
        return (0, 0, 0.0);
    }
    let a = b - 1;
    let rong = moc[b] - moc[a];
    if buoc || !(rong > 0.0) {
        return (a, a, 0.0);
    }
    (a, b, (tg - moc[a]) / rong)
}

pub(crate) fn lay_mau<T: Copy>(k: &Kenh, v: &[T], luoi_tg: &[f32], tron: impl Fn(T, T, f32) -> T) -> Vec<T> {
    luoi_tg
        .iter()
        .map(|&tg| {
            let (a, b, u) = kep(&k.moc, k.buoc, tg);
            if a == b { v[a] } else { tron(v[a], v[b], u) }
        })
        .collect()
}
