//! Đợt 13 lượt 3 (đổi cổng da): tư thế `vai_150` của cổng = đòn chuyển động ĐÚNG như `xuong-dong/src/xuong_don.rs`
//! (`tu_the_chuan/vai_150.rs`).
//! - `dung_cong_thuc_xuong_don`: so với bản CHÉP ĐỘC LẬP trong test này của `xuong_don.rs::{goc_don, goc_lan, q_don_thuan,
//!   dat_canh_tay_thuan}` (hằng chép từ `xuong_don.rs` dòng 13–23); tổng nâng 150,000° hai bên; in góc đòn/cánh tay theo thước
//!   bảng giới hạn (`vai_nhip::do_goc_vai`: [xoắn, nâng, đưa trước]) và độ lớn xoay đòn; `vai_150_cu` = đòn không quay.
//! - `trung_golden_python`: = golden Python dựng độc lập `tu_the_vai_150_moi.npz` (`vang_py/_sinh_da_vai_150_moi.py`).
//! Chạy: `cargo test -p xuong-do-da --release --test vai_150_cong -- --nocapture`.

mod chung_cong;

use std::f64::consts::PI;
use xuong_do_da::tu_the_chuan::vai_nhip::do_goc_vai;
use xuong_do_da::tu_the_chuan::{tu_the, CachVai};
use xuong_kieu::kieu::*;

/// Bản chép `xuong_don.rs` (PHAN_DON 0,15; NGUONG_VAI 45°; MEM_VAI 30°; DON_TOI_DA 35°; NGUONG_LAN 120°; PHAN_LAN 0,17;
/// LAN_TOI_DA 40°): (q đòn thế giới, q cánh tay thế giới) cho xoay thế giới cánh tay `q_tg`.
fn xuong_don(dau_don: DVec3, dau_tay: DVec3, dau_khuyu: DVec3, q_tg: DQuat) -> (DQuat, DQuat) {
    let mem = |x: f64| { let x = x.max(0.0); if x < PI / 6.0 { x * x / (2.0 * PI / 6.0) } else { x - PI / 12.0 } };
    let phan = |g: f64, g0: f64, ng: f64, tl: f64, tr: f64| (tl * (mem(g - ng) - mem(g0 - ng))).min(tr);
    let nang = |d: DVec3| (-d.dot(DVec3::Y)).clamp(-1.0, 1.0).acos();
    let d0 = (dau_khuyu - dau_tay).normalize();
    let (g, g0) = (nang(q_tg * d0), nang(d0));
    let don = (dau_tay - dau_don).normalize();
    let lan = if don.dot(DVec3::Y.cross(-DVec3::Z)) >= 0.0 { don } else { -don };
    let q_don = DQuat::from_scaled_axis(don.cross(DVec3::Y).normalize() * phan(g, g0, PI / 4.0, 0.15, 35.0 * PI / 180.0))
        * DQuat::from_scaled_axis(lan * phan(g, g0, 2.0 * PI / 3.0, 0.17, 40.0 * PI / 180.0));
    (q_don, q_don.conjugate() * q_tg)
}

#[test]
fn dung_cong_thuc_xuong_don() {
    let k = chung_cong::antonia().khung;
    let (moi, cu) = (tu_the(&k, "vai_150", CachVai::KhongChiaDon).unwrap(), tu_the(&k, "vai_150_cu", CachVai::KhongChiaDon).unwrap());
    assert_eq!((&moi.ten, moi.doi_xung, &moi.vung), (&"vai_150".to_string(), true, &cu.vung));
    let mut w = Vec::new();
    xuong_kieu::dong_hoc::the_gioi(&k, &moi.tu_the, &mut w);
    for (phai, (ct, cg, dn)) in [(false, (TenVrm::LeftUpperArm, TenVrm::LeftLowerArm, TenVrm::LeftShoulder)),
                                 (true, (TenVrm::RightUpperArm, TenVrm::RightLowerArm, TenVrm::RightShoulder))] {
        let (a, c, d) = (k.vrm_xuong(ct).unwrap(), k.vrm_xuong(cg).unwrap(), k.vrm_xuong(dn).unwrap());
        let dau = |i: usize| k.dau(i).as_dvec3();
        // q_tg của ô cũ = xoay thế giới cánh tay của `vai_150_cu` (đòn không quay)
        let r0 = |i: usize| { let m = k.xuong[i].nghi.as_dmat4(); let y = m.y_axis.truncate().normalize();
            let z = (m.z_axis.truncate() - m.z_axis.truncate().dot(y) * y).normalize(); DMat3::from_cols(y.cross(z), y, z) };
        let tg = |r: DMat3, q: Quat| { let q = q.as_dquat(); let v = r * DVec3::new(q.x, q.y, q.z); DQuat::from_xyzw(v.x, v.y, v.z, q.w) };
        let q_tg = tg(r0(a), cu.xoay[a]);
        let (q_don, q_tay) = xuong_don(dau(d), dau(a), dau(c), q_tg);
        let lech = |x: DQuat, y: DQuat| (x - if x.dot(y) < 0.0 { -y } else { y }).length();
        let (l1, l2) = (lech(tg(r0(d), moi.xoay[d]), q_don), lech(tg(r0(a), moi.xoay[a]), q_tay));
        let nang = (w[c].w_axis - w[a].w_axis).truncate().as_dvec3().angle_between(-DVec3::Y).to_degrees();
        let gv = do_goc_vai(&k, &moi, phai).unwrap();
        println!("{ct:?}: |Δq| đòn {l1:.2e} cánh tay {l2:.2e}; nâng tay {nang:.4}°; đòn xoay {:.3}° (trục·góc); theo bảng đòn \
                  [xoắn, nâng, đưa trước] = {:.2?}, cánh tay {:.2?}; vượt bảng {:.3}°", q_don.to_axis_angle().1.to_degrees(), gv.don, gv.tay, gv.vuot_do(phai));
        assert!(l1 <= 1e-6 && l2 <= 1e-6, "{l1} {l2}");
        assert!((nang - 150.0).abs() < 1e-3, "{nang}");
        assert!(cu.xoay[d] == Quat::IDENTITY && moi.xoay[d] != Quat::IDENTITY);
    }
}

/// Hai phía khớp: Rust = golden Python (|Δq| ≤ 1e-6, vị trí khớp ≤ 1e-5 m); `vai_150_cu` = khoá `vai_150_cu`.
#[test]
fn trung_golden_python() {
    let nv = chung_cong::antonia();
    let g = xuong_vang::nap::nap("da", "tu_the_vai_150_moi").unwrap().expect("thiếu xuong/vang/da/tu_the_vai_150_moi");
    for ten in ["vai_150", "vai_150_cu"] {
        let t = tu_the(&nv.khung, ten, CachVai::KhongChiaDon).unwrap();
        let q = g.quat(&format!("vao.xoay.{ten}")).unwrap();
        let lq = (0..nv.khung.so_xuong()).map(|b| {
            let (x, y) = (t.xoay[b].as_dquat(), q[b].as_dquat());
            (x - if x.dot(y) < 0.0 { -y } else { y }).length()
        }).fold(0.0f64, f64::max);
        println!("{ten}: |Δq| max {lq:.2e}");
        assert!(lq <= 1e-6, "{ten} {lq}");
    }
    let t = tu_the(&nv.khung, "vai_150", CachVai::KhongChiaDon).unwrap();
    let mut w = Vec::new();
    xuong_kieu::dong_hoc::the_gioi(&nv.khung, &t.tu_the, &mut w);
    let lv = w.iter().zip(&g.mat4("ra.the_gioi.vai_150").unwrap()).map(|(a, b)| (a.w_axis - b.w_axis).truncate().length()).fold(0.0f32, f32::max);
    println!("vai_150: vị trí khớp lệch golden {lv:.2e} m");
    assert!(lv <= 1e-5, "{lv}");
}
