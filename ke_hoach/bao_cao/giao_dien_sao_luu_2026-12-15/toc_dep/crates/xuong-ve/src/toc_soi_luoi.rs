//! Dựng lưới tóc SỢI (XEM-5.1) từ điểm sợi, và sinh sợi GIẢ để thử độc lập.
//!
//! Định dạng lưới (chọn vật liệu bằng `VlToc { anh_alpha: Some(ANH_SOI) }`, xem `vl_toc`): mỗi điểm sợi → 2 đỉnh cùng vị trí; pháp tuyến = hướng sợi (sai phân trung tâm);
//! uv = (∓ nửa bề rộng `be_rong`/2 m cho mép trái/phải, j/(n−1) + 2·`ma_soi(gốc sợi)`): phần nguyên chẵn của uv.y là MÃ SỢI băm 11 bit
//! (hàm đỉnh dùng để giữ/bỏ cả sợi mảnh ổn định, không nhiễu theo điểm ảnh; xem `toc_soi.wgsl`). Mỗi đoạn sợi 2 tam giác. Hàm đỉnh `vs_soi` dời hai mép thành dải quay mặt về máy.
//!
//! TẦNG GIẢ: TOC chưa có nguồn tóc sợi; `soi_gia` chỉ là dữ liệu thử (sợi rủ từ da đầu hình cầu), KHÔNG phải
//! đầu ra của miền TOC. Khi có nguồn thật chỉ cần đưa `&[Vec3]` (n sợi × `so_diem` điểm) vào `luoi_soi`.

use crate::kieu::{LuoiVe, Vec2, Vec3};

/// Mã băm 11 bit (0..2048) của sợi, tính từ vị trí GỐC sợi (không theo thứ tự sợi → đảo/xáo thứ tự sợi không đổi ảnh);
/// shader đổi ra số ngẫu nhiên [0,1) = (mã+0,5)/2048 để quyết sợi mảnh hiện hay ẩn.
pub fn ma_soi(goc: Vec3) -> u32 {
    let mut h = 2891336453u32;
    for b in [goc.x, goc.y, goc.z] {
        h = (h ^ b.to_bits()).wrapping_mul(747796405).wrapping_add(2891336453);
        h = ((h >> ((h >> 28) + 4)) ^ h).wrapping_mul(277803737);
        h ^= h >> 22;
    }
    h >> 21
}

/// Mã băm 11 bit từ DANH TÍNH sợi (chỉ số hoặc id ổn định do người gọi cấp), qua hàm trộn bit → phân bố đều, không phụ thuộc vị trí.
/// Dùng với `luoi_soi_ma` khi tóc chuyển động (gốc sợi dời → `ma_soi(gốc)` đổi mã, sợi mảnh nhấp nháy).
pub fn ma_tu_dinh_danh(id: u32) -> u32 {
    let mut h = id.wrapping_add(0x9e37_79b9).wrapping_mul(747796405).wrapping_add(2891336453);
    h = ((h >> ((h >> 28) + 4)) ^ h).wrapping_mul(277803737);
    h ^= h >> 22;
    h >> 21
}

/// `be_rong` = bề rộng sợi/lọn ở gốc (m). `diem` = các sợi nối liền nhau, mỗi sợi đúng `so_diem` ≥ 2 điểm (phần dư cuối bị bỏ). Sợi suy biến (điểm trùng)
/// → hướng sợi lấy từ đoạn kề, cuối cùng (0,−1,0).
/// Mã mặc định = `ma_soi(gốc sợi hiện tại)`: ổn định theo thứ tự sợi nhưng ĐỔI khi gốc dời; tóc chuyển động dùng `luoi_soi_ma`.
pub fn luoi_soi(diem: &[Vec3], so_diem: usize, be_rong: f32) -> LuoiVe {
    luoi_soi_ma(diem, so_diem, be_rong, &[])
}

/// Như `luoi_soi` nhưng `ma[i]` (11 bit; bị cắt `& 2047`) là mã của sợi thứ i do người gọi cấp (vd `ma_soi(gốc ở tư thế nghỉ)` tính một lần,
/// hoặc `ma_tu_dinh_danh(id)`) → mã không đổi khi sợi chuyển động. Sợi nào thiếu `ma[i]` (slice ngắn/rỗng) dùng `ma_soi(gốc hiện tại)`.
pub fn luoi_soi_ma(diem: &[Vec3], so_diem: usize, be_rong: f32, ma: &[u32]) -> LuoiVe {
    let nua = (be_rong.max(0.0) * 0.5).max(1e-6);
    let so_diem = so_diem.max(2);
    let n_soi = diem.len() / so_diem;
    let n = n_soi * so_diem * 2;
    let (mut vi_tri, mut phap, mut uv) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    let mut tam = Vec::with_capacity(n_soi * (so_diem - 1) * 2);
    for (si, soi) in diem.chunks_exact(so_diem).enumerate() {
        let ma_s = 2.0 * ma.get(si).map_or_else(|| ma_soi(soi[0]), |m| m & 2047) as f32;
        for (j, &p) in soi.iter().enumerate() {
            let (a, b) = (soi[j.saturating_sub(1)], soi[(j + 1).min(so_diem - 1)]);
            let t = (b - a).try_normalize().unwrap_or(Vec3::NEG_Y);
            let v = j as f32 / (so_diem - 1) as f32 + ma_s;
            for mep in 0..2 {
                vi_tri.push(p);
                phap.push(t);
                uv.push(Vec2::new(if mep == 0 { -nua } else { nua }, v));
            }
            if j + 1 < so_diem {
                let g = ((si * so_diem + j) * 2) as u32;
                tam.push([g, g + 2, g + 1]);
                tam.push([g + 1, g + 2, g + 3]);
            }
        }
    }
    LuoiVe { vi_tri, phap, uv: Some(uv), tam, dong: false }
}

/// Bộ sinh số giả ngẫu nhiên xác định (xorshift32).
struct Ngau(u32);

impl Ngau {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// SỢI GIẢ: `n` sợi × `so_diem` điểm, gốc rải trên nửa cầu trên + một phần dưới của đầu (tâm `tam`, bán kính `r`),
/// rủ xuống theo trọng lực dài ~0,14–0,38 m (lệch ngẫu nhiên), gợn/xoăn nhẹ nhẹ, không xuyên đầu. Tất định theo `hat`.
pub fn soi_gia(n: usize, so_diem: usize, tam: Vec3, r: f32, hat: u32) -> Vec<Vec3> {
    let so_diem = so_diem.max(2);
    let mut g = Ngau(hat.max(1));
    let mut ra = Vec::with_capacity(n * so_diem);
    for _ in 0..n {
        // y trong [−0,15; 1] đều theo chiều cao (cầu đều diện tích), góc ngang đều
        let y = g.f() * 1.15 - 0.15;
        let (phi, rho) = (g.f() * std::f32::consts::TAU, (1.0 - y * y).max(0.0).sqrt());
        let h = Vec3::new(rho * phi.cos(), y, rho * phi.sin());
        let (dai, pha, bien) = (0.14 + 0.2 * g.f() * g.f().sqrt() + 0.04 * g.f(), g.f() * 6.28, 0.015 + 0.05 * g.f());
        let ngang = Vec3::new(-phi.sin(), 0.0, phi.cos());
        let (mut p, mut d) = (tam + h * r * 1.01, h);
        let dl = dai / (so_diem - 1) as f32;
        ra.push(p);
        for j in 1..so_diem {
            let s = j as f32 / (so_diem - 1) as f32;
            d = (d + Vec3::NEG_Y * (0.35 + 0.5 * s) + ngang * (bien * 12.0 * (pha + s * 9.0).sin() * dl)).normalize();
            p += d * dl;
            let ra_tam = p - tam;
            if ra_tam.length() < r * 1.02 {
                p = tam + ra_tam.normalize() * r * 1.02;
            }
            ra.push(p);
        }
    }
    ra
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn luoi_dung_so_lieu_va_chi_so_hop_le() {
        let s = soi_gia(5, 8, Vec3::ZERO, 0.1, 7);
        let l = luoi_soi(&s, 8, 0.002);
        assert_eq!(l.vi_tri.len(), 5 * 8 * 2);
        assert_eq!(l.tam.len(), 5 * 7 * 2);
        assert!(l.tam.iter().flatten().all(|&i| (i as usize) < l.vi_tri.len()));
        assert!(l.phap.iter().all(|n| (n.length() - 1.0).abs() < 1e-4));
        assert_eq!(soi_gia(5, 8, Vec3::ZERO, 0.1, 7), s, "tất định");
        assert!(s.iter().all(|p| p.length() >= 0.1 * 1.01 - 1e-5), "không xuyên đầu");
        let dich = Vec3::new(1e-3, 0.0, 0.0);
        let goc: Vec<u32> = s.chunks_exact(8).map(|c| ma_soi(c[0])).collect();
        let sau: Vec<Vec3> = s.iter().map(|&p| p + dich).collect();
        let (a, b) = (luoi_soi_ma(&s, 8, 0.002, &goc), luoi_soi_ma(&sau, 8, 0.002, &goc));
        assert!(a.uv.unwrap().iter().zip(b.uv.unwrap()).all(|(x, y)| x.y == y.y), "dời 1 mm: 100 % mã giữ nguyên");
        let id: Vec<u32> = (0..1000).map(ma_tu_dinh_danh).collect();
        let mut dem = [0u32; 8];
        id.iter().for_each(|&m| dem[(m >> 8) as usize] += 1);
        assert!(dem.iter().all(|&c| (80..=170).contains(&c)), "mã theo chỉ số phân bố đều: {dem:?}");
        assert_eq!(luoi_soi(&[Vec3::ONE; 3], 2, 0.002).vi_tri.len(), 4, "phần dư bị bỏ");
    }
}
