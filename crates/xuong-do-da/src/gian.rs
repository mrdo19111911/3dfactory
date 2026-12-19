//! Giãn/co: tỉ lệ diện tích tam giác mới/nghỉ (giãn > 2, bẹp < 0,5) và tỉ lệ độ dài cạnh.
//! Chuyển từ Python: phần diện tích + cạnh của `soi_do.lat_va_gian` (bản đáp án `_sinh_da_do_chi_so.py`).
//! Mọi phép tính bên trong ở f64; so ngặt `> 2` và `< 0,5` trên tỉ lệ DIỆN TÍCH (không theo cạnh).

use xuong_kieu::kieu::*;

use crate::lat::{phap_mat_f64, sang_f64};

/// Mẫu diện tích nhỏ nhất (trên |n0| = 2 × diện tích, như Python `np.maximum(a0, 1e-18)`).
pub const MAU_DT_MIN: f64 = 1e-18;
/// Mẫu độ dài cạnh nhỏ nhất (như Python `np.maximum(e(nghi), 1e-12)`).
pub const MAU_CANH_MIN: f64 = 1e-12;
/// Ngưỡng giãn (tỉ lệ diện tích > 2).
pub const GIAN_NGUONG: f64 = 2.0;
/// Ngưỡng bẹp (tỉ lệ diện tích < 0,5).
pub const BEP_NGUONG: f64 = 0.5;

/// Kết quả đo giãn (tên như khoá dict Python).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaGian {
    pub gian_tren_2: u32,
    pub bep_duoi_05: u32,
    pub dt_min: f32,
    pub dt_max: f32,
    pub canh_min: f32,
    pub canh_max: f32,
}

/// Kết quả đủ theo tam giác (cho test đáp án và trình xem tô màu), f64.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChiTietGian {
    /// Tỉ lệ diện tích mới/nghỉ mỗi tam giác (`ti_le_dien_tich`).
    pub ti_le_dt: Vec<f64>,
    /// Tỉ lệ độ dài 3 cạnh (p0p1, p1p2, p2p0) mới/nghỉ mỗi tam giác (`ti_le_canh`).
    pub ti_le_canh: Vec<[f64; 3]>,
    /// Tỉ lệ diện tích > 2.
    pub mat_na_gian: Vec<bool>,
    /// Tỉ lệ diện tích < 0,5.
    pub mat_na_bep: Vec<bool>,
}

impl ChiTietGian {
    /// Gộp thành số đếm + min/max (tập rỗng: min = +∞, max = −∞ → ép f32).
    pub fn tong_ket(&self) -> KetQuaGian {
        let dem = |m: &[bool]| m.iter().filter(|&&b| b).count() as u32;
        let canh = self.ti_le_canh.iter().flatten();
        KetQuaGian {
            gian_tren_2: dem(&self.mat_na_gian),
            bep_duoi_05: dem(&self.mat_na_bep),
            dt_min: self.ti_le_dt.iter().copied().fold(f64::INFINITY, f64::min) as f32,
            dt_max: self.ti_le_dt.iter().copied().fold(f64::NEG_INFINITY, f64::max) as f32,
            canh_min: canh.clone().copied().fold(f64::INFINITY, f64::min) as f32,
            canh_max: canh.copied().fold(f64::NEG_INFINITY, f64::max) as f32,
        }
    }

    /// Tỉ lệ cạnh nhỏ nhất (f64; rỗng → +∞).
    pub fn canh_min(&self) -> f64 {
        self.ti_le_canh.iter().flatten().copied().fold(f64::INFINITY, f64::min)
    }

    /// Tỉ lệ cạnh lớn nhất (f64; rỗng → −∞).
    pub fn canh_max(&self) -> f64 {
        self.ti_le_canh.iter().flatten().copied().fold(f64::NEG_INFINITY, f64::max)
    }
}

/// Độ dài 3 cạnh (p0p1, p1p2, p2p0) của mỗi tam giác.
fn do_dai_canh(dinh: &[DVec3], tam: &[[u32; 3]]) -> Vec<[f64; 3]> {
    tam.iter()
        .map(|t| {
            let p = t.map(|i| dinh[i as usize]);
            [(p[0] - p[1]).length(), (p[1] - p[2]).length(), (p[2] - p[0]).length()]
        })
        .collect()
}

/// Đo giãn chi tiết theo tam giác, f64.
pub fn chi_tiet_gian_f64(dinh_nghi: &[DVec3], dinh_moi: &[DVec3], tam: &[[u32; 3]]) -> ChiTietGian {
    let (n0, n1) = (phap_mat_f64(dinh_nghi, tam), phap_mat_f64(dinh_moi, tam));
    let ti_le_dt: Vec<f64> = n0.iter().zip(&n1).map(|(a, b)| b.length() / a.length().max(MAU_DT_MIN)).collect();
    let (e0, e1) = (do_dai_canh(dinh_nghi, tam), do_dai_canh(dinh_moi, tam));
    let ti_le_canh = e0.iter().zip(&e1).map(|(a, b)| [0, 1, 2].map(|k| b[k] / a[k].max(MAU_CANH_MIN))).collect();
    ChiTietGian {
        mat_na_gian: ti_le_dt.iter().map(|&x| x > GIAN_NGUONG).collect(),
        mat_na_bep: ti_le_dt.iter().map(|&x| x < BEP_NGUONG).collect(),
        ti_le_dt,
        ti_le_canh,
    }
}

/// Đo giãn chi tiết theo tam giác (đầu vào f32, tính f64).
pub fn chi_tiet_gian(dinh_nghi: &[Vec3], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> ChiTietGian {
    chi_tiet_gian_f64(&sang_f64(dinh_nghi), &sang_f64(dinh_moi), tam)
}

/// Đo giãn trên tập tam giác `tam` (mẫu diện tích ≥ 1e-18, mẫu cạnh ≥ 1e-12 như Python).
pub fn do_gian(dinh_nghi: &[Vec3], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> KetQuaGian {
    chi_tiet_gian(dinh_nghi, dinh_moi, tam).tong_ket()
}
