//! Golden NGUON-3.2: `vang/nguon/luoi_nghi.npz` — lưới nghỉ 20 bộ (kẹp = i chẵn) ≤ 1e-9 m:
//! gia đầy đủ 20 bộ; antonia 4 bộ đầy đủ + 2000 đỉnh mẫu × 20 bộ + tổng/chuẩn (≤ 1e-9·N) + max |toạ độ|.
//! Đo thời gian (`--release -- --ignored do_`): dat_thanh ≤ 1 ms, dat_tham_so ≤ 40 ms (Antonia).

use super::thu::{lech_max, NgauNhien};
use super::*;
use crate::thanh::vang::{antonia, hang, nap_vang, nv_gia, tham_so_tu};
use std::time::Instant;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::so;

/// Lưới nghỉ (phẳng) của 20 bộ `vao.<ten>.bo.*`.
fn luoi_cac_bo(v: &Vang, ten: &str, nv: &Arc<NcmNhanVat>) -> Vec<Vec<f64>> {
    let k = |s: &str| format!("vao.{ten}.bo.{s}");
    let (kk, ee) = (nv.thanh.so_thanh(), nv.meta.ten.len());
    let (bv, bm, kt) = (v.f64(&k("v")).unwrap(), v.f64(&k("meta")).unwrap(), v.chuoi(&k("kieu_ten")).unwrap());
    let kep = v.i64(&k("kep")).unwrap();
    assert_eq!((bv.len(), bm.len(), kep.len()), (kt.len() * kk, kt.len() * ee, kt.len()), "{ten}: độ dài bộ");
    (0..kt.len())
        .map(|i| {
            let mut may = MayHinh::moi(nv.clone());
            may.dat_kep(kep[i] != 0);
            may.dat_tham_so(&tham_so_tu(nv, hang(&bv, kk, i), hang(&bm, ee, i), &kt[i])).unwrap();
            may.luoi_nghi_py().iter().flat_map(|p| p.to_array()).collect()
        })
        .collect()
}

fn so_ca(bc: &mut BaoCao, v: &Vang, ten: &str, nv: &Arc<NcmNhanVat>) {
    let r = |s: &str| format!("ra.{ten}.{s}");
    let luoi = luoi_cac_bo(v, ten, nv);
    let n = nv.n_dinh();
    let ng = Nguong::tuyet_doi(xuong_vang::nguong::F64_CHAT);
    let day = v.f64(&r("day_du")).unwrap();
    let so_day = day.len() / (3 * n).max(1);
    let thuc: Vec<f64> = luoi[..so_day].concat();
    bc.them(so::so_so(&r("day_du"), &thuc, &day, ng));
    let mau: Vec<usize> = v.i64(&r("chi_so_mau")).unwrap().iter().map(|&i| i as usize).collect();
    let thuc: Vec<f64> = luoi.iter().flat_map(|l| mau.iter().flat_map(move |&i| l[3 * i..3 * i + 3].to_vec())).collect();
    bc.them(so::so_so(&r("mau"), &thuc, &v.f64(&r("mau")).unwrap(), ng));
    let tong: Vec<f64> = luoi.iter().flat_map(|l| (0..3).map(move |c| l.iter().skip(c).step_by(3).sum::<f64>())).collect();
    let chuan: Vec<f64> = luoi.iter().map(|l| l.iter().map(|x| x * x).sum::<f64>().sqrt()).collect();
    let max_abs: Vec<f64> = luoi.iter().map(|l| l.iter().fold(0.0, |m: f64, x| m.max(x.abs()))).collect();
    let ng_n = Nguong::tuyet_doi(1e-9 * n as f64);
    bc.them(so::so_so(&r("tong"), &tong, &v.f64(&r("tong")).unwrap(), ng_n));
    bc.them(so::so_so(&r("chuan"), &chuan, &v.f64(&r("chuan")).unwrap(), ng_n));
    bc.them(so::so_so(&r("max_abs"), &max_abs, &v.f64(&r("max_abs")).unwrap(), ng));
}

#[test]
fn vang_luoi_nghi() {
    let Some(v) = nap_vang("luoi_nghi") else { return };
    let mut bc = BaoCao::moi("nguon/luoi_nghi (may.rs)");
    so_ca(&mut bc, &v, "gia", &nv_gia("luoi_nghi.npz"));
    so_ca(&mut bc, &v, "antonia", &antonia(&v));
    println!("{}", bc.bang());
    bc.kiem();
}

/// `cargo test -p xuong-nguon --release -- --ignored do_` — dat_thanh ≤ 1 ms, dat_tham_so ≤ 40 ms.
#[test]
#[ignore]
fn do_may_antonia() {
    let Some(v) = nap_vang("luoi_nghi") else { return };
    let nv = antonia(&v);
    let p = tham_so_tu(&nv, hang(&v.f64("vao.antonia.bo.v").unwrap(), nv.thanh.so_thanh(), 1), &[], "");
    let mut may = MayHinh::moi(nv.clone());
    let mut tot = f64::MAX;
    for _ in 0..10 {
        let t = Instant::now();
        may.dat_tham_so(&p).unwrap();
        tot = tot.min(t.elapsed().as_secs_f64() * 1e3);
    }
    let (mut r, lan) = (NgauNhien(5), 2000);
    let mut thoi_gian: Vec<f64> = (0..lan)
        .map(|_| {
            let k = r.chon(nv.thanh.so_thanh());
            let t = Instant::now();
            may.dat_thanh(k, r.so());
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    let tb = thoi_gian.iter().sum::<f64>() / lan as f64;
    thoi_gian.sort_by(f64::total_cmp);
    let (p99, lon) = (thoi_gian[lan * 99 / 100], thoi_gian[lan - 1]);
    let mut moi = MayHinh::moi(nv);
    moi.dat_tham_so(&may.tham_so()).unwrap();
    let l = lech_max(may.luoi_nghi_py_ref(), moi.luoi_nghi_py_ref());
    println!(
        "do_may_antonia: dat_tham_so tốt nhất {tot:.2} ms (≤ 40); dat_thanh tb {tb:.4} ms, p99 {p99:.4} ms (≤ 1), max {lon:.3} ms; lệch {l:.2e}"
    );
    assert!(tot <= 40.0 && tb <= 1.0 && p99 <= 1.0, "quá ngưỡng thời gian");
}
