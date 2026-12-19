//! Kiểm độc lập DA-2.10 vòng 6: toán `tron_cung` / `tinh_ke` (t = 0 → A, t = 1 → B, xoay quanh tâm kẽ) và rủi ro nướng.
use glam::{DQuat, DVec3, Quat};
use xuong_kieu::kieu::{ChuyenDong, TuThe};
use xuong_phu::chuoi::{mac_dinh, nuong_chuoi, tinh_ghi};
use xuong_phu::kieu::GhiPhu;
use xuong_phu::ngon::ke::{bien_doi_chuoi, duong_tu_ban, tinh_ke, tron_cung, Cung, KHOA_KE};
use xuong_phu::ngon::ke_gia::tay_ke_gia;
use xuong_phu::xoan_tinh::nghi_mot;

fn ca() -> (Cung, Cung) {
    (Cung { q: DQuat::from_rotation_x(0.9), t: DVec3::new(0.01, 0.02, 0.0) },
     Cung { q: DQuat::from_rotation_z(-0.4) * DQuat::from_rotation_x(0.2), t: DVec3::new(-0.03, 0.0, 0.01) })
}

#[test]
fn tron_cung_dau_mut_va_tam() {
    let (a, b) = ca();
    let p = DVec3::new(0.02, 0.1, -0.01);
    for x in [p, DVec3::new(0.3, -0.2, 0.5)] {
        assert!((tron_cung(&a, &b, 0.0, p).ap(x) - a.ap(x)).length() < 1e-12, "t = 0 phải = A");
        assert!((tron_cung(&a, &b, 1.0, p).ap(x) - b.ap(x)).length() < 1e-12, "t = 1 phải = B");
    }
    for t in [0.25, 0.5, 0.8] {
        let m = tron_cung(&a, &b, t, p);
        assert!((m.ap(p) - a.ap(p).lerp(b.ap(p), t)).length() < 1e-12, "tâm đi tới lerp ảnh");
        assert!((m.q.length() - 1.0).abs() < 1e-12);
        // góc xoay tăng đều: slerp
        assert!((m.q.angle_between(a.q) / a.q.angle_between(b.q) - t).abs() < 1e-9);
    }
    // dấu quaternion ngược (cùng phép quay) cho cùng kết quả
    let b2 = Cung { q: -b.q, t: b.t };
    let (m1, m2) = (tron_cung(&a, &b, 0.4, p), tron_cung(&a, &b2, 0.4, p));
    assert!((m1.ap(DVec3::X) - m2.ap(DVec3::X)).length() < 1e-12);
}

fn tu_the_goc(nv: &xuong_kieu::kieu::NhanVat, goc: [f32; 3]) -> TuThe {
    let kh = &nv.khung;
    let mut tt = TuThe { cuc_bo: (0..kh.so_xuong()).map(|b| nghi_mot(kh, b)).collect(), ..Default::default() };
    for (k, g) in goc.iter().enumerate() {
        let i = kh.vi_tri(&format!("n{k}1")).unwrap();
        tt.cuc_bo[i].r = Quat::from_rotation_x(g.to_radians()) * tt.cuc_bo[i].r;
    }
    tt
}

/// `tinh_ke` thật: he_so 0 → kẽ đi đúng biến đổi chuỗi A, he_so 1 → chuỗi B (so với `bien_doi_chuoi`).
#[test]
fn tinh_ke_t0_t1() {
    let nv = tay_ke_gia();
    let ra = xuong_phu::ngon::them_ke_vao(&nv, [1, 1], 1.0, 6).unwrap();
    let mut g = GhiPhu::doc_tu(&ra).unwrap().into_iter().find(|g| g.bo_sung.contains_key(KHOA_KE)).unwrap();
    let kh = &ra.khung;
    let ban = kh.vi_tri(&g.tren).unwrap();
    let (a, b) = (kh.vi_tri(g.duoi.as_deref().unwrap()).unwrap(), kh.vi_tri(&g.bo_sung[KHOA_KE]).unwrap());
    let k = kh.vi_tri(&g.ten[0]).unwrap();
    let mut tt = tu_the_goc(&ra, [50.0, -30.0, 10.0]);
    let (ca_, cb) = (bien_doi_chuoi(kh, &tt, &duong_tu_ban(kh, ban, a).unwrap()),
                     bien_doi_chuoi(kh, &tt, &duong_tu_ban(kh, ban, b).unwrap()));
    let p = nghi_mot(kh, k).t.as_dvec3();
    for (t, c) in [(0.0f32, ca_), (1.0, cb)] {
        g.he_so = vec![t];
        tinh_ke(&g, kh, &mut tt).unwrap();
        let ap = tt.cuc_bo[k].t.as_dvec3();
        assert!((ap - c.ap(p)).length() < 1e-5, "t = {t}: tịnh tiến {ap:?} vs {:?}", c.ap(p));
        let q0 = nghi_mot(kh, k).r.as_dquat();
        let (x, y) = (tt.cuc_bo[k].r.as_dquat(), c.q * q0);
        assert!((x - y).length().min((x + y).length()) < 1e-6, "t = {t}: xoay {x:?} vs {y:?}");
    }
}

/// Rủi ro: `nuong_chuoi` KHÔNG biết ghi kẽ. In độ lệch nướng vs `tinh_ghi` (đường đúng) của xương kẽ; không báo lỗi.
#[test]
fn nuong_voi_ghi_ke_lech_im_lang() {
    let nv = tay_ke_gia();
    let ra = xuong_phu::ngon::them_ke_vao(&nv, [1, 1], 1.0, 6).unwrap();
    let kh = &ra.khung;
    let so_goc = nv.khung.so_xuong();
    let k = kh.vi_tri(&GhiPhu::doc_tu(&ra).unwrap().into_iter().find(|g| g.bo_sung.contains_key(KHOA_KE)).unwrap().ten[0]).unwrap();
    let tt0 = tu_the_goc(&ra, [60.0, 0.0, 0.0]);
    let mut dung = tt0.clone();
    tinh_ghi(kh, &GhiPhu::doc_tu(&ra).unwrap(), &mac_dinh(), &mut dung).unwrap();
    // chuyển động gốc 1 khung: độ lệch cục bộ so với nghỉ của các xương chính
    let mut cd = ChuyenDong { ten: "t".into(), fps: 30.0, so_khung: 1, so_xuong: so_goc, xoay: vec![Quat::IDENTITY; so_goc],
                              tinh_tien: vec![glam::Vec3::ZERO; so_goc], hinh: vec![], lap: false, meta: Default::default() };
    for i in 0..so_goc {
        cd.xoay[i] = nghi_mot(kh, i).r.inverse() * tt0.cuc_bo[i].r;
    }
    let _ = (k, &dung);
    // đợt 12: đã chặn — bản trần panic rõ ràng thay vì nướng lệch im lặng (trước đó: lệch góc, không báo lỗi).
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| nuong_chuoi(&ra, &cd)));
    let e = r.expect_err("đợt 12: nướng trần với ghi kẽ phải panic");
    let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
    assert!(m.contains("kẽ") && m.contains("nuong_chuoi_kiem"), "{m}");
}
