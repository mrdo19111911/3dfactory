//! Áp hình sửa khi gắn da: x = LBS(nghỉ) + A_v·Σ_i w_i·δ_i[v] (= LBS(nghỉ + Σ w·δ), không cần bộ đệm nghỉ mới).
//! `GanHinhSua` bọc một bộ gắn LBS: dùng như mọi `GanDa` (cổng, trình xem). Không cấp phát trong `gan`.

use crate::kich::kich_mot;
use crate::kieu::*;
use crate::sinh::ma_tran_tron;

/// Trọng số mọi hình (thứ tự: nhóm → mẫu CÓ hình) tại tư thế có ma trận da `m`, ghi vào `ra` (dài = `so_hinh`).
pub fn trong_so_hinh(bo: &BoHinhSua, m: &[Mat4], ra: &mut [f32]) {
    let mut k = 0;
    let mut w = [0.0f64; TOI_DA_TAM];
    for n in &bo.nhom {
        n.rbf.trong_so_ap(&kich_mot(m, &n.khop), &mut w);
        for (i, _) in n.mau.iter().enumerate().filter(|(_, x)| x.co_hinh()) {
            ra[k] = w[i] as f32;
            k += 1;
        }
    }
}

/// Cộng hình vào `ra` (đã là LBS của lưới nghỉ với ma trận `m`). Hình có |w| < 1e-6 bỏ qua.
pub fn cong_sau_lbs(bo: &BoHinhSua, da: &Da, m: &[Mat4], ra: &mut [Vec3]) {
    let mut w = [0.0f64; TOI_DA_TAM];
    for n in &bo.nhom {
        n.rbf.trong_so_ap(&kich_mot(m, &n.khop), &mut w);
        for (i, mau) in n.mau.iter().enumerate() {
            let wi = w[i] as f32;
            if wi.abs() < 1e-6 {
                continue;
            }
            for (v, d) in mau.chi_so.iter().zip(&mau.delta) {
                let v = *v as usize;
                if v < ra.len() {
                    ra[v] += ma_tran_tron(da, m, v) * (*d * wi);
                }
            }
        }
    }
}

/// Bộ gắn da LBS (hoặc LBS song song) + hình sửa. `trong` PHẢI là LBS (công thức cộng sau chỉ đúng với LBS).
pub struct GanHinhSua {
    pub trong: Box<dyn GanDa>,
    pub bo: BoHinhSua,
    da: Da,
}

impl GanHinhSua {
    /// Bọc `trong` (chưa cần chuẩn bị) cho nhân vật `nv` (da của `nv` là da đã dùng để sinh `bo`).
    pub fn moi(mut trong: Box<dyn GanDa>, bo: BoHinhSua, nv: &NhanVat) -> Self {
        trong.chuan_bi(nv);
        GanHinhSua { trong, bo, da: nv.da.clone().unwrap_or_default() }
    }
}

impl GanDa for GanHinhSua {
    fn chuan_bi(&mut self, nv: &NhanVat) {
        self.trong.chuan_bi(nv);
        self.da = nv.da.clone().unwrap_or_default();
    }

    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        self.trong.gan(ma_tran_da, dinh_nghi, ra);
        if self.bo.so_dinh == ra.len() && self.bo.so_xuong == ma_tran_da.len() {
            cong_sau_lbs(&self.bo, &self.da, ma_tran_da, ra);
        }
    }
}
