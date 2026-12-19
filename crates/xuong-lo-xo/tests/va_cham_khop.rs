//! TOC-2.4: va chạm khớp — chuỗi 10 hạt, gốc lắc biên 0.2 m quanh cầu / viên nang, 600 bước dt = 1/60:
//! không hạt nào lấn quá 1e-5; ca bất khả không treo/NaN; nhóm rỗng = giữ độ dài; lặp lại từng bit.

use xuong_kieu::kieu::{bam_f32, HinhVaCham};
use xuong_lo_xo::do_dai::giu_do_dai;
use xuong_lo_xo::gia::*;
use xuong_lo_xo::kieu::*;
use xuong_lo_xo::va_cham_khop::{khoang_ho, va_cham_khop};
use xuong_lo_xo::verlet::verlet;

/// Khoảng hở ĐỘC LẬP (f64, tự tính): min(kc tới tâm/trục − r) − r_cham.
fn ho_doc_lap(p: Vec3, r_cham: f32, vc: &VaChamTheGioi) -> f64 {
    let p = p.as_dvec3();
    let mut m = f64::INFINITY;
    for h in &vc.hinh {
        let (kc, r) = match h {
            HinhVaCham::Cau(c) => ((p - c.tam.as_dvec3()).length(), c.r),
            HinhVaCham::VienNang(v) => {
                let (a, b) = (v.a.as_dvec3(), v.b.as_dvec3());
                let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                ((p - (a + (b - a) * t)).length(), v.r)
            }
        };
        m = m.min(kc - r as f64 - r_cham as f64);
    }
    m
}

/// Mô phỏng 600 bước: trả (khoảng hở nhỏ nhất, số lần có chạm, sai độ dài tương đối max, băm toàn bộ đuôi).
fn mo_phong(vc: &VaChamTheGioi) -> (f64, usize, f64, u64) {
    let (k, c) = chuoi_10_hat();
    let mut kh = c.khop.clone();
    for j in &mut kh {
        (j.luc_trong, j.cung) = (1.5, 0.5);
    }
    let l0: Vec<f32> = kh.iter().map(|j| k.xuong[j.xuong].dai).collect();
    let mut hien: Vec<Vec3> = kh.iter().map(|j| k.duoi(j.xuong)).collect();
    let mut truoc = hien.clone();
    let (mut ho_min, mut cham, mut sai_dai, mut vet) = (f64::INFINITY, 0usize, 0.0f64, Vec::new());
    for b in 0..600 {
        let goc = GOC + goc_rung(b as f32 * DT_CHUAN, 0.2, 1.0);
        for i in 0..kh.len() {
            let dau = if i == 0 { goc } else { hien[i - 1] };
            let cha = if i <= 1 { goc - Vec3::X } else { hien[i - 2] };
            let huong = (dau - cha).normalize();
            let du = giu_do_dai(dau, verlet(hien[i], truoc[i], huong, &kh[i], DT_CHUAN), l0[i]);
            let duoi = va_cham_khop(dau, du, l0[i], kh[i].r_cham, vc, &c.nhom_va_cham);
            cham += (khoang_ho(du, kh[i].r_cham, vc, &c.nhom_va_cham).0 < 0.0) as usize;
            ho_min = ho_min.min(ho_doc_lap(duoi, kh[i].r_cham, vc));
            let dai = (duoi.as_dvec3() - dau.as_dvec3()).length();
            sai_dai = sai_dai.max((dai - l0[i] as f64).abs() / l0[i] as f64);
            (truoc[i], hien[i]) = (hien[i], duoi);
            vet.extend(duoi.to_array());
        }
    }
    (ho_min, cham, sai_dai, bam_f32(&vet))
}

#[test]
fn cau_va_vien_nang_600_buoc() {
    let ca = [
        ("cầu", cau_the_gioi(Vec3::new(0.25, 1.32, 0.0), 0.1)),
        ("viên nang", vien_nang_the_gioi(Vec3::new(0.3, 1.4, -0.3), Vec3::new(0.3, 1.4, 0.3), 0.07)),
    ];
    for (ten, vc) in ca {
        let (ho, cham, sai, bam) = mo_phong(&vc);
        println!("{ten}: khoảng hở min = {ho:e} m, số lần chạm = {cham}, sai độ dài max = {sai:e}");
        assert!(cham > 30, "{ten}: quá ít chạm ({cham}) — test không có ý nghĩa");
        assert!(ho >= -1e-5, "{ten}: lấn {ho}");
        assert!(sai < 1e-5, "{ten}: độ dài {sai}");
        assert_eq!(bam, mo_phong(&vc).3, "{ten}: không lặp lại bit");
    }
}

#[test]
fn ca_bat_kha_va_thoat_duoc() {
    let vc = cau_the_gioi(Vec3::new(0.0, 1.0, 0.0), 0.1);
    let nhom = [0u32];
    // Đầu ở đúng tâm, l0 1 cm: không thể ra ngoài → hữu hạn, đúng độ dài, trả điểm tốt nhất.
    for (dau, duoi) in [(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)), (Vec3::new(0.03, 1.0, 0.0), Vec3::new(0.0, 1.05, 0.02))] {
        let v = va_cham_khop(dau, duoi, 0.01, 0.01, &vc, &nhom);
        assert!(v.is_finite());
        assert!(((v - dau).length() - 0.01).abs() < 1e-6);
        println!("bất khả: khoảng hở = {:e} m", khoang_ho(v, 0.01, &vc, &nhom).0);
    }
    // Đầu trong cầu nhưng l0 đủ dài, đuôi đâm xuyên qua tâm: phải thoát ra ngoài.
    let (dau, duoi) = (Vec3::new(0.05, 1.0, 0.0), Vec3::new(-0.1, 1.0, 0.0));
    let v = va_cham_khop(dau, duoi, 0.2, 0.01, &vc, &nhom);
    assert!(ho_doc_lap(v, 0.01, &vc) >= -1e-5 && ((v - dau).length() - 0.2).abs() < 1e-6, "{v}");
}

#[test]
fn nhom_rong_va_nan() {
    let vc = cau_the_gioi(Vec3::new(0.0, 1.0, 0.0), 0.1);
    let (dau, duoi) = (Vec3::new(0.0, 1.05, 0.0), Vec3::new(0.01, 0.98, 0.0));
    let a = va_cham_khop(dau, duoi, 0.05, 0.01, &vc, &[]);
    let b = va_cham_khop(dau, duoi, 0.05, 0.01, &va_cham_rong(), &[0]);
    let g = giu_do_dai(dau, duoi, 0.05);
    assert_eq!(a.to_array().map(f32::to_bits), g.to_array().map(f32::to_bits));
    assert_eq!(b.to_array().map(f32::to_bits), g.to_array().map(f32::to_bits));
    assert!(va_cham_khop(dau, Vec3::NAN, 0.05, 0.01, &vc, &[0]).is_nan());
}
