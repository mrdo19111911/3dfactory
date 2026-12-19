//! Bộ dựng tư thế chuẩn: giữ độ lệch từng xương, các phép xoay cơ bản (bản lề, háng, vai, cổ chân, chuỗi).
//! Đặt cả một tư thế theo tên: `dat.rs`.

use super::{CachVai, GhiXoay, LoiTuThe, TuTheChuan, PHAN_DON};
use crate::kieu::VungKhop;
use xuong_kieu::khop_tn::goc_quay_toi;
use xuong_kieu::kieu::*;
use TenVrm as V;

/// Bộ dựng: giữ độ lệch từng xương, cấm đặt một xương hai lần.
pub(super) struct Dung<'a> {
    pub(super) k: &'a BoKhung,
    pub(super) ten: String,
    pub(super) xoay: Vec<Quat>,
    pub(super) ghi: Vec<GhiXoay>,
    pub(super) vung: Vec<VungKhop>,
}

/// Xương `t` (khai theo bên trái) ở bên `phai`.
pub(super) fn ben(t: V, phai: bool) -> V {
    if phai { t.doi_ben() } else { t }
}

impl<'a> Dung<'a> {
    pub(super) fn x(&self, t: V) -> Result<usize, LoiTuThe> {
        self.k.vrm_xuong(t).ok_or_else(|| LoiTuThe::ThieuXuong { tu_the: self.ten.clone(), xuong: t.ten() })
    }

    fn dau(&self, t: V) -> Result<DVec3, LoiTuThe> {
        Ok(self.k.dau(self.x(t)?).as_dvec3())
    }

    /// Xoay xương `b` quanh trục thế giới lúc nghỉ `truc` góc `goc` (rad); lần đặt sau nhân dồn về bên trái.
    pub(super) fn xoay(&mut self, b: usize, truc: DVec3, goc: f64) {
        let a = truc.normalize();
        let r0 = DQuat::from_mat3(&DMat3::from_mat4(self.k.xuong[b].nghi.as_dmat4())).normalize();
        let q = DQuat::from_axis_angle(r0.inverse() * a, goc);
        let q = (q * self.xoay[b].as_dquat()).normalize();
        self.xoay[b] = Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32);
        self.ghi.push(GhiXoay { xuong: b, truc: a.as_vec3(), goc: goc as f32 });
    }

    /// Đặt THẲNG độ lệch cục bộ `q` của xương `b` (chưa được đặt; giữ đúng bit của `q`), ghi trục thế giới + góc.
    pub(super) fn dat_lech(&mut self, b: usize, q: Quat, truc: DVec3, goc: f64) {
        debug_assert_eq!(self.xoay[b], Quat::IDENTITY, "xương {b} bị đặt hai lần");
        self.xoay[b] = q;
        self.ghi.push(GhiXoay { xuong: b, truc: truc.normalize().as_vec3(), goc: goc as f32 });
    }

    pub(super) fn vung(&mut self, ds: &[V]) -> Result<(), LoiTuThe> {
        ds.iter().try_for_each(|&t| Ok(self.vung.push(VungKhop::moi(self.x(t)?))))
    }

    /// Chia đều góc cho chuỗi xương (cổ–đầu, 3 đốt sống) quanh cùng trục thế giới cố định.
    pub(super) fn chuoi(&mut self, ds: &[V], truc: DVec3, goc: f64) -> Result<(), LoiTuThe> {
        let b: Vec<usize> = ds.iter().map(|&t| self.x(t)).collect::<Result<_, _>>()?;
        b.iter().for_each(|&i| self.xoay(i, truc, goc / b.len() as f64));
        self.vung(ds)
    }

    /// Khớp bản lề ở đầu xương `t` tới góc tuyệt đối `tong` độ quanh trục tự nhiên.
    pub(super) fn ban_le(&mut self, t: V, tong: f64) -> Result<(), LoiTuThe> {
        let b = self.x(t)?;
        let loi = || LoiTuThe::KhongCoCha { tu_the: self.ten.clone(), xuong: t.ten() };
        self.k.xuong[b].cha.ok_or_else(loi)?;
        let truc = truc_ban_le_tu_nhien(self.k, b);
        let goc = goc_quay_toi(self.k, b, truc, tong.to_radians() as f32);
        self.xoay(b, truc.as_dvec3(), goc as f64);
        self.vung(&[t])
    }

    /// Đùi ra trước `goc` độ so với nghỉ, trục = hướng đùi × trước (+z).
    pub(super) fn hang(&mut self, phai: bool, goc: f64) -> Result<(), LoiTuThe> {
        let (dui, cang) = (ben(V::LeftUpperLeg, phai), ben(V::LeftLowerLeg, phai));
        let d = (self.dau(cang)? - self.dau(dui)?).normalize();
        let b = self.x(dui)?;
        self.xoay(b, d.cross(DVec3::Z), goc.to_radians());
        self.vung(&[dui])
    }

    /// Dạng tay tới `goc` độ so với buông (−y), trục = hướng cánh tay × lên.
    pub(super) fn vai(&mut self, phai: bool, goc: f64, cach: CachVai) -> Result<(), LoiTuThe> {
        let (ct, cg) = (ben(V::LeftUpperArm, phai), ben(V::LeftLowerArm, phai));
        let d = (self.dau(cg)? - self.dau(ct)?).normalize();
        let g0 = d.angle_between(-DVec3::Y);
        let truc = d.cross(DVec3::Y);
        let truc = if truc.length() > 1e-9 { truc } else { DVec3::Z * d.x.signum() };
        let them = goc.to_radians() - g0;
        let b = self.x(ct)?;
        if cach == CachVai::ChiaDon {
            let don = ben(V::LeftShoulder, phai);
            let bd = self.x(don)?;
            self.xoay(bd, truc, them * PHAN_DON);
            self.xoay(b, truc, them * (1.0 - PHAN_DON));
            self.vung(&[don])?;
        } else { self.xoay(b, truc, them) }
        self.vung(&[ct])
    }

    /// Cổ chân gập mu 30° = −30° quanh (cẳng chân × bàn chân) lúc nghỉ.
    pub(super) fn co_chan(&mut self, phai: bool) -> Result<(), LoiTuThe> {
        let (cang, ban, ngon) = (ben(V::LeftLowerLeg, phai), ben(V::LeftFoot, phai), ben(V::LeftToes, phai));
        let (u, w) = (self.dau(ban)? - self.dau(cang)?, self.dau(ngon)? - self.dau(ban)?);
        let b = self.x(ban)?;
        self.xoay(b, u.cross(w), (-30f64).to_radians());
        self.vung(&[ban])
    }
}

/// Bộ dựng mới cho khung `k`.
pub(super) fn moi<'a>(k: &'a BoKhung, ten: String) -> Dung<'a> {
    Dung { k, ten, xoay: vec![Quat::IDENTITY; k.so_xuong()], ghi: Vec::new(), vung: Vec::new() }
}

/// Ghép độ lệch vào TRS nghỉ (như `dong_hoc::cuc_bo_khung`).
pub(super) fn xong(d: Dung, doi_xung: bool) -> TuTheChuan {
    let cuc_bo = nghi_cuc_bo(d.k).into_iter().zip(&d.xoay).map(|(g, q)| Trs { r: (g.r * *q).normalize(), ..g }).collect();
    TuTheChuan { ten: d.ten, tu_the: TuThe { cuc_bo, hinh: Vec::new() }, xoay: d.xoay, ghi: d.ghi, vung: d.vung, doi_xung }
}
