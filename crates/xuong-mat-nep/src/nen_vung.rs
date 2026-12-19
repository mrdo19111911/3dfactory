//! Đường chạy mỗi khung của MAT-9.2: lưới biến dạng → độ nén 8 vùng nếp (đầu vào `nen_canh` của `nep`).
//! Dựng một lần: `VungDinh` từ UV + `BoNenCanh::moi_chon` chỉ trên đỉnh thuộc vùng + bộ đệm đỉnh.
//! Mỗi khung: `do_dam` = `tinh` (chỉ cạnh chạm đỉnh vùng) + `gop`; không cấp phát.

use crate::kieu::{DoDamNep, Vec3};
use crate::nen_canh::{BoNenCanh, SaiSoDinh};
use crate::vung_dinh::VungDinh;

/// Bộ tính độ nén theo vùng, dựng sẵn từ lưới nghỉ + UV.
#[derive(Clone, Debug)]
pub struct NenVung {
    bo: BoNenCanh,
    vd: VungDinh,
    dem: Vec<f32>,
}

impl NenVung {
    /// `uv` mỗi đỉnh theo quy ước `vung_nep` (ngoài [0,1]² = không thuộc vùng); `uv.len()` phải = số đỉnh.
    pub fn moi(nghi: &[Vec3], tam: &[[u32; 3]], uv: &[[f32; 2]]) -> Result<Self, SaiSoDinh> {
        if uv.len() != nghi.len() {
            return Err(SaiSoDinh { can: nghi.len(), co: uv.len() });
        }
        let vd = VungDinh::moi(uv);
        let bo = BoNenCanh::moi_chon(nghi, tam, &vd.dinh_chon());
        Ok(NenVung { bo, vd, dem: vec![0.0; nghi.len()] })
    }

    /// Số cạnh phải tính mỗi khung.
    pub fn so_canh(&self) -> usize {
        self.bo.so_canh()
    }

    /// Bảng vùng–đỉnh đang dùng.
    pub fn vung_dinh(&self) -> &VungDinh {
        &self.vd
    }

    /// Độ nén 8 vùng của lưới biến dạng `bien` (trung bình theo mặt nạ của độ nén mỗi đỉnh).
    pub fn do_dam(&mut self, bien: &[Vec3]) -> Result<DoDamNep, SaiSoDinh> {
        self.bo.tinh(bien, &mut self.dem)?;
        self.vd.gop(&self.dem)
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::mang;
    use crate::kieu::{VungNep, SO_VUNG_NEP};
    use crate::vung_dinh::uv_chieu_thang;

    #[test]
    fn trung_ban_day_du_va_nen_20() {
        // Mảng phẳng 41×41 phủ UV [0,1]² → cả 8 vùng có đỉnh.
        let (d, t) = mang(41, 0.005);
        let uv = uv_chieu_thang(&d, &vec![true; d.len()], [0.0, 0.0, 0.2, 0.2]);
        let mut nv = NenVung::moi(&d, &t, &uv).unwrap();
        assert!(nv.so_canh() < BoNenCanh::moi(&d, &t).so_canh());
        // Nén 20 % đều → mọi vùng 1; nghỉ → 0; giãn → 0.
        let nen: Vec<Vec3> = d.iter().map(|p| *p * 0.8).collect();
        assert!(nv.do_dam(&nen).unwrap().iter().all(|&x| (x - 1.0).abs() < 1e-4));
        assert_eq!(nv.do_dam(&d).unwrap(), [0.0; SO_VUNG_NEP]);
        assert_eq!(nv.do_dam(&d.iter().map(|p| *p * 1.1).collect::<Vec<_>>()).unwrap(), [0.0; SO_VUNG_NEP]);
        // Trùng bản đầy đủ (BoNenCanh::moi + gop) trên lưới méo.
        let meo: Vec<Vec3> = d.iter().enumerate().map(|(i, p)| *p * (0.75 + 0.3 * ((i * 37) % 11) as f32 / 11.0)).collect();
        let mut day = vec![0.0; d.len()];
        BoNenCanh::moi(&d, &t).tinh(&meo, &mut day).unwrap();
        assert_eq!(nv.do_dam(&meo).unwrap(), nv.vung_dinh().gop(&day).unwrap());
        assert!(nv.do_dam(&meo).unwrap()[VungNep::Cam as usize] > 0.0);
        assert!(NenVung::moi(&d, &t, &uv[1..]).is_err());
        assert!(nv.do_dam(&d[1..]).is_err());
    }
}
