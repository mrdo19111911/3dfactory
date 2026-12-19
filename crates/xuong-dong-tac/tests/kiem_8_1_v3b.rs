//! Kiểm độc lập DONG-8.1 VÒNG 3 — KIỂM CÁC SỬA (4) quay_nguoi, (5) dung_nghi `giu_xoan`, (3) ngoi `giu_lap` (FK riêng).
mod kiem_8_1_chung;
mod kiem_8_1_v2_chung;
use kiem_8_1_chung::*;
use kiem_8_1_v2_chung::*;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia_toc::do_gia_toc_chi_tiet;
use xuong_dong_do::than_trong_tam::{giat_than_quy_30, xoay_than};
use xuong_dong_tac::kieu::*;

fn cac_khung() -> Vec<(&'static str, BoKhung)> {
    vec![("giả", khung_gia(0, true, &[])), ("A45", khung(Kh::That45).clone()), ("A0", khung(Kh::That0).clone()), ("md45", khung(Kh::MacDinh45).clone())]
}

fn goc_q(q: glam::Quat) -> f64 {
    2.0 * (q.xyz().length() as f64).atan2(q.w.abs() as f64).to_degrees()
}

/// Góc gối (độ) chân `ben` trên FK `w`: góc giữa đùi và ống chân.
fn goi(k: &BoKhung, w: &[M4], ben: Ben) -> f64 {
    let p = |t| w[bat(k, theo_ben(ben, t)).unwrap()].w_axis.truncate();
    let (a, b, c) = (p(TenVrm::LeftUpperLeg), p(TenVrm::LeftLowerLeg), p(TenVrm::LeftFoot));
    (b - a).angle_between(c - b).to_degrees()
}

/// Ghép [nghỉ ×15] + clip + [khung cuối ×15] (mô phỏng nối với đứng yên).
fn ghep(k: &BoKhung, cd: &ChuyenDong) -> ChuyenDong {
    let (n, p) = (cd.so_khung, 15);
    let mut g = ChuyenDong::nghi(k, n + 2 * p, cd.fps, "ghep");
    g.lap = false;
    for f in p..n + 2 * p {
        let s = (f - p).min(n - 1);
        for i in 0..k.so_xuong() {
            let (o, os) = (g.o(f, i), cd.o(s, i));
            g.xoay[o] = cd.xoay[os];
            g.tinh_tien[o] = cd.tinh_tien[os];
        }
    }
    g
}

#[test]
fn c_quay_nguoi_hai_dau_nghi_noi_tiep_ha_hong_goi() {
    let mut loi = Vec::new();
    for (tk, k) in cac_khung() {
        let ih = bat(&k, TenVrm::Hips).unwrap();
        let nghi = fk(&k, &ChuyenDong::nghi(&k, 1, 30.0, "n"), 0);
        let y0 = nghi[ih].w_axis.y;
        let chan: Vec<(Ben, f64, f64)> = [Ben::Trai, Ben::Phai].iter().map(|&b| {
            let p = |t| nghi[bat(&k, theo_ben(b, t)).unwrap()].w_axis.truncate();
            let l = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg)).length() + (p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg)).length();
            (b, l, (p(TenVrm::LeftFoot) - p(TenVrm::LeftUpperLeg)).length())
        }).collect();
        let co = |b: Ben| nghi[bat(&k, theo_ben(b, TenVrm::LeftFoot)).unwrap()].w_axis.truncate();
        println!("{tk}: cổ chân nghỉ cách nhau {:.3} m; chân dài {:.3}/{:.3}, háng–cổ chân nghỉ {:.4}/{:.4} ({:.4} L)",
                 (co(Ben::Trai) - co(Ben::Phai)).length(), chan[0].1, chan[1].1, chan[0].2, chan[1].2, chan[0].2 / chan[0].1);
        for goc in [45.0, -45.0, 90.0, -90.0, 180.0, -180.0] {
            let ra = bo("quay_nguoi").sinh(&k, &ThamSo::moi(30.0).dat("goc", goc)).unwrap();
            let cd = &ra.cd;
            let n = cd.so_khung;
            let tg = fk_all(&k, cd);
            // Hai đầu: mọi xương trừ Hips lệch nghỉ ≤ 0,1°; Hips cao = nghỉ; khung 0: Hips xoay ≤ 0,1°; khung cuối: yaw = góc.
            let mut lech = 0.0f64;
            for f in [0, n - 1] {
                for i in 0..k.so_xuong() {
                    if i != ih && k.vrm_cua(i).is_some() {
                        lech = lech.max(goc_q(cd.xoay[cd.o(f, i)]));
                    }
                }
            }
            let lech_h0 = goc_q(cd.xoay[cd.o(0, ih)]);
            let dy = ((tg[0][ih].w_axis.y - y0).abs()).max((tg[n - 1][ih].w_axis.y - y0).abs()) * 1000.0;
            let dxz0 = (tg[0][ih].w_axis.truncate() - nghi[ih].w_axis.truncate()).length() * 1000.0;
            // Nối tiếp với đứng yên.
            let g = ghep(&k, cd);
            let (a1, a2) = (do_gia_toc_chi_tiet(&k, cd), do_gia_toc_chi_tiet(&k, &g));
            let tgg = fk_all(&k, &g);
            let (j1, j2) = (giat_than_quy_30(&xoay_than(&k, cd, &tg, None)), giat_than_quy_30(&xoay_than(&k, &g, &tgg, None)));
            // Gối max, hạ hông dùng vs mức tối thiểu hình học (giữ nguyên ngang hông + đích cổ chân, chỉ đổi độ cao hông).
            let (mut gmax, mut gf) = (0.0f64, 0);
            let (mut ha_max, mut can_995, mut can_thang) = (0.0f64, 0.0f64, 0.0f64);
            for f in 0..n {
                for b in [Ben::Trai, Ben::Phai] {
                    let x = goi(&k, &tg[f], b);
                    if x > gmax { gmax = x; gf = f; }
                }
                let ha = y0 - tg[f][ih].w_axis.y;
                ha_max = ha_max.max(ha);
                // δ lớn nhất nâng được: mọi chân |háng + δ·LEN − cổ chân| ≤ Lmax.
                let nang = |ti: f64| {
                    chan.iter().map(|&(b, l, d0)| {
                        let v = tg[f][bat(&k, theo_ben(b, TenVrm::LeftFoot)).unwrap()].w_axis.truncate() - tg[f][bat(&k, theo_ben(b, TenVrm::LeftUpperLeg)).unwrap()].w_axis.truncate();
                        let lm = (ti * l).max(d0);
                        let ngang2 = v.x * v.x + v.z * v.z;
                        // phần PHẢI hạ thêm (âm = còn nâng được) của chân này: |v.y| − √(Lmax² − ngang²)
                        if ngang2 >= lm * lm { f64::INFINITY } else { -v.y - (lm * lm - ngang2).sqrt() }
                    }).fold(f64::NEG_INFINITY, f64::max)
                };
                can_995 = can_995.max(ha + nang(0.995));
                can_thang = can_thang.max(ha + nang(1.0));
            }
            let mha = meta_so(cd, "ha_hong").unwrap_or(f64::NAN);
            // a_max riêng: sai phân bậc hai vị trí đầu xương (FK riêng) → (m/s², khung, xương).
            let mut am = (0.0f64, 0usize, 0usize);
            for i in 0..k.so_xuong() {
                for f in 1..n - 1 {
                    let a = (tg[f + 1][i].w_axis - 2.0 * tg[f][i].w_axis + tg[f - 1][i].w_axis).truncate().length() * 900.0;
                    if a > am.0 { am = (a, f, i); }
                }
            }
            println!("   a_max riêng {:.2} m/s² khung {} xương {} (hạ hông khung đó {:.1} mm, khung ±1: {:.1}/{:.1})", am.0, am.1, k.xuong[am.2].ten,
                     (y0 - tg[am.1][ih].w_axis.y) * 1000.0, (y0 - tg[am.1 - 1][ih].w_axis.y) * 1000.0, (y0 - tg[am.1 + 1][ih].w_axis.y) * 1000.0);
            println!("{tk} góc {goc:+}: n {n}; hai đầu lệch khớp {lech:.4}° Hips(0) {lech_h0:.4}° cao {dy:.3} mm ngang(0) {dxz0:.3} mm | a_max {:.2} (khung {} khớp {}) → ghép {:.2} (khung {}); giật30 {j1:.3} → ghép {j2:.3} | gối max {gmax:.1}° (khung {gf}) | hạ dùng {:.1} mm (meta {:.1}), tối thiểu (0,995L) {:.1}, (thẳng) {:.1} mm",
                     a1.max, a1.khung, a1.khop, a2.max, a2.khung, ha_max * 1000.0, mha * 1000.0, can_995 * 1000.0, can_thang * 1000.0);
            let mut e = |ok: bool, s: String| if !ok { loi.push(format!("{tk} {goc}: {s}")) };
            e(lech <= 0.1 && lech_h0 <= 0.1, format!("hai đầu lệch khớp {lech:.3}° / Hips {lech_h0:.3}°"));
            e(dy <= 0.1 && dxz0 <= 0.1, format!("Hips hai đầu lệch cao {dy:.3} mm / ngang {dxz0:.3} mm"));
            e(a2.max <= a1.max * 1.02 + 0.5 && j2 <= 1.0, format!("nối với đứng yên nhảy: a {:.2} → {:.2}, giật {j1:.3} → {j2:.3}", a1.max, a2.max));
            e(ha_max <= can_995 + 0.003, format!("hạ hông {:.1} mm > mức tối thiểu hình học {:.1} mm + 3 mm", ha_max * 1000.0, can_995 * 1000.0));
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn c_dung_nghi_bien_the_xoan_doi_xung() {
    let mut loi = Vec::new();
    let ds: Vec<(&str, ThamSo)> = vec![
        ("mặc định", ThamSo::moi(30.0)),
        ("dua 0.03", ThamSo::moi(30.0).dat("dung_dua", 0.03)),
        ("nghiêng 8", ThamSo::moi(30.0).dat("nghieng_hong", 8.0)),
        ("chu kỳ 10", ThamSo::moi(30.0).dat("chu_ky", 10.0)),
        ("tổ hợp 8/0.03/10", ThamSo::moi(30.0).dat("nghieng_hong", 8.0).dat("dung_dua", 0.03).dat("chu_ky", 10.0)),
        ("cực nhỏ 3/0/2", ThamSo::moi(30.0).dat("nghieng_hong", 3.0).dat("dung_dua", 0.0).dat("chu_ky", 2.0)),
    ];
    for (tk, k) in cac_khung() {
        for (nhan, ts) in &ds {
            let mut pos = Vec::new();
            for bt in [0.0, 1.0] {
                let ra = bo("dung_nghi").sinh(&k, &ts.clone().dat("ben_tru", bt)).unwrap();
                let (kq, ld) = cham(&k, &ra, "dung_nghi");
                let tg = fk_all(&k, &ra.cd);
                let c = do_cham(&k, &ra, &tg);
                let phi = meta_so(&ra.cd, "xoay_goi_giu_xoan_do").unwrap_or(f64::NAN);
                let con = meta_so(&ra.cd, "xoan_co_chan_con_vuot_do").unwrap_or(f64::NAN);
                println!("{tk} {nhan} trụ {bt}: {} φ {phi:.3}° còn vượt {con:.3}° | trượt riêng {:.3} lơ lửng {:.3} chìm {:.3} | vượt {:?} tt_z {:.3} giật {:.3} a {:.2} {ld:?}",
                         if ld.is_empty() { "PASS" } else { "FAIL" }, c.truot_mm, c.lo_lung_mm, c.chim_mm, kq.vuot_gioi_han, kq.tt_ngoai_de_mm, kq.giat_than_30, kq.gia_toc_max);
                let mut e = |ok: bool, s: String| if !ok { loi.push(format!("{tk} {nhan} trụ {bt}: {s}")) };
                e(ld.is_empty(), format!("cổng FAIL {ld:?} vượt {:?}", kq.vuot_gioi_han));
                e(phi <= 3.0 && con == 0.0, format!("φ gối {phi:.3}° (> 3) / xoắn còn vượt {con:.3}"));
                e(c.truot_mm <= 1.0 && c.lo_lung_mm <= 0.5 && c.chim_mm >= -0.5, format!("điểm tì trượt {:.3} / lơ lửng {:.3} / chìm {:.3}", c.truot_mm, c.lo_lung_mm, c.chim_mm));
                pos.push(tg);
            }
            // Gương: trụ trái ↔ trụ phải phản chiếu x → −x (xương trái ↔ phải).
            let doi = |t: TenVrm| -> TenVrm {
                use TenVrm::*;
                match t { LeftFoot => RightFoot, RightFoot => LeftFoot, LeftHand => RightHand, RightHand => LeftHand,
                          LeftLowerLeg => RightLowerLeg, RightLowerLeg => LeftLowerLeg, LeftUpperLeg => RightUpperLeg, RightUpperLeg => LeftUpperLeg, x => x }
            };
            let (mut g, mut g0) = (0.0f64, 0.0f64);
            let nghi = fk(&k, &ChuyenDong::nghi(&k, 1, 30.0, "n"), 0);
            for t in [TenVrm::Hips, TenVrm::Head, TenVrm::LeftFoot, TenVrm::RightFoot, TenVrm::LeftHand, TenVrm::LeftLowerLeg, TenVrm::RightLowerLeg, TenVrm::LeftUpperLeg] {
                let (a, b) = (bat(&k, t).unwrap(), bat(&k, doi(t)).unwrap());
                for f in 0..pos[0].len() {
                    let (p, q) = (pos[0][f][a].w_axis.truncate(), pos[1][f][b].w_axis.truncate());
                    g = g.max((p - V3::new(-q.x, q.y, q.z)).length() * 1000.0);
                }
                let (p, q) = (nghi[a].w_axis.truncate(), nghi[b].w_axis.truncate());
                g0 = g0.max((p - V3::new(-q.x, q.y, q.z)).length() * 1000.0);
            }
            // Dung sai: khung giả 0,05 mm; khung thật = lệch gương của CHÍNH tư thế nghỉ khung (g0) + 1 mm.
            let tol = if tk == "giả" { 0.05 } else { g0 + 1.0 };
            println!("{tk} {nhan}: gương trụ trái ↔ phải lệch {g:.3} mm (tư thế nghỉ của khung tự lệch {g0:.3}; dung sai {tol:.3})");
            if g > tol {
                loi.push(format!("{tk} {nhan}: hai bên trụ không gương: {g:.3} mm"));
            }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

/// Đáy chậu như `ngoi.rs`, tính riêng.
fn day_chau(k: &BoKhung, w: &[M4]) -> V3 {
    let (l, r, h) = (bat(k, TenVrm::LeftUpperLeg).unwrap(), bat(k, TenVrm::RightUpperLeg).unwrap(), bat(k, TenVrm::Hips).unwrap());
    let dui = (dau_nghi(k, bat(k, TenVrm::LeftLowerLeg).unwrap()) - dau_nghi(k, l)).length();
    0.5 * (w[l].w_axis + w[r].w_axis).truncate() - delta_tg(k, w, h) * LEN * (0.2 * dui)
}

#[test]
fn c_ngoi_moc_ghe_khop_hinh_hoc() {
    let mut loi = Vec::new();
    for (tk, k) in cac_khung() {
        for (nhan, ts) in [("mặc định", ThamSo::moi(30.0)), ("ghế 0.40", ThamSo::moi(30.0).dat("cao_ghe", 0.40)), ("ghế 0.55", ThamSo::moi(30.0).dat("cao_ghe", 0.55)),
                           ("giu_lap", ThamSo::moi(30.0).dat("giu_lap", 1.0)), ("giu_lap ghế 0.40", ThamSo::moi(30.0).dat("giu_lap", 1.0).dat("cao_ghe", 0.40))] {
            let ra = bo("ngoi").sinh(&k, &ts).unwrap();
            let h = meta_so(&ra.cd, "cao_ghe").unwrap();
            let (a, b) = (moc(&ra, "cham_ghe"), moc(&ra, "roi_ghe"));
            let Some((a, b)) = a.zip(b) else { loi.push(format!("{tk} {nhan}: thiếu mốc ghế")); continue };
            let tg = fk_all(&k, &ra.cd);
            let y: Vec<f64> = tg.iter().map(|w| (day_chau(&k, w).y - h) * 1000.0).collect();
            let trong = (a..=b).map(|f| y[f].abs()).fold(0.0, f64::max);
            let ngoai_min = (0..ra.cd.so_khung).filter(|f| *f + 2 < a || *f > b + 2).map(|f| y[f]).fold(f64::MAX, f64::min);
            let (kq, ld) = cham(&k, &ra, "ngoi");
            println!("{tk} {nhan}: mốc {a}..{b}/{} | đáy chậu − ghế trong đoạn tì max |{trong:.2}| mm; ngoài đoạn (cách 2 khung) min {ngoai_min:.1} mm | bay {} {ld:?}",
                     ra.cd.so_khung, kq.so_khung_bay);
            if trong > 5.0 || ngoai_min < -1.0 {
                loi.push(format!("{tk} {nhan}: mốc ghế lệch hình học (trong {trong:.2} mm, ngoài min {ngoai_min:.1} mm)"));
            }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn e_so_lieu_anh_ngoi_b() {
    // Số cho chú thích ảnh (mục E): bản B (tay ≤ 90°) — số khung trọng tâm ngoài đế CẢ HAI nửa (ngồi xuống + đứng lên).
    use xuong_dong_do::than_trong_tam::do_than_trong_tam;
    for (tk, kh) in [("A45", Kh::That45), ("A0", Kh::That0)] {
        let k = khung(kh);
        for (nhan, ts) in [("A mặc định", ThamSo::moi(30.0)), ("B tay 90", ThamSo::moi(30.0).dat("tay_truoc_toi_da", 90.0))] {
            let ra = bo("ngoi").sinh(k, &ts).unwrap();
            let (nx, nr) = (moc(&ra, "cham_ghe").unwrap(), moc(&ra, "roi_ghe").unwrap());
            let (_, ca) = do_than_trong_tam(k, &ra, None);
            let (_, xuong) = do_than_trong_tam(k, &ra, Some(nx));
            println!("ảnh {tk} {nhan}: tay max {:?}°; tt ngoài đế (trục z) cả clip {} khung, max {:.2} mm; nửa ngồi xuống (≤ khung {nx}) {} khung {:.2} mm; nửa đứng lên (từ khung {nr}) {} khung",
                     ra.cd.meta.get("tay_truoc_max_do"), ca.so_khung_ngoai_z, ca.vuot_z_max_mm, xuong.so_khung_ngoai_z, xuong.vuot_z_max_mm, ca.so_khung_ngoai_z - xuong.so_khung_ngoai_z);
        }
    }
}
