//! DONG-1.4: bảng giới hạn — đủ xương VRM, min ≤ 0 ≤ max, trái/phải gương (bảng và đo hình học); thử bài
//! `thu_bien_do` Python (golden TẠM) bằng `kiem_chuyen_dong`.

use std::collections::BTreeMap;

use xuong_dong::gia::{khung_gia, khung_tu_nghi};
use xuong_dong::gioi_han::{goc_khop, vuot_thanh_phan};
use xuong_dong::kieu::*;
use xuong_dong::xoay_tg::q_the_gioi_thuan;

#[test]
fn du_xuong_va_min_0_max() {
    let bang = bang_gioi_han();
    for t in TenVrm::BAT_BUOC {
        assert!(bang.iter().any(|g| g.ten == t), "thiếu xương bắt buộc {t:?}");
    }
    assert_eq!(bang.len(), 55, "bảng phải phủ cả 55 xương VRM");
    for g in &bang {
        assert_eq!(tra_gioi_han(g.ten), Some(*g));
        for (ten, (a, b)) in [("xoan", g.xoan), ("gap", g.gap), ("dang", g.dang)] {
            assert!(a <= 0.0 && 0.0 <= b && a < b || (a == 0.0 && b == 0.0), "{:?}.{ten} = ({a}, {b})", g.ten);
            assert!((-180.0..=180.0).contains(&a) && (-180.0..=180.0).contains(&b), "{:?}.{ten}", g.ten);
        }
    }
    // Khuỷu, gối: bản lề — gập 0…~150 / 0…~140, gần như không dạng.
    for (t, max) in [(TenVrm::LeftLowerArm, 150.0), (TenVrm::LeftLowerLeg, 140.0)] {
        let g = tra_gioi_han(t).unwrap();
        assert!(g.gap.0 >= -10.0 && (g.gap.1 - max).abs() <= 10.0, "{t:?}: {:?}", g.gap);
        assert!(g.dang.0 >= -10.0 && g.dang.1 <= 10.0, "{t:?}: {:?}", g.dang);
    }
}

#[test]
fn trai_phai_guong_trong_bang() {
    for t in TenVrm::TAT_CA {
        if t.ben() != Some(Ben::Trai) {
            continue;
        }
        let (l, r) = (tra_gioi_han(t).unwrap(), tra_gioi_han(t.doi_ben()).unwrap());
        assert_eq!((l.gap, l.dang), (r.gap, r.dang), "{t:?}");
        assert_eq!(r.xoan, (-l.xoan.1, -l.xoan.0), "{t:?}");
    }
}

/// Gương qua mặt x = 0 của một xoay thế giới: véc-tơ xoay (giả véc-tơ) ω → (ωx, −ωy, −ωz).
fn guong(q: Q) -> Q {
    Q::from_xyzw(q.x, -q.y, -q.z, q.w)
}

#[test]
fn trai_phai_guong_do_hinh_hoc() {
    let k = khung_gia(5, true, &[]);
    let mut s: u64 = 99;
    let mut so = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64 - 0.5
    };
    let mut max: f64 = 0.0;
    for t in TenVrm::TAT_CA.into_iter().filter(|t| t.ben() == Some(Ben::Trai)) {
        let (Some(i), Some(j)) = (tuy(&k, t), tuy(&k, t.doi_ben())) else { continue };
        let (gl, gr) = (tra_gioi_han(t).unwrap(), tra_gioi_han(t.doi_ben()).unwrap());
        for _ in 0..10 {
            let w = q_truc(V3::new(so(), so(), so()), 2.5 * so());
            let ql = q_the_gioi_thuan(xoay_nghi(&k, i), w);
            let qr = q_the_gioi_thuan(xoay_nghi(&k, j), guong(w));
            let (a, b) = (goc_khop(&k, &gl, i, ql), goc_khop(&k, &gr, j, qr));
            max = max.max((a[0] + b[0]).abs()).max((a[1] - b[1]).abs()).max((a[2] - b[2]).abs());
            let (va, vb) = (kiem_xuong(&k, &gl, i, ql), kiem_xuong(&k, &gr, j, qr));
            assert!((va - vb).abs() <= 1e-4, "{t:?}: vượt trái {va} ≠ phải {vb}");
        }
    }
    println!("gương trái/phải: lệch góc max = {max:e}°");
    assert!(max <= 1e-4, "lệch gương {max}° (khung giả f32)");
}

/// Dựng khung + chuyển động từ golden `thu_bien_do` Python.
fn nap_thu_bien_do(ca: &str) -> Option<(BoKhung, ChuyenDong)> {
    let v = xuong_vang::nap::nap("dong", ca).unwrap()?;
    let ten = v.chuoi("vao.khung.ten").unwrap();
    let cha: Vec<Option<usize>> = v.i64("vao.khung.cha").unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
    let a = v.f64("vao.khung.nghi").unwrap();
    let nghi: Vec<M4> = (0..ten.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64("vao.khung.dai").unwrap();
    let vt = v.chuoi("vao.khung.vrm_ten").unwrap();
    let vx = v.i64("vao.khung.vrm_xuong").unwrap();
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).filter_map(|(t, &i)| Some((TenVrm::tu_ten(t)?, i as usize))).collect();
    let k = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
    let fps = v.f64("vao.fps").unwrap()[0];
    let xo = v.f64("ra.cd.xoay").unwrap();
    let tt = v.f64("ra.cd.tinh_tien").unwrap();
    let so_khung = xo.len() / 4 / ten.len();
    let mut cd = ChuyenDong::nghi(&k, so_khung, fps as f32, ca);
    for (o, q) in cd.xoay.iter_mut().enumerate() {
        *q = q_sang_f(Q::from_xyzw(xo[4 * o], xo[4 * o + 1], xo[4 * o + 2], xo[4 * o + 3]));
    }
    for (o, t) in cd.tinh_tien.iter_mut().enumerate() {
        *t = sang_f(V3::new(tt[3 * o], tt[3 * o + 1], tt[3 * o + 2]));
    }
    Some((k, cd))
}

/// Báo số khung vượt > 0,5° và xương vượt nhiều nhất (kèm thành phần và khung).
fn bao_thu_bien_do(ca: &str) -> usize {
    let Some((k, cd)) = nap_thu_bien_do(ca) else { return 0 };
    let bang = bang_gioi_han();
    let vuot = kiem_chuyen_dong(&k, &cd, &bang);
    let khung: std::collections::BTreeSet<usize> = vuot.iter().filter(|v| v.do_vuot > 0.5).map(|v| v.khung).collect();
    let mut theo_xuong: BTreeMap<usize, (f64, usize)> = BTreeMap::new();
    for v in &vuot {
        let e = theo_xuong.entry(v.xuong).or_insert((0.0, 0));
        if v.do_vuot > e.0 {
            *e = (v.do_vuot, v.khung);
        }
    }
    println!("{ca}: {} khung, {} khung vượt > 0,5°", cd.so_khung, khung.len());
    let mut ds: Vec<_> = theo_xuong.into_iter().collect();
    ds.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
    for (i, (m, f)) in ds {
        let t = k.vrm_cua(i).unwrap();
        let gh = tra_gioi_han(t).unwrap();
        let g = goc_khop(&k, &gh, i, q_sang_d(cd.xoay[cd.o(f, i)]));
        let vp = vuot_thanh_phan(&gh, g);
        println!("  {:<22} vượt {m:8.3}° ở khung {f:4}; góc [xoắn, gập, dạng] = [{:.2}, {:.2}, {:.2}], vượt {vp:.2?}; giới hạn x{:?} g{:?} d{:?}",
            t.ten(), g[0], g[1], g[2], gh.xoan, gh.gap, gh.dang);
    }
    khung.len()
}

#[test]
// Golden `thu_bien_do_*_chot_sau.npz` là bản TẠM (trước khi _dong_thu.py đổi md5 4e5f12b8…); xoắn bàn tay ±90°
// (quyết định 2026-12-11) → 0 khung vượt. Khi golden sinh lại thì test này tự chấm bản mới.
fn thu_bien_do_python_trong_gioi_han() {
    let a = bao_thu_bien_do("thu_bien_do_h0_ngon_chot_sau");
    let b = bao_thu_bien_do("thu_bien_do_h0_thieu_chot_sau");
    assert_eq!((a, b), (0, 0), "T-gioi-han: còn khung vượt > 0,5° (KHÔNG nới bảng mù quáng — báo điều phối)");
}
