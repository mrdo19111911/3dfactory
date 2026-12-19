//! Chuẩn bị chung cho test mí / nhãn cầu trên Antonia: nạp, dựng hai vùng qua `VungMat::dung`, lấy dáng qua
//! `xuong_mat::tron` (đúng đường trộn), lưới quét hướng nhìn. Phép đo nằm ở `do_mat` / `do_vung`.

#![allow(dead_code)]

use crate::do_mat::MatDo;
use crate::nap_mat::{nap as nap_mat, DuLieuMat};
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{Muc, NutArkit, RaVung, TrongNut, VaoVung, VungMat};
use xuong_mat::tron::tron;
use xuong_mat_vung::{mi::VungMi, nhan_cau::VungNhanCau};
use NutArkit::*;

pub const VUNG: [&dyn VungMat; 2] = [&VungMi, &VungNhanCau];

pub struct Bo {
    pub du: DuLieuMat,
    pub nen: Vec<Vec3>,
    pub ra: Vec<RaVung>,
    /// Tam giác da (chỉ da, như lưới nguồn).
    pub tam_da: Vec<[u32; 3]>,
    /// Đỉnh lưới mắt từng bên (cầu + mống) và tâm cầu nghỉ (trọng tâm đỉnh mảnh cầu).
    pub dinh_mat: [Vec<u32>; 2],
    pub tam_mat: [Vec3; 2],
}

pub fn w(nut: &[(NutArkit, f32)]) -> TrongNut {
    let mut w = [0.0f32; 52];
    nut.iter().for_each(|(n, k)| w[n.chi_so()] += *k);
    w
}

impl Bo {
    pub fn nap() -> Option<Bo> {
        let du = nap_mat()?;
        let nen = du.du.nv.dinh.clone();
        let vao = VaoVung { luoi: &du.du.nv, nen_goc: &nen, l3: &[], nhom: &du.du.nhom, khop: &du.du.khop, muc: Muc::Phim };
        let ra: Vec<RaVung> = VUNG.iter().enumerate().map(|(k, v)| {
            let t0 = std::time::Instant::now();
            let r = v.dung(&vao).expect("dựng vùng");
            println!("dựng {:?}: {:.1} ms, {} xương, {} hình sửa", v.ten(), t0.elapsed().as_secs_f64() * 1e3, r.xuong.len(), r.sua.len());
            let kh = if k == 0 { "mi" } else { "nhan_cau" };
            println!("DO mat_dung_vung_{kh}_ms={:.1} ms", t0.elapsed().as_secs_f64() * 1e3);
            println!("DO mat_so_hinh_sua_{kh}={}", r.sua.len());
            if k == 0 {
                println!("DO mat_so_hinh_sua={}", r.sua.len());
            }
            r
        }).collect();
        let g = &du.du.nv.nhom[0];
        let tam_da = du.du.nv.tam[g.tam.start as usize..g.tam.end as usize].to_vec();
        let mut dinh_mat = [Vec::new(), Vec::new()];
        let g = &du.du.nv.nhom[1];
        for t in &du.du.nv.tam[g.tam.start as usize..g.tam.end as usize] {
            let b = usize::from(nen[t[0] as usize].x < 0.0);
            dinh_mat[b].extend_from_slice(t);
        }
        dinh_mat.iter_mut().for_each(|v| { v.sort_unstable(); v.dedup(); });
        let tam_mat = [0, 1].map(|b| {
            let mut v: Vec<u32> = du.cau[b].iter().flatten().copied().collect();
            v.sort_unstable();
            v.dedup();
            v.iter().map(|&i| nen[i as usize]).sum::<Vec3>() / v.len() as f32
        });
        Some(Bo { du, nen, ra, tam_da, dinh_mat, tam_mat })
    }

    /// Lưới sau trộn với các núm `nut`.
    pub fn dang(&self, nut: &[(NutArkit, f32)]) -> Vec<Vec3> {
        let mut out = vec![Vec3::ZERO; self.nen.len()];
        tron(&VUNG, &self.ra, &w(nut), &self.nen, &mut out);
        out
    }

    /// Mặt ngoài nhãn cầu bên `ben` trên lưới `dang`.
    pub fn mat_do(&self, dang: &[Vec3], ben: usize) -> MatDo {
        MatDo::moi(dang, &self.du.cau[ben])
    }
}

/// Núm mí / nhìn của một bên: [blink, squint, wide], [lên, xuống, ra, vào].
pub fn nut_ben(ben: usize) -> ([NutArkit; 3], [NutArkit; 4]) {
    if ben == 0 {
        ([EyeBlinkLeft, EyeSquintLeft, EyeWideLeft], [EyeLookUpLeft, EyeLookDownLeft, EyeLookOutLeft, EyeLookInLeft])
    } else {
        ([EyeBlinkRight, EyeSquintRight, EyeWideRight], [EyeLookUpRight, EyeLookDownRight, EyeLookOutRight, EyeLookInRight])
    }
}

/// Lưới hướng nhìn một bên: thẳng; 4 núm ở 0,5 và 1; 4 chéo (lên/xuống × ra/vào) ở (0,5; 0,5) và (1; 1).
pub fn huong_nhin(ben: usize) -> Vec<Vec<(NutArkit, f32)>> {
    let n = nut_ben(ben).1;
    let mut ds = vec![vec![]];
    for k in [0.5, 1.0] {
        ds.extend(n.iter().map(|&x| vec![(x, k)]));
        for (a, b) in [(0, 2), (0, 3), (1, 2), (1, 3)] {
            ds.push(vec![(n[a], k), (n[b], k)]);
        }
    }
    ds
}
