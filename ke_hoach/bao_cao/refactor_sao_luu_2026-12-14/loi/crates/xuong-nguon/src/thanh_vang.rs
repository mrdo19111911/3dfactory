//! Golden NGUON-3.1: `vang/nguon/trong_so.npz` — vc và w (2 kẹp × 20 ThamSo × {gia, antonia}) ≤ 1e-12.
//! Thiếu golden → BỎ QUA (XUONG_VANG_BAT_BUOC=1 → hỏng). Các hàm nạp dùng chung cho test của `may`, `tu_the_ncm`.

use super::*;
use crate::kieu::NcmNhanVat;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use xuong_npz::npz::Npz;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::so;

/// Nạp golden `nguon/<ca>`; thiếu → None (in "BỎ QUA").
pub(crate) fn nap_vang(ca: &str) -> Option<Vang> {
    let v = xuong_vang::nap::nap("nguon", ca).unwrap_or_else(|e| panic!("golden nguon/{ca}: {e}"));
    if v.is_none() {
        println!("BỎ QUA: thiếu golden nguon/{ca}");
    }
    v
}

/// Nhân vật giả `vao.gia.nv.*` đọc thẳng từ golden (không dùng `gia::ncm_gia`).
pub(crate) fn nv_gia(ca: &str) -> Arc<NcmNhanVat> {
    let p = xuong_vang::nap::duong_dan(&xuong_vang::nap::thu_muc_goc(), "nguon", ca.trim_end_matches(".npz"));
    let mut z = Npz::mo(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    Arc::new(crate::doc_ncm::doc_truong(&mut z, "vao.gia.nv.", ca).unwrap())
}

/// Gốc dự án (`SP4_GOC` hoặc 3 tầng trên crate).
pub(crate) fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

/// Antonia D (đường dẫn `vao.tep` của golden), nạp một lần cho cả crate test.
pub(crate) fn antonia(v: &Vang) -> Arc<NcmNhanVat> {
    static NV: OnceLock<Arc<NcmNhanVat>> = OnceLock::new();
    NV.get_or_init(|| {
        let tep = v.chuoi("vao.tep").unwrap()[0].clone();
        let p = goc_du_an().join(&tep);
        Arc::new(crate::doc_ncm::nap(&p).unwrap_or_else(|e| panic!("nạp {}: {e}", p.display())))
    })
    .clone()
}

/// Hàng i của mảng phẳng (R, c).
pub(crate) fn hang(a: &[f64], c: usize, i: usize) -> &[f64] {
    &a[i * c..(i + 1) * c]
}

/// ThamSo đủ mọi thanh/meta + kiểu theo tên, như sinh_nguon_hinh.py.
pub(crate) fn tham_so_tu(nv: &NcmNhanVat, v: &[f64], meta: &[f64], kieu: &str) -> ThamSo {
    assert_eq!(v.len(), nv.thanh.so_thanh(), "độ dài v");
    assert_eq!(meta.len(), nv.meta.ten.len(), "độ dài meta");
    let mut p = ThamSo { kieu: kieu.to_string(), ..ThamSo::default() };
    p.gia_tri = nv.thanh.ten.iter().cloned().zip(v.iter().copied()).collect();
    p.meta = nv.meta.ten.iter().cloned().zip(meta.iter().copied()).collect();
    p
}

fn so_mot(bc: &mut BaoCao, v: &Vang, ten: &str, nv: &NcmNhanVat) {
    let k = |s: &str| format!("vao.{ten}.bo.{s}");
    let (kk, ee) = (nv.thanh.so_thanh(), nv.meta.ten.len());
    let (bv, bm, kt) = (v.f64(&k("v")).unwrap(), v.f64(&k("meta")).unwrap(), v.chuoi(&k("kieu_ten")).unwrap());
    let kieu_so = v.i64(&k("kieu")).unwrap();
    let n = kt.len();
    assert_eq!((bv.len(), bm.len(), kieu_so.len()), (n * kk, n * ee, n), "{ten}: độ dài bộ");
    let (mut vc_all, mut w_all) = (Vec::new(), Vec::new());
    for kep in v.i64("vao.kep").unwrap().iter().map(|&x| x != 0) {
        for i in 0..n {
            let p = tham_so_tu(nv, hang(&bv, kk, i), hang(&bm, ee, i), &kt[i]);
            let (vv, mm, kieu) = giai_tham_so(nv, &p).unwrap();
            assert_eq!(kieu as i64, kieu_so[i], "{ten} bộ {i}: kiểu");
            vc_all.extend(gia_tri_cuoi(nv, &vv, &mm, kep).0);
            w_all.extend(trong_so_tham_so(nv, &p, kep).unwrap());
        }
    }
    let ng = Nguong::tuyet_doi(1e-12);
    bc.them(so::so_so(&format!("ra.{ten}.vc"), &vc_all, &v.f64(&format!("ra.{ten}.vc")).unwrap(), ng));
    bc.them(so::so_so(&format!("ra.{ten}.w"), &w_all, &v.f64(&format!("ra.{ten}.w")).unwrap(), ng));
}

#[test]
fn vang_trong_so() {
    let Some(v) = nap_vang("trong_so") else { return };
    let mut bc = BaoCao::moi("nguon/trong_so (thanh.rs)");
    so_mot(&mut bc, &v, "gia", &nv_gia("trong_so.npz"));
    so_mot(&mut bc, &v, "antonia", &antonia(&v));
    println!("{}", bc.bang());
    bc.kiem();
}
