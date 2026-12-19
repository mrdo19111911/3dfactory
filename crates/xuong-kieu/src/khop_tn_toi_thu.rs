//! Test luật trục bản lề MỚI (`truc_ban_le_toi`, `goc_quay_toi`, `goc_gap_theo`) — chép các ca của
//! `bo_xuong/tests/test_dong_khuyu.py` (test_truc_ban_le_vuong_goc_doan_tren_va_du_phong, test_goc_tuyet_doi,
//! test_truc_ban_le_doi_muot), đổi trục Python (x, y, z) → glTF (x, z, −y); TRƯỚC Python (0, −1, 0) = +Z glTF.

use super::*;
use crate::khung::{LopXuong, Xuong};
use crate::toan::khung_tu_dau_duoi;
use glam::DQuat;

const TRUOC: Vec3 = Vec3::Z;

/// Điểm hệ Python → glTF.
fn gl(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x as f32, z as f32, -y as f32)
}

/// Bản Rust của `khung_tay` Python: vai–khuỷu–cổ tay trái thẳng hàng dọc, khuỷu lệch `lech` (hệ Python).
fn khung_tay(lech: [f64; 3]) -> BoKhung {
    let vai = gl(0.2, 0.0, 1.4);
    let khuyu = gl(0.2 + lech[0], lech[1], 1.1 + lech[2]);
    let co_tay = khuyu + gl(0.0, 0.0, -0.25);
    let ngon = co_tay + gl(0.0, 0.0, -0.05);
    let x = |ten: &str, cha, dau: Vec3, duoi: Vec3| Xuong {
        ten: ten.into(),
        cha,
        nghi: khung_tu_dau_duoi(dau, duoi, gl(0.3, 0.5, 0.2)).unwrap(),
        dai: (duoi - dau).length(),
        lop: LopXuong::Chinh,
    };
    let xuong = vec![x("a", None, vai, khuyu), x("b", Some(0), khuyu, co_tay), x("c", Some(1), co_tay, ngon)];
    BoKhung::moi(xuong, vec![]).unwrap()
}

/// (u, w) nghỉ đơn vị (f64) của khuỷu.
fn doan(k: &BoKhung) -> (DVec3, DVec3) {
    ((k.dau(1) - k.dau(0)).as_dvec3().normalize(), (k.duoi(1) - k.dau(1)).as_dvec3().normalize())
}

fn goc(u: DVec3, w: DVec3) -> f64 {
    u.cross(w).length().atan2(u.dot(w))
}

/// Ma trận thế giới khi xoay cẳng tay (và bàn tay) quanh `truc` qua khuỷu góc `th`.
fn gap(k: &BoKhung, truc: Vec3, th: f32) -> Vec<Mat4> {
    let d = k.dau(1);
    let r = Mat4::from_translation(d) * Mat4::from_axis_angle(truc, th) * Mat4::from_translation(-d);
    (0..3).map(|j| if j >= 1 { r * k.xuong[j].nghi } else { k.xuong[j].nghi }).collect()
}

#[test]
fn truc_moi_vuong_goc_doan_tren_va_du_phong() {
    for lech in [[0.12, 0.16, 0.0], [0.06, 0.08, 0.0], [0.11, 0.0, 0.0], [0.0, -0.08, 0.0], [0.0, 0.0, 0.0]] {
        let k = khung_tay(lech);
        let (t, g0) = truc_ban_le_toi(&k, 1, Some(TRUOC));
        let (u, t) = (doan(&k).0, t.as_dvec3());
        assert!(t.dot(u).abs() < 1e-6 && (t.length() - 1.0).abs() < 1e-6, "{lech:?}");
        let n = u.cross(DVec3::NEG_Y);
        if g0 as f64 >= GAP_TIN_DO.to_radians() {
            assert!((t - n.normalize()).length() < 1e-6, "{lech:?}: pháp tuyến mặt phẳng gập");
        }
        if lech[0] == 0.0 {
            assert!((t - u.cross(TRUOC.as_dvec3()).normalize()).length() < 1e-6, "{lech:?}: trục gập về TRƯỚC");
        }
    }
}

#[test]
fn goc_tuyet_doi_moi_huong_gap_san() {
    let lech_ds = [
        [0.06, 0.08, 0.0], [0.0, 0.0, 0.0], [0.02, 0.01, 0.0], [0.0, 0.004, 0.0], [0.0, -0.08, 0.0],
        [0.11, 0.0, 0.0], [0.035, 0.0, 0.0], [-0.11, 0.0, 0.0], [0.08, -0.08, 0.0],
    ];
    let muc = [0.0f64, 8.0, 16.0, 24.0, 45.0, 120.0].map(f64::to_radians);
    for lech in lech_ds {
        let k = khung_tay(lech);
        let (t, g0) = truc_ban_le_toi(&k, 1, Some(TRUOC));
        let (u, w) = doan(&k);
        assert!((g0 as f64 - goc(u, w)).abs() < 1e-6, "{lech:?}: g0");
        let mut tr = Vec::new();
        for (j, &m) in muc.iter().enumerate() {
            let th = goc_quay_toi(&k, 1, t, m as f32);
            let w2 = DQuat::from_axis_angle(t.as_dvec3().normalize(), th as f64) * w;
            let g = goc(u, w2);
            if j == 0 {
                assert!(g < 7f64.to_radians().min(g0 as f64 + 1e-6), "{lech:?}: duỗi về gần thẳng, đo {g}");
                assert!(lech[0] != 0.0 || g < 1e-5, "{lech:?}: mặt phẳng dọc phải duỗi thẳng hẳn, đo {g}");
            } else {
                assert!((g - m).abs() < 2e-6, "{lech:?}: mục {} đo {}", m.to_degrees(), g.to_degrees());
                let gg = goc_gap_theo(&k, &gap(&k, t, th), 1, t) as f64;
                assert!((gg - m).abs() < 1e-5, "{lech:?}: goc_gap_theo {} ≠ {}", gg.to_degrees(), m.to_degrees());
            }
            tr.push(w2.dot(TRUOC.as_dvec3()) - u.dot(TRUOC.as_dvec3()));
        }
        assert!(tr[5] > 0.0, "{lech:?}: gập sâu thì cẳng tay đi ra TRƯỚC");
        assert!(lech[0].abs() > 0.05 || tr[2..].iter().all(|&x| x > 0.0), "{lech:?}: {tr:?}");
    }
}

#[test]
fn truc_moi_doi_muot() {
    let (mut truoc, mut nhay): (Option<(DVec3, f64)>, f64) = (None, 0.0);
    for s in 0..300 {
        let k = khung_tay([0.14 * s as f64 / 299.0, 0.0, 0.0]);
        let t = truc_ban_le_toi(&k, 1, Some(TRUOC)).0;
        let (u, w) = doan(&k);
        let g0 = goc(u, w);
        for m in [8.0f64, 16.0] {
            let th = goc_quay_toi(&k, 1, t, m.to_radians() as f32);
            let g = goc(u, DQuat::from_axis_angle(t.as_dvec3().normalize(), th as f64) * w);
            assert!((g.to_degrees() - m).abs() < 1e-4, "bước {s}: mục {m}° đo {}°", g.to_degrees());
        }
        let t = t.as_dvec3();
        if let Some((t0, g_truoc)) = truoc {
            nhay = f64::max(nhay, goc(t, t0).to_degrees() / (g0 - g_truoc).to_degrees().max(1e-9));
        }
        truoc = Some((t, g0));
    }
    assert!(nhay < 5.0, "trục đổi {nhay}° mỗi 1° gập sẵn (≤ 0,5° mỗi 0,1°)");
}

#[test]
fn khong_toi_bang_luat_cu_va_du_phong() {
    for lech in [[0.06, 0.08, 0.0], [0.0, 0.0, 0.0]] {
        let k = khung_tay(lech);
        assert_eq!(truc_ban_le_toi(&k, 1, None).0, truc_ban_le_tu_nhien(&k, 1));
        assert_eq!(truc_ban_le_toi(&k, 1, Some(Vec3::ZERO)).0, truc_ban_le_tu_nhien(&k, 1));
        assert_eq!(truc_ban_le_toi(&k, 0, Some(TRUOC)), (truc_ban_le_tu_nhien(&k, 0), 0.0));
        assert_eq!(goc_quay_toi(&k, 0, Vec3::X, 1.0), 0.0);
    }
    // Đoạn trên (dọc xuống) song song `toi` → không xác định trục gập lý tưởng → luật cũ.
    let k = khung_tay([0.0; 3]);
    assert_eq!(truc_ban_le_toi(&k, 1, Some(Vec3::Y)).0, truc_ban_le_tu_nhien(&k, 1));
}
