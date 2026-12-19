//! Gộp độ nén mỗi đỉnh → độ nén 8 vùng nếp (đầu vào `nen_canh` của `trong_so_nep::nep`).
//! Dựng một lần từ UV mỗi đỉnh: danh sách thưa (đỉnh, vùng, trọng số mặt nạ) sắp theo đỉnh; mỗi khung chỉ là
//! một vòng cộng có trọng số. UV ngoài [0, 1]² (vd đỉnh không phải da) → không thuộc vùng nào.

use crate::kieu::{DoDamNep, Vec3, SO_VUNG_NEP};
use crate::nen_canh::SaiSoDinh;
use crate::vung_nep::lay_mau_tat_ca;

/// Trọng số mặt nạ của các đỉnh trong 8 vùng.
#[derive(Clone, Debug, Default)]
pub struct VungDinh {
    dinh: Vec<u32>,
    vung: Vec<u8>,
    w: Vec<f32>,
    /// 1 / Σ trọng số của vùng (0 nếu vùng rỗng).
    nghich_tong: [f32; SO_VUNG_NEP],
    so_dinh: usize,
}

impl VungDinh {
    /// Dựng từ UV mỗi đỉnh (quy ước của `vung_nep`: [0,1]², v hướng xuống, u > 0,5 = trái nhân vật).
    pub fn moi(uv: &[[f32; 2]]) -> Self {
        let mut vd = VungDinh { so_dinh: uv.len(), ..Default::default() };
        let mut tong = [0.0f32; SO_VUNG_NEP];
        for (i, p) in uv.iter().enumerate() {
            if !(0.0..=1.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1]) {
                continue;
            }
            for (v, &m) in lay_mau_tat_ca(*p).iter().enumerate() {
                if m > 0.0 {
                    vd.dinh.push(i as u32);
                    vd.vung.push(v as u8);
                    vd.w.push(m);
                    tong[v] += m;
                }
            }
        }
        vd.nghich_tong = tong.map(|t| if t > 0.0 { 1.0 / t } else { 0.0 });
        vd
    }

    /// Số đỉnh có trọng số > 0 trong vùng `v` (theo thứ tự `VungNep::TAT_CA`).
    pub fn so_dinh_vung(&self, v: usize) -> usize {
        self.vung.iter().filter(|&&x| x as usize == v).count()
    }

    /// Mặt nạ đỉnh thuộc ít nhất một vùng (dùng cho `BoNenCanh::moi_chon`).
    pub fn dinh_chon(&self) -> Vec<bool> {
        let mut c = vec![false; self.so_dinh];
        self.dinh.iter().for_each(|&i| c[i as usize] = true);
        c
    }

    /// Trung bình có trọng số (mặt nạ) của `nen` trên từng vùng, kẹp [0, 1]; NaN → 0 (như `tinh`).
    /// `nen` khác số đỉnh → `Err(SaiSoDinh { can, co })` (không trả số 0 lặng lẽ).
    pub fn gop(&self, nen: &[f32]) -> Result<DoDamNep, SaiSoDinh> {
        let mut s = [0.0f32; SO_VUNG_NEP];
        if nen.len() != self.so_dinh {
            return Err(SaiSoDinh { can: self.so_dinh, co: nen.len() });
        }
        for ((&i, &v), &w) in self.dinh.iter().zip(&self.vung).zip(&self.w) {
            s[v as usize] += w * nen[i as usize];
        }
        Ok(std::array::from_fn(|v| (s[v] * self.nghich_tong[v]).max(0.0).min(1.0)))
    }
}

/// UV GIẢ (chờ UV da thật): chiếu thẳng từ trước (trục −z glTF nhìn về +z) rồi chuẩn hoá theo khung
/// [x0, y0, x1, y1] (mét): u = (x − x0)/(x1 − x0) (x lớn = trái nhân vật → u lớn), v = (y1 − y)/(y1 − y0).
/// Đỉnh có `chon[i] == false` → [−1, −1] (ngoài mọi vùng).
pub fn uv_chieu_thang(dinh: &[Vec3], chon: &[bool], khung: [f32; 4]) -> Vec<[f32; 2]> {
    let (du, dv) = ((khung[2] - khung[0]).max(1e-9), (khung[3] - khung[1]).max(1e-9));
    dinh.iter()
        .enumerate()
        .map(|(i, p)| {
            if chon.get(i).copied().unwrap_or(false) {
                [(p.x - khung[0]) / du, (khung[3] - p.y) / dv]
            } else {
                [-1.0, -1.0]
            }
        })
        .collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::VungNep;
    use crate::vung_nep::mat_na;

    #[test]
    fn gop_theo_vung() {
        // 8 đỉnh đặt ở tâm 8 vùng + 1 đỉnh ngoài.
        let mut uv: Vec<[f32; 2]> = VungNep::TAT_CA.iter().map(|&v| mat_na(v).tam).collect();
        uv.push([-1.0, -1.0]);
        let vd = VungDinh::moi(&uv);
        let mut nen = vec![0.0; 9];
        nen[VungNep::Cam as usize] = 0.6;
        nen[8] = 1.0;
        let g = vd.gop(&nen).unwrap();
        assert!((g[VungNep::Cam as usize] - 0.6).abs() < 1e-6);
        assert_eq!(g[VungNep::TranNgang as usize], 0.0);
        assert_eq!(vd.gop(&[1.0]), Err(SaiSoDinh { can: 9, co: 1 }));
        assert_eq!(vd.gop(&[0.0; 10]), Err(SaiSoDinh { can: 9, co: 10 }));
        assert_eq!(vd.gop(&[]), Err(SaiSoDinh { can: 9, co: 0 }));
        // NaN không lọt ra: vùng có đỉnh NaN → 0, vùng khác giữ nguyên.
        nen[VungNep::TranNgang as usize] = f32::NAN;
        let g = vd.gop(&nen).unwrap();
        assert_eq!(g[VungNep::TranNgang as usize], 0.0);
        assert!(g.iter().all(|x| (0.0..=1.0).contains(x)) && (g[VungNep::Cam as usize] - 0.6).abs() < 1e-6);
        assert!((0..SO_VUNG_NEP).all(|v| vd.so_dinh_vung(v) >= 1));
    }

    #[test]
    fn chieu_thang() {
        let d = [Vec3::new(0.1, 0.2, 0.0), Vec3::new(-0.1, 0.0, 0.0), Vec3::ZERO];
        let uv = uv_chieu_thang(&d, &[true, true, false], [-0.1, 0.0, 0.1, 0.2]);
        assert_eq!(uv, vec![[1.0, 0.0], [0.0, 1.0], [-1.0, -1.0]]);
    }
}
