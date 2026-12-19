//! Một "ca" đo ô cổ: nhân vật (đã cắt k = 6) + bộ gắn da + bộ xương phụ; đặt tư thế cổng theo phần f của góc (0..1).
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, do_mot_o_voi, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

pub struct Ca {
    pub nvk: NhanVat,
    pub gan: Box<dyn GanDa>,
    pub phu: Vec<Box<dyn XuongPhu>>,
    pub bo: Vec<TuTheChuan>,
}

impl Ca {
    pub fn moi(nv: &NhanVat, tao: &dyn Fn(&NhanVat) -> Box<dyn GanDa>, co_phu: bool) -> Ca {
        let nvk = cat_nhan_vat(nv, CauHinhCong::default().k);
        let gan = tao(&nvk);
        let phu = if co_phu { xuong_phu::chuoi::mac_dinh() } else { Vec::new() };
        let bo = bo_17(&nvk).expect("17 tư thế");
        Ca { nvk, gan, phu, bo }
    }

    /// Tư thế `ten` với mọi xương chính xoay `f` lần góc (slerp từ nghỉ).
    pub fn tu_the(&self, ten: &str, f: f32) -> TuTheChuan {
        let mut t = self.bo.iter().find(|t| t.ten == ten).expect("tên tư thế").clone();
        let r0 = nghi_cuc_bo(&self.nvk.khung);
        for (b, trs) in t.tu_the.cuc_bo.iter_mut().enumerate().take(r0.len()) {
            let lech = r0[b].r.inverse() * trs.r;
            trs.r = r0[b].r * Quat::IDENTITY.slerp(lech, f);
        }
        t
    }

    /// (da đã gắn, thế giới, ma trận da).
    pub fn dang(&self, t: &TuTheChuan) -> (Vec<Vec3>, Vec<Mat4>, Vec<Mat4>) {
        gan_tu_the(&self.nvk, self.gan.as_ref(), &self.phu, t).expect("gan_tu_the")
    }

    /// Chỉ số từng ô (tên VRM xương, ChiSo) của tư thế `ten` ở phần `f`.
    pub fn do_o(&self, ten: &str, f: f32) -> Vec<(String, ChiSo)> {
        let t = self.tu_the(ten, f);
        let (dinh, tg, mtd) = self.dang(&t);
        t.vung.iter().map(|v| {
            let vrm = self.nvk.khung.vrm_cua(v.xuong).map(|x| x.ten().to_string()).unwrap_or_default();
            let vd = chuan_bi_vung(&self.nvk, v);
            (vrm, do_mot_o_voi(&self.nvk, &vd, &mtd, &tg, &dinh, false))
        }).collect()
    }
}

/// V/V0 của ô `vrm` (neck/head) trong kết quả `do_o`.
pub fn v_cua(kq: &[(String, ChiSo)], vrm: &str) -> f32 {
    kq.iter().find(|(t, _)| t == vrm).map(|(_, c)| c.v_v0).unwrap_or(f32::NAN)
}
