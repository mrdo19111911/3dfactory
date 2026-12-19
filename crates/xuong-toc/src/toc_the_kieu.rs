//! Tóc THẺ có ảnh: kiểu dùng chung cho tóc đọc từ tệp (`nguon_toc::the_tu_nhom`) và tóc sinh bằng code (`sinh`).
//! Đỉnh/tam giác là `LuoiToc` như cũ (căn, da, mô phỏng không đổi); uv và pháp tuyến đi kèm theo ĐÚNG thứ tự đỉnh đó.

use crate::kieu::{LuoiToc, Mat4, Vec3};
use std::collections::HashMap;
use std::sync::Arc;
use xuong_kieu::kieu::{AnhRgba8, Vec2};

/// Lưới thẻ + uv + pháp tuyến mỗi đỉnh. `uv`/`phap` rỗng = không có; có thì cùng độ dài `luoi.dinh`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TocThe {
    pub luoi: Arc<LuoiToc>,
    /// Thẻ chạy DỌC theo v (hướng sợi = ∂p/∂v).
    pub uv: Vec<Vec2>,
    pub phap: Vec<Vec3>,
}

impl TocThe {
    /// Pháp tuyến sau phép căn đồng dạng `m` (xoay, chuẩn hoá). Không có → rỗng.
    pub fn phap_sau(&self, m: &Mat4) -> Vec<Vec3> {
        self.phap.iter().map(|&n| m.transform_vector3(n).normalize_or(Vec3::Y)).collect()
    }
}

/// Ảnh sợi của một kiểu tóc: RGB = sắc độ sợi (sRGB), A = độ trong.
#[derive(Clone, Debug, PartialEq)]
pub struct AnhToc {
    pub anh: AnhRgba8,
    /// Màu tuyến tính trung bình của phần thấy được (trọng số alpha).
    pub trung_binh: [f32; 3],
    /// Màu gốc của kiểu (tuyến tính): tệp → `trung_binh` (sáng nhất `SANG_TOI_DA`), kiểu sinh → màu của bảng kiểu.
    pub mau_goc: [f32; 3],
    /// true = lúc vẽ, làm sắc mép alpha của ảnh (bản tạm trước khi lên GPU; `anh` và tệp xuất không đổi). Mặc định false.
    pub lam_sac: bool,
}

impl AnhToc {
    /// Ảnh đã nhuộm `mau` để xuất, cùng công thức với `toc.wgsl` (`soi` = độ đậm ảnh sợi 0..1). Bảng tra 256 mục mỗi kênh.
    pub fn nhuom(&self, mau: [f32; 3], soi: f32) -> AnhRgba8 {
        let sac = |i: usize, c: usize| 1.0 + soi * (tu_srgb(i as u8) / self.trung_binh[c].max(1e-3) - 1.0);
        let bang: [[u8; 256]; 3] = std::array::from_fn(|c| std::array::from_fn(|i| ra_srgb(mau[c] * sac(i, c))));
        let mut a = self.anh.clone();
        a.dl.chunks_exact_mut(4).for_each(|p| (0..3).for_each(|c| p[c] = bang[c][p[c] as usize]));
        a
    }
}

/// sRGB 8 bit → tuyến tính.
pub fn tu_srgb(x: u8) -> f32 {
    let c = x as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// Tuyến tính → sRGB 8 bit (kẹp).
pub fn ra_srgb(x: f32) -> u8 {
    let c = x.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round() as u8
}

/// Pháp tuyến theo KHỐI tóc: hướng từ tâm cụm tóc quanh đỉnh ra đỉnh, cộng pháp tuyến có sẵn đã quay về phía đó. Thẻ
/// trong tệp úp ngửa lẫn lộn; tô từng thẻ theo mặt của nó lộ ra mảng đa giác sáng tối. `dinh` theo mét.
/// Tâm cụm = trường trơn: rải và lấy mẫu tam tuyến trên lưới nút cạnh `O_KHOI` (O(n), không thành bậc ở ranh giới ô).
pub fn phap_khoi(dinh: &[Vec3], phap: &mut [Vec3]) {
    let nut = |p: Vec3| {
        let q = p / O_KHOI;
        let o = q.floor();
        (0..8).map(move |k| {
            let d = Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
            let w = Vec3::ONE - (q - o - d).abs();
            ((o + d).to_array().map(|x| x as i32), w.x * w.y * w.z)
        })
    };
    let mut luoi: HashMap<[i32; 3], (Vec3, f32)> = HashMap::new();
    for p in dinh {
        for (o, w) in nut(*p) {
            let c = luoi.entry(o).or_default();
            *c = (c.0 + *p * w, c.1 + w);
        }
    }
    for (p, n) in dinh.iter().zip(phap) {
        let (s, w) = nut(*p).map(|(o, w)| (luoi[&o], w)).fold((Vec3::ZERO, 1e-6), |a, (c, w)| (a.0 + c.0 * w, a.1 + c.1 * w));
        let ra = (*p - s / w) / (0.3 * O_KHOI);
        let ra = ra / ra.length().max(1.0);
        // nghiêng gần vuông góc thì bỏ bớt, không lật đột ngột giữa hai đỉnh kề
        *n = (*n * (0.6 * (3.0 * n.dot(ra)).clamp(-1.0, 1.0)) + ra).normalize_or(*n);
    }
}
const O_KHOI: f32 = 0.08;

/// Tóc trắng thật phản xạ chưa tới một nửa ánh sáng; ảnh trắng tinh dùng thẳng làm màu sẽ cháy, mất sợi.
const SANG_TOI_DA: f32 = 0.42;

/// Độ lệch chuẩn / trung bình (tuyến tính) tối thiểu giữa các sợi: dưới mức này nhìn thành mảng phẳng.
const LECH_SOI: f32 = 0.4;

/// Chuẩn bị ảnh đọc từ tệp: (1) tính màu trung bình theo alpha; (2) thay RGB ở chỗ gần trong suốt bằng màu trung bình,
/// pha dần theo alpha — nhiều tệp để RGB đen/trắng ngoài mép sợi, lọc + mipmap sẽ kéo màu đó vào thành VIỀN quanh sợi;
/// (3) ảnh nhạt (độ lệch tương đối giữa các sợi < `LECH_SOI`) được tăng tương phản quanh màu trung bình.
pub fn anh_tu_tep(mut anh: AnhRgba8) -> AnhToc {
    let bang: [f32; 256] = std::array::from_fn(|i| tu_srgb(i as u8));
    let (mut s, mut w) = ([0f64; 3], 0f64);
    for p in anh.dl.chunks_exact(4).filter(|p| p[3] >= 128) {
        let a = p[3] as f64;
        (0..3).for_each(|c| s[c] += a * bang[p[c] as usize] as f64);
        w += a;
    }
    let trung_binh = if w > 0.0 { s.map(|x| (x / w) as f32) } else { [1.0; 3] };
    let nen = trung_binh.map(ra_srgb);
    let lech2: f64 = anh.dl.chunks_exact(4).filter(|p| p[3] >= 128).map(|p| p[3] as f64 * (bang[p[1] as usize] - trung_binh[1]).powi(2) as f64).sum();
    let lech = (lech2 / w.max(1.0)).sqrt() as f32 / trung_binh[1].max(1e-4);
    let tang = (LECH_SOI / lech.max(1e-4)).clamp(1.0, 2.0);
    for p in anh.dl.chunks_exact_mut(4) {
        let k = (p[3] as f32 / 128.0).min(1.0);
        let k = k * (1.0 + (tang - 1.0) * k); // chỗ gần trong suốt không tăng tương phản, kẻo viền đen hiện lại
        (0..3).for_each(|c| p[c] = (nen[c] as f32 + (p[c] as f32 - nen[c] as f32) * k).round() as u8);
    }
    anh.srgb = true;
    let k = (SANG_TOI_DA / trung_binh[0].max(trung_binh[1]).max(trung_binh[2])).min(1.0);
    AnhToc { anh, trung_binh, mau_goc: trung_binh.map(|x| x * k), lam_sac: false }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn vien_den_bi_lap_va_nhuom_dung_mau() {
        // 2 điểm đục xám + 2 điểm trong suốt đen: phần đen không lọt vào màu.
        let dl = vec![128, 128, 128, 255, 128, 128, 128, 255, 0, 0, 0, 0, 0, 0, 0, 10];
        let a = anh_tu_tep(AnhRgba8 { rong: 2, cao: 2, dl, srgb: true });
        assert!((a.trung_binh[0] - tu_srgb(128)).abs() < 1e-6);
        assert!(a.anh.dl[8] >= 127 && a.anh.dl[12] >= 115, "{:?}", a.anh.dl);
        let m = [0.4, 0.1, 0.05];
        let n = a.nhuom(m, 1.0);
        for c in 0..3 {
            assert!((tu_srgb(n.dl[c]) - m[c]).abs() < 0.01);
        }
        assert_eq!(a.nhuom(a.trung_binh, 1.0).dl[..4], a.anh.dl[..4]);
        assert!(a.nhuom(m, 0.0).dl.chunks(4).all(|p| p[..3] == n.dl[..3]), "soi = 0: màu phẳng");
    }
}
