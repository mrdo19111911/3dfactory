//! Test DA-1.3 (DQS): ống vặn 180°, bất biến q/−q, 1 xương/đỉnh = LBS, nghỉ = đứng yên, tỉ lệ ≠ 1 không panic.
//! Chạy `cargo test -p xuong-da --test dqs -- --nocapture` để xem số đo.

use std::f64::consts::PI;
use xuong_da::dqs::{dqs_qk, quat_kep_tu, QuatKep};
use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::kieu::{DMat4, DQuat, DVec3};

fn chay(f: fn(&Da, &[Mat4], &[Vec3], &mut [Vec3]), nv: &NhanVat, ma: &[Mat4]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    f(nv.da.as_ref().unwrap(), ma, &nv.dinh, &mut ra);
    ra
}

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(p, q)| (*p - *q).length()).fold(0.0, f32::max)
}

/// Ma trận da: xương 0 đứng yên, xương 1 vặn `goc` quanh trục ống (y = CAO, z = 0, dọc x).
fn ma_van(nv: &NhanVat, goc: f64) -> Vec<Mat4> {
    let c = DVec3::new(0.0, gia::CAO as f64, 0.0);
    let van = DMat4::from_translation(c) * DMat4::from_quat(DQuat::from_rotation_x(goc)) * DMat4::from_translation(-c);
    let tg: Vec<DMat4> = nv.khung.xuong.iter().enumerate()
        .map(|(i, x)| if i == 0 { x.nghi.as_dmat4() } else { van * x.nghi.as_dmat4() })
        .collect();
    gia::ma_tran_da_tu(&nv.khung, &tg)
}

/// Bán kính nhỏ nhất / r0 sau gắn da.
fn r_min(ra: &[Vec3]) -> f32 {
    ra.iter().map(|p| Vec3::new(0.0, p.y - gia::CAO, p.z).length() / gia::BAN_KINH).fold(f32::INFINITY, f32::min)
}

/// (1) Ống vặn 180°: DQS giữ bán kính (≥ 0,98), LBS sụp về ~0 ở giữa.
#[test]
fn ong_van_180_giu_ban_kinh() {
    let nv = gia::ong_2_xuong();
    for goc_do in [90.0, 150.0, 180.0] {
        let ma = ma_van(&nv, goc_do * PI / 180.0);
        let (rd, rl) = (r_min(&chay(dqs_csr, &nv, &ma)), r_min(&chay(lbs_csr, &nv, &ma)));
        println!("vặn {goc_do}°: r/r0 nhỏ nhất DQS = {rd:.5}, LBS = {rl:.5}");
        assert!(rd >= 0.98, "DQS vặn {goc_do}°: r/r0 = {rd}");
    }
}

/// (2) Thay q̂ của một xương bằng −q̂ (cùng phép biến đổi) → kết quả trùng ≤ 1e-6.
#[test]
fn q_va_tru_q_cung_ket_qua() {
    let mut lon = 0.0f32;
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong()] {
        let nx = nv.khung.so_xuong();
        for hat in 0..10u64 {
            let ma = gia::ma_tran_da_tu(&nv.khung, &gia::bien_doi_cung(nx, hat));
            let qk: Vec<QuatKep> = ma.iter().map(quat_kep_tu).collect();
            let mut goc = vec![Vec3::ZERO; nv.dinh.len()];
            dqs_qk(nv.da.as_ref().unwrap(), &qk, &nv.dinh, &mut goc);
            for b in 0..nx {
                let mut qd = qk.clone();
                qd[b] = qd[b].doi_dau();
                let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
                dqs_qk(nv.da.as_ref().unwrap(), &qd, &nv.dinh, &mut ra);
                lon = lon.max(lech(&goc, &ra));
            }
        }
    }
    println!("q/−q: lệch lớn nhất {lon:e} m");
    assert!(lon <= 1e-6, "q/−q lệch {lon:e}");
}

/// (3) Ống cứng (1 xương/đỉnh), biến đổi cứng bất kỳ: DQS = LBS ≤ 1e-6 m.
#[test]
fn mot_xuong_bang_lbs() {
    let mut lon = 0.0f32;
    for n in [1usize, 2, 3] {
        let nv = gia::ong_cung(n);
        for hat in 0..20u64 {
            let ma = gia::ma_tran_da_tu(&nv.khung, &gia::bien_doi_cung(n, hat));
            lon = lon.max(lech(&chay(dqs_csr, &nv, &ma), &chay(lbs_csr, &nv, &ma)));
        }
    }
    println!("1 xương/đỉnh: |DQS − LBS| lớn nhất {lon:e} m");
    assert!(lon <= 1e-6, "DQS ≠ LBS: {lon:e}");
}

/// (4) Tư thế nghỉ (đơn vị, và W = nghi) → đỉnh nghỉ ≤ 1e-6.
#[test]
fn nghi_dung_yen() {
    let mut lon = 0.0f32;
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong(), gia::ong_cung(3)] {
        let don_vi = vec![Mat4::IDENTITY; nv.khung.so_xuong()];
        let tg: Vec<DMat4> = nv.khung.xuong.iter().map(|x| x.nghi.as_dmat4()).collect();
        for ma in [don_vi, gia::ma_tran_da_tu(&nv.khung, &tg)] {
            lon = lon.max(lech(&chay(dqs_csr, &nv, &ma), &nv.dinh));
        }
    }
    println!("nghỉ: lệch lớn nhất {lon:e} m");
    assert!(lon <= 1e-6);
}

/// (5) Tỉ lệ ≠ 1: 1 xương/đỉnh vẫn = LBS (tách M = T·R·S chính xác); vùng trộn ra số hữu hạn;
/// ma trận suy biến (0) / phản chiếu không panic. Hàng rỗng / gắn qua trait giữ nguyên.
#[test]
fn ti_le_khac_1_khong_panic() {
    let s = DMat4::from_scale(DVec3::new(1.5, 0.7, 1.2));
    let nv = gia::ong_cung(2);
    let tg: Vec<DMat4> = gia::bien_doi_cung(2, 5).iter().zip(&nv.khung.xuong).map(|(m, x)| *m * x.nghi.as_dmat4() * s).collect();
    let ma = gia::ma_tran_da_tu(&nv.khung, &tg);
    let l = lech(&chay(dqs_csr, &nv, &ma), &chay(lbs_csr, &nv, &ma));
    println!("tỉ lệ (1,5; 0,7; 1,2), 1 xương/đỉnh: |DQS − LBS| = {l:e} m");
    assert!(l <= 1e-6);
    let tron = gia::ong_3_xuong();
    let ma3 = vec![ma[0], Mat4::ZERO, Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0))];
    assert!(chay(dqs_csr, &tron, &ma3).iter().all(|p| p.is_finite()));
    let mut g = GanDqs::default();
    g.chuan_bi(&tron);
    let mut ra = vec![Vec3::ZERO; tron.dinh.len()];
    g.gan(&[], &tron.dinh, &mut ra);
    assert_eq!(ra, tron.dinh, "không ma trận → đứng yên");
}

/// Hàng có tổng quaternion suy biến (‖b₀‖ ≈ 0: trọng số ±0,5 triệt tiêu, hoặc trọng số 0) → đỉnh giữ nguyên, không NaN;
/// hàng thường bên cạnh vẫn biến đổi đúng. Gọi `dqs_csr` hai lần (bộ đệm dùng lại) cho kết quả trùng bit.
#[test]
fn hang_tong_quaternion_suy_bien_giu_nguyen() {
    let m = (DMat4::from_translation(DVec3::new(0.3, -0.2, 0.1)) * DMat4::from_quat(DQuat::from_rotation_y(1.2))).as_mat4();
    let da = Da { con_tro: vec![0, 2, 3, 4], xuong: vec![0, 1, 0, 1], trong_so: vec![0.5, -0.5, 0.0, 1.0] };
    let dinh = vec![Vec3::new(0.1, 0.2, 0.3), Vec3::new(-0.4, 0.5, 0.6), Vec3::new(0.7, -0.8, 0.9)];
    let mut ra = vec![Vec3::ZERO; 3];
    xuong_da::dqs::dqs_csr(&da, &[m, m], &dinh, &mut ra);
    assert!(ra.iter().all(|p| p.is_finite()), "{ra:?}");
    assert_eq!(&ra[..2], &dinh[..2], "hàng suy biến phải giữ nguyên tư thế nghỉ");
    assert!((ra[2] - m.transform_point3(dinh[2])).length() < 1e-5, "hàng thường: {:?}", ra[2]);
    let mut ra2 = vec![Vec3::ZERO; 3];
    xuong_da::dqs::dqs_csr(&da, &[m, m], &dinh, &mut ra2);
    assert_eq!(ra, ra2);
}
