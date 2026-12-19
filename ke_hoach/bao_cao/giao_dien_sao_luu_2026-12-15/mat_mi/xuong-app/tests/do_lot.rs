//! Đồ lót mặc sẵn (`src/ghep/do_lot.rs`): vải cách da ≥ 0,5 mm, không giãn tam giác quá 2 lần ở 4 dáng; mặt nạ khi bị áo che.
//! Chạy độc lập (nạp tệp nguồn bằng `#[path]`, chưa cần nối vào `ghep/mod.rs`).
mod kieu {
    pub use xuong_ve::kieu::LuoiVe;
}
#[path = "../src/ghep/do_lot.rs"]
mod do_lot;

use do_lot::DoLot;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_kieu::kieu::{phap_tuyen, MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};
use xuong_ve::kieu::LuoiVe;

fn goc() -> PathBuf {
    r"D:\single-person-v4".into()
}

/// Thân với các thanh `(tên, số lần đầu thanh)`; kẹp tắt để vượt mức.
fn than(thanh: &[(&str, f32)]) -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    for (ten, p) in thanh {
        let ks: Vec<usize> = m.thanh().iter().enumerate().filter(|(_, t)| t.ten == *ten).map(|(k, _)| k).collect();
        assert!(!ks.is_empty(), "không có thanh {ten}");
        for k in ks {
            let dau = m.thanh()[k].lon_nhat;
            m.dat_thanh(k, p * dau);
        }
    }
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

fn dang() -> Vec<(&'static str, NhanVat)> {
    let chan = ["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"].map(|t| (t, 1.0));
    vec![
        ("goc", than(&[])),
        ("chan_dai_100", than(&chan)),
        ("hong_rong_200", than(&[("Hip wide", 2.0)])),
        ("nguc_to_200", than(&[("Breast big", 2.0)])),
    ]
}

/// Khoảng cách có dấu nhỏ nhất của đỉnh vải tới da (dọc pháp tuyến mặt gần nhất), độc lập với cách buộc.
fn kc_nho_nhat(l: &LuoiVe, nv: &NhanVat) -> f32 {
    let kc = KcLuoi::moi(&nv.dinh, &nv.tam);
    let mut ph = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut ph);
    l.vi_tri
        .iter()
        .map(|p| {
            let (_, ti) = kc.diem_gan(*p);
            let t = nv.tam[ti as usize].map(|i| i as usize);
            let (q, w) = diem_gan_tam_giac(*p, nv.dinh[t[0]], nv.dinh[t[1]], nv.dinh[t[2]]);
            let n = (ph[t[0]] * w.x + ph[t[1]] * w.y + ph[t[2]] * w.z).normalize();
            (*p - q).dot(n)
        })
        .fold(f32::MAX, f32::min)
}

fn canh_dai_nhat(l: &LuoiVe, r: &LuoiVe) -> f32 {
    let mut m = 0.0f32;
    for (a, b) in l.tam.iter().zip(&r.tam) {
        for k in 0..3 {
            let d = |x: &LuoiVe, t: &[u32; 3]| x.vi_tri[t[k] as usize].distance(x.vi_tri[t[(k + 1) % 3] as usize]);
            m = m.max(d(l, a) / d(r, b).max(1e-6));
        }
    }
    m
}

#[test]
fn ba_dang_cach_da_va_khong_gian() {
    let mut lot = DoLot::moi(goc());
    let ds = dang();
    let (nv0, mut ra) = (&ds[0].1, Vec::new());
    let (goc_l, _) = lot.mac(nv0, &nv0.dinh, &[], "").unwrap().expect("có lưới");
    for (ten, nv) in &ds {
        let (l, da) = lot.mac(nv, &nv.dinh, &[], "").unwrap().unwrap();
        let (kc, gian) = (kc_nho_nhat(&l, nv), canh_dai_nhat(&l, &goc_l));
        println!("DO_LOT {ten}: đỉnh {} tam {} kc_nhỏ_nhất {:.2} mm, cạnh giãn lớn nhất {:.2}", l.vi_tri.len(), l.tam.len(), kc * 1e3, gian);
        assert!(kc >= 0.0005, "{ten}: vải cách da {kc} m");
        assert!(gian <= 2.0, "{ten}: tam giác giãn {gian} lần");
        assert_eq!(da.so_dinh(), l.vi_tri.len());
        ra.push(l.tam.len());
    }
    assert!(ra.iter().all(|n| *n == ra[0]), "số tam giác không đổi theo dáng");
}

/// Áo ngoài giả: vỏ dời 1 cm theo pháp tuyến của lưới đồ lót, chỉ các đỉnh cao hơn `tu` (trục dài nhất = trục đứng).
fn vo(l: &LuoiVe, tu: f32, truc: usize) -> LuoiVe {
    let mut v = LuoiVe { vi_tri: l.vi_tri.iter().zip(&l.phap).map(|(p, n)| *p + *n * 0.01).collect(), tam: Vec::new(), ..Default::default() };
    v.tam = l.tam.iter().filter(|t| t.iter().all(|&i| l.vi_tri[i as usize][truc] > tu)).cloned().collect();
    v.phap = l.phap.clone();
    v
}

#[test]
fn mat_na_khi_ao_che() {
    let mut lot = DoLot::moi(goc());
    let nv = than(&[]);
    let (l, _) = lot.mac(&nv, &nv.dinh, &[], "").unwrap().unwrap();
    let (lo, hi) = l.vi_tri.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let e = hi - lo;
    let truc = if e.y > e.z { 1 } else { 2 };
    // áo che phần ngực (cao hơn giữa hai món): chỉ còn quần lót
    let giua = (lo[truc] + hi[truc]) * 0.5 + 0.02;
    let (nua, _) = lot.mac(&nv, &nv.dinh, &[vo(&l, giua, truc)], "ngực").unwrap().unwrap();
    let cao = nua.vi_tri.iter().map(|p| p[truc]).fold(f32::MIN, f32::max);
    println!("DO_LOT mặt nạ: {} → {} tam giác, cao nhất còn {:.3}", l.tam.len(), nua.tam.len(), cao);
    assert!(nua.tam.len() < l.tam.len() && !nua.tam.is_empty());
    assert!(cao < giua + 0.03, "phần dưới áo vẫn hiện, phần dưới bị che bỏ");
    // che hết: không còn món
    assert!(lot.mac(&nv, &nv.dinh, &[vo(&l, lo[truc] - 1.0, truc)], "het").unwrap().is_none());
}
