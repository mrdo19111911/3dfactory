//! Ca đo trên Antonia (dáng gốc, hoặc co giãn đều quanh một điểm): dựng vùng môi qua `dung_moi`, trộn đúng đường
//! `xuong_mat::tron` (hình sửa) + vùng hàm THẬT (MAT-5.7, `VungHam` trộn qua `tron` ở jawOpen = hệ số; LBS quanh
//! bản lề nên jawOpen 0,5 là quay nửa góc, không phải nửa trường).
//!
//! CẤU HÌNH CÓ RĂNG (2026-12-11, theo lời 5.6/5.7): lưới nghỉ ĐÃ GỠ cặp môi cài sẵn (`nap_moi`), nhóm da + răng
//! (`LoaiBe::Rang`) + lưỡi (`LoaiBe::Luoi`) như `nap_ham`, nên vùng hàm tìm được răng và góc há thật (~23,26°).
//! Phép đo môi dùng `tam_da` (chỉ da), KHÔNG dùng `nv.tam` (gồm răng/lưỡi).

use crate::nap_moi;
use xuong_kieu::kieu::{LoaiBe, NhanVat, NhomLuoi, Vec3};
use xuong_mat::kieu::{KhopRigify, Muc, NutArkit, RaVung, VaoVung};
use xuong_mat::tron::tron;
use xuong_mat_vung::ham::{dung_ham, VungHam};
use xuong_mat_vung::ham_kieu::ThamSoHam;
use xuong_mat_vung::moi::{dung_moi, VungMoi};
use xuong_mat_vung::moi_kieu::{HinhMoi, ThamSoMoi};
use NutArkit::*;

pub struct Ca {
    pub nv: NhanVat,
    /// Tam giác da (đứng đầu `nv.tam`).
    pub tam_da: Vec<[u32; 3]>,
    pub ra: RaVung,
    pub h: HinhMoi,
    /// Vùng hàm thật đã dựng (trộn riêng ở hệ số jaw).
    pub ra_ham: RaVung,
    /// Thời gian dựng vùng môi (ms).
    pub ms_dung: f64,
}

/// Thêm nhóm da / răng / lưỡi vào `nv` (tam giác da giữ đứng đầu).
fn them_rang(nv: &mut NhanVat) -> Option<()> {
    let (rang, luoi) = nap_moi::rang_va_luoi()?;
    let so_da = nv.tam.len() as u32;
    nv.tam.extend(rang);
    let so_rang = nv.tam.len() as u32;
    nv.tam.extend(luoi);
    nv.nhom = vec![
        NhomLuoi { tam: 0..so_da, vat_lieu: 0, loai: LoaiBe::Da },
        NhomLuoi { tam: so_da..so_rang, vat_lieu: 1, loai: LoaiBe::Rang },
        NhomLuoi { tam: so_rang..nv.tam.len() as u32, vat_lieu: 1, loai: LoaiBe::Luoi },
    ];
    Some(())
}

/// Nạp Antonia (có răng), co giãn đều `k` quanh `tam` (đỉnh và độ lệch khớp), dựng vùng môi. Thiếu dữ liệu → None.
pub fn dung(k: f32, tam: Vec3) -> Option<Ca> {
    let du = nap_moi::nap()?;
    let mut nv = du.nv.clone();
    let tam_da = nv.tam.clone();
    them_rang(&mut nv)?;
    nv.dinh.iter_mut().for_each(|p| *p = tam + (*p - tam) * k);
    let mut khop = KhopRigify::default();
    for (t, kd) in du.khop.ten.iter().zip(&du.khop.khop) {
        khop.them(t, xuong_kieu::kieu::KhopDinh { lech: kd.lech * k, ..kd.clone() });
    }
    let vao = VaoVung { luoi: &nv, nen_goc: &nv.dinh, l3: &[], nhom: &du.nhom, khop: &khop, muc: Muc::Phim };
    let t0 = std::time::Instant::now();
    let (ra, h) = dung_moi(&vao, &ThamSoMoi::default()).expect("dựng vùng môi");
    let ms_dung = t0.elapsed().as_secs_f64() * 1e3;
    let ra_ham = dung_ham(&vao, &ThamSoHam::default()).expect("vùng hàm thật").0;
    Some(Ca { nv, tam_da, ra, h, ra_ham, ms_dung })
}

impl Ca {
    pub fn nen(&self) -> &[Vec3] {
        &self.nv.dinh
    }

    /// Lưới sau trộn núm `ws` (qua `tron`) + vùng hàm thật ở các núm hàm của `ws` (qua `tron`; jawOpen theo `jaw`).
    pub fn ap_kieu(&self, ws: &[(NutArkit, f32)], jaw: f32) -> Vec<Vec3> {
        let mut w = [0.0f32; 52];
        ws.iter().for_each(|(n, v)| w[n.chi_so()] = *v);
        let mut out = vec![Vec3::ZERO; self.nen().len()];
        tron(&[&VungMoi], std::slice::from_ref(&self.ra), &w, self.nen(), &mut out);
        let mut wj = [0.0f32; 52];
        wj[JawOpen.chi_so()] = jaw;
        for &(n, v) in ws.iter().filter(|x| matches!(x.0, JawLeft | JawRight | JawForward)) {
            wj[n.chi_so()] = v;
        }
        if wj.iter().any(|&x| x != 0.0) {
            let mut hj = vec![Vec3::ZERO; out.len()];
            tron(&[&VungHam], std::slice::from_ref(&self.ra_ham), &wj, self.nen(), &mut hj);
            out.iter_mut().zip(hj.iter().zip(self.nen())).for_each(|(o, (a, b))| *o += *a - *b);
        }
        out
    }

    /// Lưới sau trộn đầy đủ. Núm hàm trong `ws` (jawOpen/Left/Right/Forward) cũng cộng trường hàm cùng hệ số.
    pub fn ap(&self, ws: &[(NutArkit, f32)]) -> Vec<Vec3> {
        let jaw = ws.iter().filter(|x| x.0 == JawOpen).map(|x| x.1).sum();
        self.ap_kieu(ws, jaw)
    }

    /// Dáng đo của một núm ở hệ số `w` (Close: jawOpen = 1 + mouthClose = w).
    pub fn dang(&self, n: NutArkit, w: f32) -> Vec<Vec3> {
        if n == MouthClose { self.ap(&[(JawOpen, 1.0), (MouthClose, w)]) } else { self.ap(&[(n, w)]) }
    }

    /// Delta riêng của núm ở w = 1 (Close: riêng hình sửa jawOpen × mouthClose, không gồm hàm).
    pub fn delta(&self, n: NutArkit) -> Vec<Vec3> {
        let p = if n == MouthClose { self.ap_kieu(&[(JawOpen, 1.0), (MouthClose, 1.0)], 0.0) } else { self.dang(n, 1.0) };
        p.iter().zip(self.nen()).map(|(a, b)| *a - *b).collect()
    }
}
