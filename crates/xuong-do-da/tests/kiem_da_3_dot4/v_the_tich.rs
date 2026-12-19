//! (V1, V2) Thể tích thân (DA-3.4): hình giải tích và Antonia nghỉ / LBS.

use super::kiem_dot4::{antonia, dinh_vang};
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::the_tich_than::{tam_than_chinh, thanh_phan, ti_le_the_tich_than, the_tich_than};
use xuong_kieu::kieu::*;

/// Cầu UV bán kính `r` tại `o`: `nv` vĩ tuyến, `nl` kinh tuyến; pháp tuyến hướng ra (CCW nhìn từ ngoài).
fn cau(r: f32, o: Vec3, nv: usize, nl: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = vec![o + Vec3::new(0.0, r, 0.0)];
    for i in 1..nv {
        let th = std::f32::consts::PI * i as f32 / nv as f32;
        for j in 0..nl {
            let ph = 2.0 * std::f32::consts::PI * j as f32 / nl as f32;
            d.push(o + r * Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()));
        }
    }
    d.push(o - Vec3::new(0.0, r, 0.0));
    let (cuoi, mut t) = (d.len() as u32 - 1, Vec::new());
    let v = |i: usize, j: usize| 1 + ((i - 1) * nl + j % nl) as u32;
    for j in 0..nl {
        t.push([0, v(1, j + 1), v(1, j)]);
        t.push([cuoi, v(nv - 1, j), v(nv - 1, j + 1)]);
    }
    for i in 1..nv - 1 {
        for j in 0..nl {
            t.push([v(i, j), v(i, j + 1), v(i + 1, j)]);
            t.push([v(i, j + 1), v(i + 1, j + 1), v(i + 1, j)]);
        }
    }
    (d, t)
}

fn gop(a: (Vec<Vec3>, Vec<[u32; 3]>), b: (Vec<Vec3>, Vec<[u32; 3]>)) -> NhanVat {
    let n = a.0.len() as u32;
    let (mut d, mut t) = a;
    d.extend(b.0);
    t.extend(b.1.iter().map(|x| x.map(|i| i + n)));
    NhanVat { ten: "cau_doi".into(), dinh: d, tam: t, ..Default::default() }
}

/// Σ det/6 tự viết trên lưới kín (gốc tâm lưới) — thước độc lập với `the_tich_kin`.
fn v_kin(d: &[Vec3], t: &[[u32; 3]]) -> f64 {
    let c: DVec3 = d.iter().map(|p| p.as_dvec3()).sum::<DVec3>() / d.len() as f64;
    t.iter().map(|x| { let [a, b, e] = x.map(|i| d[i as usize].as_dvec3() - c); a.dot(b.cross(e)) }).sum::<f64>() / 6.0
}

/// (V1) Hình giải tích: cầu lớn + cầu nhỏ rời: bỏ nhỏ (< 2 % đỉnh), giữ nhỏ ≥ 2 %, ngưỡng đúng ở 20/1000.
#[test]
fn v1_hinh_giai_tich_va_nguong_2_phan_tram() {
    let lon = cau(1.0, Vec3::ZERO, 61, 96);
    let v_lon = v_kin(&lon.0, &lon.1);
    let ly_thuyet = 4.0 / 3.0 * std::f64::consts::PI;
    println!("cầu lớn: {} đỉnh, V lưới {v_lon:.6} giải tích {ly_thuyet:.6} ({:+.3} %)", lon.0.len(), (v_lon / ly_thuyet - 1.0) * 100.0);
    assert!((v_lon / ly_thuyet - 1.0).abs() < 0.005);
    let nv = gop(lon.clone(), cau(0.2, Vec3::new(3.0, 0.0, 0.0), 4, 6)); // nhỏ 20 đỉnh / 5 882 → < 2 %
    assert_eq!(thanh_phan(nv.dinh.len(), &nv.tam).1, 2);
    let v = the_tich_than(&nv, &nv.dinh, 0.02);
    assert!((v - v_lon).abs() / v_lon < 1e-9, "không bỏ cầu nhỏ: {v} vs {v_lon}");
    let nho = cau(0.3, Vec3::new(3.0, 0.0, 0.0), 21, 12);
    let nv2 = gop(lon.clone(), nho.clone());
    let tong = v_lon + v_kin(&nho.0, &nho.1);
    let v2 = the_tich_than(&nv2, &nv2.dinh, 0.02);
    assert!((v2 - tong).abs() / tong < 1e-9, "giữ cầu 4,1 %: {v2} vs {tong}");
    let nv3 = gop(cau(1.0, Vec3::ZERO, 7, 163), cau(0.2, Vec3::new(3.0, 0.0, 0.0), 4, 6));
    assert_eq!(nv3.dinh.len(), 1000);
    assert_eq!(tam_than_chinh(&nv3, 0.02).len(), nv3.tam.len(), "2,0 % phải giữ");
    assert!(tam_than_chinh(&nv3, 0.0201).len() < nv3.tam.len(), "dưới ngưỡng phải bỏ");
    // bất biến: tịnh tiến, xoay, đổi thứ tự tam giác, xoay vòng chỉ số; ×2 → ×8; gương + lật chiều = như cũ
    let r = Mat3::from_rotation_y(0.9) * Mat3::from_rotation_x(-0.4);
    let (mut bien, mut a) = (nv2.clone(), nv2.clone());
    bien.dinh.iter_mut().for_each(|p| *p = r * *p + Vec3::new(7.0, -2.0, 4.0));
    bien.tam.reverse();
    bien.tam.iter_mut().for_each(|t| t.rotate_left(1));
    let vb = the_tich_than(&bien, &bien.dinh, 0.02);
    assert!((vb - v2).abs() / v2 < 1e-6, "bất biến cứng: {vb} vs {v2}");
    a.dinh.iter_mut().for_each(|p| *p *= 2.0);
    assert!((the_tich_than(&a, &a.dinh, 0.02) / v2 - 8.0).abs() < 1e-6);
    a = nv2.clone();
    a.dinh.iter_mut().for_each(|p| p.x = -p.x);
    a.tam.iter_mut().for_each(|t| t.swap(1, 2));
    assert!((the_tich_than(&a, &a.dinh, 0.02) - v2).abs() / v2 < 1e-9, "gương");
    let ti = ti_le_the_tich_than(&a, &nv2.dinh.iter().map(|p| *p * 1.1).collect::<Vec<_>>());
    assert!((ti - 1.331).abs() < 1e-3, "tỉ lệ phóng 1,1 = {ti}");
}

/// (V2) Antonia nghỉ: 5 thành phần, giữ 1; V0 trùng thước Python (thuoc.the_tich_nap) 0,060460926699; 6 tư thế LBS trùng Python.
#[test]
fn v2_antonia_nghi_va_ti_le_lbs() {
    let nv = antonia();
    let (nhan, so) = thanh_phan(nv.dinh.len(), &nv.tam);
    let mut dem = vec![0usize; so];
    nhan.iter().for_each(|&l| dem[l as usize] += 1);
    dem.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(dem, vec![34584, 514, 514, 209, 209]);
    let v0 = the_tich_than(&nv, &nv.dinh, 0.02);
    assert!((v0 / 0.060460926698985944 - 1.0).abs() < 1e-6, "V0 {v0}");
    let chinh = tam_than_chinh(&nv, 0.02);
    println!("V0 thân {v0:.9} m³, tam giác giữ {}/{}", chinh.len(), nv.tam.len());
    // [python, tư thế]: phần trăm V/V0−1 (chỉ thân chính, trên đỉnh golden LBS)
    for (t, py) in [("hang_90", -2.957), ("ngoi_xom", -7.611), ("goi_120", -2.209), ("khuyu_120", -0.295), ("vai_150", -0.830), ("van_than_45", -0.460)] {
        let x = dinh_vang("lbs_antonia_", t);
        let rs = (ti_le_the_tich_than(&nv, &x) as f64 - 1.0) * 100.0;
        let toan = (the_tich_kin(&x, &nv.tam) / the_tich_kin(&nv.dinh, &nv.tam) - 1.0) * 100.0;
        println!("LBS {t}: Rust thân chính {rs:+.3} % (Python {py:+.3}); toàn lưới {toan:+.3} %");
        assert!((rs - py).abs() < 0.005, "{t}: {rs} vs {py}");
    }
}
