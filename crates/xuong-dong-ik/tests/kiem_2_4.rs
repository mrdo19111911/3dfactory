//! Kiểm độc lập DONG-2.4 (agent kiểm): `voi_tay` — 500 đích ngẫu nhiên trong tầm (cả hai tay): sai cổ tay ≤ 1 mm (FK lõi), khuỷu về
//! phía pole ± 2°, góc khuỷu trong giới hạn; ngoài tầm: sai = khoảng thiếu ± 1 mm; ca xấu. Tầm với suy lại độc lập từ độ dài đoạn tay.
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::goc_khop;
use xuong_dong::gioi_han_bang::tra_gioi_han;
use xuong_dong::huong::{dau_nghi, xoay_nghi};
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_ik::kieu::*;
use xuong_dong_ik::tay_dich::voi_tay;

struct Ngau(u64);
impl Ngau {
    fn u(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }
    fn huong(&mut self) -> V3 {
        loop {
            let v = V3::new(self.u(-1.0, 1.0), self.u(-1.0, 1.0), self.u(-1.0, 1.0));
            if (0.1..=1.0).contains(&v.length()) {
                return v.normalize();
            }
        }
    }
}
fn idx(k: &BoKhung, ben: Ben, t: TenVrm) -> usize {
    k.vrm_xuong(xuong_dong::tra_xuong::theo_ben(ben, t)).unwrap()
}
/// (vai, a, b, dmin, dmax): tầm với theo giới hạn khuỷu gập ∈ [−5°, 150°] so với nghỉ (chừa 1,5° cho đo).
fn tam(k: &BoKhung, ben: Ben) -> (V3, f64, f64, f64, f64) {
    tam_chua(k, ben, 1.5)
}
fn tam_chua(k: &BoKhung, ben: Ben, chua_do: f64) -> (V3, f64, f64, f64, f64) {
    let (u, l, h) = (idx(k, ben, TenVrm::LeftUpperArm), idx(k, ben, TenVrm::LeftLowerArm), idx(k, ben, TenVrm::LeftHand));
    let (v, e, c) = (dau_nghi(k, u), dau_nghi(k, l), dau_nghi(k, h));
    let (a, b) = ((e - v).length(), (c - e).length());
    let g0 = (e - v).normalize().angle_between((c - e).normalize());
    let ch = |al: f64| (a * a + b * b + 2.0 * a * b * al.cos()).max(0.0).sqrt();
    let (nho, lon) = ((g0 - 5f64.to_radians() + chua_do.to_radians()).max(0.0), g0 + 150f64.to_radians() - chua_do.to_radians());
    (v, a, b, ch(lon), ch(nho))
}
fn dat(k: &BoKhung, ben: Ben, dich: &[V3], pole: V3) -> (ChuyenDong, Vec<f64>) {
    let mut cd = ChuyenDong::nghi(k, dich.len(), 30.0, "tay");
    let thieu = voi_tay(k, &mut cd, ben, dich, pole, None).unwrap();
    (cd, thieu)
}

#[test]
fn nam_tram_dich_trong_tam() {
    let (mut m_sai, mut m_pole, mut m_gh, mut n_pole) = (0f64, 0f64, 0f64, 0usize);
    let mut r = Ngau(99);
    for (hat, ngon) in [(0u64, true), (3, false)] {
        let k = khung_gia(hat, ngon, &[]);
        for ben in [Ben::Trai, Ben::Phai] {
            let (v, _, _, dmin, dmax) = tam(&k, ben);
            let gh = tra_gioi_han(xuong_dong::tra_xuong::theo_ben(ben, TenVrm::LeftLowerArm)).unwrap();
            let (il, ih, iu) = (idx(&k, ben, TenVrm::LeftLowerArm), idx(&k, ben, TenVrm::LeftHand), idx(&k, ben, TenVrm::LeftUpperArm));
            for _ in 0..125 {
                let t = v + r.huong() * r.u(dmin + 0.01, dmax - 0.01);
                let pole = r.huong();
                let (cd, thieu) = dat(&k, ben, &[t], pole);
                let w = the_gioi_d(&k, &cd, 0);
                let sai = (w[ih].w_axis.truncate() - t).length();
                m_sai = m_sai.max(sai).max(thieu[0]);
                // Khuỷu về phía pole: phần ⟂ trục vai→cổ tay của (khuỷu − vai) so với phần ⟂ của pole.
                let (e, c) = (w[il].w_axis.truncate() - w[iu].w_axis.truncate(), w[ih].w_axis.truncate() - w[iu].w_axis.truncate());
                let ax = c.normalize();
                let (pe, pp) = (e - e.dot(ax) * ax, pole - pole.dot(ax) * ax);
                if pe.length() > 0.02 && pp.length() > 0.2 {
                    n_pole += 1;
                    m_pole = m_pole.max(pe.angle_between(pp).to_degrees());
                }
                let g = goc_khop(&k, &gh, il, xuong_dong::huong::q_sang_d(cd.xoay[cd.o(0, il)]));
                m_gh = m_gh.max((gh.gap.0 - g[1]).max(g[1] - gh.gap.1).max(0.0));
            }
        }
    }
    println!("500 đích trong tầm: sai cổ tay lớn nhất {:.5} mm; lệch pole {m_pole:.4}° ({n_pole} ca đo được); vượt giới hạn gập khuỷu {m_gh:e}°", m_sai * 1e3);
    assert!(m_sai <= 1e-3 && m_pole <= 2.0 && m_gh <= 1e-6 && n_pole > 300);
}

#[test]
fn ngoai_tam_sai_bang_khoang_thieu() {
    let k = khung_gia(1, true, &[]);
    let mut r = Ngau(7);
    let (mut m_xa, mut m_gan, mut m_bao) = (0f64, 0f64, 0f64);
    for ben in [Ben::Trai, Ben::Phai] {
        let (v, _, _, dmin, dmax) = tam_chua(&k, ben, 0.0); // giới hạn bảng chính xác (150°, −5°)
        let ih = idx(&k, ben, TenVrm::LeftHand);
        for i in 0..40 {
            let (d, mong) = if i % 2 == 0 { let t = r.u(0.03, 0.4); (dmax + t, t) } else { let t = r.u(0.02, 0.1).min(dmin - 0.01); (dmin - t, t) };
            let t = v + r.huong() * d;
            let (cd, thieu) = dat(&k, ben, &[t], r.huong());
            let sai = (the_gioi_d(&k, &cd, 0)[ih].w_axis.truncate() - t).length();
            m_bao = m_bao.max((thieu[0] - sai).abs());
            if i % 2 == 0 { m_xa = m_xa.max((sai - mong).abs()) } else { m_gan = m_gan.max((sai - mong).abs()) }
        }
    }
    println!("ngoài tầm: khoảng thiếu báo vs sai đo {:.4} mm; |sai − thiếu theo giới hạn bảng|: phía duỗi {:.3} mm, phía gập {:.3} mm (chừa 1° ở biên gập → ≈ 4,35 mm)", m_bao * 1e3, m_xa * 1e3, m_gan * 1e3);
    assert!(m_bao <= 1e-3 && m_xa <= 1e-3, "phía duỗi và khoảng thiếu báo phải ≤ 1 mm");
    assert!(m_gan <= 6e-3, "phía gập: tối đa chừa 1°");
}

#[test]
fn ca_xau() {
    let k = khung_gia(0, true, &[]);
    let (v, ..) = tam(&k, Ben::Trai);
    let ok = [v + V3::new(0.1, -0.2, 0.1)];
    let mut cd = ChuyenDong::nghi(&k, 1, 30.0, "x");
    for (ten, r) in [
        ("đích NaN", voi_tay(&k, &mut cd, Ben::Trai, &[V3::NAN], V3::Z, None)),
        ("pole NaN", voi_tay(&k, &mut cd, Ben::Trai, &ok, V3::NAN, None)),
        ("số đích ≠ khung", voi_tay(&k, &mut cd, Ben::Trai, &[V3::ZERO; 2], V3::Z, None)),
        ("huong_tay sai độ dài", voi_tay(&k, &mut cd, Ben::Trai, &ok, V3::Z, Some(&[M3::IDENTITY; 3]))),
        ("thiếu LowerArm", voi_tay(&khung_gia(0, false, &[TenVrm::LeftLowerArm]), &mut ChuyenDong::nghi(&khung_gia(0, false, &[TenVrm::LeftLowerArm]), 1, 30.0, "x"), Ben::Trai, &ok, V3::Z, None)),
    ] {
        assert!(r.is_err(), "{ten}");
    }
    for (p, pole) in [(v, V3::Z), (ok[0], V3::ZERO), (ok[0], V3::Y)] {
        let mut c = ChuyenDong::nghi(&k, 1, 30.0, "x");
        let r = voi_tay(&k, &mut c, Ben::Trai, &[p], pole, None);
        assert!(r.is_ok() && c.xoay.iter().all(|q| q.is_finite()), "đích trùng vai / pole 0 / pole ∥ trục: {r:?}");
    }
    let mut c0 = ChuyenDong::nghi(&k, 0, 30.0, "x");
    assert!(voi_tay(&k, &mut c0, Ben::Trai, &[], V3::Z, None).unwrap().is_empty());
    let _ = xoay_nghi;
}
