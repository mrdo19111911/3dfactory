//! Kiểm độc lập DONG-8.1 VÒNG 2 — PHÁ THỬ CỔNG (người kiểm, không phải tác giả). Không có git nên dựng lại lỗi cũ bằng
//! cách sửa clip hiện tại, rồi đòi `do_tat_ca` + `nguong_cho` phải ĐỎ đúng chỉ tiêu:
//! (i) thân nhảy 33° trong một khung (lỗi λ 12°→45° vòng 1) → `giat_than`; (ii) hông lùi 7 cm trước khi chạm ghế (chân
//! đặt lại bằng IK) → `tt_ngoai_de`; (iii) quay người bỏ phần dồn trọng tâm (Hips = giữa hai cổ chân ở khung một chân)
//! → `tt_ngoai_de_2d`; (iv) giật vừa trên/dưới ngưỡng + quy đổi fps; (v) NaN; (vi) thước "chân nhấc < 10 mm vẫn tì".
mod kiem_8_1_chung;
mod kiem_8_1_v2_chung;
use kiem_8_1_chung::*;
use kiem_8_1_v2_chung::*;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::than_trong_tam::do_than_trong_tam;
use xuong_dong_tac::kieu::*;

fn cac_khung() -> Vec<(&'static str, BoKhung)> {
    vec![("giả", khung_gia(0, true, &[])), ("A45", khung(Kh::That45).clone()), ("A0", khung(Kh::That0).clone()), ("md45", khung(Kh::MacDinh45).clone())]
}

#[test]
fn i_than_nhay_33_do_mot_khung_bi_bat() {
    let mut lot = Vec::new();
    for (tk, k) in cac_khung() {
        let mut ra = bo("ngoi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        let (kq0, ld0) = cham(&k, &ra, "ngoi");
        let nx = moc(&ra, "cham_ghe").unwrap();
        let sp = bat(&k, TenVrm::Spine).unwrap();
        let r = glam::Quat::from_rotation_x(33f32.to_radians());
        for f in nx / 2..=nx {
            let o = ra.cd.o(f, sp);
            ra.cd.xoay[o] = ra.cd.xoay[o] * r;
        }
        let (kq, ld) = cham(&k, &ra, "ngoi");
        println!("(i) {tk}: gốc giat30 {:.3} {:?} → tiêm: giat30 {:.2}, lý do {ld:?}", kq0.giat_than_30, ld0, kq.giat_than_30);
        if !ld.contains(&"giat_than") {
            lot.push(tk);
        }
    }
    assert!(lot.is_empty(), "cú nhảy thân 33° lọt cổng ở {lot:?}");
}

#[test]
fn ii_hong_lui_7cm_truoc_cham_ghe_bi_bat() {
    let mut lot = Vec::new();
    for (tk, k) in cac_khung() {
        let mut ra = bo("ngoi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        let nx = moc(&ra, "cham_ghe").unwrap();
        let h = bat(&k, TenVrm::Hips).unwrap();
        for f in (nx * 2 / 5)..nx {
            let goc = fk(&k, &ra.cd, f);
            dat_tinh_tien_tg(&k, &mut ra.cd, f, h, -TRUOC * 0.07);
            dat_lai_chan(&k, &mut ra.cd, f, &goc);
        }
        let tg = fk_all(&k, &ra.cd);
        let c = do_cham(&k, &ra, &tg);
        let (kq, ld) = cham(&k, &ra, "ngoi");
        println!("(ii) {tk}: chân sau IK trượt {:.3} mm; tt_z {:.1} mm, tt_2d {:.1} mm, lý do {ld:?}", c.truot_mm, kq.tt_ngoai_de_mm, kq.tt_ngoai_de_2d_mm);
        assert!(c.truot_mm < 1.0, "{tk}: IK đặt lại chân hỏng (trượt {})", c.truot_mm);
        if !ld.contains(&"tt_ngoai_de") || kq.tt_ngoai_de_mm < 20.0 {
            lot.push(format!("{tk}: tt_z {:.1}", kq.tt_ngoai_de_mm));
        }
    }
    assert!(lot.is_empty(), "hông lùi 7 cm lọt: {lot:?}");
}

#[test]
fn iii_quay_nguoi_bo_don_trong_tam_bi_bat() {
    let mut lot = Vec::new();
    for (tk, k) in cac_khung() {
        for goc in [90.0, -90.0, 180.0] {
            let mut ra = bo("quay_nguoi").sinh(&k, &ThamSo::moi(30.0).dat("goc", goc)).unwrap();
            let h = bat(&k, TenVrm::Hips).unwrap();
            let (il, ir) = (bat(&k, TenVrm::LeftFoot).unwrap(), bat(&k, TenVrm::RightFoot).unwrap());
            let mut so = 0;
            for f in 0..ra.cd.so_khung {
                if dang_cham(&ra, Ben::Trai, f) && dang_cham(&ra, Ben::Phai, f) {
                    continue;
                }
                let w = fk(&k, &ra.cd, f);
                let giua = 0.5 * (w[il].w_axis + w[ir].w_axis).truncate();
                let d = giua - w[h].w_axis.truncate();
                dat_tinh_tien_tg(&k, &mut ra.cd, f, h, V3::new(d.x, 0.0, d.z));
                dat_lai_chan(&k, &mut ra.cd, f, &w);
                so += 1;
            }
            let (kq, ld) = cham(&k, &ra, "quay_nguoi");
            println!("(iii) {tk} góc {goc}: {so} khung một chân sửa; tt_2d {:.1} mm (tt_z {:.1}), lý do {ld:?}", kq.tt_ngoai_de_2d_mm, kq.tt_ngoai_de_mm);
            if !ld.contains(&"tt_ngoai_de_2d") || kq.tt_ngoai_de_2d_mm < 50.0 {
                lot.push(format!("{tk} {goc}: {:.1} mm", kq.tt_ngoai_de_2d_mm));
            }
        }
    }
    assert!(lot.is_empty(), "bỏ dồn trọng tâm khi quay lọt: {lot:?}");
}

/// Clip nghỉ khung giả, Spine xoay quanh x theo `goc(t)` (độ, t giây), `giay` giây ở `fps`.
fn clip_spine(fps: f32, giay: f32, goc: impl Fn(f64) -> f64) -> (BoKhung, DongTacRa) {
    let k = khung_gia(0, true, &[]);
    let n = (giay * fps).round() as usize + 1;
    let mut cd = ChuyenDong::nghi(&k, n, fps, "thu");
    cd.lap = false; // clip một lượt (ChuyenDong::nghi mặc định lặp: bước cuối → đầu sẽ thành cú nhảy)
    let sp = bat(&k, TenVrm::Spine).unwrap();
    for f in 0..n {
        let o = cd.o(f, sp);
        cd.xoay[o] = glam::Quat::from_rotation_x((goc(f as f64 / fps as f64) as f32).to_radians());
    }
    (k, DongTacRa { cd, cham: Vec::new(), moc: Vec::new() })
}

#[test]
fn iv_giat_sat_nguong_va_quy_doi_fps() {
    // Bậc vận tốc (gia tốc vô hạn): v nhảy 0 → x °/khung ở 30 fps, giữ 10 khung, rồi về 0.
    let mut loi = Vec::new();
    for (x, phai_do) in [(1.2, true), (0.8, false)] {
        let (k, ra) = clip_spine(30.0, 2.0, |t| { let f = t * 30.0; x * (f - 10.0).clamp(0.0, 10.0) });
        let (kq, ld) = cham(&k, &ra, "ngoi");
        println!("(iv) bậc {x}°/khung@30: giat30 {:.4}, lý do {ld:?}", kq.giat_than_30);
        if ld.contains(&"giat_than") != phai_do {
            loi.push(format!("bậc {x}: giat30 {:.3}, lý do {ld:?}", kq.giat_than_30));
        }
    }
    // Chuyển động TRƠN (s5, gia tốc đỉnh 5,77·A/T²): cùng chuyển động ở 24/30/60 fps phải cho cùng giat30 (±15 %).
    for (a, phai_do) in [(35.0, false), (50.0, true)] {
        let s5 = |u: f64| { let u = u.clamp(0.0, 1.0); u * u * u * (10.0 + u * (6.0 * u - 15.0)) };
        let mut so = Vec::new();
        for fps in [24.0f32, 30.0, 60.0] {
            let (k, ra) = clip_spine(fps, 1.5, |t| a * s5((t - 0.5) / 0.5));
            let (kq, ld) = cham(&k, &ra, "ngoi");
            println!("(iv) trơn A={a}° T=0,5 s @{fps} fps: giat30 {:.4} (lý thuyết {:.4}), lý do {ld:?}", kq.giat_than_30, 5.7735 * a * 4.0 / 900.0);
            if ld.contains(&"giat_than") != phai_do {
                loi.push(format!("trơn A={a} @{fps}: giat30 {:.3}", kq.giat_than_30));
            }
            so.push(kq.giat_than_30);
        }
        let (lo, hi) = (so.iter().cloned().fold(f64::MAX, f64::min), so.iter().cloned().fold(0.0, f64::max));
        if hi > 1.15 * lo {
            loi.push(format!("trơn A={a}: giat30 theo fps {so:?} lệch > 15 %"));
        }
    }
    // Bậc vận tốc 36 °/s ở 24/60 fps — chỉ in (bậc là gia tốc vô hạn, số đo tỉ lệ fps).
    for fps in [24.0f32, 60.0] {
        let (k, ra) = clip_spine(fps, 2.0, |t| 36.0 * (t - 0.3).clamp(0.0, 0.33));
        let (kq, _) = cham(&k, &ra, "ngoi");
        println!("(iv) bậc 36°/s @{fps} fps: giat30 {:.3} (ở 30 fps = 1,2)", kq.giat_than_30);
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn v_nan_trong_clip_khong_pass() {
    let mut lot = Vec::new();
    let k = khung(Kh::That45);
    for (ten, chot) in [("ngoi", "spine"), ("ngoi", "hips_tt"), ("quay_nguoi", "spine"), ("quay_nguoi", "hips_tt"), ("dung_nghi", "hips_tt")] {
        let mut ra = bo(ten).sinh(k, &ThamSo::moi(30.0)).unwrap();
        let f = 10;
        if chot == "spine" {
            let o = ra.cd.o(f, bat(k, TenVrm::Spine).unwrap());
            ra.cd.xoay[o] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
        } else {
            let o = ra.cd.o(f, bat(k, TenVrm::Hips).unwrap());
            ra.cd.tinh_tien[o].y = f32::NAN;
        }
        let (kq, ld) = cham(k, &ra, ten);
        let (x, de) = do_than_trong_tam(k, &ra, None);
        let g = x.iter().map(|s| s.1.giat_khung).fold(0.0f64, |a, b| if b.is_nan() { f64::NAN } else { a.max(b) });
        println!("(v) {ten}/{chot}: lý do {ld:?}; giat30 {} tt_z {} tt_2d {}; thước riêng: giật {g}, khung bay {} / xét {}",
                 kq.giat_than_30, kq.tt_ngoai_de_mm, kq.tt_ngoai_de_2d_mm, de.so_khung_bay, de.so_khung_xet);
        if ld.is_empty() {
            lot.push(format!("{ten}/{chot}"));
        }
    }
    assert!(lot.is_empty(), "NaN mà vẫn PASS: {lot:?}");
}

#[test]
fn vi_thuoc_chan_nhac_duoi_10mm_van_tinh_la_ti() {
    // Đứng trên chân TRÁI, chân phải nhấc h mm (IK), trọng tâm ở giữa hai chân (dáng nghỉ) ⇒ thật ra trọng tâm ở NGOÀI
    // đế (chân phải không chịu lực). Thước coi điểm ≤ 10 mm là "đang tì" ⇒ h = 8 mm bị che?
    let mut che = Vec::new();
    for (tk, k) in cac_khung() {
        for nhac in [0.008, 0.012] {
            let mut cd = ChuyenDong::nghi(&k, 5, 30.0, "thu");
            let ir = bat(&k, TenVrm::RightFoot).unwrap();
            for f in 0..5 {
                let w = fk(&k, &cd, f);
                let d = DichChan { co_chan: w[ir].w_axis.truncate() + LEN * nhac, d_ban: M3::IDENTITY, d_ngon: None, huong_goi: TRUOC };
                dat_chan_khung(&k, &mut cd, Ben::Phai, f, &d).unwrap();
            }
            let cham_trai: Vec<KhoangCham> = [DIEM_GOT, DIEM_DE].iter().map(|&d| KhoangCham { ben: Ben::Trai, diem: d, tu: 0, den: 4 }).collect();
            let ra = DongTacRa { cd, cham: cham_trai, moc: Vec::new() };
            let (kq, _) = cham(&k, &ra, "quay_nguoi");
            let w = fk(&k, &ra.cd, 2);
            let that = tt_de(&k, &ra, &w, 2).unwrap().0;
            println!("(vi) {tk} chân phải nhấc {:.0} mm: thước tt_2d {:.1} mm, tt_z {:.1} mm; thật (chỉ chân trái tì) {that:.1} mm",
                     nhac * 1000.0, kq.tt_ngoai_de_2d_mm, kq.tt_ngoai_de_mm);
            if that > 20.0 && kq.tt_ngoai_de_2d_mm < 1.0 {
                che.push(format!("{tk} nhấc {:.0} mm: thật {that:.1} mm, thước {:.1}", nhac * 1000.0, kq.tt_ngoai_de_2d_mm));
            }
        }
    }
    assert!(che.is_empty(), "THƯỚC CHE LỖI (chân nhấc < 10 mm tính là tì):\n{}", che.join("\n"));
}

#[test]
fn v_b_chi_tieu_moi_tu_bao_nan() {
    // Hợp đồng ghi trong `than_trong_tam.rs` ("clip hỏng (NaN) … giật = NaN để cổng không PASS"; "clip hỏng: không PASS
    // (cả hai thước)"): RIÊNG hai chỉ tiêu mới cũng phải báo NaN/∞, không được đọc NaN thành số đẹp.
    let k = khung(Kh::That45);
    let mut ra = bo("ngoi").sinh(k, &ThamSo::moi(30.0)).unwrap();
    let o = ra.cd.o(10, bat(k, TenVrm::Spine).unwrap());
    ra.cd.xoay[o] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    let (kq, ld) = cham(k, &ra, "ngoi");
    println!("(v-b) NaN spine khung 10: giat30 {} tt_z {} tt_2d {} lý do {ld:?}", kq.giat_than_30, kq.tt_ngoai_de_mm, kq.tt_ngoai_de_2d_mm);
    let mut loi = Vec::new();
    if kq.giat_than_30.is_finite() { loi.push(format!("giat_than_30 = {} (NaN bị nuốt: fold(0, f64::max))", kq.giat_than_30)); }
    if kq.tt_ngoai_de_mm.is_finite() { loi.push(format!("tt_ngoai_de_mm = {} (NaN bị nuốt: .max(0.0))", kq.tt_ngoai_de_mm)); }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}
