//! ĐO A + B (`ham_nhap`, mặc định BẬT từ 2026-12-12; KHÔNG chấm): so TẮT (vùng hàm cũ 2 xương) với BẬT.
//! (1) cấu hình test `ham_xuyen_that` (VungHam một mình): cặp xuyên mới > 0,1 mm theo loại; (2) cấu hình app
//! (VungHam + VungMoi): răng/lưỡi–da quanh miệng và da–da quanh miệng; (3) lệch "lưỡi cứng" theo đoạn, tỉ |dời y|,
//! khe/góc jawOpen, giãn cạnh, đối xứng L/R. Chạy:
//! `cargo test -p xuong-mat-vung --release --test ham_nhap_do -- --nocapture --ignored`
//! (tham số bật: biến môi trường `NHAP_HA` (mm), `NHAP_DEN`, `NHAP_GOC`, `NHAP_MEM`).

#[allow(dead_code)]
mod do_ham;
#[allow(dead_code)]
mod do_vung;
#[allow(dead_code)]
mod nap_ham;
#[path = "nap_moi/mod.rs"]
mod nap_moi;

use do_ham::{cung, mep};
use std::collections::{BTreeMap, HashSet};
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{Muc, NutArkit, RaVung, VaoVung};
use xuong_mat::tron::tron;
use xuong_mat_vung::ham::{dung_ham, VungHam};
use xuong_mat_vung::ham_kieu::ThamSoHam;
use xuong_mat_vung::moi::{dung_moi, VungMoi};
use xuong_mat_vung::moi_kieu::ThamSoMoi;
use NutArkit::*;

const LOAI: [&str; 5] = ["da", "dưới", "trên", "lưỡi", "nối"];
const NUM: [NutArkit; 4] = [JawOpen, JawForward, JawLeft, JawRight];

fn so(ten: &str, mac: f32) -> f32 {
    std::env::var(ten).ok().and_then(|s| s.parse().ok()).unwrap_or(mac)
}

fn ts_bat() -> ThamSoHam {
    let m = ThamSoHam::default();
    ThamSoHam { ha_tach: so("NHAP_HA", m.ha_tach * 1e3) * 1e-3, ha_tach_den: so("NHAP_DEN", m.ha_tach_den), luoi_goc: so("NHAP_GOC", m.luoi_goc), luoi_mem: so("NHAP_MEM", m.luoi_mem), ..m }
}

struct Du {
    dl: nap_ham::DuLieuHam,
    nen: Vec<Vec3>,
    loai: Vec<u8>,
    ra_moi: RaVung,
}

impl Du {
    fn vao(&self) -> VaoVung<'_> {
        VaoVung { luoi: &self.dl.du.nv, nen_goc: &self.nen, l3: &[], nhom: &self.dl.du.nhom, khop: &self.dl.du.khop, muc: Muc::Phim }
    }
    fn dang(&self, vung: &[&dyn xuong_mat::kieu::VungMat], ra: &[RaVung], ds: &[(NutArkit, f32)]) -> Vec<Vec3> {
        let mut w = [0.0f32; 52];
        ds.iter().for_each(|(n, k)| w[n.chi_so()] += *k);
        let mut out = vec![Vec3::ZERO; self.nen.len()];
        tron(vung, ra, &w, &self.nen, &mut out);
        out
    }
    /// Cặp mới > 0,1 mm trên tập tam giác `tg` (chỉ số vào lưới đầy đủ): (đếm theo loại, sâu max mm, tổng).
    fn cap(&self, bien: &[Vec3], tg: &[usize], nghi: &HashSet<(usize, usize)>) -> (BTreeMap<String, usize>, f32, usize) {
        let tam: Vec<[u32; 3]> = tg.iter().map(|&k| self.dl.du.nv.tam[k]).collect();
        let dong: Vec<bool> = bien.iter().zip(&self.nen).map(|(a, b)| a.distance(*b) > 1e-7).collect();
        let mut dem = BTreeMap::new();
        let (mut sau, mut tong) = (0.0f32, 0);
        for &(a, b) in do_vung::cap_cat(bien, &tam, &dong).difference(nghi) {
            let s = do_vung::do_sau(bien, tam[a], tam[b]) * 1e3;
            if s > 0.1 {
                let (x, y) = (self.loai[tg[a]].min(self.loai[tg[b]]), self.loai[tg[a]].max(self.loai[tg[b]]));
                *dem.entry(format!("{}–{}", LOAI[x as usize], LOAI[y as usize])).or_default() += 1;
                (sau, tong) = (sau.max(s), tong + 1);
            }
        }
        (dem, sau, tong)
    }
}

fn nap() -> Option<Du> {
    let dl = nap_ham::nap()?;
    let nen = dl.du.nv.dinh.clone();
    let mut manh = vec![0u8; nen.len()];
    for (k, ds) in [(1u8, &dl.duoi), (2, &dl.tren), (3, &dl.luoi)] {
        ds.iter().for_each(|&i| manh[i as usize] = k);
    }
    let tam = &dl.du.nv.tam;
    let loai = tam.iter().enumerate().map(|(k, t)| if k < dl.so_da { 0 } else if t.iter().all(|&i| manh[i as usize] == manh[t[0] as usize]) { manh[t[0] as usize] } else { 4 }).collect();
    let mut du = Du { dl, nen, loai, ra_moi: RaVung { xuong: vec![], da: Default::default(), bang: Default::default(), sua: vec![] } };
    du.ra_moi = dung_moi(&du.vao(), &ThamSoMoi::default()).expect("dựng môi").0;
    Some(du)
}

fn gian(nen: &[Vec3], bien: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    tam.iter().flat_map(|t| (0..3).map(move |k| (t[k] as usize, t[(k + 1) % 3] as usize))).map(|(a, b)| bien[a].distance(bien[b]) / nen[a].distance(nen[b]).max(1e-9)).fold(0.0, f32::max)
}

#[test]
#[ignore = "đo A+B (hàm nhập), không chấm; chạy tay bằng --release --test ham_nhap_do -- --ignored"]
fn nhap_a_b() {
    let Some(du) = nap() else { return };
    let (n, so_da, nen) = (du.nen.len(), du.dl.so_da, &du.nen);
    let tat_ca: Vec<usize> = (0..du.dl.du.nv.tam.len()).collect();
    let nghi_tat = do_vung::cap_cat(nen, &du.dl.du.nv.tam, &vec![true; n]);
    let (u_tren, u_duoi) = (mep(nen, &du.dl.tren, true) as usize, mep(nen, &du.dl.duoi, false) as usize);
    let tam_mieng = 0.5 * (nen[u_tren] + nen[u_duoi]);
    let quanh: Vec<usize> = tat_ca.iter().copied().filter(|&k| k >= so_da || du.dl.du.nv.tam[k].iter().any(|&i| nen[i as usize].distance(tam_mieng) < 0.045)).collect();
    let tam_q: Vec<[u32; 3]> = quanh.iter().map(|&k| du.dl.du.nv.tam[k]).collect();
    let nghi_q = do_vung::cap_cat(nen, &tam_q, &vec![true; n]);
    let (zl0, zl1) = du.dl.luoi.iter().fold((f32::MAX, f32::MIN), |(a, b), &i| (a.min(nen[i as usize].z), b.max(nen[i as usize].z)));
    let ts1 = ts_bat();
    println!("BẬT: ha_tach {:.2} mm, den {:.2}, luoi_goc {:.2}, luoi_mem {:.2}", ts1.ha_tach * 1e3, ts1.ha_tach_den, ts1.luoi_goc, ts1.luoi_mem);
    for (ten, ts) in [("TẮT", ThamSoHam { luoi_goc: 1.0, ha_tach: 0.0, ..Default::default() }), ("BẬT", ts1)] {
        let t0 = std::time::Instant::now();
        let (ra, h) = dung_ham(&du.vao(), &ts).expect("dựng hàm");
        println!("== {ten}: dựng vùng hàm {:.1} ms", t0.elapsed().as_secs_f64() * 1e3);
        let ras = [ra.clone(), du.ra_moi.clone()];
        let mot = |ds: &[(NutArkit, f32)]| du.dang(&[&VungHam], std::slice::from_ref(&ra), ds);
        let app = |ds: &[(NutArkit, f32)]| du.dang(&[&VungHam, &VungMoi], &ras, ds);
        for nut in NUM {
            for w in [0.05f32, 0.1, 0.25, 0.5, 0.75, 1.0] {
                let b = mot(&[(nut, w)]);
                let (dem, sau, tong) = du.cap(&b, &tat_ca, &nghi_tat);
                let d: Vec<Vec3> = b.iter().zip(nen).map(|(a, c)| *a - *c).collect();
                let c = cung(nen, &b, &du.dl.duoi);
                let mut lech = [0.0f64; 3];
                for &i in &du.dl.luoi {
                    let k = (((nen[i as usize].z - zl0) / (zl1 - zl0).max(1e-9) * 3.0) as usize).min(2);
                    lech[k] = lech[k].max((c.r * nen[i as usize].as_dvec3() + c.t - b[i as usize].as_dvec3()).length() * 1e3);
                }
                let dm = d[u_duoi];
                let ti = if nut == JawForward { dm.y.abs() / dm.z.max(1e-7) } else { dm.y.abs() / dm.x.abs().max(1e-7) };
                println!("{ten} {:<10} {w:.2} | test: {tong:>5} cặp sâu {sau:.3} {dem:?} | lưỡi lệch cứng gốc/thân/đầu {:.2}/{:.2}/{:.2} mm | mép dưới dời {:.2?} mm tỉ {ti:.3} | giãn {:.2}×",
                    nut.ten(), lech[0], lech[1], lech[2], dm * 1e3, gian(nen, &b, &du.dl.du.nv.tam[..so_da]));
                if w == 1.0 {
                    println!("DO nhap_{ten}_{}_cap={tong}", nut.ten());
                    println!("DO nhap_{ten}_{}_sau_mm={sau:.4} mm", nut.ten());
                    println!("DO nhap_{ten}_{}_ti_y={ti:.4}", nut.ten());
                }
            }
            let (mut tong_a, mut sau_a, mut dem_a) = (0usize, 0.0f32, BTreeMap::<String, usize>::new());
            for k in 0..=20 {
                let (dem, sau, tong) = du.cap(&app(&[(nut, k as f32 / 20.0)]), &quanh, &nghi_q);
                (tong_a, sau_a) = (tong_a.max(tong), sau_a.max(sau));
                dem.into_iter().for_each(|(k, v)| { let e = dem_a.entry(k).or_default(); *e = (*e).max(v) });
            }
            println!("{ten} APP {:<10} 21 mức: max {tong_a} cặp, sâu {sau_a:.3} mm, theo loại (max) {dem_a:?}", nut.ten());
            println!("DO nhap_{ten}_app_{}_cap={tong_a}", nut.ten());
            println!("DO nhap_{ten}_app_{}_sau_mm={sau_a:.4} mm", nut.ten());
        }
        let (mut t2, mut s2) = (0usize, 0.0f32);
        for k in 0..=10 {
            let (_, sau, tong) = du.cap(&app(&[(JawOpen, k as f32 / 10.0), (MouthClose, 1.0)]), &quanh, &nghi_q);
            (t2, s2) = (t2.max(tong), s2.max(sau));
        }
        println!("{ten} APP jawOpen+Close1: max {t2} cặp, sâu {s2:.3} mm");
        let b = mot(&[(JawOpen, 1.0)]);
        let khe = nen[u_tren].y - b[u_duoi].y;
        println!("{ten} jawOpen 1: khe răng cửa {:.3} mm, góc {:.3}°, bản lề {:.2?} mm", khe * 1e3, cung(nen, &b, &du.dl.duoi).truc_goc().1, h.ban_le * 1e3);
        let cap = do_vung::guong(nen, 5e-4);
        let (l, r) = (mot(&[(JawLeft, 1.0)]), mot(&[(JawRight, 1.0)]));
        let lech = (0..n).filter_map(|i| cap[i].map(|j| ((l[i] - nen[i]).distance({ let v = r[j] - nen[j]; Vec3::new(-v.x, v.y, v.z) })) * 1e3)).fold(0.0, f32::max);
        println!("{ten} đối xứng jawLeft/jawRight: lệch max {lech:.4} mm");
    }
}
