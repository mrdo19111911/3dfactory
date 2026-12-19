//! XUAT-5.4 — rút khoá trên NGƯỜI THẬT (đáp án `xuong/vang/xuat/nguoi_k8.glb`, `nguoi_phu.glb`): lệch lưới mọi khung gốc
//! ≤ 0,5 mm với `TuyChonWeb::default()`. Đo ĐỘC LẬP với code rút: đọc lại GLB đã ghi bằng `xuong_glb`, nội suy tại mọi
//! khung gốc, da LBS TOÀN BỘ đỉnh (`xuong_kieu::lbs`), so với lưới của chuyển động gốc.
//! Thiếu đáp án: bỏ qua, trừ khi `XUONG_VANG_BAT_BUOC=1` (panic).

use std::time::Instant;
use xuong_kieu::kieu::*;
use xuong_vang::nap::{bat_buoc_tu_moi_truong, thu_muc_goc};
use xuong_xuat::kieu::{GoiXuat, TuyChonXuat};
use xuong_xuat_web::bo_web::xuat_web;
use xuong_xuat_web::kieu::TuyChonWeb;

/// (nhân vật, chuyển động gốc) từ GLB đáp án; None khi thiếu file và không bắt buộc.
fn nap(ca: &str) -> Option<(NhanVat, ChuyenDong)> {
    let p = thu_muc_goc().join("xuat").join(format!("{ca}.glb"));
    let Ok(byte) = std::fs::read(&p) else {
        assert!(!bat_buoc_tu_moi_truong(), "thiếu đáp án {} (XUONG_VANG_BAT_BUOC=1)", p.display());
        eprintln!("BỎ QUA: thiếu {}", p.display());
        return None;
    };
    let kq = xuong_glb::kieu::doc(&byte).unwrap();
    let cd = tu_hoat_anh(&kq.nhan_vat, &kq.hoat_anh[0]);
    Some((kq.nhan_vat, cd))
}

fn lay_q(tg: &[f32], v: &[Quat], t: f32) -> Quat {
    let j = tg.partition_point(|&x| x <= t).saturating_sub(1).min(tg.len() - 2);
    v[j].slerp(v[j + 1], ((t - tg[j]) / (tg[j + 1] - tg[j])).clamp(0.0, 1.0))
}

fn lay_v(tg: &[f32], v: &[Vec3], t: f32) -> Vec3 {
    let j = tg.partition_point(|&x| x <= t).saturating_sub(1).min(tg.len() - 2);
    v[j].lerp(v[j + 1], ((t - tg[j]) / (tg[j + 1] - tg[j])).clamp(0.0, 1.0))
}

type KenhQ = (usize, Vec<f32>, Vec<Quat>);
type KenhT = (usize, Vec<f32>, Vec<Vec3>);

/// Kênh xoay/tịnh tiến của animation 0 trong GLB đã ghi, đọc thẳng bằng crate `gltf` (nút → chỉ số khớp của skin).
fn doc_kenh(byte: &[u8]) -> (Vec<KenhQ>, Vec<KenhT>) {
    let (doc, buf, _) = gltf::import_slice(byte).unwrap();
    let khop: Vec<usize> = doc.skins().next().unwrap().joints().map(|j| j.index()).collect();
    let (mut q, mut t) = (Vec::new(), Vec::new());
    for c in doc.animations().next().unwrap().channels() {
        let Some(b) = khop.iter().position(|&n| n == c.target().node().index()) else { continue };
        let r = c.reader(|d| Some(&buf[d.index()]));
        let tg: Vec<f32> = r.read_inputs().unwrap().collect();
        match r.read_outputs().unwrap() {
            gltf::animation::util::ReadOutputs::Rotations(v) => q.push((b, tg, v.into_f32().map(Quat::from_array).collect())),
            gltf::animation::util::ReadOutputs::Translations(v) => t.push((b, tg, v.map(Vec3::from_array).collect())),
            _ => {}
        }
    }
    (q, t)
}

/// Lệch lưới (mm) lớn nhất trên TOÀN BỘ đỉnh, mọi khung gốc, giữa `cd` và hoạt ảnh trong GLB `byte`.
fn lech_do_doc_lap(nv: &NhanVat, cd: &ChuyenDong, byte: &[u8]) -> f64 {
    let (kq, kt) = doc_kenh(byte);
    let nghi = nv.tu_the_nghi();
    let (mut t1, mut a, mut b, mut lon) = (TuThe::default(), Vec::new(), Vec::new(), 0.0f32);
    for f in 0..cd.so_khung {
        tu_the_khung(nv, cd, f, &mut t1);
        let t = (f as f64 / cd.fps as f64) as f32;
        let mut t2 = nghi.clone();
        for (x, tg, v) in &kq {
            t2.cuc_bo[*x].r = lay_q(tg, v, t);
        }
        for (x, tg, v) in &kt {
            t2.cuc_bo[*x].t = lay_v(tg, v, t);
        }
        lbs(nv, &t1, &mut a);
        lbs(nv, &t2, &mut b);
        lon = a.iter().zip(&b).map(|(x, y)| x.distance(*y)).fold(lon, f32::max);
    }
    lon as f64 * 1000.0
}

/// Catmull-Rom 8× (phi tuyến) từ chuyển động gốc → (F−1)·8+1 khung: ca khó, có nhiều khoá để rút.
fn day(cd: &ChuyenDong) -> ChuyenDong {
    const N: usize = 8;
    let (f0, nb) = (cd.so_khung, cd.so_xuong);
    let ft = (f0 - 1) * N + 1;
    let mut r = ChuyenDong { so_khung: ft, fps: cd.fps * N as f32, lap: false, ..cd.clone() };
    r.xoay = vec![Quat::IDENTITY; ft * nb];
    r.tinh_tien = vec![Vec3::ZERO; ft * nb];
    let cr = |p: f32, a: f32, b: f32, q: f32, t: f32| {
        0.5 * (2.0 * a + (-p + b) * t + (2.0 * p - 5.0 * a + 4.0 * b - q) * t * t + (-p + 3.0 * a - 3.0 * b + q) * t * t * t)
    };
    for f in 0..ft {
        let (s, u) = ((f / N).min(f0 - 2), (f % N) as f32 / N as f32 + if f / N >= f0 - 1 { 1.0 } else { 0.0 });
        let id = |k: isize| k.clamp(0, f0 as isize - 1) as usize;
        let (i0, i1, i2, i3) = (id(s as isize - 1), s, s + 1, id(s as isize + 2));
        for b in 0..nb {
            let q = |i: usize| cd.xoay[cd.o(i, b)];
            let a = q(i1);
            let lat = |x: Quat| if a.dot(x) < 0.0 { -x } else { x };
            let (p, c, d) = (lat(q(i0)).to_array(), lat(q(i2)).to_array(), lat(q(i3)).to_array());
            let a4 = a.to_array();
            r.xoay[f * nb + b] = Quat::from_array(std::array::from_fn(|k| cr(p[k], a4[k], c[k], d[k], u))).normalize();
            let t = |i: usize| cd.tinh_tien[cd.o(i, b)].to_array();
            let (p, a3, c, d) = (t(i0), t(i1), t(i2), t(i3));
            r.tinh_tien[f * nb + b] = Vec3::from_array(std::array::from_fn(|k| cr(p[k], a3[k], c[k], d[k], u)));
        }
    }
    r
}

fn chay(ca: &str, dan: bool) {
    let Some((nv, cd)) = nap(ca) else { return };
    let cd = if dan { day(&cd) } else { cd };
    let goi = GoiXuat { ten: "nhan_vat", nhan_vat: &nv, chuyen_dong: std::slice::from_ref(&cd), vat_lieu: &[], anh: &[], vrm: None, bieu_cam: None };
    let tc = TuyChonWeb { k: 8, ..Default::default() };
    let t0 = Instant::now();
    let (kq, tk) = xuat_web(&goi, &TuyChonXuat::default(), &tc).unwrap();
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let lech = lech_do_doc_lap(&nv, &cd, &kq.byte);
    println!("DO rut_luoi_lech_mm={lech:.4} ({ca}, {} khung)", cd.so_khung);
    println!("DO rut_luoi_lech_tu_bo_mm={:.4}", tk.rut_luoi_lech_mm);
    println!("DO rut_nguong_goc_do={:.5}", tk.rut_nguong_goc_do);
    println!("DO rut_nguong_mm={:.5}", tk.rut_nguong_mm);
    println!("DO rut_so_khoa_ti_le_that={:.4}", tk.so_khoa_sau as f64 / tk.so_khoa_truoc.max(1) as f64);
    println!("DO xuat_web_that_ms={ms:.1}");
    println!("DO xuat_web_that_mb={:.3}", kq.byte.len() as f64 / 1048576.0);
    assert_eq!(tk.phan_cat, 0.0, "K=8 không được cắt");
    assert_eq!(tk.so_dinh_bi_cat, 0);
    assert!(lech <= 0.5, "{ca}: lệch lưới {lech:.4} mm > 0,5 mm");
    assert!(tk.rut_luoi_lech_mm <= 0.5, "{ca}: bộ tự đo {} mm", tk.rut_luoi_lech_mm);
    assert!(tk.rut_nguong_goc_do <= 0.1 && tk.rut_nguong_mm <= 0.1, "ngưỡng kênh không được vượt trần");
    assert!(ms <= 1500.0, "{ca}: xuất web {ms:.0} ms > 1,5 s");
}

#[test]
fn nguoi_k8_lech_luoi() {
    chay("nguoi_k8", false);
}

#[test]
fn nguoi_phu_lech_luoi() {
    chay("nguoi_phu", false);
}

#[test]
fn nguoi_k8_121_khung_lech_luoi() {
    chay("nguoi_k8", true);
}
