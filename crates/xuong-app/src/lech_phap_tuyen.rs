//! Chế độ xem "Lệch pháp tuyến": mỗi tam giác t có e_t = trung bình |v_t − v_i|² trên các tam giác i chung cạnh với t
//! (v = pháp tuyến đơn vị của mặt, theo chiều quấn). e = 2 − 2cos θ, trong 0…4; mặt lật chiều cho e ≈ 4.
//! Hàn các đỉnh trùng vị trí trước khi tìm cạnh chung (lưới GLB tách đỉnh ở đường may UV). Bảng kề chỉ dựng khi
//! topology đổi (`BangKe`), phần tính mỗi khung (`Tinh::chay`) chỉ là một lượt qua mặt.
use std::sync::LazyLock;
/// Bảng kề và phép tính e dùng chung với bước Chia nhỏ (`xuong_chia::lech`, cùng phép tính từng bit).
pub use xuong_chia::lech::{BangKe, Tinh};

/// Số bậc màu của thang log (e từ `E_NHO` đến `E_LON`); bậc `SO_BAC` = xám "không xác định".
pub const SO_BAC: usize = 20;
pub const E_NHO: f32 = 1e-3;
pub const E_LON: f32 = 1.0;

/// Bậc màu của e (log, `E_NHO`…`E_LON`; dưới → bậc đầu, trên → bậc cuối); NaN → `SO_BAC` (xám).
pub fn bac(e: f32) -> usize {
    if !e.is_finite() {
        return SO_BAC;
    }
    let x = ((e.max(1e-30).log10() + 3.0) / 3.0 * SO_BAC as f32).floor();
    (x.max(0.0) as usize).min(SO_BAC - 1)
}

/// e ở giữa bậc `b` (dùng để chú giải).
pub fn e_giua(b: usize) -> f32 {
    10f32.powf(-3.0 + 3.0 * (b as f32 + 0.5) / SO_BAC as f32)
}

/// Góc lệch (độ) ứng với e: θ = acos(1 − e/2).
pub fn goc_do(e: f32) -> f32 {
    (1.0 - e / 2.0).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Màu (RGB 0..1) của bậc: xanh dương → xanh lá → vàng → đỏ; bậc `SO_BAC` = xám.
pub fn mau(b: usize) -> [f32; 3] {
    const MOC: [[f32; 3]; 4] = [[0.10, 0.25, 0.95], [0.10, 0.80, 0.25], [1.0, 0.90, 0.10], [0.90, 0.08, 0.05]];
    if b >= SO_BAC {
        return [0.5; 3];
    }
    let x = b as f32 / (SO_BAC - 1) as f32 * 3.0;
    let (i, f) = ((x as usize).min(2), x - (x as usize).min(2) as f32);
    std::array::from_fn(|k| MOC[i][k] + (MOC[i + 1][k] - MOC[i][k]) * f)
}

/// Màu các bậc 0..SO_BAC dạng u8 cho chú giải trên dải góc nhìn.
pub fn chu_giai() -> &'static [[u8; 3]] {
    static T: LazyLock<Vec<[u8; 3]>> = LazyLock::new(|| (0..SO_BAC).map(|b| mau(b).map(|c| (c * 255.0).round() as u8)).collect());
    &T
}
