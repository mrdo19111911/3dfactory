//! Đặt mọi phép xoay của một tư thế theo tên (17 chuẩn, 6 TOC, biến thể) + nắm tay.

use super::dung::{ben, Dung};
use super::{CachVai, LoiTuThe};
use crate::kieu::VungKhop;
use xuong_kieu::kieu::*;
use TenVrm as V;

impl<'a> Dung<'a> {
    /// Nắm tay của cổng: 4 ngón dài như cũ; ngón cái MỚI theo trục bảng giới hạn (`nam_tay_cai.rs`, đợt 13).
    fn nam_tay(&mut self, phai: bool) -> Result<(), LoiTuThe> {
        self.bon_ngon_dai(phai)?;
        self.nam_tay_cai(phai)
    }

    /// Nắm tay CŨ (cổng tới đợt 12, = Python golden `nam_tay`): ngón cái quanh Y(Metacarpal) × Y(Proximal) 20/35/45°
    /// — tự xuyên mức xương (capsule cái–trỏ −17,3 mm). Giữ để so cũ/mới; tên `nam_tay_cu`.
    fn nam_tay_cu(&mut self, phai: bool) -> Result<(), LoiTuThe> {
        self.bon_ngon_dai(phai)?;
        self.cai_cu(phai)
    }

    /// 4 ngón dài quanh trục X nghỉ của đốt (80/95/65°).
    fn bon_ngon_dai(&mut self, phai: bool) -> Result<(), LoiTuThe> {
        const DAI: [[V; 3]; 4] = [
            [V::LeftIndexProximal, V::LeftIndexIntermediate, V::LeftIndexDistal],
            [V::LeftMiddleProximal, V::LeftMiddleIntermediate, V::LeftMiddleDistal],
            [V::LeftRingProximal, V::LeftRingIntermediate, V::LeftRingDistal],
            [V::LeftLittleProximal, V::LeftLittleIntermediate, V::LeftLittleDistal],
        ];
        for ngon in DAI {
            for (t, g) in ngon.into_iter().zip([80.0f64, 95.0, 65.0]) {
                let b = self.x(ben(t, phai))?;
                self.xoay(b, self.k.xuong[b].nghi.x_axis.truncate().as_dvec3(), g.to_radians());
                self.vung(&[ben(t, phai)])?;
            }
        }
        Ok(())
    }

    /// Ngón cái CŨ: quanh Y(Metacarpal) × Y(Proximal) lúc nghỉ, 20/35/45°.
    fn cai_cu(&mut self, phai: bool) -> Result<(), LoiTuThe> {
        use super::nam_tay_cai::CAI;
        let cai: Vec<usize> = CAI.iter().map(|&t| self.x(ben(t, phai))).collect::<Result<_, _>>()?;
        let y = |i: usize| self.k.xuong[cai[i]].nghi.y_axis.truncate().as_dvec3();
        let truc = y(0).cross(y(1));
        for (i, g) in [20.0f64, 35.0, 45.0].into_iter().enumerate() {
            self.xoay(cai[i], truc, g.to_radians());
            self.vung(&[ben(CAI[i], phai)])?;
        }
        Ok(())
    }

    /// Đặt mọi phép xoay của tư thế `ten`; trả cờ đối xứng.
    pub(super) fn dat(&mut self, ten: &str, cach: CachVai) -> Result<bool, LoiTuThe> {
        let hai = |d: &mut Self, f: &dyn Fn(&mut Self, bool) -> Result<(), LoiTuThe>| f(d, false).and_then(|_| f(d, true));
        let (cdai, nguoc) = ([V::Neck, V::Head], [V::Spine, V::Chest, V::UpperChest]);
        let so = |s: &str| s.parse::<f64>().ok();
        match ten {
            _ if ten.starts_with("khuyu_") && so(&ten[6..]).is_some() => {
                let g = so(&ten[6..]).unwrap_or(0.0);
                hai(self, &|d, p| d.ban_le(ben(V::LeftLowerArm, p), g))?
            }
            "goi_120" => hai(self, &|d, p| d.ban_le(ben(V::LeftLowerLeg, p), 120.0))?,
            "hang_90" => hai(self, &|d, p| d.hang(p, 90.0))?,
            // vai 150° của cổng: đòn chuyển động đúng `xuong_don.rs` (`vai_150.rs`, đợt 13 lượt 3); cũ = `vai_150_cu`
            "vai_150" if cach == CachVai::KhongChiaDon => hai(self, &|d, p| d.vai_xuong_don(p, 150.0))?,
            "vai_150_cu" => hai(self, &|d, p| d.vai(p, 150.0, CachVai::KhongChiaDon))?,
            "vai_90" | "vai_150" | "vai_90_chia_don" | "vai_150_chia_don" | "A" | "T" | "gio_tay_160" => {
                let (g, c) = match ten {
                    "A" => (45.0, CachVai::KhongChiaDon),
                    "T" => (90.0, CachVai::KhongChiaDon),
                    "gio_tay_160" => (160.0, CachVai::ChiaDon),
                    _ if ten.ends_with("_chia_don") => (so(&ten[4..ten.len() - 9]).unwrap_or(0.0), CachVai::ChiaDon),
                    _ => (so(&ten[4..]).unwrap_or(0.0), cach),
                };
                hai(self, &|d, p| d.vai(p, g, c))?
            }
            "co_cui_40" | "co_ngua_40" | "co_xoay_40" | "co_nghieng_40" => {
                let (truc, g) = match ten {
                    "co_cui_40" => (DVec3::X, 40.0),
                    "co_ngua_40" => (DVec3::X, -40.0),
                    "co_xoay_40" => (DVec3::Y, 40.0),
                    _ => (DVec3::Z, 40.0f64),
                };
                self.chuoi(&cdai, truc, g.to_radians())?;
                return Ok(truc == DVec3::X);
            }
            "cui_40_quay_70" => {
                let q = DQuat::from_rotation_y(70f64.to_radians()) * DQuat::from_rotation_x(40f64.to_radians());
                let (truc, g) = q.to_axis_angle();
                self.chuoi(&cdai, truc, g)?;
                return Ok(false);
            }
            "ngoi_xom" | "squat" | "ngoi" => {
                let (h, g) = if ten == "ngoi" { (90.0, 90.0) } else { (120.0, 140.0) };
                hai(self, &|d, p| d.hang(p, h))?;
                hai(self, &|d, p| d.ban_le(ben(V::LeftLowerLeg, p), g))?;
                if ten != "ngoi" { hai(self, &|d, p| d.co_chan(p))? }
            }
            "van_than_45" | "van_than_am_45" => {
                let g = if ten == "van_than_45" { 45f64 } else { -45.0 };
                self.chuoi(&nguoc, DVec3::Y, g.to_radians())?;
                return Ok(false);
            }
            "van_cang_tay_90" => hai(self, &|d, p| {
                let t = ben(V::LeftLowerArm, p);
                let b = d.x(t)?;
                let g = if p { -90f64 } else { 90.0 };
                d.xoay(b, d.k.xuong[b].nghi.y_axis.truncate().as_dvec3(), g.to_radians());
                d.vung.push(VungKhop { xuong: b, tu: 0.0, den: 1.0 });
                Ok(())
            })?,
            "nam_tay" => hai(self, &|d, p| d.nam_tay(p))?,
            "nam_tay_cu" => hai(self, &|d, p| d.nam_tay_cu(p))?,
            _ => return Err(LoiTuThe::TenLa(ten.to_string())),
        }
        Ok(true)
    }
}
