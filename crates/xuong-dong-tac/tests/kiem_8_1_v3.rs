//! Kiểm độc lập DONG-8.1 VÒNG 3 — PHÁ THỬ (người kiểm, không phải tác giả).
//! a1: miễn `khung_bay` là TÊN CỨNG (`nguong_cho` so khớp chuỗi): chỉ `chay`, `thu_bien_do` được miễn.
//! a2: né thước bằng khai chạm: (i) khai chạm mà cả người hở 2 mm; (ii) khai THIẾU chạm vài khung; (iii) ngoại lệ "clip
//! không khai chạm nào" với `tho`; (iv) khai chạm MỘT điểm; (v) `ngoi` ghi `cham_ghe` SỚM (mông còn cách ghế ~10 cm).
mod kiem_8_1_chung;
mod kiem_8_1_v2_chung;
use kiem_8_1_chung::*;
use kiem_8_1_v2_chung::*;
use xuong_dong::gia::khung_gia;
use xuong_dong_tac::kieu::*;

fn cac_khung() -> Vec<(&'static str, BoKhung)> {
    vec![("giả", khung_gia(0, true, &[])), ("A45", khung(Kh::That45).clone()), ("A0", khung(Kh::That0).clone()), ("md45", khung(Kh::MacDinh45).clone())]
}

/// Clip đứng nghỉ `n` khung, cả người nâng `cao` m (Hips), KHÔNG khai chạm.
fn clip_nang(k: &BoKhung, n: usize, cao: f64) -> DongTacRa {
    let mut cd = ChuyenDong::nghi(k, n, 30.0, "thu");
    cd.lap = false;
    let h = bat(k, TenVrm::Hips).unwrap();
    for f in 0..n {
        dat_tinh_tien_tg(k, &mut cd, f, h, LEN * cao);
    }
    DongTacRa { cd, cham: Vec::new(), moc: Vec::new() }
}

#[test]
fn a1_mien_khung_bay_chi_hai_ten_cung() {
    let mut loi = Vec::new();
    for (tk, k) in cac_khung() {
        let ra = clip_nang(&k, 12, 0.05);
        let ten_fail = ["tho", "dung_nghi", "ngoi", "quay_nguoi", "di_bo", "xyz", "", "thu_bien_do2", "Thu_Bien_Do", " thu_bien_do", "thu_bien_do ", "thu bien do", "Chay", "chay2", "chay "];
        for ten in ten_fail {
            let (kq, ld) = cham(&k, &ra, ten);
            if !ld.contains(&"khung_bay") || kq.so_khung_bay != 12 {
                loi.push(format!("{tk} '{ten}': bay {} lý do {ld:?} (phải FAIL khung_bay)", kq.so_khung_bay));
            }
        }
        for ten in ["thu_bien_do", "chay"] {
            let (kq, ld) = cham(&k, &ra, ten);
            println!("a1 {tk} '{ten}': khung bay {} (in), lý do {ld:?}", kq.so_khung_bay);
            if ld.contains(&"khung_bay") || kq.so_khung_bay != 12 {
                loi.push(format!("{tk} '{ten}': phải miễn mà vẫn in số; bay {} {ld:?}", kq.so_khung_bay));
            }
        }
        // Clip thu_bien_do THẬT (không khai chạm) chấm dưới tên khác: bao nhiêu khung bay?
        let tb = bo("thu_bien_do").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        for ten in ["thu_bien_do", "tho", "dung_nghi"] {
            let (kq, ld) = cham(&k, &tb, ten);
            println!("a1 {tk} clip thu_bien_do thật (khai {} khoảng) chấm tên '{ten}': bay {}/{} lý do {ld:?}", tb.cham.len(), kq.so_khung_bay, tb.cd.so_khung);
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

/// Nâng Hips mọi khung lên `cao` m (giữ nguyên khai chạm).
fn nang(k: &BoKhung, ra: &mut DongTacRa, cao: f64) {
    let h = bat(k, TenVrm::Hips).unwrap();
    for f in 0..ra.cd.so_khung {
        dat_tinh_tien_tg(k, &mut ra.cd, f, h, LEN * cao);
    }
}

/// Bỏ khai chạm (mọi điểm, hai chân) ở các khung [a, b].
fn bo_khai(ra: &mut DongTacRa, a: usize, b: usize) {
    let mut moi = Vec::new();
    for c in &ra.cham {
        if c.tu > c.den || c.den < a || c.tu > b {
            moi.push(c.clone());
            continue;
        }
        if c.tu < a {
            moi.push(KhoangCham { den: a - 1, ..c.clone() });
        }
        if c.den > b {
            moi.push(KhoangCham { tu: b + 1, ..c.clone() });
        }
    }
    ra.cham = moi;
}

#[test]
fn a2_i_ii_khai_cham_ma_ho_2mm_hoac_khai_thieu() {
    let mut lot = Vec::new();
    for (tk, k) in cac_khung() {
        for ten in ["dung_nghi", "ngoi", "quay_nguoi", "tho", "di_bo"] {
            let goc = bo(ten).sinh(&k, &ThamSo::moi(30.0)).unwrap();
            let (kq0, ld0) = cham(&k, &goc, ten);
            let mut ra = goc.clone();
            nang(&k, &mut ra, 0.002);
            let (kq, ld) = cham(&k, &ra, ten);
            println!("a2(i) {tk} {ten}: gốc bay {} {ld0:?}; hở 2 mm: bay {}/{} lý do {ld:?}", kq0.so_khung_bay, kq.so_khung_bay, ra.cd.so_khung);
            if !ld.contains(&"khung_bay") {
                lot.push(format!("(i) {tk} {ten}: {ld:?}"));
            }
            if ten == "tho" || ten == "di_bo" {
                continue;
            }
            // (ii) khai thiếu: bỏ khai 4 khung (ngồi: trước lúc chạm ghế).
            let a = if ten == "ngoi" { moc(&goc, "cham_ghe").unwrap() / 3 } else { goc.cd.so_khung / 3 };
            let mut ra = goc.clone();
            bo_khai(&mut ra, a, a + 3);
            let (kq, ld) = cham(&k, &ra, ten);
            println!("a2(ii) {tk} {ten}: bỏ khai khung {a}..={}: bay {} lý do {ld:?}", a + 3, kq.so_khung_bay);
            if !ld.contains(&"khung_bay") || kq.so_khung_bay < 4 {
                lot.push(format!("(ii) {tk} {ten}: bay {} {ld:?}", kq.so_khung_bay));
            }
        }
    }
    assert!(lot.is_empty(), "né thước bằng khai chạm LỌT:\n{}", lot.join("\n"));
}

/// Dời hông (thế giới, ngang) mọi khung để trọng tâm z = mũi chân trước nhất + `vuot` (m); đặt lại chân bằng IK.
fn day_tt_truoc_mui(k: &BoKhung, ra: &mut DongTacRa, vuot: f64) {
    let h = bat(k, TenVrm::Hips).unwrap();
    let mui = [Ben::Trai, Ben::Phai].iter().flat_map(|&b| diem_tuc(k, b)).map(|(x, c)| fk(k, &ra.cd, 0)[x].transform_point3(c).z).fold(f64::MIN, f64::max);
    for f in 0..ra.cd.so_khung {
        let goc = fk(k, &ra.cd, f);
        dat_tinh_tien_tg(k, &mut ra.cd, f, h, -LEN * 0.10); // hạ hông để chân với tới khi hông dời trước (không lơ lửng)
        for _ in 0..6 {
            let w = fk(k, &ra.cd, f);
            let dz = mui + vuot - tt(k, &w).z;
            dat_tinh_tien_tg(k, &mut ra.cd, f, h, TRUOC * (dz * 1.25));
            dat_lai_chan(k, &mut ra.cd, f, &goc);
        }
    }
}

#[test]
fn a2_iii_tho_khong_khai_cham() {
    let mut lot = Vec::new();
    for (tk, k) in cac_khung() {
        let goc = bo("tho").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        assert!(goc.cham.is_empty(), "tho đã khai chạm — ca này không còn thử ngoại lệ");
        let mut ra = goc.clone();
        day_tt_truoc_mui(&k, &mut ra, 0.030);
        let tg = fk_all(&k, &ra.cd);
        let c = do_cham(&k, &DongTacRa { cham: cham_hai_chan(&k, ra.cd.so_khung), ..ra.clone() }, &tg);
        let mui = [Ben::Trai, Ben::Phai].iter().flat_map(|&b| diem_tuc(&k, b)).map(|(x, p)| tg[0][x].transform_point3(p).z).fold(f64::MIN, f64::max);
        let truoc = (0..ra.cd.so_khung).map(|f| (tt(&k, &tg[f]).z - mui) * 1000.0).fold(f64::MAX, f64::min);
        let (kq, ld) = cham(&k, &ra, "tho");
        println!("a2(iii) {tk} tho tt trước mũi {truoc:.1} mm (chân trượt {:.3} chìm {:.3} lơ lửng {:.3}): tt_z {:.2} tt_2d {:.2} bay {} lý do {ld:?}",
                 c.truot_mm, c.chim_mm, c.lo_lung_mm, kq.tt_ngoai_de_mm, kq.tt_ngoai_de_2d_mm, kq.so_khung_bay);
        if !ld.contains(&"tt_ngoai_de") || kq.tt_ngoai_de_mm < 25.0 {
            lot.push(format!("{tk} tho tt trước mũi 30 mm: tt_z {:.2} {ld:?}", kq.tt_ngoai_de_mm));
        }
        let mut ra = goc.clone();
        nang(&k, &mut ra, 0.002);
        let (kq, ld) = cham(&k, &ra, "tho");
        println!("a2(iii) {tk} tho hở 2 mm: bay {}/{} lý do {ld:?}", kq.so_khung_bay, ra.cd.so_khung);
        if !ld.contains(&"khung_bay") {
            lot.push(format!("{tk} tho hở 2 mm: {ld:?}"));
        }
        // GHI THÊM (không chặn): clip không khai chạm thì thước TRƯỢT không có gì để đo — chân trái trượt 30 mm trên sàn.
        let mut ra = goc.clone();
        let il = bat(&k, TenVrm::LeftFoot).unwrap();
        for f in 0..ra.cd.so_khung {
            let s = f as f64 / (ra.cd.so_khung - 1) as f64;
            let w = fk(&k, &ra.cd, f);
            let d = DichChan { co_chan: w[il].w_axis.truncate() + TRUOC * (0.03 * s), d_ban: M3::IDENTITY, d_ngon: None, huong_goi: TRUOC };
            dat_chan_khung(&k, &mut ra.cd, Ben::Trai, f, &d).unwrap();
        }
        ra.cd.lap = false;
        let (kq, ld) = cham(&k, &ra, "tho");
        println!("a2(iii-ghi) {tk} tho chân trái trượt 30 mm trên sàn, không khai chạm: truot {:.3} lý do {ld:?}", kq.truot_mm);
    }
    assert!(lot.is_empty(), "{}", lot.join("\n"));
}

/// Khai chạm cả clip hai chân (gót, đế, đầu ngón nếu có).
fn cham_hai_chan(k: &BoKhung, n: usize) -> Vec<KhoangCham> {
    let mut v = xuong_dong_do::gia::cham_ca_clip(k, Ben::Trai, n);
    v.extend(xuong_dong_do::gia::cham_ca_clip(k, Ben::Phai, n));
    v
}

#[test]
fn a2_iv_khai_mot_diem_duy_nhat() {
    let mut loi = Vec::new();
    for (tk, k) in cac_khung() {
        let goc = bo("dung_nghi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        for dm in [DIEM_GOT, DIEM_DE] {
            let mut ra = goc.clone();
            ra.cham.retain(|c| c.ben == Ben::Trai && c.diem == dm);
            let (kq, ld) = cham(&k, &ra, "dung_nghi");
            let tg = fk_all(&k, &ra.cd);
            let (x, c) = diem_tuc(&k, Ben::Trai)[if dm == DIEM_GOT { 0 } else { 1 }];
            let d = (0..ra.cd.so_khung).map(|f| { let p = tg[f][x].transform_point3(c); let t = tt(&k, &tg[f]); ((p.x - t.x).powi(2) + (p.z - t.z).powi(2)).sqrt() * 1000.0 }).fold(0.0, f64::max);
            let dz = (0..ra.cd.so_khung).map(|f| (tg[f][x].transform_point3(c).z - tt(&k, &tg[f]).z).abs() * 1000.0).fold(0.0, f64::max);
            println!("a2(iv) {tk} chỉ khai '{dm}' chân trái: tt_2d {:.2} (tự tính khoảng cách tới điểm {d:.2}), tt_z {:.2} (tự tính {dz:.2}), bay {} lý do {ld:?}",
                     kq.tt_ngoai_de_2d_mm, kq.tt_ngoai_de_mm, kq.so_khung_bay);
            if (kq.tt_ngoai_de_2d_mm - d).abs() > 0.05 || (kq.tt_ngoai_de_mm - dz).abs() > 0.05 || (dz > 0.01 && !ld.contains(&"tt_ngoai_de")) {
                loi.push(format!("{tk} '{dm}': thước {:.2}/{:.2} vs tự tính {d:.2}/{dz:.2} {ld:?}", kq.tt_ngoai_de_2d_mm, kq.tt_ngoai_de_mm));
            }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

/// Đáy chậu (thế giới) như mô tả `ngoi.rs` — tính riêng trên FK riêng: trung điểm hai khớp háng hạ 0,2 × dài đùi theo trục
/// đứng của hông.
pub fn day_chau(k: &BoKhung, w: &[M4]) -> V3 {
    let (l, r, h) = (bat(k, TenVrm::LeftUpperLeg).unwrap(), bat(k, TenVrm::RightUpperLeg).unwrap(), bat(k, TenVrm::Hips).unwrap());
    let dui = (dau_nghi(k, bat(k, TenVrm::LeftLowerLeg).unwrap()) - dau_nghi(k, l)).length();
    0.5 * (w[l].w_axis + w[r].w_axis).truncate() - delta_tg(k, w, h) * LEN * (0.2 * dui)
}

#[test]
fn a2_v_ngoi_moc_cham_ghe_som_lot_cong() {
    // Lỗi dựng lại: hông lùi 7 cm từ 0,4·nx (như phá thử (ii) vòng 2, cổng bắt được) RỒI ghi mốc cham_ghe sớm tại 0,4·nx.
    let mut lot = Vec::new();
    for (tk, k) in cac_khung() {
        let mut ra = bo("ngoi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        let nx = moc(&ra, "cham_ghe").unwrap();
        let a = nx * 2 / 5;
        let h = bat(&k, TenVrm::Hips).unwrap();
        for f in a..nx {
            let goc = fk(&k, &ra.cd, f);
            dat_tinh_tien_tg(&k, &mut ra.cd, f, h, -TRUOC * 0.07);
            dat_lai_chan(&k, &mut ra.cd, f, &goc);
        }
        let (kq1, ld1) = cham(&k, &ra, "ngoi");
        ra.moc.iter_mut().filter(|m| m.0 == "cham_ghe").for_each(|m| m.1 = a as f64 / ra.cd.fps as f64);
        let (kq, ld) = cham(&k, &ra, "ngoi");
        let y = day_chau(&k, &fk(&k, &ra.cd, a)).y;
        println!("a2(v) {tk}: hông lùi 7 cm, mốc đúng: tt_z {:.1} {ld1:?}; mốc sớm (khung {a}, đáy chậu cao hơn ghế {:.0} mm): tt_z {:.2} bay {} lý do {ld:?}",
                 kq1.tt_ngoai_de_mm, (y - 0.45) * 1000.0, kq.tt_ngoai_de_mm, kq.so_khung_bay);
        if ld.is_empty() {
            lot.push(format!("{tk}: cổng PASS dù trọng tâm ngoài đế {:.1} mm (mốc sớm, mông cách ghế {:.0} mm)", kq1.tt_ngoai_de_mm, (y - 0.45) * 1000.0));
        }
    }
    assert!(lot.is_empty(),
            "LỖI (trung bình): mốc cham_ghe ghi sớm làm thước trọng tâm bỏ qua đoạn chưa tì ghế — cổng không có kiểm 'mốc chạm ghế khớp hình học' (đáy chậu tại cham_ghe..roi_ghe phải ở mặt ghế ±5 mm):\n{}",
            lot.join("\n"));
}

/// Ngồi + hông lùi 7 cm ở [0,4·nx, nx) (chân IK lại) — lỗi dựng lại của a2(v).
fn ngoi_loi(k: &BoKhung) -> (DongTacRa, usize, usize) {
    let mut ra = bo("ngoi").sinh(k, &ThamSo::moi(30.0)).unwrap();
    let nx = moc(&ra, "cham_ghe").unwrap();
    let (a, h) = (nx * 2 / 5, bat(k, TenVrm::Hips).unwrap());
    for f in a..nx {
        let goc = fk(k, &ra.cd, f);
        dat_tinh_tien_tg(k, &mut ra.cd, f, h, -TRUOC * 0.07);
        dat_lai_chan(k, &mut ra.cd, f, &goc);
    }
    (ra, a, nx)
}

#[test]
fn a2_vb_cao_ghe_gia_va_moc_lech() {
    // VÒNG 3b: khai cao_ghe GIẢ để mông "khớp" sớm; mông lơ lửng 4 mm; mốc khai muộn (mông ở ghế ngoài đoạn khai).
    let mut lot = Vec::new();
    for (tk, k) in cac_khung() {
        let dat = |ra: &mut DongTacRa, ten: &str, f: usize| ra.moc.iter_mut().filter(|m| m.0 == ten).for_each(|m| m.1 = f as f64 / 30.0);
        let (goc, a, nx) = ngoi_loi(&k);
        let cao = |ra: &DongTacRa, f: usize| day_chau(&k, &fk(&k, &ra.cd, f)).y;
        for (nhan, cg) in [("thật", None), ("giả = đáy chậu khung sớm", Some(cao(&goc, a))), ("giả = giữa đường xuống", Some(cao(&goc, (a + nx) / 2))), ("giả thấp 0.40", Some(0.40))] {
            let mut ra = goc.clone();
            dat(&mut ra, "cham_ghe", a);
            if let Some(c) = cg { ra.cd.meta.insert("cao_ghe".into(), format!("{c:?}")); }
            let (kq, ld) = cham(&k, &ra, "ngoi");
            println!("3b {tk} lỗi hông lùi + mốc sớm, cao_ghe {nhan}: tt_z {:.2} bay {} {ld:?}", kq.tt_ngoai_de_mm, kq.so_khung_bay);
            if ld.is_empty() { lot.push(format!("{tk} cao_ghe {nhan}")); }
        }
        // Clip đúng (không lỗi): lơ lửng 4 mm (khai cao_ghe thấp hơn thật 4 mm = mông cao hơn ghế 4 mm) / 6 mm; mốc khai muộn 10 khung.
        let sach = bo("ngoi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        for (nhan, dh, tre) in [("lơ lửng 4 mm", 0.004, 0), ("lơ lửng 6 mm", 0.006, 0), ("mốc khai muộn 10 khung", 0.0, 10)] {
            let mut ra = sach.clone();
            ra.cd.meta.insert("cao_ghe".into(), format!("{:?}", 0.45 - dh));
            dat(&mut ra, "cham_ghe", nx + tre);
            let (kq, ld) = cham(&k, &ra, "ngoi");
            println!("3b {tk} clip đúng, {nhan}: tt_z {:.2} bay {} {ld:?}", kq.tt_ngoai_de_mm, kq.so_khung_bay);
        }
    }
    assert!(lot.is_empty(), "cao_ghe giả làm lọt lỗi trọng tâm: {lot:?}");
}
