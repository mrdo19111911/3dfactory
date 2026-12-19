//! Golden NGUON-3.3: `vang/nguon/tu_the.npz` — lưới nghỉ (dựng lại bằng MayHinh), khớp, G (T,B,3,4), đỉnh sau LBS
//! ≤ 1e-9 cho gia (5 tư thế) và antonia (5 ngẫu nhiên + chữ T của `tham_so_makima_chu_T.json`); bước 7 trọn gói
//! (`MayHinh::luoi_py` ép f32) so `luoi_chu_T_f32`. Đo `dat_tu_the` Antonia (`--ignored do_`): ≤ 25 ms.

use super::*;
use crate::kieu::{MayHinh, NcmNhanVat};
use crate::thanh::vang::{antonia, goc_du_an, nap_vang, nv_gia, tham_so_tu};
use std::sync::Arc;
use std::time::Instant;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::{nguong, so};

fn phang(v: &[DVec3]) -> Vec<f64> {
    v.iter().flat_map(|p| p.to_array()).collect()
}

fn dvec3(a: &[f64]) -> Vec<DVec3> {
    a.as_chunks::<3>().0.iter().map(|c| DVec3::from_array(*c)).collect()
}

/// So lưới nghỉ / khớp / G / đỉnh (mọi tư thế `vao.<ten>.goc`) của một nhân vật.
fn so_ca(bc: &mut BaoCao, v: &Vang, ten: &str, may: &MayHinh) {
    let r = |s: &str| format!("ra.{ten}.{s}");
    let ng = Nguong::tuyet_doi(nguong::F64_CHAT);
    let x = may.nv().xuong.as_ref().unwrap();
    // Lưới nghỉ dựng lại bằng MayHinh so golden; các bước sau dùng lưới golden để thử riêng khop/fk/lbs.
    bc.them(so::so_so(&r("luoi_nghi"), &phang(may.luoi_nghi_py_ref()), &v.f64(&r("luoi_nghi")).unwrap(), ng));
    let nghi = dvec3(&v.f64(&r("luoi_nghi")).unwrap());
    let c = khop_tu_luoi(x, &nghi);
    bc.them(so::so_so(&r("khop"), &phang(&c), &v.f64(&r("khop")).unwrap(), ng));
    let goc = dvec3(&v.f64(&format!("vao.{ten}.goc")).unwrap());
    let b = x.so_xuong();
    assert_eq!(goc.len() % b.max(1), 0, "{ten}: độ dài góc");
    let (mut g_all, mut y_all) = (Vec::new(), Vec::new());
    for gt in goc.chunks(b) {
        let g = fk(x, &c, gt).unwrap();
        for a in &g {
            let m = a.matrix3;
            for i in 0..3 {
                g_all.extend([m.x_axis[i], m.y_axis[i], m.z_axis[i], a.translation[i]]);
            }
        }
        let y = lbs(x, &g, &nghi);
        assert_eq!(y, dat_tu_the(x, &nghi, gt).unwrap(), "{ten}: dat_tu_the = lbs∘fk∘khop");
        y_all.extend(phang(&y));
    }
    bc.them(so::so_so(&r("G"), &g_all, &v.f64(&r("G")).unwrap(), ng));
    bc.them(so::so_so(&r("dinh"), &y_all, &v.f64(&r("dinh")).unwrap(), ng));
}

fn may_gia(v: &Vang) -> MayHinh {
    let nv = nv_gia("tu_the.npz");
    let kieu = v.i64("vao.gia.bo.kieu").unwrap()[0] as usize;
    let ten_kieu = if kieu == nv.kieu_mac_dinh { String::new() } else { nv.kieu_ten[kieu].clone() };
    let p = tham_so_tu(&nv, &v.f64("vao.gia.bo.v").unwrap(), &v.f64("vao.gia.bo.meta").unwrap(), &ten_kieu);
    let mut may = MayHinh::moi(nv);
    may.dat_kep(v.i64("vao.gia.bo.kep").unwrap()[0] != 0);
    may.dat_tham_so(&p).unwrap();
    may
}

/// Máy Antonia đặt bằng chính file json chữ T (vao.tep_chu_T).
fn may_chu_t(v: &Vang, nv: Arc<NcmNhanVat>) -> MayHinh {
    let tep = goc_du_an().join(&v.chuoi("vao.tep_chu_T").unwrap()[0]);
    let p = crate::tham_so::nap(&tep).unwrap_or_else(|e| panic!("{}: {e}", tep.display()));
    let mut may = MayHinh::moi(nv);
    may.dat_tham_so(&p).unwrap();
    may
}

#[test]
fn vang_tu_the() {
    let Some(v) = nap_vang("tu_the") else { return };
    let mut bc = BaoCao::moi("nguon/tu_the (khop.rs, tu_the_ncm.rs)");
    so_ca(&mut bc, &v, "gia", &may_gia(&v));
    let may = may_chu_t(&v, antonia(&v));
    assert_eq!(may.kep(), v.i64("vao.antonia.bo.kep").unwrap()[0] != 0);
    let ng = Nguong::tuyet_doi(nguong::F64_CHAT);
    bc.them(so::so_so("vao.antonia.bo.v (json)", may.v(), &v.f64("vao.antonia.bo.v").unwrap(), ng));
    so_ca(&mut bc, &v, "antonia", &may);
    // Góc chữ T của json = tư thế cuối của vao.antonia.goc; ti_le/tinh_tien = vao.antonia.*.
    let goc = v.f64("vao.antonia.goc").unwrap();
    let b3 = 3 * may.goc().len();
    bc.them(so::so_so("goc chữ T (json)", &phang(may.goc()), &goc[goc.len() - b3..], ng));
    bc.them(so::so_so("ti_le", &[may.ti_le], &v.f64("vao.antonia.ti_le").unwrap(), ng));
    bc.them(so::so_so("tinh_tien", &may.tinh_tien.to_array(), &v.f64("vao.antonia.tinh_tien").unwrap(), ng));
    // Bước 4–7 trọn gói, ép f32 như MayNumpy.luoi().
    let f32s: Vec<f32> = may.luoi_py(true, true).iter().flat_map(|p| p.as_vec3().to_array()).collect();
    let ng32 = Nguong::tuyet_doi(nguong::F32_DON);
    bc.them(so::so_f32("ra.antonia.luoi_chu_T_f32", &f32s, &v.f32("ra.antonia.luoi_chu_T_f32").unwrap(), ng32));
    println!("{}", bc.bang());
    bc.kiem();
}

/// `cargo test -p xuong-nguon --release -- --ignored do_` — dat_tu_the Antonia ≤ 25 ms.
#[test]
#[ignore]
fn do_tu_the_antonia() {
    let Some(v) = nap_vang("tu_the") else { return };
    let may = may_chu_t(&v, antonia(&v));
    let x = may.nv().xuong.as_ref().unwrap();
    let mut tot = f64::MAX;
    for _ in 0..10 {
        let t = Instant::now();
        let y = dat_tu_the(x, may.luoi_nghi_py_ref(), may.goc()).unwrap();
        tot = tot.min(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(y.len(), x.n_dinh());
    }
    println!("do_tu_the_antonia: dat_tu_the (khớp + FK + LBS, N = {}) tốt nhất {tot:.2} ms (≤ 25)", x.n_dinh());
    assert!(tot <= 25.0);
}
