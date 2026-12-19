//! DA-3.11: độ gồ mỏm lồi/lõm — dữ liệu giả có đáp số, đáp án DA-0.3 (≤ 0,05 mm, NaN đúng chỗ).

mod chung_xuyen;

use chung_xuyen::*;
use xuong_do_da::mom::*;
use xuong_kieu::kieu::*;

#[test]
fn gia_cau_day_ra_keo_vao() {
    // 6 đỉnh trên cầu r = 5 cm quanh tâm, 1 đỉnh ngoài 7 cm
    let c = Vec3::new(0.1, 0.2, 0.3);
    let huong = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];
    let mut nghi: Vec<Vec3> = huong.iter().map(|&h| c + h * 0.05).collect();
    nghi.push(c + Vec3::X * 0.09);
    let mut moi = nghi.clone();
    moi[0] += Vec3::X * 0.002; // đẩy ra 2 mm
    moi[3] += Vec3::Y * 0.003; // kéo vào 3 mm
    moi[6] += Vec3::X * 0.05; // ngoài vùng: bỏ qua
    let chon: Vec<u32> = (0..7).collect();
    let (loi, lom) = loi_lom_mm(&nghi, &moi, &chon, c, c, BAN_KINH_MOM);
    assert!((loi - 2.0).abs() < 1e-3 && (lom + 3.0).abs() < 1e-3, "{loi} {lom}");
    // dời cứng cả đỉnh lẫn tâm → 0
    let t = Vec3::new(0.3, -0.1, 0.05);
    let dich: Vec<Vec3> = nghi.iter().map(|&p| p + t).collect();
    let (loi, lom) = loi_lom_mm(&nghi, &dich, &chon, c, c + t, BAN_KINH_MOM);
    assert!(loi.abs() < 1e-3 && lom.abs() < 1e-3);
    // không đỉnh nào trong 7 cm → NaN
    let (loi, lom) = loi_lom_mm(&nghi, &moi, &[6], c, c, BAN_KINH_MOM);
    assert!(loi.is_nan() && lom.is_nan());
    assert_eq!(dinh_duy_nhat(&[[3, 1, 2], [2, 1, 5]]), vec![1, 2, 3, 5]);
}

fn cung(a: f64, b: f64, ng: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= ng
}

/// Đối chiếu biến thể `b`; trả số ô lệch.
fn doi_chieu(b: usize) -> usize {
    let (mut lech, mut so_o, mut max64, mut max32, mut so_nan) = (0, 0, 0.0f64, 0.0f64, 0);
    for ca in tat_ca() {
        let n32: Vec<Vec3> = ca.dinh_nghi.iter().map(|p| p.as_vec3()).collect();
        let m32: Vec<Vec3> = ca.dinh_moi[b].iter().map(|p| p.as_vec3()).collect();
        for g in &ca.nhom {
            let dv = dinh_duy_nhat(&tam_nhom(ca, g));
            let (c0, c1) = (g.tam_khop_nghi, g.tam_khop_moi);
            let r64 = loi_lom_mm_f64(&ca.dinh_nghi, &ca.dinh_moi[b], &dv, c0, c1, BAN_KINH_MOM as f64);
            let r64b = loi_lom_mm_f64(&ca.dinh_nghi, &ca.dinh_moi[b], &dv, c0, c1, 0.07);
            let r32 = loi_lom_mm(&n32, &m32, &dv, c0.as_vec3(), c1.as_vec3(), BAN_KINH_MOM);
            let (v_loi, v_lom) = (g.loi_mm[b], g.lom_mm[b]);
            let dung = cung(r32.0 as f64, v_loi, 0.05) && cung(r32.1 as f64, v_lom, 0.05)
                && cung(r64b.0, v_loi, 1e-9) && cung(r64b.1, v_lom, 1e-9) && cung(r64.0, v_loi, 0.05);
            if !v_loi.is_nan() {
                max64 = max64.max((r64b.0 - v_loi).abs()).max((r64b.1 - v_lom).abs());
                max32 = max32.max((r32.0 as f64 - v_loi).abs()).max((r32.1 as f64 - v_lom).abs());
            } else {
                so_nan += 1;
            }
            println!(
                "{} {} {}: lồi {:.4}/{:.4} lõm {:.4}/{:.4} {}",
                ca.ten, BIEN[b], g.ten, r32.0, v_loi, r32.1, v_lom, if dung { "TRÙNG" } else { "LỆCH" }
            );
            so_o += 1;
            lech += !dung as usize;
        }
    }
    println!("{}: {so_o} ô, lệch {lech}, NaN {so_nan}; lệch max f64 {max64:.2e} mm, f32 {max32:.2e} mm", BIEN[b]);
    lech
}

#[test]
fn vang_tat() {
    assert_eq!(doi_chieu(0), 0);
}

#[test]
fn tam_vang_bat() {
    assert_eq!(doi_chieu(1), 0);
}
