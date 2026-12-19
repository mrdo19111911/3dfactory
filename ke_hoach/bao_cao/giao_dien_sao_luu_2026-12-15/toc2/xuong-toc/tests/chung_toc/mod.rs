//! Tiện ích chung cho test TOC-3.4/3.5/3.1: chạy đường ống chân → cụm → chuỗi → da trên một lưới.
#![allow(dead_code)]

use xuong_toc::chan_toc::chan_va_do_sau;
use xuong_toc::cum_soi::{chia_cum, tom_cum};
use xuong_toc::da_toc::da_toc;
use xuong_toc::dung_chuoi::{bo_cum_suy_bien, dung_chuoi};
use xuong_toc::gia::TocGia;
use xuong_toc::kieu::*;

/// Thân giả: 3 xương (Head = 2).
pub const SO_XUONG_THAN: usize = 3;
pub const GOC: usize = 2;

pub struct KetQua {
    pub sau: Vec<f32>,
    pub nhan: Vec<u32>,
    pub cum: Vec<CumToc>,
    pub xuong: Vec<Xuong>,
    pub chuoi: Vec<Vec<usize>>,
    pub da: Da,
    /// Số cụm suy biến đã loại (`bo_cum_suy_bien`).
    pub bo_cum: usize,
}

pub fn kc_cau(g: &TocGia) -> Vec<f32> {
    g.luoi.dinh.iter().map(|p| p.distance(g.tam_dau) - g.r_dau).collect()
}

pub fn chay(t: &LuoiToc, kc: &[f32], so_cum: u32, so_dot: u32, seed: u64) -> KetQua {
    let (chan, sau) = chan_va_do_sau(t, kc, 0.005);
    let nhan = chia_cum(t, &sau, so_cum, seed);
    let mut cum = tom_cum(&nhan, &sau, &chan);
    let bo_cum = bo_cum_suy_bien(&t.dinh, &sau, &mut cum);
    let (xuong, chuoi) = dung_chuoi(&t.dinh, &sau, &cum, so_dot, GOC, SO_XUONG_THAN);
    let da = da_toc(t, &sau, &nhan, &cum, &chuoi, GOC);
    KetQua { sau, nhan, cum, xuong, chuoi, da, bo_cum }
}

/// Bit của mọi ma trận/độ dài xương + trọng số da (so lặp lại bit).
pub fn bit(k: &KetQua) -> Vec<u32> {
    let mut b: Vec<u32> = k.xuong.iter().flat_map(|x| x.nghi.to_cols_array().map(f32::to_bits).into_iter().chain([x.dai.to_bits()])).collect();
    b.extend(k.da.trong_so.iter().map(|w| w.to_bits()));
    b.extend(&k.da.xuong);
    b
}
