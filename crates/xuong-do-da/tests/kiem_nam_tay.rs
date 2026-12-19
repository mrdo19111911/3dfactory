//! KIỂM ĐỘC LẬP đợt 12 (người kiểm): nắm tay — chẩn đoán (A) và ứng viên `nam_tay_vat_ly` (B). Chỉ ĐO/in số.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_nam_tay -- --nocapture --test-threads=1`
#![allow(dead_code)]

mod chung_cong;
#[path = "nam_tay_vat_ly/ban_kinh.rs"]
mod ban_kinh;
#[path = "nam_tay_vat_ly/capsule.rs"]
mod capsule;
#[path = "nam_tay_vat_ly/da_phat.rs"]
mod da_phat;
#[path = "nam_tay_vat_ly/goc_bang.rs"]
mod goc_bang;
#[path = "nam_tay_vat_ly/tim_kiem.rs"]
mod tim_kiem;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "nam_tay_vat_ly/do_bang.rs"]
mod do_bang;
#[path = "nam_tay_vat_ly/tim.rs"]
mod tim;

#[path = "kiem_nam_tay/e1.rs"]
mod e1;

use std::collections::{BTreeMap, HashSet};

use capsule::{ho_cap, ho_cap_bk, TEN_CAP};
use chung_cong::antonia;
use ctx::{doan_xuong, kc_doan_diem, Ca};
use tim::{ung_vien, Goc, Tay};
use xuong_do_da::cong::do_mot_o;
use xuong_do_da::kieu::CapCong;
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::CauHinhNgon;

fn moi(ch: &CauHinhNgon) -> Ca {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    moi_cu(&nvp, ch)
}

/// Dựng `Ca` với tư thế `nam_tay` CŨ (đợt 13 đổi mặc định; bộ kiểm này viết cho tư thế cũ).
fn moi_cu(nvp: &NhanVat, ch: &CauHinhNgon) -> Ca {
    xuong_do_da::tu_the_chuan::voi_nam_tay_cu(|| Ca::moi(nvp, ch))
}

/// Bán kính theo phân vị `p` (cùng cách chọn đỉnh như `Ca::do_ban_kinh`).
fn bk_phan_vi(ca: &Ca, p: f64) -> Vec<f64> {
    let (nv, k) = (&ca.nv, &ca.nv.khung);
    let da = nv.da.as_ref().unwrap();
    let mut ds: Vec<Vec<f64>> = vec![Vec::new(); k.so_xuong()];
    for v in 0..nv.dinh.len() {
        let mut m: Vec<(usize, f32)> = Vec::new();
        let (xs, ws) = da.hang(v);
        for (&b, &w) in xs.iter().zip(ws) {
            if let Some(c) = ca.chinh[b as usize].filter(|&c| ca.ben[c] < 2 && (1..6).contains(&ca.chuoi[c])) {
                match m.iter_mut().find(|e| e.0 == c) { Some(e) => e.1 += w, None => m.push((c, w)) }
            }
        }
        if let Some(&(c, _)) = m.iter().find(|e| e.1 >= 0.6) {
            let (a, b) = doan_xuong(&k.xuong[c].nghi, k.xuong[c].dai);
            let (d, t) = kc_doan_diem(nv.dinh[v].as_dvec3(), a, b);
            if t > 0.02 && t < 0.98 { ds[c].push(d) }
        }
    }
    ds.iter_mut().map(|d| { d.sort_by(|a, b| a.total_cmp(b)); if d.is_empty() { f64::NAN } else { d[((d.len() - 1) as f64 * p) as usize] } }).collect()
}

fn in_ho(ten: &str, h: &[f64; 8]) {
    let v: Vec<String> = TEN_CAP.iter().zip(h).map(|(t, x)| format!("{t} {:+.1}", x * 1e3)).collect();
    println!("    {ten:<22}: {}", v.join(" | "));
}

#[test]
fn kiem_a_do_nhay_ban_kinh() {
    let mut ca = moi(&CauHinhNgon::default());
    let tg = ca.dang(&ca.tt_nam).tg;
    let nghi: Vec<Mat4> = ca.nv.khung.xuong.iter().map(|x| x.nghi).collect();
    let goc = ca.bk.clone();
    let k = &ca.nv.khung;
    let r: Vec<String> = ca.dai[0][1].iter().map(|&b| format!("{:.1}", goc[b] * 1e3)).collect();
    println!("A1 bán kính cái (3 đốt) trung vị mm {r:?}; dài xương mm {:?}", ca.dai[0][1].iter().map(|&b| (k.xuong[b].dai * 1e3).round()).collect::<Vec<_>>());
    let cac: Vec<(&str, Vec<f64>)> = vec![
        ("trung vị ×1 (cổng)", goc.clone()), ("×0,85", goc.iter().map(|x| x * 0.85).collect()), ("×0,7", goc.iter().map(|x| x * 0.7).collect()),
        ("phân vị 25%", bk_phan_vi(&ca, 0.25)), ("phân vị 10%", bk_phan_vi(&ca, 0.10)), ("phân vị 75%", bk_phan_vi(&ca, 0.75)),
        ("×0,5", goc.iter().map(|x| x * 0.5).collect()),
    ];
    for (ten, bk) in cac {
        ca.bk = bk;
        let r: Vec<String> = ca.dai[0][1].iter().map(|&b| format!("{:.1}", ca.bk[b] * 1e3)).collect();
        println!("  [{ten}] bk cái {r:?}");
        in_ho(&format!("nghỉ"), &ho_cap(&ca, &nghi, 0));
        in_ho(&format!("nắm cổng"), &ho_cap(&ca, &tg, 0));
    }
}

#[test]
fn kiem_a_lat_o_dem_lap() {
    for (ten, ch) in [("TẮT", CauHinhNgon::default()), ("GOC_GON", CauHinhNgon::GOC_GON)] {
        let ca = moi(&ch);
        let d = ca.dang(&ca.tt_nam);
        let r = ca.lat_o(&d);
        let k = &ca.nv.khung;
        println!("A2 [{ten}]");
        for s in 0..2u8 {
            let tay_set: HashSet<u32> = ca.tam_tay[s as usize].iter().copied().collect();
            let mut dem: BTreeMap<[u32; 3], usize> = BTreeMap::new();
            let mut goc: Vec<HashSet<[u32; 3]>> = Vec::new();
            let mut tong = 0;
            for ((tenô, b, n, l), (_, _, vd)) in r.iter().zip(&ca.o).filter(|(x, _)| x.1 == s) {
                tong += l.len();
                for t in l { *dem.entry(*t).or_default() += 1 }
                let i = vd.vung.xuong;
                let cha = k.xuong[i].cha.map(|c| k.xuong[c].dai).unwrap_or(0.0);
                if tenô.contains(".01.") && !tenô.contains("thumb") { goc.push(l.iter().copied().collect()) }
                if tenô.contains(".01.") {
                    println!("    tay {s} ô {tenô}: R {:.1} mm (= max(dài {:.1}, dài cha {:.1})) nhóm {n}/{} tam giác tay ({:.0}%) lật {}",
                             vd.ban_kinh * 1e3, k.xuong[i].dai * 1e3, cha * 1e3, tay_set.len(), 100.0 * *n as f64 / tay_set.len() as f64, l.len());
                }
            }
            let hop: HashSet<_> = goc.iter().flatten().copied().collect();
            let giao = hop.iter().filter(|t| goc.iter().all(|g| g.contains(*t))).count();
            let mut hist: BTreeMap<usize, usize> = BTreeMap::new();
            for v in dem.values() { *hist.entry(*v).or_default() += 1 }
            println!("    tay {s}: Σ lật theo ô {tong}; lật THỰC (hợp 15 ô) {}; 4 ô gốc ngón: hợp {} giao {giao}; số ô đếm mỗi tam giác lật (số ô→số tam giác) {hist:?}",
                     dem.len(), hop.len());
        }
    }
}

