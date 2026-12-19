//! Đo ms/khung của interface bước theo khung (`om_khung::OmSong`, `rong_khung::RongSong`, mảnh cứng `CungTheo`,
//! `ao_khung::AoChay`) trên 3 bộ chuẩn + thân A: `mac_nghi` → dựng (đo `moi`) → 120 khung một chuyển động liên tục
//! (nghỉ → tư thế 1 trong 60 khung → tư thế 2 trong 60 khung), một luồng như app. In trung vị + p95 từng phần. Chỉ là
//! số báo cáo, không ngưỡng; kiểm thêm `AoChay` trùng bit với gọi từng mảnh ở 3 khung đầu. Chạy:
//! `cargo test --release --offline -p xuong-vai --test do_ms_khung -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_that::{bam_dinh, than_bat_buoc};
use chung_vua::mac;
use std::time::Instant;
use xuong_kieu::kieu::TuThe;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::ao_khung::AoChay;
use xuong_vai::cung_theo::{CungTheo, ThamSoCung};
use xuong_vai::kieu::{LoaiManh, Vec3, KHOANG_HO};
use xuong_vai::mac_khung::DT;
use xuong_vai::mac_nghi::mac_nghi;
use xuong_vai::om_khung::OmSong;
use xuong_vai::rong_khung::RongSong;

const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];
const N_KHUNG: usize = 120;
const N_SO_BIT: usize = 3;

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

/// (trung vị, p95) ms.
fn tk(v: &[f64]) -> (f64, f64) {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    (q(0.5), q(0.95))
}

/// Tư thế khung f (1..=N_KHUNG) của chuyển động.
fn tu_the(nghi: &TuThe, a: &TuThe, b: &TuThe, f: usize) -> TuThe {
    if f <= 60 { khung_chuyen(nghi, a, f, 60) } else { khung_chuyen(a, b, f - 60, 60) }
}

#[test]
#[ignore = "đo ms/khung bước theo khung, 3 bộ thật"]
fn ms_khung_buoc_theo_khung() {
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    let (a, b) = (&t.tu_the[0].1, &t.tu_the[1].1);
    println!("chuyển động: nghỉ → {} → {} ({N_KHUNG} khung, dt {DT})", t.tu_the[0].0, t.tu_the[1].0);
    let tam = &t.nv.tam;
    for ten in BA_BO {
        let (bo, cao) = kho.nap(ten).unwrap_or_else(|e| panic!("nạp {ten}: {e}"));
        let (bo, _) = mac_nghi(bo, &than, &t.kc, cao);
        let loai = |l: LoaiManh| bo.manh.iter().enumerate().filter(move |(_, m)| m.loai == l);
        let t0 = Instant::now();
        let mut om: Vec<(usize, OmSong)> = loai(LoaiManh::Om).map(|(i, m)| (i, OmSong::moi(m, &than))).collect();
        let moi_om = ms(t0);
        let t0 = Instant::now();
        let mut rong: Vec<(usize, RongSong)> = loai(LoaiManh::Rong).map(|(i, m)| (i, RongSong::moi(m, &than))).collect();
        let moi_rong = ms(t0);
        let t0 = Instant::now();
        let kcn = KcLuoi::moi(than.dinh, than.tam);
        let cung: Vec<(usize, CungTheo)> = loai(LoaiManh::Cung).map(|(i, m)| (i, CungTheo::moi(&m.dinh, &m.tam, than.dinh, than.tam, &kcn, ThamSoCung::default()))).collect();
        let moi_cung = ms(t0);
        let t0 = Instant::now();
        let mut ao = AoChay::moi(&bo, &than);
        let moi_ao = ms(t0);
        for (_, r) in &rong {
            if let Some(l) = &r.loi { println!("  [{ten}] RONG lỗi: {l}"); }
        }
        let (mut tk_t, mut tm, mut mt, mut ra) = (t.tk.clone(), Vec::new(), Vec::new(), Vec::new());
        let mut so: [Vec<f64>; 6] = Default::default(); // thân+tk, KcLuoi, KcHop, ôm, rộng, cứng
        let can_kc = !rong.is_empty() || !cung.is_empty();
        for f in 1..=N_KHUNG {
            let tt = tu_the(&t.nghi, a, b, f);
            let c = Instant::now();
            than_va_ma_tran(&t.nv, &tt, &mut tm, &mut mt);
            tk_t.chuan_bi(&tm, tam, KHOANG_HO);
            so[0].push(ms(c));
            let c = Instant::now();
            let kcl = can_kc.then(|| KcLuoi::moi(&tm, tam));
            so[1].push(ms(c));
            let c = Instant::now();
            let kch = (!rong.is_empty()).then(|| KcHop::moi(&tm, tam, 1e-6));
            so[2].push(ms(c));
            let mut bam = vec![0u64; bo.manh.len()];
            let c = Instant::now();
            om.iter_mut().for_each(|(i, o)| bam[*i] = bam_dinh(o.buoc(&mt, &tm, tam, &tk_t), 0));
            so[3].push(ms(c));
            let c = Instant::now();
            rong.iter_mut().for_each(|(i, r)| bam[*i] = bam_dinh(r.buoc(&tm, tam, kcl.as_ref().unwrap(), kch.as_ref().unwrap(), DT), 0));
            so[4].push(ms(c));
            let c = Instant::now();
            cung.iter().for_each(|(i, x)| (x.dat(&tm, kcl.as_ref().unwrap() as &KcLuoi, &mut ra), bam[*i] = bam_dinh(&ra, 0)).1);
            so[5].push(ms(c));
            if f <= N_SO_BIT {
                let d: Vec<u64> = ao.buoc(&mt, &tm, tam, &tk_t, DT).into_iter().map(|x: &[Vec3]| bam_dinh(x, 0)).collect();
                assert_eq!(d, bam, "[{ten}] AoChay khác gọi từng mảnh ở khung {f}");
            }
        }
        let tong: Vec<f64> = (0..N_KHUNG).map(|f| so.iter().map(|v| v[f]).sum()).collect();
        let p = |v: &[f64]| { let (m, q) = tk(v); format!("{m:.2}/{q:.2}") };
        println!("[{ten}] mảnh Om/Rong/Cung {}/{}/{} | moi ms: ôm {moi_om:.0}, rộng {moi_rong:.0}, cứng {moi_cung:.0}, AoChay {moi_ao:.0}",
            om.len(), rong.len(), cung.len());
        println!("[{ten}] ms/khung trung vị/p95: thân+tk {} | KcLuoi {} | KcHop {} | ôm {} | rộng {} | cứng {} | TỔNG {}",
            p(&so[0]), p(&so[1]), p(&so[2]), p(&so[3]), p(&so[4]), p(&so[5]), p(&tong));
    }
}
