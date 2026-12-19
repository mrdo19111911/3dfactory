//! Chẩn đoán (`#[ignore]`): mảnh ôm cách thân 10–19 cm sau vừa dáng? In hộp bao + phân bố kc có dấu tới thân
//! (p5/p50/p95/max) ở 3 mốc (GLB gốc, sau co giãn chiều cao, sau vừa dáng) cho `do_chien`, `bo_cong_so`, kèm
//! bảng theo dải độ cao y và hộp bao đỉnh xa. Chạy: `cargo test --release --offline -p xuong-vai --test
//! chan_doan_vua -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use xuong_vai::kieu::{TruongKc, Vec3};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

const BO: [&str; 2] = ["do_chien", "bo_cong_so"];

fn hop(d: &[Vec3]) -> (Vec3, Vec3) {
    d.iter().filter(|p| p.is_finite()).fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |a, p| (a.0.min(*p), a.1.max(*p)))
}

fn pv(v: &[f32], q: f32) -> f32 {
    if v.is_empty() { f32::NAN } else { v[((v.len() - 1) as f32 * q).round() as usize] }
}

/// (p5, p50, p95, max) kc có dấu theo cm.
fn phan_bo(d: &[Vec3], kc: &dyn TruongKc) -> [f32; 4] {
    let mut v: Vec<f32> = d.iter().filter(|p| p.is_finite()).map(|p| kc.kc(*p).0).filter(|x| x.is_finite()).collect();
    v.sort_by(|a, b| a.total_cmp(b));
    [pv(&v, 0.05) * 100.0, pv(&v, 0.5) * 100.0, pv(&v, 0.95) * 100.0, pv(&v, 1.0) * 100.0]
}

fn dong(ten: &str, mo: &str, d: &[Vec3], kc: &dyn TruongKc) {
    let (lo, hi) = hop(d);
    let p = phan_bo(d, kc);
    println!(
        "  {ten:<14} {mo:<8} hộp x[{:.2},{:.2}] y[{:.2},{:.2}] z[{:.2},{:.2}] | kc cm p5 {:.1} p50 {:.1} p95 {:.1} max {:.1}",
        lo.x, hi.x, lo.y, hi.y, lo.z, hi.z, p[0], p[1], p[2], p[3]
    );
}

/// Dải độ cao 0,2 m: số đỉnh, kc p50/p95 (cm) và x trung bình của đỉnh (|x| nhỏ = giữa người).
fn theo_dai(d: &[Vec3], kc: &dyn TruongKc) {
    let (lo, hi) = hop(d);
    let mut y = (lo.y / 0.2).floor() * 0.2;
    while y < hi.y {
        let mut v: Vec<f32> = d.iter().filter(|p| p.is_finite() && p.y >= y && p.y < y + 0.2).map(|p| kc.kc(*p).0).filter(|x| x.is_finite()).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        if !v.is_empty() {
            println!("      y[{y:.1},{:.1}) n={:<6} p50 {:.1} p95 {:.1} max {:.1}", y + 0.2, v.len(), pv(&v, 0.5) * 100.0, pv(&v, 0.95) * 100.0, pv(&v, 1.0) * 100.0);
        }
        y += 0.2;
    }
}

/// Hộp bao của đỉnh xa thân hơn 5 cm và hộp bao điểm gần nhất tương ứng (p − d·n̂): đo nhầm phần thân?
fn dinh_xa(d: &[Vec3], kc: &dyn TruongKc) {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for p in d.iter().filter(|p| p.is_finite()) {
        let (dd, n) = kc.kc(*p);
        if dd.is_finite() && dd > 0.05 {
            a.push(*p);
            b.push(*p - dd * n);
        }
    }
    if a.is_empty() {
        return;
    }
    let (l1, h1) = hop(&a);
    let (l2, h2) = hop(&b);
    println!("      {} đỉnh xa>5cm: y[{:.2},{:.2}] x[{:.2},{:.2}] | điểm gần thân y[{:.2},{:.2}] x[{:.2},{:.2}]", a.len(), l1.y, h1.y, l1.x, h1.x, l2.y, h2.y, l2.x, h2.x);
}

#[test]
#[ignore = "chẩn đoán trên GLB thật: --release -- --ignored --nocapture"]
fn chan_doan_vua() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let than = mac(&t.nv);
    let (lo, hi) = hop(than.dinh);
    println!("THÂN A: cao {:.3} hộp x[{:.2},{:.2}] y[{:.2},{:.2}] z[{:.2},{:.2}]", hi.y - lo.y, lo.x, hi.x, lo.y, hi.y, lo.z, hi.z);
    let kho = KhoThat::mo();
    for ten in BO {
        let Ok((mut bo, cao)) = kho.nap(ten) else { println!("không nạp được {ten}"); continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        let (lo0, hi0) = hop(&bo.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect::<Vec<_>>());
        println!("BỘ {ten}: cao người mặc gốc {cao:?}, tỉ lệ co {s:.4}, hộp bộ gốc y[{:.2},{:.2}] x[{:.2},{:.2}]", lo0.y, hi0.y, lo0.x, hi0.x);
        let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        for (m, v) in bo.manh.iter().zip(&moi.manh) {
            if m.loai == xuong_vai::kieu::LoaiManh::Rong && !m.ten.to_lowercase().contains("lowerbody") {
                continue;
            }
            let co: Vec<Vec3> = m.dinh.iter().map(|p| *p * s).collect();
            println!(" mảnh {} ({:?}, {} đỉnh)", m.ten, m.loai, m.dinh.len());
            dong("gốc", "", &m.dinh, &t.kc);
            dong("co giãn", "", &co, &t.kc);
            dong("vừa dáng", "", &v.dinh, &t.kc);
            theo_dai(&v.dinh, &t.kc);
            dinh_xa(&v.dinh, &t.kc);
            dinh_xa(&co, &t.kc);
        }
    }
}

/// Tìm tịnh tiến cứng t (lưới 3 cm) làm trung vị |kc| của mảnh nhỏ nhất: nếu trung vị rơi về ≈ 0 mà
/// t lớn thì mảnh bị đặt lệch cứng trong GLB (không phải lỗi vừa dáng).
#[test]
#[ignore = "chẩn đoán: tìm tịnh tiến cứng khớp thân nhất"]
fn chan_doan_tinh_tien() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    for ten in BO {
        let Ok((mut bo, cao)) = kho.nap(ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        for m in &bo.manh {
            let buoc = (m.dinh.len() / 120).max(1);
            let mau: Vec<Vec3> = m.dinh.iter().step_by(buoc).map(|p| *p * s).collect();
            let med = |dt: Vec3| {
                let mut v: Vec<f32> = mau.iter().map(|p| kc_abs(&t.kc, *p + dt)).collect();
                v.sort_by(|a, b| a.total_cmp(b));
                v[v.len() / 2]
            };
            let (mut tot, mut dt_tot) = (med(Vec3::ZERO), Vec3::ZERO);
            for ix in -20..=20 {
                for iy in -8..=8 {
                    for iz in -6..=6 {
                        let dt = Vec3::new(ix as f32, iy as f32, iz as f32) * 0.03;
                        let c = med(dt);
                        if c < tot {
                            (tot, dt_tot) = (c, dt);
                        }
                    }
                }
            }
            println!("{ten} {:<40} trung vị |kc| {:.1} cm → {:.1} cm với t=({:.2},{:.2},{:.2})", m.ten, med(Vec3::ZERO) * 100.0, tot * 100.0, dt_tot.x, dt_tot.y, dt_tot.z);
        }
    }
}

fn kc_abs(kc: &dyn TruongKc, p: Vec3) -> f32 {
    kc.kc(p).0.abs()
}
