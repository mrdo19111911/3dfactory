//! Test bộ đo sàn trên mặt mốc giả (chỉ các mốc, mỗi mốc một đỉnh da; khe mắt cao 10 mm, rộng 30 mm, miệng 50 mm).

use super::*;
use crate::san_do::{BoDoSan, VaoSan};

fn mat_gia() -> (Vec<Vec3>, Vec<(String, u32)>) {
    let mut dinh = Vec::new();
    let mut moc = Vec::new();
    let ds: [(&str, [f32; 3]); 8] = [
        ("khoe_mat_ngoai", [0.045, 0.0, 0.0]), ("khoe_mat_trong", [0.015, 0.0, 0.0]), ("mi_tren_giua", [0.03, 0.005, 0.01]),
        ("mi_duoi_giua", [0.03, -0.005, 0.01]), ("dau_may", [0.02, 0.025, 0.01]), ("duoi_may", [0.045, 0.025, 0.0]),
        ("khoe_mieng", [0.025, -0.06, 0.01]), ("canh_mui", [0.0175, -0.035, 0.02]),
    ];
    for (ten, p) in ds {
        for (hau, s) in [("_t", 1.0f32), ("_p", -1.0)] {
            moc.push((format!("{ten}{hau}"), dinh.len() as u32));
            dinh.push(Vec3::new(p[0] * s, p[1], p[2]));
        }
    }
    (dinh, moc)
}

#[test]
fn kich_thuoc_va_may_ngoai() {
    let (nen, moc) = mat_gia();
    let n = nen.len();
    let (da, khong) = (vec![true; n], vec![false; n]);
    let bo = BoDoSan::moi(VaoSan { nen: &nen, la_da: &da, la_mat: &khong, la_luoi: &khong, moc: &moc, ham: None }).unwrap();
    assert!((bo.kt.cao_khe_mat[0] - 0.01).abs() < 1e-6 && (bo.kt.rong_khe_mat[1] - 0.03).abs() < 1e-6);
    assert!((bo.kt.rong_mieng - 0.05).abs() < 1e-6 && (bo.kt.may_mi[0] - 0.02).abs() < 1e-6);
    // Đuôi mày trái lên 5 mm: sàn 0,13 × 30 = 3,9 mm → đạt; hướng +y; đầu mày đứng yên → tỉ số lớn.
    let mut dang = nen.clone();
    dang[bo.dinh("duoi_may_t").unwrap() as usize].y += 0.005;
    let x = bo.do_nut(NutArkit::BrowOuterUpLeft, &nen, &dang).unwrap();
    assert!((x.gia_tri - 5.0).abs() < 1e-3 && (x.san - 3.9).abs() < 1e-3, "{x:?}");
    assert!(x.dat(), "{x:?}");
    // Bên phải không dời → trượt sàn.
    assert!(!bo.do_nut(NutArkit::BrowOuterUpRight, &nen, &dang).unwrap().dat_san());
    // Hướng sai (đuôi mày xuống) → trượt hướng.
    dang[bo.dinh("duoi_may_t").unwrap() as usize].y -= 0.01;
    assert!(!bo.do_nut(NutArkit::BrowOuterUpLeft, &nen, &dang).unwrap().dat_huong());
    assert!(bo.do_nut(NutArkit::JawOpen, &nen, &dang).is_err(), "thiếu hàm → lỗi");
}

/// Mặt giả + mốc má dưới, stomion, môi giữa; mỗi bên một mảng da 5×5 đỉnh (bước 2 mm) quanh má dưới, nằm trên mặt
/// phẳng pháp tuyến (s·0,8; −0,36; 0,48) — má hơi chúc xuống như mặt thật. Trả (đỉnh, mốc, pháp tuyến bên trái).
fn mat_gia_ma() -> (Vec<Vec3>, Vec<(String, u32)>, Vec3) {
    let (mut dinh, mut moc) = mat_gia();
    let n = Vec3::new(0.8, -0.36, 0.48).normalize();
    let (u, v) = (n.cross(Vec3::Y).normalize(), n.cross(n.cross(Vec3::Y)).normalize());
    for (ten, p) in [("stomion", Vec3::new(0.0, -0.06, 0.045)), ("moi_tren_giua", Vec3::new(0.0, -0.058, 0.045)), ("moi_duoi_giua", Vec3::new(0.0, -0.062, 0.045))] {
        moc.push((ten.to_string(), dinh.len() as u32));
        dinh.push(p);
    }
    for (hau, s) in [("_t", 1.0f32), ("_p", -1.0)] {
        let c = Vec3::new(0.05 * s, -0.055, 0.0);
        let g = |w: Vec3| Vec3::new(w.x * s, w.y, w.z);
        for a in -2..=2 {
            for b in -2..=2 {
                if a == 0 && b == 0 {
                    moc.push((format!("ma_duoi{hau}"), dinh.len() as u32));
                }
                dinh.push(c + g(u) * (0.002 * a as f32) + g(v) * (0.002 * b as f32));
            }
        }
    }
    (dinh, moc, n)
}

#[test]
fn phong_ma_theo_phap_tuyen_va_khe_mat_theo_chieu_cao() {
    let (nen, moc, n) = mat_gia_ma();
    let k = nen.len();
    let (da, khong) = (vec![true; k], vec![false; k]);
    let bo = BoDoSan::moi(VaoSan { nen: &nen, la_da: &da, la_mat: &khong, la_luoi: &khong, moc: &moc, ham: None }).unwrap();
    let (it, ip) = (bo.dinh("ma_duoi_t").unwrap(), bo.dinh("ma_duoi_p").unwrap());
    let ph = bo.phap_cuc_bo(it, bo.r_mat(), 0.5 * (nen[it as usize] + nen[ip as usize]));
    assert!(ph.dot(n) > 0.999, "pháp tuyến cục bộ {ph} ≠ {n}");
    // Cả hai má phồng 6 mm theo pháp tuyến (sàn 0,1 × 50 = 5 mm): đạt sàn + hướng; hóp vào: trượt cả hai.
    let phong = |k: f32| -> Vec<Vec3> {
        let mut d = nen.clone();
        for (i, s) in [(it, 1.0f32), (ip, -1.0)] {
            d[i as usize] += Vec3::new(n.x * s, n.y, n.z) * k;
        }
        d
    };
    let x = bo.do_nut(NutArkit::CheekPuff, &nen, &phong(0.006)).unwrap();
    assert!(x.dat() && (x.gia_tri - 6.0).abs() < 1e-2 && x.cos > 0.99, "{x:?}");
    let x = bo.do_nut(NutArkit::CheekPuff, &nen, &phong(-0.006)).unwrap();
    assert!(!x.dat_san() && !x.dat_huong(), "{x:?}");
    // Blink: mí trên xuống đúng độ cao mí dưới nhưng lệch x 2 mm, z 1,5 mm (bề dày mí) → khe 0 (khép kín).
    let mut dang = nen.clone();
    let (t, d) = (bo.dinh("mi_tren_giua_t").unwrap() as usize, bo.dinh("mi_duoi_giua_t").unwrap() as usize);
    dang[t] = dang[d] + Vec3::new(0.002, 0.0, 0.0015);
    let x = bo.do_nut(NutArkit::EyeBlinkLeft, &nen, &dang).unwrap();
    assert!(x.dat() && x.kiem.abs() < 1e-4, "{x:?}");
    // Mí trên còn cao hơn mí dưới 1 mm (> 0,03 × 10 mm) → trượt kiểm.
    dang[t].y += 0.001;
    assert!(!bo.do_nut(NutArkit::EyeBlinkLeft, &nen, &dang).unwrap().dat_kiem());
}
