//! (C1–C4) Cổng + báo cáo (DA-3.15): da trong cổng, ô cổng so numpy độc lập, JSON khứ hồi, tốc độ.

use super::kiem_dot4::{antonia, dinh_vang};
use std::time::Instant;
use xuong_do_da::bao_cao::{bang_chu, doc_json, json};
use xuong_do_da::cong::{chuan_bi_vung, gan_tu_the};
use xuong_do_da::kieu::*;
use xuong_do_da::the_tich_than::ti_le_the_tich_than;
use xuong_do_da::tu_the_chuan::{bo_17, voi_tu_the_cu};
use xuong_kieu::kieu::*;

fn lbs_da(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

/// (C1) Da trong cổng = đáp án 17 tư thế: LBS tắt phụ vs `lbs_antonia_*`; bật phụ Rust vs `phu_antonia_f32_*` (k=0).
#[test]
fn c1_da_trong_cong_trung_dap_an() {
    // đáp án golden/numpy đo trên tư thế CŨ (nắm tay, vai_150): đợt 13 đổi tư thế cổng nên dựng bằng `voi_tu_the_cu`
    voi_tu_the_cu(c1_da_trong_cong_trung_dap_an_trong);
}

fn c1_da_trong_cong_trung_dap_an_trong() {
    let nv = antonia();
    let g = lbs_da(&nv);
    let bo = bo_17(&nv).unwrap();
    let lon = bo.iter().map(|t| gan_tu_the(&nv, g.as_ref(), &[], t).unwrap().0.iter().zip(dinh_vang("lbs_antonia_", &t.ten)).map(|(a, b)| a.distance(b)).fold(0f32, f32::max)).fold(0f32, f32::max);
    println!("LBS tắt phụ vs golden 17 tư thế: max {lon:e} m");
    assert!(lon <= 2e-5);
    let phu = xuong_phu::chuoi::mac_dinh();
    let nvp = xuong_phu::chuoi::them_chuoi(&nv, &phu).expect("thêm phụ");
    let gp = lbs_da(&nvp);
    let (mut lon_p, mut v_than) = (0f32, Vec::new());
    for t in bo_17(&nvp).unwrap() {
        let (x, _, _) = gan_tu_the(&nvp, gp.as_ref(), &phu, &t).unwrap();
        let py = dinh_vang("phu_antonia_f32_", &t.ten);
        lon_p = lon_p.max(x.iter().zip(&py).map(|(a, b)| a.distance(*b)).fold(0f32, f32::max));
        v_than.push((t.ten.clone(), (ti_le_the_tich_than(&nvp, &x) as f64 - 1.0) * 100.0));
    }
    println!("LBS + phụ Rust (174 xương) vs phu_antonia_f32_*: max {lon_p:e} m");
    assert!(lon_p <= 1e-5, "phụ {lon_p:e}");
    for (t, py) in [("hang_90", 0.009), ("ngoi_xom", -1.088), ("goi_120", -0.674), ("khuyu_120", -0.189), ("vai_150", -0.040), ("van_than_45", -0.417)] {
        let r = v_than.iter().find(|(n, _)| n == t).unwrap().1;
        println!("phụ {t}: V thân Rust {r:+.3} % (Python {py:+.3})");
        assert!((r - py).abs() < 0.01, "{t}");
    }
}

/// Số lật theo định nghĩa "xương trội" (người kiểm: R_troi = xoay của xương có w lớn nhất, trung bình 3 đỉnh) trên tập tam giác `t`.
fn lat_troi(nv: &NhanVat, m: &[Mat4], x: &[Vec3], t: &[[u32; 3]]) -> u32 {
    let da = nv.da.as_ref().unwrap();
    let troi: Vec<usize> = (0..nv.dinh.len()).map(|v| { let (xs, ws) = da.hang(v); let mut b = 0; for i in 0..xs.len() { if ws[i] > ws[b] { b = i; } } xs[b] as usize }).collect();
    let n = |d: &[Vec3], k: &[u32; 3]| { let [a, b, c] = k.map(|i| d[i as usize].as_dvec3()); (b - a).cross(c - a) };
    t.iter().filter(|k| {
        let r = k.iter().map(|&i| DMat3::from_mat4(m[troi[i as usize]].as_dmat4())).fold(DMat3::ZERO, |a, b| a + b) * (1.0 / 3.0);
        (r * n(&nv.dinh, k)).dot(n(x, k)) < 0.0
    }).count() as u32
}

/// (C2) Từng ô cổng LBS thuần so số độc lập (numpy, người kiểm): lật xoay-trộn (cổng) khác lật xương-trội (nền người kiểm) đúng
/// như đã định nghĩa; lồi/lõm LBS thuần = (0,0 / âm) chứ KHÔNG phải +4,1 (số +4,1 là cột CŨ của nền, không phải LBS).
#[test]
fn c2_o_cong_so_voi_numpy_doc_lap() {
    // đáp án golden/numpy đo trên tư thế CŨ (nắm tay, vai_150): đợt 13 đổi tư thế cổng nên dựng bằng `voi_tu_the_cu`
    voi_tu_the_cu(c2_o_cong_so_voi_numpy_doc_lap_trong);
}

fn c2_o_cong_so_voi_numpy_doc_lap_trong() {
    let nv = antonia();
    let g = lbs_da(&nv);
    let kq = chay_cong(&nv, g.as_ref(), &[], CapCong::N);
    let bo = bo_17(&nv).unwrap();
    // (tư thế, vùng, lật trộn numpy, lật xương trội numpy = nền người kiểm, lồi numpy 7 cm hoặc None, lõm numpy)
    let ca = [
        ("khuyu_90", "forearm.L", 15, 17, Some((0.0, -5.03))),
        ("khuyu_120", "forearm.L", 45, 40, Some((0.0, -11.45))),
        ("khuyu_140", "forearm.L", 48, 42, Some((0.0, -16.82))),
        ("hang_90", "thigh.L", 123, 113, None),
        ("goi_120", "shin.L", 37, 24, None),
        ("vai_150", "upper_arm.L", 24, 15, None),
    ];
    for (tt, vung, tron, troi, loi) in ca {
        let o = kq.o.iter().find(|o| o.tu_the == tt && o.vung == vung).unwrap_or_else(|| panic!("{tt} {vung}"));
        let t = bo.iter().find(|t| t.ten == tt).unwrap();
        let v = t.vung.iter().find(|v| nv.khung.xuong[v.xuong].ten == vung).unwrap();
        let (x, _, m) = gan_tu_the(&nv, g.as_ref(), &[], t).unwrap();
        let vd = chuan_bi_vung(&nv, v);
        let l_troi = lat_troi(&nv, &m, &x, &vd.tam_nhom);
        println!("{tt} {vung}: lật cổng {} (numpy trộn {tron}) | xương trội trên cùng nhóm {l_troi} (nền người kiểm {troi}) | lồi/lõm {:+.2}/{:+.2} bán kính mỏm {:.2} m", o.chi_so.lat, o.chi_so.loi_mm, o.chi_so.lom_mm, vd.ban_kinh_mom);
        assert_eq!(o.chi_so.lat, tron, "{tt}");
        assert_eq!(l_troi, troi, "{tt} thước xương trội");
        if let Some((a, b)) = loi {
            assert!(o.chi_so.loi_mm.abs() <= 0.02 && (o.chi_so.lom_mm - b).abs() <= 0.03 && vd.ban_kinh_mom == 0.07, "{tt}: {:?} vs {a}/{b}", o.chi_so);
        }
    }
    for (tt, vung, n) in [("khuyu_90", "forearm.L", 805usize), ("hang_90", "thigh.L", 2209), ("goi_120", "shin.L", 942), ("vai_150", "upper_arm.L", 2208)] {
        let t = bo.iter().find(|t| t.ten == tt).unwrap();
        let v = t.vung.iter().find(|v| nv.khung.xuong[v.xuong].ten == vung).unwrap();
        let vd = chuan_bi_vung(&nv, v);
        println!("{tt} {vung}: R = {} m, {} tam giác nhóm (numpy {n})", vd.ban_kinh, vd.tam_nhom.len());
        assert_eq!(vd.tam_nhom.len(), n);
    }
}

/// (C3) JSON khứ hồi (N, P, bật phụ), mọi sửa hỏng bị từ chối; thời gian (release ≤ 10 s) — in thời gian.
#[test]
fn c3_json_khu_hoi_va_thoi_gian() {
    let nv = antonia();
    let g = lbs_da(&nv);
    for cap in [CapCong::N, CapCong::P] {
        let t = Instant::now();
        let kq = chay_cong(&nv, g.as_ref(), &[], cap);
        let s = t.elapsed().as_secs_f64();
        let j = json(&kq);
        assert_eq!(doc_json(&j).as_ref(), Some(&kq), "khứ hồi {cap:?}");
        assert!(doc_json(&j.replace("\"cap\":\"N\"", "\"cap\":\"Z\"").replace("\"cap\":\"P\"", "\"cap\":\"Z\"")).is_none());
        assert!(doc_json(&j.replacen("\"v_v0\":", "\"v_vx\":", 1)).is_none());
        assert!(doc_json(&j.replacen("\"dat\":false", "\"dat\":1", 1).replacen("\"dat\":true", "\"dat\":1", 1)).is_none());
        let b = bang_chu(&kq);
        assert!(b.contains("Kết luận") && b.lines().count() > kq.o.len());
        println!("cổng {cap:?} LBS thuần: {} ô, {s:.2} s (debug), JSON {} byte, kết luận {}", kq.o.len(), j.len(), kq.dat);
    }
}

/// (C4, release) Bật phụ: cổng N + P ≤ 10 s; khớp cổng ↔ JSON; in tổng ô TRƯỢT.
#[test]
#[ignore = "nặng, đo tốc độ cổng N+P, chạy tay --release -- --ignored"]
fn c4_cong_phu_toc_do() {
    let nv = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let nvp = xuong_phu::chuoi::them_chuoi(&nv, &phu).unwrap();
    let g = lbs_da(&nvp);
    for cap in [CapCong::N, CapCong::P] {
        let t = Instant::now();
        let kq = chay_cong(&nvp, g.as_ref(), &phu, cap);
        let s = t.elapsed().as_secs_f64();
        assert_eq!(doc_json(&json(&kq)).as_ref(), Some(&kq));
        let tr = kq.o.iter().filter(|o| !o.truot.is_empty()).count();
        println!("cổng {cap:?} + phụ 174 xương: {s:.2} s; {} ô, {tr} ô trượt; toàn cục {:?}", kq.o.len(), kq.chung.truot);
        assert!(s <= 10.0);
    }
}
