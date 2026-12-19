//! Dùng chung cho `tests/vung_ke.rs`, `tests/vung_ke_tro.rs`: Antonia #14+#18+#16 cắt k = 6, tư thế `nam_tay` của cổng, pháp tuyến đỉnh.
#![allow(dead_code)]
use crate::chung_cong::{antonia, lbs, vrm_cua_ten};
use xuong_do_da::cong::{cat::cat_nhan_vat, gan_tu_the};
use xuong_do_da::kieu::{ChiSo, VungKhop};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

pub fn nv_cong() -> NhanVat {
    cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap(), 6)
}

pub fn bit(c: &ChiSo) -> [u32; 9] {
    [c.v_v0, c.r_r0, c.canh_max, c.canh_min, c.loi_mm, c.lom_mm, c.lat as f32, c.xuyen_them as f32, (c.nep_moi + c.gian2 + c.bep05) as f32].map(f32::to_bits)
}

/// Pháp tuyến đỉnh theo tư thế `p` (cộng pháp tuyến mặt), quay ra xa `tam`.
pub fn phap_tuyen(nv: &NhanVat, p: &[Vec3], tam: Vec3) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; p.len()];
    for t in &nv.tam {
        let f = (p[t[1] as usize] - p[t[0] as usize]).cross(p[t[2] as usize] - p[t[0] as usize]);
        t.iter().for_each(|&v| n[v as usize] += f);
    }
    n.iter().zip(p).map(|(n, x)| { let n = n.normalize_or_zero(); if n.dot(*x - tam) < 0.0 { -n } else { n } }).collect()
}

pub struct Ca { pub nv: NhanVat, pub p: Vec<Vec3>, pub tg: Vec<Mat4>, pub m: Vec<Mat4>, pub o: Vec<(String, VungKhop)> }

pub fn nam_tay() -> Ca {
    let nv = nv_cong();
    let (g, phu) = (lbs(&nv), xuong_phu::chuoi::mac_dinh());
    let t = bo_17(&nv).unwrap().into_iter().find(|t| t.ten == "nam_tay").unwrap();
    let (p, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
    let o = t.vung.iter().map(|v| (vrm_cua_ten(&nv.khung, &nv.khung.xuong[v.xuong].ten), v.clone())).collect();
    Ca { nv, p, tg, m, o }
}

