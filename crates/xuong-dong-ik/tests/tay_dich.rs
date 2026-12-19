//! DONG-2.4: tay với điểm đích — 500 đích trong tầm: sai ≤ 1 mm; khuỷu về phía pole ± 2°; góc khuỷu trong giới
//! hạn (0 khung vượt); ngoài tầm: sai = khoảng thiếu ± 1 mm. Hông xoay/dời ngẫu nhiên (cha không ở nghỉ).

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia};
use xuong_dong::gioi_han::thu_kiem_xuong;
use xuong_dong::khop::goc_gap_diem;
use xuong_dong::xoay_tg::{dat_tinh_tien_tg, the_gioi_d, xoay_the_gioi};
use xuong_dong_ik::kieu::*;

/// Xorshift64 → [0, 1).
struct Ngau(u64);
impl Ngau {
    fn so(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn huong(&mut self) -> V3 {
        loop {
            let v = V3::new(self.so() * 2.0 - 1.0, self.so() * 2.0 - 1.0, self.so() * 2.0 - 1.0);
            if v.length() > 0.1 && v.length() <= 1.0 {
                return v.normalize();
            }
        }
    }
}

struct Ca {
    k: BoKhung,
    cd: ChuyenDong,
    ben: Ben,
    vai: Vec<V3>,
    tam: (f64, f64),
}

/// Clip `n` khung, hông xoay ≤ 10° và dời ≤ 3 cm; tầm với [gần, xa] của cánh tay theo giới hạn khuỷu (chừa 2°).
fn ca(hat: u64, ngon: bool, ben: Ben, n: usize, r: &mut Ngau) -> Ca {
    let k = khung_gia(hat, ngon, &[]);
    let mut cd = chuyen_dong_nghi_gia(&k, n, 30.0);
    let ih = bat(&k, TenVrm::Hips).unwrap();
    for f in 0..n {
        xoay_the_gioi(&k, &mut cd, f, ih, q_truc(r.huong(), 0.17 * r.so()));
        dat_tinh_tien_tg(&k, &mut cd, f, ih, r.huong() * 0.03 * r.so());
    }
    let t = |x: TenVrm| bat(&k, theo_ben(ben, x)).unwrap();
    let (iu, il, ih) = (t(TenVrm::LeftUpperArm), t(TenVrm::LeftLowerArm), t(TenVrm::LeftHand));
    let (s0, e0, w0) = (dau_nghi(&k, iu), dau_nghi(&k, il), dau_nghi(&k, ih));
    let (a, b, g0) = ((e0 - s0).length(), (w0 - e0).length(), goc_gap_diem(s0, e0, w0));
    let gh = tra_gioi_han(theo_ben(ben, TenVrm::LeftLowerArm)).unwrap().gap;
    let d = |al: f64| (a * a + b * b + 2.0 * a * b * al.cos()).sqrt();
    let (nho, lon) = ((g0 + (gh.0 + 2.0).to_radians()).max(0.0), (g0 + (gh.1 - 2.0).to_radians()).min(168f64.to_radians()));
    let vai = (0..n).map(|f| the_gioi_d(&k, &cd, f)[iu].w_axis.truncate()).collect();
    Ca { k, cd, ben, vai, tam: (d(lon), d(nho)) }
}

fn chi(c: &Ca, x: TenVrm) -> usize {
    bat(&c.k, theo_ben(c.ben, x)).unwrap()
}

#[test]
fn trong_tam_500_dich() {
    let mut r = Ngau(0x9E37_79B9_7F4A_7C15);
    let (mut sai, mut lech_pole, mut vuot, mut n_pole) = (0f64, 0f64, 0f64, 0);
    for (hat, ngon, ben) in [(0u64, true, Ben::Trai), (5, false, Ben::Phai)] {
        let mut c = ca(hat, ngon, ben, 250, &mut r);
        let dich: Vec<V3> = c.vai.iter().map(|&s| s + r.huong() * (c.tam.0 + (c.tam.1 - c.tam.0) * r.so())).collect();
        let pole: V3 = r.huong();
        let thieu = voi_tay(&c.k, &mut c.cd, c.ben, &dich, pole, None).unwrap();
        let (iu, il, ih) = (chi(&c, TenVrm::LeftUpperArm), chi(&c, TenVrm::LeftLowerArm), chi(&c, TenVrm::LeftHand));
        let gh = tra_gioi_han(theo_ben(ben, TenVrm::LeftLowerArm)).unwrap();
        for (f, d) in dich.iter().enumerate() {
            let w = the_gioi_d(&c.k, &c.cd, f);
            let (s, e, h) = (w[iu].w_axis.truncate(), w[il].w_axis.truncate(), w[ih].w_axis.truncate());
            sai = sai.max(h.distance(*d));
            assert!(thieu[f] < 1e-9, "trong tầm thì thiếu = 0");
            let q = q_sang_d(c.cd.xoay[c.cd.o(f, il)]);
            vuot = vuot.max(thu_kiem_xuong(&c.k, &gh, il, q).unwrap());
            let truc = (h - s).normalize();
            let (pe, pp) = (e - s - (e - s).dot(truc) * truc, pole - pole.dot(truc) * truc);
            if goc_gap_diem(s, e, h) > 10f64.to_radians() && pp.length() > 0.2 {
                lech_pole = lech_pole.max(pe.angle_between(pp).to_degrees());
                n_pole += 1;
            }
        }
    }
    println!("500 đích trong tầm: sai max {:.6} mm; khuỷu lệch pole max {lech_pole:.6}° ({n_pole} khung); khuỷu vượt giới hạn max {vuot:.3e}°", sai * 1e3);
    assert!(sai <= 1e-3 && lech_pole <= 2.0 && vuot <= 1e-6 && n_pole > 300);
}

#[test]
fn ngoai_tam_sai_bang_khoang_thieu() {
    let mut r = Ngau(12345);
    let mut lech = 0f64;
    for (hat, ben) in [(1u64, Ben::Trai), (2, Ben::Phai)] {
        let mut c = ca(hat, true, ben, 100, &mut r);
        let dich: Vec<V3> = c
            .vai
            .iter()
            .enumerate()
            .map(|(f, &s)| if f % 2 == 0 { s + r.huong() * (c.tam.1 + 0.02 + 0.5 * r.so()) } else { s + r.huong() * 0.5 * c.tam.0 * r.so() })
            .collect();
        let thieu = voi_tay(&c.k, &mut c.cd, c.ben, &dich, TRUOC * -1.0, None).unwrap();
        let ih = chi(&c, TenVrm::LeftHand);
        for (f, d) in dich.iter().enumerate() {
            let h = the_gioi_d(&c.k, &c.cd, f)[ih].w_axis.truncate();
            assert!(thieu[f] > 1e-3);
            lech = lech.max((h.distance(*d) - thieu[f]).abs());
        }
    }
    println!("ngoài tầm (xa + quá gần): |sai − khoảng thiếu| max {:.6} mm", lech * 1e3);
    assert!(lech <= 1e-3);
}

#[test]
fn ban_tay_theo_huong_va_loi() {
    let k = khung_gia(3, true, &[]);
    let mut cd = chuyen_dong_nghi_gia(&k, 2, 30.0);
    let ih = bat(&k, TenVrm::RightHand).unwrap();
    let s = dau_nghi(&k, bat(&k, TenVrm::RightUpperArm).unwrap());
    let dich = vec![s + V3::new(-0.1, -0.2, 0.3); 2];
    let m = M3::from_axis_angle(LEN, 0.7);
    voi_tay(&k, &mut cd, Ben::Phai, &dich, -TRUOC, Some(&[m, m])).unwrap();
    let w = the_gioi_d(&k, &cd, 1);
    let d = M3::from_mat4(w[ih]) * xuong_dong::huong::xoay_nghi(&k, ih).transpose();
    assert!((d - m).to_cols_array().iter().all(|x| x.abs() < 1e-5), "hướng bàn tay thế giới = huong_tay");
    let mut nan = dich.clone();
    nan[1].x = f64::NAN;
    assert!(matches!(voi_tay(&k, &mut cd, Ben::Phai, &nan, TRUOC, None), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(voi_tay(&k, &mut cd, Ben::Phai, &dich[..1], TRUOC, None), Err(LoiDong::ThamSoSai(_))));
    let k2 = khung_gia(3, false, &[TenVrm::LeftHand]);
    let mut cd2 = chuyen_dong_nghi_gia(&k2, 1, 30.0);
    assert_eq!(voi_tay(&k2, &mut cd2, Ben::Trai, &[V3::ZERO], TRUOC, None), Err(LoiDong::ThieuXuong(vec![TenVrm::LeftHand])));
    let mut rong = chuyen_dong_nghi_gia(&k, 0, 30.0);
    assert_eq!(voi_tay(&k, &mut rong, Ben::Trai, &[], TRUOC, None), Ok(vec![]));
}
