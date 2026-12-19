//! VAI-1.9 đo tốc độ vải (release): `cargo bench -p xuong-pbd --bench pbd`.
//! In bảng theo cấu hình (bước con × vòng): giãn max/tb của dải 20 cm ghim 2 góc 600 khung (ca VAI-1.8)
//! và ms/khung của lưới 5k đỉnh (ghim 2 góc, không vật, trung bình 120 khung sau 30 khung khởi động);
//! rồi thời gian từng khâu của một lượt quét trên lưới 5k.

use std::hint::black_box;
use std::time::Instant;
use xuong_pbd::buoc::BoGiai;
use xuong_pbd::kieu::*;
use xuong_pbd::goi::Goi;
use xuong_pbd::{dung, gia, keo, nhan, so_do, tich_phan, uon, va_cham_vai};

const DT: f32 = 1.0 / 60.0;

fn ts(bc: u32, vong: u32, ck: u32) -> ThamSoVai {
    ThamSoVai { buoc_con: bc, vong, chu_ky_uon: ck, ..ThamSoVai::default() }
}

/// (giãn max, giãn tb max) của dải ghim 2 góc qua 600 khung.
fn gian_dai(t: &ThamSoVai) -> (f64, f64) {
    let (phang, tam) = gia::luoi_vuong(gia::DAI_SO_O, gia::DAI_CANH, Vec3::ZERO);
    let dinh: Vec<Vec3> = phang.iter().map(|p| Vec3::new(p.x - 0.1, 0.5 - p.z, 0.0)).collect();
    let (mut v, k, u) = dung::dung(&dinh, &tam, 0.2);
    let g = [0usize, gia::DAI_SO_O].map(|i| Ghim { dinh: i as u32, dich: dinh[i], mem: 0.0 }).to_vec();
    let mut bg = BoGiai::default();
    let (mut gmax, mut gtb) = (0.0f64, 0.0f64);
    for f in 0..600 {
        bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, t, DT).unwrap();
        let s = so_do::do_vai(&v, &k, t.trong_luc);
        if std::env::var("CHI_TIET").is_ok() && (s.gian_max > gmax || f % 100 == 0) {
            let (j, r) = k.iter().enumerate().max_by(|a, b| {
                let gi = |r: &RangBuocKeo| (v.x[r.a as usize] - v.x[r.b as usize]).length() / r.l0;
                gi(a.1).total_cmp(&gi(b.1))
            }).unwrap();
            println!("  khung {f}: gian max {:.3}% canh {j} ({},{})", s.gian_max * 100.0, r.a, r.b);
        }
        gmax = gmax.max(s.gian_max);
        gtb = gtb.max(s.gian_tb);
    }
    (gmax, gtb)
}

fn luoi_5k() -> (Vai, Vec<RangBuocKeo>, Vec<RangBuocUon>, Vec<Ghim>) {
    let (dinh, tam) = gia::luoi_5k();
    let (v, k, u) = dung::dung(&dinh, &tam, 0.2);
    let g = [0usize, 70].map(|i| Ghim { dinh: i as u32, dich: dinh[i], mem: 0.0 }).to_vec();
    (v, k, u, g)
}

/// ms/khung trên lưới 5k.
fn ms_5k(t: &ThamSoVai, so_luong: usize) -> f64 {
    let (mut v, k, u, g) = luoi_5k();
    let mut bg = if so_luong == 0 { BoGiai::default() } else { BoGiai::voi_so_luong(so_luong) };
    for _ in 0..30 {
        bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, t, DT).unwrap();
    }
    let n = 120;
    let t0 = Instant::now();
    for _ in 0..n {
        bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, t, DT).unwrap();
    }
    t0.elapsed().as_secs_f64() * 1e3 / n as f64
}

/// µs cho `lan` lần chạy `f`.
fn us(lan: u32, mut f: impl FnMut()) -> f64 {
    let t0 = Instant::now();
    for _ in 0..lan {
        f();
    }
    t0.elapsed().as_secs_f64() * 1e6 / lan as f64
}

/// Thời gian từng khâu (µs/lượt) trên lưới 5k ở trạng thái sau 30 khung mặc định.
fn khau() {
    let (mut v, k, u, g) = luoi_5k();
    let mut bg = BoGiai::default();
    let t = ThamSoVai::default();
    for _ in 0..30 {
        bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, &t, DT).unwrap();
    }
    let dtc = DT / t.buoc_con as f32;
    let mut x_cu = v.x.clone();
    let mut lk = vec![0.0f32; k.len()];
    let mut lu = vec![0.0f32; u.len()];
    let w = v.w.clone();
    let x0 = v.x.clone();
    let mut x = x0.clone();
    let n = 200;
    let a = us(n, || {
        for (r, l) in k.iter().zip(&mut lk) {
            keo::giai_keo(&mut x, &w, r, l, dtc);
        }
    });
    x.copy_from_slice(&x0);
    let b = us(n, || {
        for (r, l) in u.iter().zip(&mut lu) {
            uon::giai_uon_kep(&mut x, &w, r, l, dtc, uon::KEP_UON);
        }
    });
    let c = us(n, || {
        va_cham_vai::va_cham(&mut x, &x_cu, &w, &gia::KhongVat, t.day, t.ma_sat);
    });
    let d = us(n, || {
        tich_phan::du_doan(&mut v, t.trong_luc, t.tat_dan, dtc, &mut x_cu);
        tich_phan::cap_nhat_van_toc(&mut v, &x_cu, dtc);
    });
    let mut goi = Goi::default();
    goi.cap_nhat(&w, &k, &u, &g, dtc, dtc);
    let e = us(n, || goi.cap_nhat(&w, &k, &u, &g, dtc, dtc));
    let mut xa = x0.clone();
    let a2 = us(n, || {
        nhan::quet_keo(&mut xa[..], &goi.keo, &mut lk);
    });
    xa.copy_from_slice(&x0);
    let lu_a: Vec<_> = lu.iter().map(|l| std::sync::atomic::AtomicU32::new(l.to_bits())).collect();
    let mut dem = (0, 0);
    let b2 = us(n, || xuong_pbd::nhan_uon::quet_uon(&mut xa[..], &goi.uon, &lu_a, uon::KEP_UON, &mut dem));
    let f = us(n, || nhan::quet_neo(&mut xa[..], &goi.neo, &g));
    let co: Vec<usize> = goi.dau_uon.windows(2).map(|c| c[1] - c[0]).collect();
    println!("màu uốn: {} (tuần tự {}), cỡ {:?}", co.len(), goi.uon_tuan_tu, co);
    for so in [1usize, 2, 4, 8, 12] {
        println!("5k mặc định, {so} luồng: {:.3} ms/khung", ms_5k(&t, so));
    }
    black_box(&x);
    println!("khâu tham chiếu (µs/lượt, 5k): kéo {a:.1} ({} rb), uốn {b:.1} ({} rb), va chạm {c:.1}, tích phân {d:.1}", k.len(), u.len());
    println!("khâu nhân nhanh (µs/lượt): kéo {a2:.1}, uốn {b2:.1}, neo {f:.1} ({} neo), đóng gói/khung {e:.1}", goi.neo.len());
}

fn main() {
    let cau_hinh = std::env::args().skip(1).filter(|a| a.contains('x')).collect::<Vec<_>>();
    let ds: Vec<(u32, u32, u32)> = if cau_hinh.is_empty() {
        let d = ThamSoVai::default();
        vec![(d.buoc_con, d.vong, d.chu_ky_uon), (4, 8, 1), (32, 1, 1)]
    } else {
        cau_hinh
            .iter()
            .filter_map(|s| {
                let mut p = s.split('x').map(|v| v.parse().ok());
                Some((p.next()??, p.next()??, p.next().flatten().unwrap_or(1)))
            })
            .collect()
    };
    println!("bước con × vòng (chu kỳ uốn) | giãn max | giãn tb | ms/khung 5k");
    for (bc, vg, ck) in ds {
        let t = ts(bc, vg, ck);
        let (gm, gt) = gian_dai(&t);
        println!("{bc:>3} × {vg:<2} ({ck}) | {:>6.3} % | {:>6.3} % | {:>7.3}", gm * 100.0, gt * 100.0, ms_5k(&t, 0));
    }
    khau();
}
