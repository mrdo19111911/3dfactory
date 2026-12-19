//! DONG-4.1: đứng nghỉ có sức nặng — trọng tâm (de Leva, `xuong_dong_do::trong_tam`) chiếu trong đế chân trụ 100 %
//! khung; hông nghiêng 3–8°, vai nghiêng NGƯỢC dấu; gối trụ ≤ 5°, gối nghỉ 10–25°; T-truot ≤ 0,5 mm; T-chim; T-lap;
//! đổi bên = phản chiếu ≤ 1 mm. Đế chân trụ = dải quanh đoạn gót → điểm tì trước nhất, rộng ± `NUA_RONG`.

use xuong_dong_do::chim::{diem_ti, quy_dao, the_gioi_moi_khung};
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_do::trong_tam::trong_tam;
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

/// Nửa bề rộng bàn chân dùng làm đa giác đế (m).
const NUA_RONG: f64 = 0.035;

fn goc_goi(w: &[M4], k: &BoKhung, ben: Ben) -> f64 {
    let p = |t: TenVrm| w[k.vrm_xuong(theo_ben(ben, t)).unwrap()].w_axis.truncate();
    let (u, v) = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg), p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg));
    u.cross(v).length().atan2(u.dot(v)).to_degrees()
}

/// Nghiêng (độ, dương = bên TRÁI cao hơn) của đoạn nối đầu hai xương `t` trái/phải.
fn nghieng(w: &[M4], k: &BoKhung, t: TenVrm) -> f64 {
    let (l, r) = (w[k.vrm_xuong(t).unwrap()].w_axis.truncate(), w[k.vrm_xuong(t.doi_ben()).unwrap()].w_axis.truncate());
    let d = l - r;
    d.y.atan2(d.x.hypot(d.z)).to_degrees()
}

/// Khoảng cách (m, ≤ 0 = trong) từ hình chiếu `c` tới dải đế chân: âm khi nằm trong.
fn ra_ngoai_de(c: V3, got: V3, mui: V3) -> f64 {
    let (a, b, p) = (V3::new(got.x, 0.0, got.z), V3::new(mui.x, 0.0, mui.z), V3::new(c.x, 0.0, c.z));
    let ab = b - a;
    let s = (p - a).dot(ab) / ab.length_squared();
    let ngang = (p - (a + ab * s.clamp(0.0, 1.0))).length();
    if (0.0..=1.0).contains(&s) { ngang - NUA_RONG } else { ngang.max((p - (a + ab * s.clamp(0.0, 1.0))).length()) }
}

fn sinh(k: &BoKhung, tru: f64, ng: f64, dd: f64) -> DongTacRa {
    dung_nghi(k, &ThamSo::moi(30.0).dat("ben_tru", tru).dat("nghieng_hong", ng).dat("dung_dua", dd).dat("chu_ky", 4.0)).unwrap()
}

#[test]
fn tieu_chuan() {
    for (ten, k) in cac_khung_gia() {
        for (ng, dd) in [(3.0, 0.0), (5.0, 0.01), (8.0, 0.03)] {
            for tru in [0.0, 1.0] {
                let ra = sinh(&k, tru, ng, dd);
                let (b_tru, b_nghi) = if tru < 0.5 { (Ben::Trai, Ben::Phai) } else { (Ben::Phai, Ben::Trai) };
                let tg = the_gioi_moi_khung(&k, &ra.cd);
                let dt = diem_ti(&k, b_tru);
                let qd: Vec<Vec<V3>> = dt.iter().map(|d| quy_dao(&tg, d)).collect();
                let (mut ngoai, mut h, mut v, mut gt, mut gn) = (f64::NEG_INFINITY, (99.0f64, 0.0f64), (99.0f64, -99.0f64), 0.0f64, (99.0f64, 0.0f64));
                for f in 0..ra.cd.so_khung {
                    let mui = *qd[1..].iter().map(|q| &q[f]).max_by(|a, b| a.z.total_cmp(&b.z)).unwrap();
                    ngoai = ngoai.max(ra_ngoai_de(trong_tam(&k, &ra.cd, f), qd[0][f], mui));
                    let s = dau_ben(b_tru);
                    let (a, b) = (s * nghieng(&tg[f], &k, TenVrm::LeftUpperLeg), s * nghieng(&tg[f], &k, TenVrm::LeftUpperArm));
                    h = (h.0.min(a), h.1.max(a));
                    v = (v.0.min(b), v.1.max(b));
                    gt = gt.max(goc_goi(&tg[f], &k, b_tru));
                    let g = goc_goi(&tg[f], &k, b_nghi);
                    gn = (gn.0.min(g), gn.1.max(g));
                }
                let (tr, ch, lp) = (do_truot(&k, &ra), do_chim(&k, &ra.cd), do_lap(&k, &ra.cd));
                println!("{ten:15} nghiêng {ng} đưa {dd} trụ {b_tru:?}: TT ra ngoài đế {:.1} mm; hông {:.2}…{:.2}°, vai {:.2}…{:.2}°; \
                    gối trụ ≤ {gt:.2}°, gối nghỉ {:.1}…{:.1}°; trượt {tr:.4} mm, chìm {ch:.3} mm, lặp {lp:.3}",
                    ngoai * 1e3, h.0, h.1, v.0, v.1, gn.0, gn.1);
                assert!(ngoai <= 0.0, "trọng tâm ra ngoài đế {} mm", ngoai * 1e3);
                assert!(h.0 >= 3.0 - 1e-6 && h.1 <= 8.0 + 1e-6 && v.1 < 0.0, "hông {h:?} vai {v:?}");
                assert!(gt <= 5.0 && gn.0 >= 10.0 && gn.1 <= 25.0);
                assert!(tr <= 0.5 && ch >= -0.5 && lp <= 1.5);
            }
        }
    }
}

#[test]
fn doi_ben_la_phan_chieu() {
    for (ten, k) in cac_khung_gia() {
        let (a, b) = (sinh(&k, 0.0, 5.0, 0.01), sinh(&k, 1.0, 5.0, 0.01));
        let g = |v: V3| V3::new(-v.x, v.y, v.z);
        let mut m: f64 = 0.0;
        for f in 0..a.cd.so_khung {
            let (wa, wb) = (the_gioi_d(&k, &a.cd, f), the_gioi_d(&k, &b.cd, f));
            for t in TenVrm::TAT_CA {
                let (Some(i), Some(j)) = (k.vrm_xuong(t), k.vrm_xuong(t.doi_ben())) else { continue };
                m = m.max((wa[i].w_axis.truncate() - g(wb[j].w_axis.truncate())).length());
            }
        }
        println!("{ten}: đổi bên lệch phản chiếu {:.2e} mm", m * 1e3);
        assert!(m <= 1e-3);
    }
}

#[test]
fn loi() {
    let k = &cac_khung_gia()[0].1;
    assert!(matches!(dung_nghi(k, &ThamSo::moi(30.0).dat("nghieng_hong", 20.0)), Err(LoiDong::ThamSoSai(_))));
    let thieu = xuong_dong_tac::gia::khung_thieu_bat_buoc();
    assert!(matches!(dung_nghi(&thieu, &ThamSo::moi(30.0)), Err(LoiDong::ThieuXuong(_))));
}
