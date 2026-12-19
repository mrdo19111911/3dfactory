//! TOC-2.4 (bổ sung): collider CHỒNG nhau. Fuzz 10⁴ ca seed cố định (1–5 cầu/viên nang chồng ngẫu nhiên,
//! đầu trong/ngoài): đối chiếu tính khả thi bằng lấy mẫu dày (4000 hướng Fibonacci + xoay ngẫu nhiên) trên
//! mặt cầu bán kính l0 quanh đầu. Ca khả thi → kết quả ở ngoài (hở ≥ −1e-5 m); cờ bất khả khớp kết quả.

use xuong_kieu::kieu::{Cau, DQuat, DVec3, HinhVaCham, VienNang};
use xuong_lo_xo::kieu::*;
use xuong_lo_xo::va_cham_khop::va_cham_khop_d;
use xuong_va_cham::gia::XorShift;

const SO_CA: usize = 10_000;
const SO_MAU: usize = 4000;
const DUNG_SAI: f64 = 1e-5;

/// Khoảng hở ĐỘC LẬP (f64, tự tính): min(kc tới tâm/trục − r) − r_cham.
fn ho_doc_lap(p: DVec3, r_cham: f64, vc: &VaChamTheGioi) -> f64 {
    let mut m = f64::INFINITY;
    for h in &vc.hinh {
        let (kc, r) = match h {
            HinhVaCham::Cau(c) => ((p - c.tam.as_dvec3()).length(), c.r),
            HinhVaCham::VienNang(v) => {
                let (a, b) = (v.a.as_dvec3(), v.b.as_dvec3());
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-300)).clamp(0.0, 1.0);
                ((p - (a + (b - a) * t)).length(), v.r)
            }
        };
        m = m.min(kc - r as f64 - r_cham);
    }
    m
}

/// Bộ collider ngẫu nhiên chồng nhau quanh gốc toạ độ (một nhóm chứa tất cả).
fn sinh_vc(r: &mut XorShift) -> VaChamTheGioi {
    let n = 1 + r.chi_so(5);
    let hinh = (0..n)
        .map(|_| {
            let tam = r.vec3(Vec3::splat(-0.12), Vec3::splat(0.12));
            let ban_kinh = r.khoang(0.02, 0.12);
            if r.chi_so(2) == 0 {
                HinhVaCham::Cau(Cau { xuong: 0, tam, r: ban_kinh })
            } else {
                let lech = r.vec3(Vec3::splat(-0.12), Vec3::splat(0.12));
                HinhVaCham::VienNang(VienNang { xuong: 0, a: tam - lech, b: tam + lech, r: ban_kinh })
            }
        })
        .collect::<Vec<_>>();
    VaChamTheGioi { nhom: vec![(0..n as u32).collect()], hinh }
}

/// Hở lớn nhất qua lấy mẫu dày trên mặt cầu (tâm `dau`, bán kính `l0`), hướng Fibonacci xoay `q`.
fn ho_max_mau(dau: DVec3, l0: f64, r_cham: f64, vc: &VaChamTheGioi, q: DQuat) -> f64 {
    (0..SO_MAU)
        .map(|i| {
            let y = 1.0 - (2.0 * i as f64 + 1.0) / SO_MAU as f64;
            let rr = (1.0 - y * y).sqrt();
            let (s, c) = (i as f64 * 2.399_963_229_728_653).sin_cos();
            ho_doc_lap(dau + q * DVec3::new(rr * c, y, rr * s) * l0, r_cham, vc)
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn fuzz_collider_chong_10_mu_4_ca() {
    let mut r = XorShift::moi(0xC0_11DE_2026);
    let (mut kha_thi, mut vi_pham, mut bat_kha, mut co_sai, mut kho) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut ho_min_kt, mut sai_dai, mut thieu_bk, mut kem_1mm) = (f64::INFINITY, 0.0f64, 0.0f64, 0usize);
    for _ in 0..SO_CA {
        let vc = sinh_vc(&mut r);
        // Đầu: nửa số ca sát tâm một hình (thường nằm trong vùng chồng), nửa còn lại rải rộng.
        let lech = r.vec3(Vec3::splat(-0.08), Vec3::splat(0.08));
        let dau = match (r.chi_so(2), &vc.hinh[r.chi_so(vc.hinh.len())]) {
            (0, HinhVaCham::Cau(c)) => c.tam + lech,
            (0, HinhVaCham::VienNang(v)) => (v.a + v.b) * 0.5 + lech,
            _ => r.vec3(Vec3::splat(-0.2), Vec3::splat(0.2)),
        }
        .as_dvec3();
        let l0 = r.khoang(0.01, 0.15) as f64;
        let r_cham = r.khoang(0.0, 0.02);
        // Đuôi: thường hướng vào giữa đám collider (ca khó: điểm đích lấn sâu).
        let duoi = r.vec3(Vec3::splat(-0.1), Vec3::splat(0.1)).as_dvec3();
        let q = DQuat::from_scaled_axis(r.vec3(Vec3::splat(-3.0), Vec3::splat(3.0)).as_dvec3());
        let (p, bk) = va_cham_khop_d(dau, duoi, l0, r_cham, &vc, &[0]);
        assert!(p.is_finite());
        sai_dai = sai_dai.max(((p - dau).length() - l0).abs() / l0);
        let ho = ho_doc_lap(p, r_cham as f64, &vc);
        let ho_mau = ho_max_mau(dau, l0, r_cham as f64, &vc, q);
        let chieu = dau + (duoi - dau).try_normalize().unwrap_or(DVec3::Y) * l0;
        kho += (ho_mau >= 0.0 && ho_doc_lap(chieu, r_cham as f64, &vc) < 0.0) as usize;
        bat_kha += bk as usize;
        // Cờ phải khớp kết quả: không bất khả ⇒ ở ngoài.
        co_sai += (!bk && ho < -DUNG_SAI) as usize;
        if ho_mau >= 0.0 {
            kha_thi += 1;
            ho_min_kt = ho_min_kt.min(ho);
            vi_pham += (ho < -DUNG_SAI) as usize;
        } else if bk {
            // Bất khả: điểm trả về không lấn sâu hơn đáng kể so với điểm ít lấn nhất của lấy mẫu.
            thieu_bk = thieu_bk.max(ho_mau - ho);
            kem_1mm += (ho_mau - ho > 1e-3) as usize;
        }
    }
    println!(
        "fuzz {SO_CA} ca: khả thi {kha_thi} (khó — điểm chiếu đầu tiên lấn: {kho}), vi phạm {vi_pham}, hở min (khả thi) {ho_min_kt:e} m, bất khả báo {bat_kha}, \
         cờ sai {co_sai}, sai độ dài max {sai_dai:e}, bất khả: kém lấy mẫu tối đa {thieu_bk:e} m ({kem_1mm} ca kém > 1 mm)"
    );
    assert!(kha_thi > 1000, "quá ít ca khả thi ({kha_thi}) — fuzz không có ý nghĩa");
    assert!(kho > 1000, "quá ít ca khó ({kho})");
    assert!(SO_CA - kha_thi > 500, "quá ít ca bất khả — fuzz không thử nhánh bất khả");
    assert_eq!(vi_pham, 0, "ca khả thi mà vẫn lấn");
    assert_eq!(co_sai, 0, "báo khả thi mà lấn");
    assert!(sai_dai < 1e-12, "độ dài {sai_dai}");
    // Bất khả: điểm trả về gần điểm ít lấn nhất của lấy mẫu dày (≤ 1 mm) ở ≥ 99 % số ca.
    assert!(kem_1mm * 100 <= SO_CA - kha_thi, "{kem_1mm} ca bất khả kém lấy mẫu > 1 mm");
}

#[test]
fn cau_va_vien_nang_chong_dau_ket_giua() {
    // Đầu nằm trong vùng giao cầu + viên nang; khe hở hẹp phía trên: phải tìm ra khe.
    let vc = VaChamTheGioi {
        hinh: vec![
            HinhVaCham::Cau(Cau { xuong: 0, tam: Vec3::new(-0.05, 0.0, 0.0), r: 0.08 }),
            HinhVaCham::VienNang(VienNang { xuong: 0, a: Vec3::new(0.05, -0.1, 0.0), b: Vec3::new(0.05, 0.0, 0.0), r: 0.08 }),
        ],
        nhom: vec![vec![0, 1]],
    };
    let dau = DVec3::new(0.0, 0.02, 0.0);
    for duoi in [DVec3::new(0.0, -0.2, 0.0), DVec3::new(0.3, 0.0, 0.0), DVec3::new(-0.3, 0.0, 0.1)] {
        let (p, bk) = va_cham_khop_d(dau, duoi, 0.1, 0.01, &vc, &[0]);
        let ho = ho_doc_lap(p, 0.01, &vc);
        println!("đuôi {duoi}: hở {ho:e}, bất khả {bk}");
        assert!(!bk && ho >= -DUNG_SAI, "{p} hở {ho}");
        assert!(((p - dau).length() - 0.1).abs() < 1e-12);
    }
}
