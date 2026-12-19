//! Test DONG-0.3: clip giả của `xuong-dong-tron`.

use xuong_dong::gia::{goc_con_lac, khung_gia};
use xuong_dong_tron::gia::*;
use xuong_dong_tron::kieu::*;

#[test]
fn clip_con_lac_dung_nghiem() {
    let k = khung_gia(0, true, &[]);
    let cd = clip_con_lac_gia(&k, 31);
    cd.kiem(&k).unwrap();
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    for f in 0..31 {
        let q = cd.xoay[cd.o(f, i)].as_dquat();
        let goc = 2.0 * q.xyz().length().atan2(q.w.abs());
        assert!((goc - goc_con_lac(CON_LAC_BIEN_DO, CON_LAC_TAN_SO, f, 30.0).abs()).abs() < 1e-5);
        for b in (0..k.so_xuong()).filter(|&b| b != i) {
            assert_eq!(cd.xoay[cd.o(f, b)], glam::Quat::IDENTITY);
        }
    }
    let nghi = clip_gia(&k, 5);
    assert!(nghi.lap && nghi.xoay.iter().all(|q| *q == glam::Quat::IDENTITY));
}
