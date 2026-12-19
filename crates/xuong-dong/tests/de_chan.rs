//! DONG-1.3: đế chân (`mui_nghi`, `diem_de`) — so golden `vang/dong/chan.npz` (thuần f64 < 1e-9; qua khung f32
//! ≤ 2e-5 m; thiếu Toes → `dau_ngon` = None ứng với NaN của golden) + khung thiếu Foot/Toes.

use xuong_dong::de_chan::{diem_de_thuan, mui_nghi_thuan};
use xuong_dong::gia::{khung_gia, khung_tu_nghi};
use xuong_dong::kieu::*;
use xuong_vang::kieu::Vang;

fn nap() -> Vang {
    xuong_vang::nap::nap("dong", "chan").unwrap().expect("thiếu golden vang/dong/chan.npz")
}

/// (nghi f64, dai, ten_vrm, BoKhung f32) từ golden.
fn khung_vang(v: &Vang, ca: &str) -> (Vec<M4>, Vec<f64>, Vec<(TenVrm, usize)>, BoKhung) {
    let g = |s: &str| format!("vao.{ca}.khung.{s}");
    let ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64(&g("dai")).unwrap();
    let vt = v.chuoi(&g("vrm_ten")).unwrap();
    let vx = v.i64(&g("vrm_xuong")).unwrap();
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    let bk = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
    (nghi, dai, tv, bk)
}

fn lech(a: V3, b: &[f64]) -> f64 {
    (a - V3::from_slice(b)).abs().max_element()
}

#[test]
fn vang_mui_nghi_diem_de_ba_khung() {
    let v = nap();
    let (mut m64, mut m32): (f64, f64) = (0.0, 0.0);
    for ca in ["h0_ngon", "h1_ngon", "h0_thieu"] {
        let (nghi, dai, tv, bk) = khung_vang(&v, ca);
        let tra = |t: TenVrm| tv.iter().find(|(x, _)| *x == t).map(|(_, i)| *i);
        for (ben, s) in [(Ben::Trai, "left"), (Ben::Phai, "right")] {
            let r = |k: &str| format!("ra.{ca}.{s}.{k}");
            let mui = v.f64(&r("mui_nghi")).unwrap();
            m64 = m64.max(lech(mui_nghi_thuan(&nghi, &dai, tra, ben).unwrap(), &mui));
            m32 = m32.max(lech(mui_nghi(&bk, ben).unwrap(), &mui));
            let co: Vec<i64> = v.i64(&r("diem_de.co")).unwrap();
            let xu = v.i64(&r("diem_de.xuong")).unwrap();
            let di = v.f64(&r("diem_de.diem")).unwrap();
            for (bo, w) in [(diem_de_thuan(&nghi, &dai, tra, ben).unwrap(), 0), (diem_de(&bk, ben).unwrap(), 1)] {
                let ds = [Some(bo.got), Some(bo.de), bo.dau_ngon];
                for j in 0..3 {
                    assert_eq!(ds[j].is_some(), co[j] != 0, "{ca} {s} điểm {j}");
                    match ds[j] {
                        Some(d) => {
                            assert_eq!(d.xuong as i64, xu[j]);
                            let l = lech(d.vi_tri, &di[3 * j..]);
                            if w == 0 { m64 = m64.max(l) } else { m32 = m32.max(l) }
                        }
                        None => assert!(xu[j] == -1 && di[3 * j].is_nan()),
                    }
                }
            }
        }
    }
    assert_eq!(TI_LE_GOT, v.f64("ra.TI_LE_GOT").unwrap()[0]);
    assert_eq!(TI_LE_NGON, v.f64("ra.TI_LE_NGON").unwrap()[0]);
    assert_eq!(SAN, v.f64("ra.SAN").unwrap()[0]);
    println!("mui_nghi/diem_de: thuần f64 lệch max = {m64:e}; qua khung f32 {m32:e} m");
    assert!(m64 < 1e-9 && m32 <= 2e-5);
}

#[test]
fn khung_thieu_foot_toes() {
    let k = khung_gia(2, false, &[TenVrm::LeftToes]);
    let i_f = bat(&k, TenVrm::LeftFoot).unwrap();
    let mui = mui_nghi(&k, Ben::Trai).unwrap();
    assert!((mui - sang_d(k.duoi(i_f))).length() < 1e-6, "thiếu Toes → mũi = đuôi Foot");
    let d = diem_de(&k, Ben::Trai).unwrap();
    assert!(d.dau_ngon.is_none() && d.de.xuong == i_f && d.got.vi_tri.y == SAN);
    assert!(diem_de(&k, Ben::Phai).unwrap().dau_ngon.is_some());
    let k2 = khung_gia(2, false, &[TenVrm::RightFoot, TenVrm::RightToes]);
    assert_eq!(diem_de(&k2, Ben::Phai), Err(LoiDong::ThieuXuong(vec![TenVrm::RightFoot])));
    assert_eq!(mui_nghi(&k2, Ben::Phai), Err(LoiDong::ThieuXuong(vec![TenVrm::RightFoot])));
}
