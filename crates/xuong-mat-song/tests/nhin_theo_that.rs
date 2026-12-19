//! MAT-8.1 trên mắt THẬT (Antonia): tâm quay + trục nghỉ từ `nhan_cau_hinh::tim_mat`, 8 núm từ `nhin_theo_dau`,
//! dáng lưới qua đúng đường trộn (`xuong_mat::tron`, vùng mí + nhãn cầu). Trục mắt đo lại TỪ ĐỈNH LƯỚI MẮT đã
//! trộn (phép quay cứng qua 3 đỉnh, kiểm dư trên mọi đỉnh mắt), không lấy từ công thức của tác giả.
//! - điểm 1 m từ giữa hai tâm mắt, lệch 20° theo 24 phương vị: khoảng cách điểm → mỗi trục ≤ 5 mm;
//! - kẹp: điểm 60° ngang / 50° lên / 60° xuống → góc nhãn cầu thật = 35 / 25 / 30° (±0,5°, như MAT-5.3);
//! - thời gian mỗi khung (nhìn theo + liếc).
//! Chạy: `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-mat-song --offline --release --test nhin_theo_that -- --nocapture`.

#[path = "../../xuong-mat-vung/tests/chung_mat/mod.rs"]
mod chung_mat;
#[path = "../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
#[path = "../../xuong-mat-vung/tests/nap_mat/mod.rs"]
mod nap_mat;
#[path = "../../xuong-mat-vung/tests/nap_moi/mod.rs"]
#[allow(dead_code)]
mod nap_moi;

use glam::{Mat3, Quat};
use std::hint::black_box;
use std::time::Instant;
use xuong_kieu::kieu::{Trs, Vec3};
use xuong_mat::kieu::{Muc, NutArkit, TrongNut, VaoVung};
use xuong_mat_song::kieu::{GioiHanMat, GocMat, MatDau, ThamSoLiec};
use xuong_mat_song::liec::liec_ts;
use xuong_mat_song::nhin_theo::nhin_theo_dau;
use xuong_mat_song::nhin_theo_do::{diem_hoi_tu, kc_toi_tia};
use xuong_mat_vung::nhan_cau_hinh::tim_mat;

/// Phép quay cứng quanh `c` đưa đỉnh `a` sang `b`, dựng từ 3 đỉnh trải rộng; trả (quay, dư lớn nhất m trên mọi đỉnh).
fn quay_cung(c: Vec3, a: &[Vec3], b: &[Vec3], truc: Vec3) -> (Quat, f32) {
    let r = |i: usize| a[i] - c;
    let chon = |f: &dyn Fn(Vec3) -> f32| (0..a.len()).max_by(|&i, &j| f(r(i)).total_cmp(&f(r(j)))).unwrap_or(0);
    let i0 = chon(&|v| v.dot(truc));
    let i1 = chon(&|v| v.cross(r(i0)).length());
    let n = r(i0).cross(r(i1));
    let i2 = chon(&|v| v.dot(n).abs());
    let khung = |p: [Vec3; 3]| {
        let e1 = p[0].normalize();
        let e2 = p[0].cross(p[1]).normalize();
        Mat3::from_cols(e1, e2, e1.cross(e2))
    };
    let (k0, k1) = (khung([r(i0), r(i1), r(i2)]), khung([b[i0] - c, b[i1] - c, b[i2] - c]));
    let q = Quat::from_mat3(&(k1 * k0.transpose())).normalize();
    let du = a.iter().zip(b).map(|(p, s)| (q * (*p - c) + c).distance(*s)).fold(0.0f32, f32::max);
    (q, du)
}

fn cap(w: &TrongNut) -> Vec<(NutArkit, f32)> {
    NutArkit::tat_ca().filter(|n| w[n.chi_so()] != 0.0).map(|n| (n, w[n.chi_so()])).collect()
}

#[test]
fn hoi_tu_va_kep_tren_mat_that() {
    let Some(bo) = chung_mat::Bo::nap() else { return };
    let vao = VaoVung { luoi: &bo.du.du.nv, nen_goc: &bo.nen, l3: &[], nhom: &bo.du.du.nhom, khop: &bo.du.du.khop, muc: Muc::Phim };
    let mc = tim_mat(&vao).expect("tìm mắt");
    let mat = [0, 1].map(|b| MatDau { tam: mc[b].tam, truc: mc[b].truc });
    println!("tâm L {:?} R {:?}; trục L {:?} R {:?}", mat[0].tam, mat[1].tam, mat[0].truc, mat[1].truc);
    let gh = GioiHanMat::MAC_DINH;
    let giua = (mat[0].tam + mat[1].tam) * 0.5;
    let dinh: [Vec<usize>; 2] = [0, 1].map(|b| mc[b].dinh.iter().map(|&i| i as usize).collect());
    let truc_that = |dang: &[Vec3], b: usize| {
        let (a, s): (Vec<Vec3>, Vec<Vec3>) = dinh[b].iter().map(|&i| (bo.nen[i], dang[i])).unzip();
        let (q, du) = quay_cung(mat[b].tam, &a, &s, mat[b].truc);
        (q, (q * mat[b].truc).normalize(), du)
    };
    let (mut lon, mut lon_hoi, mut du_lon) = (0.0f32, 0.0f32, 0.0f32);
    for k in 0..24 {
        let (l, p) = (20f32.to_radians(), (15.0 * k as f32).to_radians());
        let diem = giua + Vec3::new(l.sin() * p.cos(), l.sin() * p.sin(), l.cos());
        let mut w = [0.0f32; 52];
        let kq = nhin_theo_dau(diem, &Trs::DON_VI, &mat, GocMat::default(), &gh, &mut w);
        assert!(!kq.kep[0] && !kq.kep[1]);
        let dang = bo.dang(&cap(&w));
        let ((_, dl, du0), (_, dr, du1)) = (truc_that(&dang, 0), truc_that(&dang, 1));
        let kc = [kc_toi_tia(diem, mat[0].tam, dl), kc_toi_tia(diem, mat[1].tam, dr)];
        let hoi = diem_hoi_tu(mat[0].tam, dl, mat[1].tam, dr).distance(diem);
        println!("pv {:>5.1}°: L ngang {:>7.3} dọc {:>7.3} | R ngang {:>7.3} dọc {:>7.3} | điểm→trục L {:.4} R {:.4} mm, điểm hội tụ {:.4} mm, dư cứng {:.5} mm",
            15.0 * k as f32, kq.goc[0].ngang, kq.goc[0].doc, kq.goc[1].ngang, kq.goc[1].doc, kc[0] * 1e3, kc[1] * 1e3, hoi * 1e3, du0.max(du1) * 1e3);
        lon = lon.max(kc[0]).max(kc[1]);
        lon_hoi = lon_hoi.max(hoi);
        du_lon = du_lon.max(du0).max(du1);
    }
    println!("DO nhin_hoi_tu_truc_max_mm={:.4} mm", lon * 1e3);
    println!("DO nhin_hoi_tu_diem_max_mm={:.4} mm", lon_hoi * 1e3);
    println!("DO nhin_du_quay_cung_mm={:.5} mm", du_lon * 1e3);
    println!("HỘI TỤ: điểm → trục lớn nhất {:.4} mm; điểm hội tụ → điểm lớn nhất {:.4} mm; dư quay cứng {:.5} mm (ngưỡng 5 mm)", lon * 1e3, lon_hoi * 1e3, du_lon * 1e3);
    assert!(lon <= 5e-3 && lon_hoi <= 5e-3);
    // Kẹp: góc nhãn cầu thật (đo từ đỉnh) = giới hạn.
    let mut hong = Vec::new();
    // Cách chấm: thành phần bị kẹp của véc-tơ trục–góc THẬT (ngang = quanh +Y, dọc = quanh −X) = giới hạn; tổng
    // góc quay có thể lớn hơn vì mắt thật nghỉ lệch ra ~5° nên nhìn thẳng lên vẫn cần thêm thành phần ngang.
    for (ten, huong, thanh_phan, muc_tieu) in [
        ("trái 60°", Vec3::new(60f32.to_radians().sin(), 0.0, 60f32.to_radians().cos()), 0, gh.ngang),
        ("phải 60°", Vec3::new(-60f32.to_radians().sin(), 0.0, 60f32.to_radians().cos()), 0, -gh.ngang),
        ("lên 50°", Vec3::new(0.0, 50f32.to_radians().sin(), 50f32.to_radians().cos()), 1, gh.len),
        ("xuống 60°", Vec3::new(0.0, -60f32.to_radians().sin(), 60f32.to_radians().cos()), 1, -gh.xuong),
    ] {
        let mut w = [0.0f32; 52];
        let kq = nhin_theo_dau(giua + huong, &Trs::DON_VI, &mat, GocMat::default(), &gh, &mut w);
        let dang = bo.dang(&cap(&w));
        for b in 0..2 {
            let q = truc_that(&dang, b).0;
            let v = q.to_scaled_axis();
            let (ngang, doc) = (v.y.to_degrees(), -v.x.to_degrees());
            let g = [ngang, doc][thanh_phan];
            println!("kẹp {ten} mắt {}: kẹp={} thật ngang {ngang:.3}° dọc {doc:.3}° (tổng {:.3}°; mục tiêu {} = {muc_tieu})",
                ["L", "R"][b], kq.kep[b], q.angle_between(Quat::IDENTITY).to_degrees(), ["ngang", "dọc"][thanh_phan]);
            if !kq.kep[b] || (g - muc_tieu).abs() > 0.5 {
                hong.push(format!("{ten} {b}: {g}"));
            }
        }
    }
    assert!(hong.is_empty(), "{hong:?}");
}

#[test]
fn thoi_gian_moi_khung() {
    let mat = xuong_mat_song::gia::hai_mat_dau();
    let (gh, ts) = (GioiHanMat::MAC_DINH, ThamSoLiec::MAC_DINH);
    let dau = Trs { t: Vec3::new(0.0, 1.5, 0.0), r: Quat::from_rotation_y(0.3), s: Vec3::ONE };
    let mut w = [0.0f32; 52];
    let so = 1_000_000;
    let t0 = Instant::now();
    for f in 0..so {
        let t = f as f32 / 60.0;
        let lech = liec_ts(t, 11, &ts);
        let diem = Vec3::new((t * 0.7).sin(), 1.5 + 0.3 * (t * 0.3).cos(), 1.0);
        black_box(nhin_theo_dau(black_box(diem), &dau, &mat, lech, &gh, &mut w));
    }
    let ns = t0.elapsed().as_secs_f64() * 1e9 / so as f64;
    println!("DO nhin_theo_ns_khung={ns:.1} ns");
    println!("nhìn theo + liếc: {ns:.1} ns/khung ({so} khung)");
    assert!(ns < 10_000.0);
}
