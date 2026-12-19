//! Tiện ích chung cho test golden của `xuong-dong-tac`: dựng khung từ golden, so THẾ GIỚI với `ra.cd.the_gioi.*`.
#![allow(dead_code)]

use xuong_dong::gia::khung_tu_nghi;
use xuong_dong_tac::kieu::*;
use xuong_vang::kieu::Vang;

pub fn nap(ca: &str) -> Option<Vang> {
    xuong_vang::nap::nap("dong", ca).unwrap()
}

/// Khung từ `<tien_to>khung.*` của golden (vd. "vao.").
pub fn khung_vang(v: &Vang, tien_to: &str) -> BoKhung {
    let g = |s: &str| format!("{tien_to}khung.{s}");
    let ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..ten.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64(&g("dai")).unwrap();
    let vt = v.chuoi(&g("vrm_ten")).unwrap();
    let vx = v.i64(&g("vrm_xuong")).unwrap();
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).filter_map(|(t, &i)| Some((TenVrm::tu_ten(t)?, i as usize))).collect();
    khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap()
}

/// Lệch (vị trí m, hướng rad) giữa `cd` của Rust và golden `<tien_to>the_gioi.{dau,duoi,xoay}`, khung [f0, f0+F).
pub fn lech_the_gioi(k: &BoKhung, cd: &ChuyenDong, v: &Vang, tien_to: &str) -> (f64, f64) {
    let g = |s: &str| v.f64(&format!("{tien_to}the_gioi.{s}")).unwrap();
    let (dau, duoi, xo) = (g("dau"), g("duoi"), g("xoay"));
    let b = k.so_xuong();
    let (mut mp, mut mh): (f64, f64) = (0.0, 0.0);
    for f in 0..cd.so_khung {
        let w = the_gioi_d(k, cd, f);
        for i in 0..b {
            let o = f * b + i;
            let p = w[i].w_axis.truncate();
            let r = M3::from_mat4(w[i]);
            mp = mp.max((p - V3::from_slice(&dau[3 * o..])).length());
            mp = mp.max((p + r.y_axis * k.xuong[i].dai as f64 - V3::from_slice(&duoi[3 * o..])).length());
            for j in 0..3 {
                let gg = V3::new(xo[9 * o + j], xo[9 * o + 3 + j], xo[9 * o + 6 + j]);
                mh = mh.max(r.col(j).cross(gg).length().atan2(r.col(j).dot(gg)));
            }
        }
    }
    (mp, mh)
}

/// Đọc số từ chuỗi JSON phẳng.
pub fn json(s: &str, k: &str) -> Option<String> {
    let i = s.find(&format!("\"{k}\":"))? + k.len() + 3;
    Some(s[i..].split([',', '}']).next()?.trim().to_string())
}
