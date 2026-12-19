//! DONG-3.2: thở — G-golden (`tho_h0_ngon`, `tho_h0_thieu`) ≤ 2e-5 m / 1e-4 rad; T-lap ≤ 1,5; hướng nhìn của đầu
//! lệch nghỉ ≤ 0,2°; gia tốc ≤ 2 m/s²; tham số sai → lỗi.

mod chung_tac;
use chung_tac::*;
use xuong_dong_do::kieu::{do_gia_toc, do_lap};
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

#[test]
fn vang_hai_ca() {
    for ca in ["tho_h0_ngon", "tho_h0_thieu"] {
        let v = nap(ca).unwrap_or_else(|| panic!("thiếu {ca}"));
        let k = khung_vang(&v, "vao.");
        let s = &v.chuoi("vao.tham_so_json").unwrap()[0];
        let chu_ky = json(s, "chu_ky").map_or(4.0, |x| x.parse().unwrap());
        let ra = tho(&k, chu_ky, v.f64("vao.fps").unwrap()[0]).unwrap();
        assert_eq!(ra.cd.so_khung as f64, v.f64("ra.so_khung").unwrap()[0]);
        let ck: f64 = ra.cd.meta["chu_ky"].parse().unwrap();
        assert!((ck - v.f64("ra.meta.chu_ky").unwrap()[0]).abs() < 1e-12);
        let (mp, mh) = lech_the_gioi(&k, &ra.cd, &v, "ra.cd.");
        println!("{ca}: F={}, vị trí lệch {mp:.2e} m, hướng {mh:.2e} rad", ra.cd.so_khung);
        assert!(mp <= 2e-5 && mh <= 1e-4);
    }
}

#[test]
fn tieu_chuan_khung_gia() {
    for (ten, k) in cac_khung_gia() {
        for (ck, fps) in [(4.0, 30.0), (3.0, 24.0), (2.0, 60.0), (8.0, 30.0)] {
            let ra = tho(&k, ck, fps).unwrap();
            let h = bat(&k, TenVrm::Head).unwrap();
            let d0 = xoay_nghi(&k, h);
            let mut nhin: f64 = 0.0;
            for f in 0..ra.cd.so_khung {
                let r = M3::from_mat4(the_gioi_d(&k, &ra.cd, f)[h]);
                for j in 0..3 {
                    nhin = nhin.max(r.col(j).cross(d0.col(j)).length().atan2(r.col(j).dot(d0.col(j))).to_degrees());
                }
            }
            let (lap, (gt, _)) = (do_lap(&k, &ra.cd), do_gia_toc(&k, &ra.cd));
            println!("{ten:15} chu_ky {ck} fps {fps}: lặp {lap:.3}, đầu lệch nghỉ {nhin:.2e}°, gia tốc {gt:.4} m/s²");
            assert!(lap <= 1.5 && nhin <= 0.2 && gt <= 2.0);
        }
    }
}

#[test]
fn loi() {
    let k = &cac_khung_gia()[0].1;
    assert!(matches!(tho(k, 0.0, 30.0), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(tho(k, f64::NAN, 30.0), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(tho(k, 4.0, -1.0), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(Tho.sinh(k, &ThamSo::moi(30.0).dat("chu_ky", 99.0)), Err(LoiDong::ThamSoSai(_))));
    let thieu = xuong_dong::gia::khung_gia(0, false, &[TenVrm::Chest]);
    assert!(matches!(tho(&thieu, 4.0, 30.0), Err(LoiDong::ThieuXuong(_))));
}
