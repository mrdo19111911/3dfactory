//! DA-1.4 (CoR thô).
use super::chung::*;
use glam::{DMat4, DQuat, DVec3, Vec3};
use std::time::Instant;
use xuong_da::kieu::*;

/// Ống dọc x: `tang` tầng × `vong` đỉnh, bán kính r; `nb` xương cứng theo đoạn, vùng trộn rộng `rong` quanh khớp.
fn ong_cor(tang: usize, vong: usize, nb: usize, rong: f32) -> NhanVat {
    let (mut dinh, mut da, mut tam) = (vec![], Da { con_tro: vec![0], ..Default::default() }, vec![]);
    for t in 0..tang {
        let x = t as f32 / (tang - 1) as f32 * nb as f32;
        let b = (x.floor() as usize).min(nb - 1);
        let f = x - b as f32;
        let w_len = if b + 1 < nb { ((f - (1.0 - rong)) / rong).clamp(0.0, 1.0) } else { 0.0 };
        let w_len = w_len * 0.5; // trộn tối đa 50/50 ở khớp
        for j in 0..vong {
            let a = std::f32::consts::TAU * j as f32 / vong as f32;
            dinh.push(Vec3::new(x, 0.05 * a.cos(), 0.05 * a.sin()));
            if rong > 0.0 && w_len > 0.0 { da.xuong.extend([b as u32, b as u32 + 1]); da.trong_so.extend([1.0 - w_len, w_len]); } else { da.xuong.push(b as u32); da.trong_so.push(1.0); }
            da.con_tro.push(da.xuong.len() as u32);
        }
        if t > 0 { for j in 0..vong { let (a, b, c, d) = (((t - 1) * vong + j) as u32, ((t - 1) * vong + (j + 1) % vong) as u32, (t * vong + j) as u32, (t * vong + (j + 1) % vong) as u32); tam.push([a, b, c]); tam.push([b, d, c]); } }
    }
    NhanVat { dinh, tam, da: Some(da), ..Default::default() }
}
fn tam(nv: &NhanVat) -> TamXoay { tinh_tam(nv, SIGMA_MAC_DINH) }
#[test]
fn t14_truc_va_cung() {
    let nv = ong_cor(60, 12, 3, 0.2);
    let tx = tam(&nv);
    let da = nv.da.as_ref().unwrap();
    let (mut truc, mut dem) = (0f32, 0);
    for i in 0..nv.dinh.len() {
        if da.hang(i).0.len() >= 2 { dem += 1; truc = truc.max(Vec3::new(0.0, tx.tam[i].y, tx.tam[i].z).length()); assert!(tx.co_tam[i]); }
        else { assert!(tx.tam[i] == nv.dinh[i] && tx.co_tam[i], "1 xương: tâm = đỉnh"); }
    }
    println!("T14 {dem} đỉnh trộn: cách trục lớn nhất {:.3e} m (ngưỡng 1e-3)", truc);
    assert!(dem > 0 && truc <= 1e-3);
    // ống cứng 0/1
    let c = ong_cor(40, 12, 3, 0.0);
    let tc = tam(&c);
    assert!(tc.tam == c.dinh && tc.co_tam.iter().all(|&b| b));
    // không da / hàng rỗng → co_tam = false, tâm = đỉnh; σ ≤ 0 → mặc định
    let mut kd = nv.clone(); kd.da = None;
    let tk = tam(&kd);
    assert!(tk.tam == nv.dinh && tk.co_tam.iter().all(|&b| !b));
    assert_eq!(bits(&tinh_tam(&nv, 0.0).tam), bits(&tx.tam));
    assert_eq!(bits(&tinh_tam(&nv, -1.0).tam), bits(&tx.tam));
}
#[test]
fn t14_tat_dinh_va_bat_bien() {
    let nv = ong_cor(60, 12, 3, 0.2);
    let a = tam(&nv);
    assert_eq!((bits(&a.tam), &a.co_tam), (bits(&tam(&nv).tam), &tam(&nv).co_tam), "2 lần chạy trùng bit");
    // biến đổi cứng + co đều ×2 → tâm biến đổi theo
    let m = DMat4::from_scale(DVec3::splat(2.0)) * DMat4::from_rotation_translation(DQuat::from_axis_angle(DVec3::new(1.0, 2.0, 3.0).normalize(), 1.1), DVec3::new(0.3, -0.7, 5.0));
    let mut mv = nv.clone();
    mv.dinh = nv.dinh.iter().map(|p| m.transform_point3(p.as_dvec3()).as_vec3()).collect();
    let b = tam(&mv);
    let l = a.tam.iter().zip(&b.tam).map(|(c, c2)| (m.transform_point3(c.as_dvec3()) - c2.as_dvec3()).length()).fold(0.0, f64::max);
    println!("T14 bất biến xoay+tịnh tiến+co đều: {l:.3e} m (kích thước ống ~3 m)");
    assert!(l <= 1e-4 && a.co_tam == b.co_tam);
    // đảo thứ tự tam giác (đảo ngược) → tâm lệch rất nhỏ
    let mut dao = nv.clone(); dao.tam.reverse();
    let l = lech(&a.tam, &tam(&dao).tam);
    println!("T14 đảo thứ tự tam giác: {l:.3e} m");
    assert!(l <= 1e-5);
}
#[test]
fn t14_dap_so_vet_can() {
    // Lưới ngẫu nhiên nhỏ, trọng số dày đặc; đáp số tự viết: tổng j≠k (đủ hai chiều), trọng số tam giác = TB 3 đỉnh.
    let mut r = R(3);
    let (dinh, tamg, da) = luoi(150, 4, 3, &mut r);
    let nv = NhanVat { dinh: dinh.clone(), tam: tamg.clone(), da: Some(da.clone()), ..Default::default() };
    let w = |i: usize| { let mut v = [0f64; 4]; let (xs, ws) = da.hang(i); for (&b, &x) in xs.iter().zip(ws) { v[b as usize] += x as f64; } v };
    let s = |p: [f64; 4], q: [f64; 4]| { let mut t = 0.0; for j in 0..4 { for k in 0..4 { if j != k { let d = p[j] * q[k] - p[k] * q[j]; t += p[j] * p[k] * q[j] * q[k] * (-d * d / 0.01).exp(); } } } t };
    let tg: Vec<([f64; 4], DVec3, f64)> = tamg.iter().map(|t| {
        let ws: Vec<[f64; 4]> = t.iter().map(|&v| w(v as usize)).collect();
        let [a, b, c] = t.map(|v| dinh[v as usize].as_dvec3());
        (std::array::from_fn(|j| (ws[0][j] + ws[1][j] + ws[2][j]) / 3.0), (a + b + c) / 3.0, 0.5 * (b - a).cross(c - a).length())
    }).collect();
    let tx = tam(&nv);
    let (mut mx, mut n_tron) = (0f64, 0);
    for i in 0..dinh.len() {
        if da.hang(i).0.len() < 2 { continue }
        let p = w(i);
        let (mut tu, mut mau) = (DVec3::ZERO, 0.0);
        for (wt, c, a) in &tg { let k = s(p, *wt) * a; tu += *c * k; mau += k; }
        if mau > 1e-300 { mx = mx.max((tu / mau - tx.tam[i].as_dvec3()).length()); assert!(tx.co_tam[i]); n_tron += 1; } else { assert!(!tx.co_tam[i]); }
    }
    println!("T14 so với công thức Le&Hodgins tự viết ({n_tron} đỉnh trộn): lệch lớn nhất {mx:.3e} m");
    assert!(mx <= 1e-5 && n_tron > 50);
    // thời gian (chỉ in)
    let nv = ong_cor(105, 12, 3, 0.2);
    let t = Instant::now();
    let _ = tam(&nv);
    println!("T14 thời gian thô: {} đỉnh × {} tam giác = {:.1} ms (build hiện tại)", nv.dinh.len(), nv.tam.len(), t.elapsed().as_secs_f64() * 1e3);
}
