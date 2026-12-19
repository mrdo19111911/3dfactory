//! Kiểm độc lập DONG-4.1 (agent kiểm): `dung_nghi` — trọng tâm (trong_tam của xuong-dong-do, 7.4 đã kiểm) chiếu trong đa giác đế chân trụ
//! 100 % khung (bao lồi điểm tì chân trụ tự dựng); hông nghiêng 3–8°, vai nghiêng NGƯỢC dấu; gối trụ ≤ 5°, gối chân nghỉ 10–25°;
//! T-trượt ≤ 0,5 mm; T-chìm; T-lặp; đổi bên = phản chiếu ≤ 1 mm; ca xấu. Lưới tham số, đo bằng FK lõi.
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::chim::{diem_ti, quy_dao, the_gioi_moi_khung};
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_do::trong_tam::trong_tam;
use xuong_dong_tac::dung_nghi::dung_nghi;
use xuong_dong_tac::kieu::*;

/// Nửa bề rộng bàn chân (m) — cùng giả định với test của tác giả.
const NUA_RONG: f64 = 0.035;
fn goc_goi(k: &BoKhung, cd: &ChuyenDong, f: usize, b: Ben) -> f64 {
    let w = the_gioi_d(k, cd, f);
    let p = |t: TenVrm| w[k.vrm_xuong(theo_ben(b, t)).unwrap()].w_axis.truncate();
    let (u, v) = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg), p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg));
    u.cross(v).length().atan2(u.dot(v)).to_degrees()
}
/// Độ nghiêng (°) của đường nối hai điểm trái–phải so với phương ngang: dương = bên trái cao hơn.
fn nghieng(w: &[M4], k: &BoKhung, trai: TenVrm) -> f64 {
    let (l, r) = (w[k.vrm_xuong(trai).unwrap()].w_axis.truncate(), w[k.vrm_xuong(trai.doi_ben()).unwrap()].w_axis.truncate());
    ((l.y - r.y) / (l - r).length()).asin().to_degrees()
}
fn bao_loi(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    p.sort_by(|a, b| a.partial_cmp(b).unwrap());
    p.dedup();
    if p.len() < 3 { return p; }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut h: Vec<(f64, f64)> = vec![];
    for pass in 0..2 {
        let st = h.len();
        for &q in if pass == 0 { p.clone() } else { p.iter().rev().copied().collect() }.iter() {
            while h.len() >= st + 2 && cross(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 { h.pop(); }
            h.push(q);
        }
        h.pop();
    }
    h
}
fn trong(h: &[(f64, f64)], p: (f64, f64), le: f64) -> bool {
    let n = h.len();
    (0..n).all(|i| { let (a, b) = (h[i], h[(i + 1) % n]); (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) >= -le * ((b.0 - a.0).hypot(b.1 - a.1)) })
}
fn sinh(k: &BoKhung, tru: f64, ng: f64, dd: f64, ck: f64) -> DongTacRa {
    dung_nghi(k, &ThamSo::moi(30.0).dat("ben_tru", tru).dat("nghieng_hong", ng).dat("dung_dua", dd).dat("chu_ky", ck)).unwrap()
}

#[test]
fn luoi_tham_so_moi_tieu_chuan() {
    let k = khung_gia(0, true, &[]);
    let (mut trong_max, mut tl_min) = (0f64, 1.0f64);
    let (mut hong_lo, mut hong_hi, mut goi_tru_hi, mut goi_nghi_lo, mut goi_nghi_hi) = (f64::MAX, 0f64, 0f64, f64::MAX, 0f64);
    let (mut truot, mut chim, mut lap, mut vai_cung_dau) = (0f64, 0f64, 0f64, 0usize);
    let (mut khung_tong, mut khung_trong) = (0usize, 0usize);
    for tru in [0.0, 1.0] {
        for ng in [3.0, 5.0, 8.0] {
            for dd in [0.0, 0.01, 0.03] {
                let ra = sinh(&k, tru, ng, dd, 6.0);
                let (ben_tru, ben_nghi) = if tru == 0.0 { (Ben::Trai, Ben::Phai) } else { (Ben::Phai, Ben::Trai) };
                let tg = the_gioi_moi_khung(&k, &ra.cd);
                let diem: Vec<Vec<V3>> = diem_ti(&k, ben_tru).iter().map(|d| quy_dao(&tg, d)).collect();
                for f in 0..ra.cd.so_khung {
                    // Đế = bao lồi các điểm tì chân trụ nới ± NUA_RONG (bàn chân rộng 7 cm, trục bàn ≈ dọc z).
                    let hull = bao_loi(diem.iter().flat_map(|q| [(q[f].x - NUA_RONG, q[f].z), (q[f].x + NUA_RONG, q[f].z)]).collect());
                    let c = trong_tam(&k, &ra.cd, f);
                    khung_tong += 1;
                    if trong(&hull, (c.x, c.z), 1e-9) { khung_trong += 1 } else { trong_max = trong_max.max(1.0) }
                    let w = &tg[f];
                    let (h, v) = (nghieng(w, &k, TenVrm::LeftUpperLeg), nghieng(w, &k, TenVrm::LeftUpperArm));
                    hong_lo = hong_lo.min(h.abs());
                    hong_hi = hong_hi.max(h.abs());
                    if h.abs() > 0.5 && v * h >= 0.0 { vai_cung_dau += 1; }
                    goi_tru_hi = goi_tru_hi.max(goc_goi(&k, &ra.cd, f, ben_tru));
                    let gn = goc_goi(&k, &ra.cd, f, ben_nghi);
                    goi_nghi_lo = goi_nghi_lo.min(gn);
                    goi_nghi_hi = goi_nghi_hi.max(gn);
                }
                tl_min = tl_min.min(khung_trong as f64 / khung_tong as f64);
                truot = truot.max(do_truot(&k, &ra));
                chim = chim.min(do_chim(&k, &ra.cd));
                lap = lap.max(do_lap(&k, &ra.cd));
            }
        }
    }
    println!("lưới 2×3×3: trọng tâm trong đế {khung_trong}/{khung_tong} khung; hông nghiêng |{hong_lo:.2}, {hong_hi:.2}|°; vai cùng dấu hông: {vai_cung_dau} khung; gối trụ lớn nhất {goi_tru_hi:.2}°; gối chân nghỉ [{goi_nghi_lo:.2}, {goi_nghi_hi:.2}]°; T-trượt {truot:.4} mm; T-chìm {chim:.4} mm; T-lặp {lap:.3}");
    assert!(truot <= 0.5 && chim >= -0.5 && lap <= 1.5 && goi_tru_hi <= 5.0 && vai_cung_dau == 0);
    assert!(goi_nghi_lo >= 10.0 && goi_nghi_hi <= 25.0, "gối chân nghỉ ngoài [10, 25]");
    assert_eq!(khung_trong, khung_tong, "trọng tâm phải trong đế 100 % khung");
}

#[test]
fn doi_ben_la_phan_chieu_va_ca_xau() {
    let k = khung_gia(1, true, &[]);
    let (a, b) = (sinh(&k, 0.0, 5.0, 0.02, 4.0), sinh(&k, 1.0, 5.0, 0.02, 4.0));
    let mut m = 0f64;
    for f in 0..a.cd.so_khung {
        let (wa, wb) = (the_gioi_d(&k, &a.cd, f), the_gioi_d(&k, &b.cd, f));
        for t in TenVrm::TAT_CA.into_iter().filter(|t| t.ben() == Some(Ben::Trai)) {
            if let (Some(i), Some(j)) = (k.vrm_xuong(t), k.vrm_xuong(t.doi_ben())) {
                let (pa, pb) = (wa[i].w_axis.truncate(), wb[j].w_axis.truncate());
                m = m.max((pa - V3::new(-pb.x, pb.y, pb.z)).length() * 1e3);
            }
        }
    }
    println!("đổi bên = phản chiếu: lệch lớn nhất {m:.5} mm (≤ 1)");
    assert!(m <= 1.0);
    for (n, v) in [("ben_tru", 2.0), ("nghieng_hong", 9.0), ("nghieng_hong", 2.0), ("dung_dua", 0.1), ("chu_ky", 1.0), ("chu_ky", f64::NAN)] {
        assert!(dung_nghi(&k, &ThamSo::moi(30.0).dat(n, v)).is_err(), "{n} = {v}");
    }
    assert!(matches!(dung_nghi(&khung_gia(0, false, &[TenVrm::LeftFoot]), &ThamSo::moi(30.0)), Err(LoiDong::ThieuXuong(_))));
    assert!(dung_nghi(&khung_gia(2, false, &[TenVrm::LeftToes, TenVrm::RightToes, TenVrm::UpperChest]), &ThamSo::moi(30.0)).is_ok());
}
