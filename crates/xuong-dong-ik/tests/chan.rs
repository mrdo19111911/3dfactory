//! DONG-2.3: `dat_chan` — so golden `vang/dong/chan.npz` (ra.<ca>.dat_chan.the_gioi.*) ở THẾ GIỚI (G-golden:
//! vị trí ≤ 2e-5 m, hướng xương ≤ 1e-4 rad) + T-ik (cổ chân sai ≤ 0,1 mm khi đích trong tầm) + đầu vào hỏng.

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia, khung_tu_nghi};
use xuong_dong::xoay_tg::{dat_tinh_tien_tg, the_gioi_d, xoay_the_gioi};
use xuong_dong_ik::kieu::*;
use xuong_vang::kieu::Vang;

fn nap() -> Vang {
    xuong_vang::nap::nap("dong", "chan").unwrap().expect("thiếu golden vang/dong/chan.npz")
}

fn khung_vang(v: &Vang, ca: &str) -> BoKhung {
    let g = |s: &str| format!("vao.{ca}.khung.{s}");
    let ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64(&g("dai")).unwrap();
    let vt = v.chuoi(&g("vrm_ten")).unwrap();
    let vx = v.i64(&g("vrm_xuong")).unwrap();
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap()
}

fn cd_vang(v: &Vang, ca: &str, k: &BoKhung) -> ChuyenDong {
    let x = v.f64(&format!("vao.{ca}.dat_chan.cd_truoc.xoay")).unwrap();
    let t = v.f64(&format!("vao.{ca}.dat_chan.cd_truoc.tinh_tien")).unwrap();
    let f = x.len() / (4 * k.so_xuong());
    let mut cd = ChuyenDong::nghi(k, f, 30.0, "vang");
    cd.xoay = x.chunks(4).map(|q| glam::Quat::from_xyzw(q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32)).collect();
    cd.tinh_tien = t.chunks(3).map(|p| glam::Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)).collect();
    cd
}

fn v3s(a: &[f64]) -> Vec<V3> {
    a.chunks(3).map(V3::from_slice).collect()
}

fn m3s(a: &[f64]) -> Vec<M3> {
    a.chunks(9).map(|m| M3::from_cols_slice(m).transpose()).collect()
}

/// Gọi dat_chan hai bên như `_sinh_dong_chan._dat_chan`; trả (lệch vị trí max, lệch hướng max rad, sai T-ik max).
fn chay_ca(v: &Vang, ca: &str) -> (f64, f64, f64, usize) {
    let k = khung_vang(v, ca);
    let mut cd = cd_vang(v, ca, &k);
    let mut dich = Vec::new();
    for (ben, s) in [(Ben::Trai, "left"), (Ben::Phai, "right")] {
        let g = |x: &str| format!("vao.{ca}.dat_chan.{s}.{x}");
        let co = v3s(&v.f64(&g("co_chan")).unwrap());
        let db = m3s(&v.f64(&g("D_ban")).unwrap());
        let dn = (v.i64(&g("co_D_ngon")).unwrap()[0] != 0).then(|| m3s(&v.f64(&g("D_ngon")).unwrap()));
        let hg = V3::from_slice(&v.f64(&g("huong_goi")).unwrap());
        dat_chan_goi(&k, &mut cd, ben, &co, Some(&db), dn.as_deref(), hg).unwrap();
        dich.push((ben, co));
    }
    let r = |x: &str| v3s(&v.f64(&format!("ra.{ca}.dat_chan.the_gioi.{x}")).unwrap());
    let (dau, duoi) = (r("dau"), r("duoi"));
    let b = k.so_xuong();
    let (mut mv, mut mh, mut mik, mut n_tam) = (0f64, 0f64, 0f64, 0usize);
    for f in 0..cd.so_khung {
        let w = the_gioi_d(&k, &cd, f);
        for i in 0..b {
            let p = w[i].w_axis.truncate();
            let q = p + w[i].y_axis.truncate() * k.xuong[i].dai as f64;
            mv = mv.max((p - dau[f * b + i]).length()).max((q - duoi[f * b + i]).length());
            let (h1, h2) = ((q - p).normalize(), (duoi[f * b + i] - dau[f * b + i]).normalize());
            mh = mh.max(h1.angle_between(h2));
        }
        for (ben, co) in &dich {
            let t = |x: TenVrm| k.vrm_xuong(theo_ben(*ben, x)).unwrap();
            let (iu, il, i_f) = (t(TenVrm::LeftUpperLeg), t(TenVrm::LeftLowerLeg), t(TenVrm::LeftFoot));
            let (a, c) = (k.dau(il).distance(k.dau(iu)) as f64, k.dau(i_f).distance(k.dau(il)) as f64);
            let kc = co[f].distance(w[iu].w_axis.truncate());
            if kc < (a + c) * (1.0 - 1e-4) && kc > (a - c).abs() + 1e-4 {
                n_tam += 1;
                mik = mik.max(w[i_f].w_axis.truncate().distance(co[f]));
            }
        }
    }
    (mv, mh, mik, n_tam)
}

#[test]
fn vang_dat_chan_ba_khung() {
    let v = nap();
    for ca in ["h0_ngon", "h1_ngon", "h0_thieu"] {
        let (mv, mh, mik, n) = chay_ca(&v, ca);
        println!("{ca}: lệch golden vị trí {mv:e} m, hướng {mh:e} rad; T-ik {n} khung-chân trong tầm, sai max {mik:e} m");
        assert!(mv <= 2e-5 && mh <= 1e-4, "{ca}: G-golden trượt");
        assert!(n > 0 && mik <= 1e-4, "{ca}: T-ik trượt");
    }
}

/// Khung giả roll xorshift, hông xoay/dời theo khung, đích trong tầm phủ rộng: cổ chân sai ≤ 0,1 mm, gối về trước.
#[test]
fn t_ik_khung_gia_dich_rong() {
    for (hat, ngon) in [(0u64, true), (3, false)] {
        let k = khung_gia(hat, ngon, &[]);
        let f_n = 200;
        let mut cd = chuyen_dong_nghi_gia(&k, f_n, 30.0);
        let ih = bat(&k, TenVrm::Hips).unwrap();
        for f in 0..f_n {
            let s = f as f64 * 0.37;
            xoay_the_gioi(&k, &mut cd, f, ih, q_truc(V3::new(s.sin(), 1.0, s.cos()), 0.25 * (s * 1.3).sin()));
            dat_tinh_tien_tg(&k, &mut cd, f, ih, V3::new(0.03 * s.cos(), -0.08 * (s * 0.7).sin().abs(), 0.02 * s.sin()));
        }
        let mut mik = 0f64;
        for ben in [Ben::Trai, Ben::Phai] {
            let i_f = bat(&k, theo_ben(ben, TenVrm::LeftFoot)).unwrap();
            let il = bat(&k, theo_ben(ben, TenVrm::LeftLowerLeg)).unwrap();
            let co0 = dau_nghi(&k, i_f);
            let dich: Vec<V3> = (0..f_n)
                .map(|f| {
                    let s = f as f64 * 0.21;
                    co0 + V3::new(0.06 * s.sin(), 0.1 + 0.25 * (s * 0.5).sin().abs(), 0.2 * s.cos())
                })
                .collect();
            dat_chan(&k, &mut cd, ben, &dich, None, None).unwrap();
            for (f, d) in dich.iter().enumerate() {
                let w = the_gioi_d(&k, &cd, f);
                let (goi, ch) = (w[il].w_axis.truncate(), w[i_f].w_axis.truncate());
                let hong = w[bat(&k, theo_ben(ben, TenVrm::LeftUpperLeg)).unwrap()].w_axis.truncate();
                let (a, c) = (goi.distance(hong), ch.distance(goi));
                assert!((d.distance(hong) - (a + c)) < -1e-3, "đích thử phải trong tầm (khung {f})");
                mik = mik.max(ch.distance(*d));
                let lech = goi - (hong + (ch - hong) * (goi - hong).dot(ch - hong) / (ch - hong).length_squared());
                assert!(lech.dot(TRUOC) > -1e-9, "gối phải chìa về trước (khung {f})");
            }
        }
        println!("khung giả hạt {hat}: T-ik sai max {mik:e} m");
        assert!(mik <= 1e-4);
    }
}

#[test]
fn dau_vao_hong_tra_loi() {
    let k = khung_gia(1, false, &[]);
    let mut cd = chuyen_dong_nghi_gia(&k, 4, 30.0);
    let mut dich = xuong_dong_ik::gia::dich_co_chan_nghi(&k, Ben::Trai, 4);
    assert!(matches!(dat_chan(&k, &mut cd, Ben::Trai, &dich[..3], None, None), Err(LoiDong::ThamSoSai(_))));
    dich[2].y = f64::NAN;
    let truoc = cd.clone();
    assert!(matches!(dat_chan(&k, &mut cd, Ben::Trai, &dich, None, None), Err(LoiDong::ThamSoSai(_))));
    assert_eq!(cd, truoc, "lỗi thì không sửa cd");
    let k2 = khung_gia(1, false, &[TenVrm::RightToes, TenVrm::RightFoot]);
    let mut cd2 = chuyen_dong_nghi_gia(&k2, 2, 30.0);
    let r = dat_chan(&k2, &mut cd2, Ben::Phai, &[V3::ZERO; 2], None, None);
    assert_eq!(r, Err(LoiDong::ThieuXuong(vec![TenVrm::RightFoot])));
    let mut rong = chuyen_dong_nghi_gia(&k, 0, 30.0);
    assert!(dat_chan(&k, &mut rong, Ben::Trai, &[], None, None).is_ok());
    let mut lech = chuyen_dong_nghi_gia(&k2, 2, 30.0);
    let d2 = xuong_dong_ik::gia::dich_co_chan_nghi(&k, Ben::Trai, 2);
    assert!(dat_chan(&k, &mut lech, Ben::Trai, &d2, None, None).is_err(), "cd khác số xương khung");
}
