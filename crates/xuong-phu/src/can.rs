//! Đo bảng K(φ, ψ) của xương sửa khớp TRÊN CHÍNH DA lúc thêm xương — bản Rust của `bo_xuong/_phu_can.py`
//! (can_bang, _vung, _nhanh, _lbs_con, _k_can; K_TRAN), dùng chung cho bản lề và khớp cầu: mỗi ô (φ, ψ) gập RIÊNG
//! khớp ấy (mọi xương khác ở nghỉ), tìm K (nghiệm bậc ba gần 0 nhất, kẹp ±k_tran) để thể tích toàn thân bằng lúc
//! nghỉ. ΔV chỉ tính trên tam giác có đỉnh "trộn", gốc ở tâm khớp (chính xác với lưới kín). Tính ở f64.
//! Hình học dùng chung: `can/hinh.rs`; giải K bậc ba: `can/nghiem.rs`.

use glam::{DMat4, DQuat, DVec3};
use xuong_kieu::kieu::{BoKhung, Da, NhanVat};

use crate::ban_le_tinh::{nghi_cuc_bo64, HeSo, NghiSua, HINH_DAY, PHI_BANG_DO, SO_PSI};
use crate::kieu::{BangK, GhiPhu, LoiPhu};

mod doan;
mod hinh;
mod nghiem;

/// Thước đo thể tích khi giải K: `ToanThan` = mọi tam giác pha trộn quanh khớp (Python vòng 1, mặc định);
/// `DoanChi` = đoạn chi dọc trục `duoi` (|t| ≤ nửa dải) đóng nắp (đợt 12, tuỳ chọn — `can/doan.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CachCan {
    #[default]
    ToanThan,
    DoanChi,
}

use hinh::det_tong;
pub use hinh::{luoi_truc, q_tu_truc_goc64};
pub(crate) use hinh::{thu_gon, vung};
use nghiem::k_can;
pub use nghiem::nghiem_gan_0;

/// Độ dời lớn nhất của da so với bán kính chi — giá trị CẤU HÌNH V1 (Python vòng 1). Mặc định mới (DA-5.2, #14)
/// dùng 0,10 qua `cau_hinh::CauHinhPhu::default()`; các hàm không nhận cấu hình (`them_chuoi`) vẫn dùng hằng này.
pub const K_TRAN: f64 = 0.15;

/// Đo và ghi `bang_k` (làm tròn 5 số lẻ như Python), `hinh` (nếu chưa có) cho mọi ghi sửa khớp trong `ghi`
/// (hoặc chỉ ghi có `duoi` thuộc `ds_duoi`). `nv_phu` là nhân vật ĐÃ có các xương của `ghi`.
pub fn can_bang(nv_phu: &NhanVat, ghi: &mut [GhiPhu], ds_duoi: Option<&[String]>, k_tran: f64)
                -> Result<(), LoiPhu> {
    can_bang_voi(nv_phu, ghi, ds_duoi, k_tran, CachCan::ToanThan)
}

/// `can_bang` với thước đo thể tích `cach` (`ToanThan` = đúng `can_bang` từng bit).
pub fn can_bang_voi(nv_phu: &NhanVat, ghi: &mut [GhiPhu], ds_duoi: Option<&[String]>, k_tran: f64, cach: CachCan)
                    -> Result<(), LoiPhu> {
    let mo = Mo { cach, ..Mo::moi(nv_phu)? };
    for g in ghi.iter_mut().filter(|g| g.loai != "xoan") {
        if ds_duoi.is_some_and(|d| !g.duoi.as_ref().is_some_and(|x| d.contains(x))) {
            continue;
        }
        g.hinh.get_or_insert(HINH_DAY);
        let k = mo.bang_tho(g, k_tran)?.into_iter().map(|x| (x * 1e5).round_ties_even() / 1e5).collect();
        g.bang_k = Some(BangK::moi(PHI_BANG_DO.len(), SO_PSI, k)?);
    }
    Ok(())
}

/// Bảng K CHƯA làm tròn của một ghi (PHI_BANG × SO_PSI, theo hàng φ; hàng φ = 0 là 0) — để so trước khi làm tròn.
pub fn bang_tho(nv_phu: &NhanVat, ghi: &GhiPhu, k_tran: f64) -> Result<Vec<f64>, LoiPhu> {
    Mo::moi(nv_phu)?.bang_tho(ghi, k_tran)
}

/// Dữ liệu nghỉ dùng chung khi đo: khung, da, lưới (đỉnh f64), hướng tam giác, nghỉ cục bộ và nghịch đảo nghỉ.
pub(crate) struct Mo<'a> {
    pub(crate) kh: &'a BoKhung,
    pub(crate) da: &'a Da,
    pub(crate) tam: &'a [[u32; 3]],
    pub(crate) dinh: Vec<DVec3>,
    dau: f64,
    cb: Vec<(DVec3, DQuat)>,
    nghich: Vec<DMat4>,
    cach: CachCan,
}

impl<'a> Mo<'a> {
    pub(crate) fn moi(nv: &'a NhanVat) -> Result<Self, LoiPhu> {
        let (kh, da) = (&nv.khung, nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
        let dinh: Vec<DVec3> = nv.dinh.iter().map(|p| p.as_dvec3()).collect();
        let o = dinh.iter().sum::<DVec3>() / dinh.len().max(1) as f64;
        let s = det_tong(&nv.tam, |i| dinh[i] - o);
        Ok(Mo { kh, da, tam: &nv.tam, dau: if s == 0.0 { 0.0 } else { s.signum() }, dinh,
                cb: (0..kh.so_xuong()).map(|b| nghi_cuc_bo64(kh, b)).collect(),
                nghich: kh.xuong.iter().map(|x| x.nghi.as_dmat4().inverse()).collect(), cach: CachCan::ToanThan })
    }

    fn bang_tho(&self, g: &GhiPhu, k_tran: f64) -> Result<Vec<f64>, LoiPhu> {
        let (kh, truc, hinh) = (self.kh, luoi_truc(), g.hinh.unwrap_or(HINH_DAY));
        let ng = NghiSua::moi(g, kh, kh)?;
        let mui: Vec<usize> = ng.mui.iter().map(|m| m.0).collect();
        let la_doan = self.cach == CachCan::DoanChi;
        let tam_i = if la_doan {
            let it = kh.vi_tri(&g.tren).ok_or_else(|| LoiPhu::KhongCoXuong(g.tren.clone()))?;
            doan::doan_chi(kh, self.da, self.tam, &self.dinh, it, ng.idu, g.rong as f64)
        } else {
            vung(kh, self.da, self.tam, ng.idu, &mui)
        };
        let mut k = vec![0.0; truc.len()];
        if tam_i.is_empty() {
            return Ok(k);
        }
        let (chon, mut tam) = thu_gon(self.tam, &tam_i, self.dinh.len());
        let vong = if la_doan {
            let (them, vong) = doan::nap(&tam, chon.len());
            tam.extend(them);
            vong
        } else {
            Vec::new()
        };
        let tk = kh.xuong[ng.idu].nghi.as_dmat4().w_axis.truncate();
        let mut p0: Vec<DVec3> = chon.iter().map(|&v| self.dinh[v]).collect();
        doan::them_ao(&mut p0, &vong);
        let v_nghi = det_tong(&tam, |i| p0[i] - tk);
        let tran = k_tran / (hinh[1] + hinh[0]).max(hinh[1] + hinh[2]).max(1e-9);
        for (kf, &v) in k.iter_mut().zip(&truc) {
            let q = q_tu_truc_goc64(v);
            let mut x0 = self.lbs_con(&chon, &ng, q, HeSo::EpK(0.0));
            let mut u: Vec<DVec3> = self.lbs_con(&chon, &ng, q, HeSo::EpK(1.0)).iter().zip(&x0).map(|(a, b)| *a - *b).collect();
            doan::them_ao(&mut x0, &vong);
            doan::them_ao(&mut u, &vong);
            *kf = k_can(&x0, &u, &tam, tk, v_nghi, self.dau, tran);
        }
        for (i, d) in PHI_BANG_DO.iter().enumerate() {
            if (*d as f64).to_radians() < 1e-9 {
                k[i * SO_PSI..(i + 1) * SO_PSI].fill(0.0);
            }
        }
        Ok(k)
    }

    /// Gập riêng `duoi` theo `q` (mọi xương khác nghỉ, múi theo `he`), LBS các đỉnh `chon` (`_lbs_con`).
    pub(crate) fn lbs_con(&self, chon: &[usize], ng: &NghiSua, q: DQuat, he: HeSo) -> Vec<DVec3> {
        let m = self.ma_tran_con(ng, q, he);
        chon.iter().map(|&v| {
            let (x, t) = self.da.hang(v);
            x.iter().zip(t).map(|(&b, &wt)| m[b as usize].transform_point3(self.dinh[v]) * wt as f64).sum()
        }).collect()
    }

    /// Ma trận da (thế giới · nghịch nghỉ) mỗi xương khi gập riêng `duoi` theo `q`, múi theo `he`.
    pub(crate) fn ma_tran_con(&self, ng: &NghiSua, q: DQuat, he: HeSo) -> Vec<DMat4> {
        let mut buf = Vec::new();
        ng.khung(q, DVec3::ZERO, he, false, &mut buf);
        let mut lech = vec![(DQuat::IDENTITY, DVec3::ZERO); self.kh.so_xuong()];
        lech[ng.idu].0 = q;
        for &(j, x, t) in &buf {
            lech[j] = (x, t);
        }
        let mut w: Vec<DMat4> = Vec::with_capacity(lech.len());
        for (b, x) in self.kh.xuong.iter().enumerate() {
            let (t0, r0) = self.cb[b];
            let l = DMat4::from_rotation_translation((r0 * lech[b].0).normalize(), t0 + lech[b].1);
            let m = x.cha.map_or(l, |c| w[c] * l);
            w.push(m);
        }
        w.iter().zip(&self.nghich).map(|(a, n)| *a * *n).collect()
    }
}
