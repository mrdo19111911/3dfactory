//! Kiểm độc lập DONG-8.1 VÒNG 4 — bao lồi 2D với ĐẾ BÀN CHÂN THẬT (`xuong_nguon::de_chan`), người kiểm (không phải tác giả).
//! (1) lệch NGANG ra ngoài đế bị bắt, số thước khớp số tự tính (≤ 0,5 mm); (2) không dễ hơn trước: phá thử vòng 2/3 vẫn
//! bị bắt khi có đế; (3) `BatBuoc` + không đế → `thieu_de`; (4) né: đế phóng to / NaN / chân nhấc.
mod kiem_8_1_chung;
mod kiem_8_1_v2_chung;
use kiem_8_1_chung::*;
use kiem_8_1_v2_chung::*;
use std::path::Path;
use xuong_dong_do::bao_cao::{ly_do_co_yeu_cau, YeuCauDe};
use xuong_dong_do::kieu::{do_tat_ca_co_de, nguong_cho, DeChan, KetQuaDo};
use xuong_dong_tac::kieu::*;

/// Khung thật + đế (dựng riêng, cùng nguồn như `do_dong_that`).
fn khung_de(ha: f32, mac_dinh: bool) -> (BoKhung, DeChan) {
    let g = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).unwrap();
    let ts = if mac_dinh { xuong_nguon::kieu::ThamSo::default() } else { xuong_nguon::tham_so::nap(&g.join("newcharmorph/du_lieu/tham_so_makima.json")).unwrap() };
    let kq = xuong_nguon::dung::tu_newcharmorph(&nv, &ts, &xuong_kieu::kieu::TuyChonDung { ha_tay_do: ha, so_xuong_moi_dinh: 0 }).unwrap();
    let d = xuong_nguon::de_chan::de_hai_chan(&kq).unwrap();
    let m = |b: xuong_nguon::de_chan::DeBanChan| [b.got_trong, b.got_ngoai, b.mui_trong, b.mui_ngoai].map(|v| [v.x as f64, v.y as f64, v.z as f64]);
    (kq.nv.khung, DeChan { trai: m(d.trai.unwrap()), phai: m(d.phai.unwrap()) })
}

fn cac_khung() -> Vec<(&'static str, BoKhung, DeChan)> {
    let (a, b, c) = (khung_de(45.0, false), khung_de(0.0, false), khung_de(45.0, true));
    vec![("A45", a.0, a.1), ("A0", b.0, b.1), ("md45", c.0, c.1)]
}

fn cham_de(k: &BoKhung, ra: &DongTacRa, ten: &str, de: Option<&DeChan>) -> (KetQuaDo, Vec<&'static str>) {
    let ng = nguong_cho(ten);
    let (kq, _) = do_tat_ca_co_de(k, ra, &ng, de, YeuCauDe::BatBuoc);
    let ld = ly_do_co_yeu_cau(&kq, &ng, YeuCauDe::BatBuoc);
    (kq, ld)
}

/// Tự tính (FK riêng, bao lồi riêng): max khoảng trọng tâm ra ngoài bao lồi {điểm tì + 4 điểm đế} của các chân đang chạm
/// (khai chạm + cao ≤ 0,5 mm; clip không khai chạm → chỉ cao độ), khung f < `den`. mm.
fn tu_tinh(k: &BoKhung, ra: &DongTacRa, de: &DeChan, den: usize) -> f64 {
    let mut mx = 0.0f64;
    for f in 0..den.min(ra.cd.so_khung) {
        let w = fk(k, &ra.cd, f);
        let mut p = Vec::new();
        for (j, ben) in [Ben::Trai, Ben::Phai].into_iter().enumerate() {
            let mut cham = false;
            for (x, c) in diem_tuc(k, ben) {
                let v = w[x].transform_point3(c);
                if (ra.cham.is_empty() || dang_cham(ra, ben, f)) && v.y <= 0.0005 {
                    p.push([v.x, v.z]);
                    cham = true;
                }
            }
            if cham {
                let fi = bat(k, theo_ben(ben, TenVrm::LeftFoot)).unwrap();
                for q in if j == 0 { &de.trai } else { &de.phai } {
                    let v = w[fi].transform_point3(V3::new(q[0], q[1], q[2]));
                    p.push([v.x, v.z]);
                }
            }
        }
        if p.is_empty() {
            continue; // khung bay: thước không chấm 2D (bắt bằng khung_bay)
        }
        let c = tt(k, &w);
        mx = mx.max(ngoai(&p, [c.x, c.z]) * 1000.0);
    }
    mx
}

/// Dời hông ngang `d` (m, theo TRAI) ở khung [a, b), hạ 3 cm để chân với tới, đặt lại chân IK.
fn doi_ngang(k: &BoKhung, ra: &mut DongTacRa, a: usize, b: usize, d: f64) {
    let h = bat(k, TenVrm::Hips).unwrap();
    for f in a..b.min(ra.cd.so_khung) {
        let goc = fk(k, &ra.cd, f);
        dat_tinh_tien_tg(k, &mut ra.cd, f, h, TRAI * d - LEN * (0.03 + 0.5 * d.abs())); // hạ 3 cm + ½|d|
        dat_lai_chan(k, &mut ra.cd, f, &goc);
    }
}

#[test]
fn v4_1_lech_ngang_bi_bat_va_khop_so_tu_tinh() {
    let mut loi = Vec::new();
    for (tk, k, de) in cac_khung() {
        // Kiểm đế: 4 điểm ở tư thế nghỉ, cao (mm) và bề ngang gót/mũi.
        let w0 = fk(&k, &ChuyenDong::nghi(&k, 1, 30.0, "n"), 0);
        let fi = bat(&k, TenVrm::LeftFoot).unwrap();
        let p: Vec<V3> = de.trai.iter().map(|q| w0[fi].transform_point3(V3::new(q[0], q[1], q[2]))).collect();
        println!("{tk} đế trái nghỉ: cao {:.1}/{:.1}/{:.1}/{:.1} mm; ngang gót {:.1} mũi {:.1} mm", p[0].y * 1e3, p[1].y * 1e3, p[2].y * 1e3, p[3].y * 1e3,
                 (p[0] - p[1]).length() * 1e3, (p[2] - p[3]).length() * 1e3);
        for ten in ["dung_nghi", "tho", "ngoi", "quay_nguoi"] {
            let goc = bo(ten).sinh(&k, &ThamSo::moi(30.0)).unwrap();
            let den = if ten == "ngoi" { moc(&goc, "cham_ghe").unwrap() } else { goc.cd.so_khung };
            let (mut co_pass, mut co_fail) = (false, false);
            for d in [0.0, 0.01, 0.04, -0.04, 0.08, 0.15, -0.15, 0.25, -0.25] {
                let mut ra = goc.clone();
                if d != 0.0 { doi_ngang(&k, &mut ra, if ten == "ngoi" { den * 2 / 5 } else { 0 }, den, d); }
                if ten == "tho" && d.abs() > 0.2 {
                    // tho đứng rộng: thêm nghiêng thân 50° về phía lệch (Spine quanh TRUOC) để trọng tâm ra ngoài đế.
                    let sp = bat(&k, TenVrm::Spine).unwrap();
                    for f in 0..ra.cd.so_khung { xoay_the_gioi(&k, &mut ra.cd, f, sp, q_truc(TRUOC, -d.signum() * 50f64.to_radians())); }
                }
                let (kq, ld) = cham_de(&k, &ra, ten, Some(&de));
                let ttz = kq.tt_ngoai_de_mm;
                let thuoc = if ten == "ngoi" { xuong_dong_do::than_trong_tam::do_than_trong_tam_co_de(&k, &ra, Some(den - 1), Some(&de)).1.vuot_max_mm } else { kq.tt_2d_de_mm.unwrap() };
                let rieng = tu_tinh(&k, &ra, &de, den);
                let fail = ld.contains(&"tt_ngoai_de_2d_de") || ld.contains(&"khung_bay");
                println!("v4(1) {tk} {ten} lệch ngang {:+.0} mm: thước 2D-đế {thuoc:.2} / tự tính {rieng:.2} mm (trục z {ttz:.2}, bay {}) {ld:?}", d * 1e3, kq.so_khung_bay);
                if (thuoc - rieng).abs() > 0.5 { loi.push(format!("{tk} {ten} {d}: thước {thuoc:.2} ≠ tự tính {rieng:.2}")); }
                if rieng > 0.01 && !fail { loi.push(format!("{tk} {ten} lệch {d}: ngoài đế {rieng:.1} mm mà không FAIL 2D-đế")); }
                if rieng <= 0.0 && fail { loi.push(format!("{tk} {ten} lệch {d}: trong đế mà FAIL")); }
                co_pass |= !fail;
                co_fail |= fail;
            }
            if !(co_pass && co_fail) { loi.push(format!("{tk} {ten}: thiếu ca trong/ngoài đế (pass {co_pass}, fail {co_fail})")); }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn v4_2_pha_thu_cu_van_bi_bat_khi_co_de() {
    let mut lot = Vec::new();
    for (tk, k, de) in cac_khung() {
        // Hông lùi 7 cm trước chạm ghế; + mốc ghế sớm.
        let mut ra = bo("ngoi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        let nx = moc(&ra, "cham_ghe").unwrap();
        let h = bat(&k, TenVrm::Hips).unwrap();
        for f in nx * 2 / 5..nx {
            let goc = fk(&k, &ra.cd, f);
            dat_tinh_tien_tg(&k, &mut ra.cd, f, h, -TRUOC * 0.07);
            dat_lai_chan(&k, &mut ra.cd, f, &goc);
        }
        let (kq, ld) = cham_de(&k, &ra, "ngoi", Some(&de));
        println!("v4(2) {tk} hông lùi 7 cm: tt_z {:.1} 2D-đế {:?} {ld:?}", kq.tt_ngoai_de_mm, kq.tt_2d_de_mm);
        if !ld.iter().any(|l| l.starts_with("tt_")) { lot.push(format!("{tk} hông lùi")); }
        ra.moc.iter_mut().filter(|m| m.0 == "cham_ghe").for_each(|m| m.1 = (nx * 2 / 5) as f64 / 30.0);
        let (kq, ld) = cham_de(&k, &ra, "ngoi", Some(&de));
        println!("v4(2) {tk} + mốc ghế sớm: tt_z {:.1} 2D-đế {:?} {ld:?}", kq.tt_ngoai_de_mm, kq.tt_2d_de_mm);
        if !ld.iter().any(|l| l.starts_with("tt_")) { lot.push(format!("{tk} mốc ghế sớm")); }
        // Quay bỏ dồn trọng tâm: so số đế-đoạn cũ với đế-thật.
        for goc in [90.0, -90.0, 180.0] {
            let mut ra = bo("quay_nguoi").sinh(&k, &ThamSo::moi(30.0).dat("goc", goc)).unwrap();
            let (il, ir) = (bat(&k, TenVrm::LeftFoot).unwrap(), bat(&k, TenVrm::RightFoot).unwrap());
            for f in 0..ra.cd.so_khung {
                if dang_cham(&ra, Ben::Trai, f) && dang_cham(&ra, Ben::Phai, f) { continue; }
                let w = fk(&k, &ra.cd, f);
                let d = 0.5 * (w[il].w_axis + w[ir].w_axis).truncate() - w[h].w_axis.truncate();
                dat_tinh_tien_tg(&k, &mut ra.cd, f, h, V3::new(d.x, 0.0, d.z));
                dat_lai_chan(&k, &mut ra.cd, f, &w);
            }
            let (kq, ld) = cham_de(&k, &ra, "quay_nguoi", Some(&de));
            println!("v4(2) {tk} quay {goc} bỏ dồn: đế-đoạn {:.1} → đế-thật {:?} mm {ld:?}", kq.tt_ngoai_de_2d_mm, kq.tt_2d_de_mm);
            if !ld.contains(&"tt_ngoai_de_2d_de") { lot.push(format!("{tk} quay {goc} bỏ dồn: {:?}", kq.tt_2d_de_mm)); }
        }
        // Chân phải nhấc 8 mm, trọng tâm giữa hai chân (chấm như quay_nguoi và dung_nghi).
        let mut cd = ChuyenDong::nghi(&k, 5, 30.0, "thu");
        let ir = bat(&k, TenVrm::RightFoot).unwrap();
        for f in 0..5 {
            let w = fk(&k, &cd, f);
            let d = DichChan { co_chan: w[ir].w_axis.truncate() + LEN * 0.008, d_ban: M3::IDENTITY, d_ngon: None, huong_goi: TRUOC };
            dat_chan_khung(&k, &mut cd, Ben::Phai, f, &d).unwrap();
        }
        let c: Vec<KhoangCham> = [DIEM_GOT, DIEM_DE].iter().flat_map(|&d| [Ben::Trai, Ben::Phai].map(|b| KhoangCham { ben: b, diem: d, tu: 0, den: 4 })).collect();
        let ra = DongTacRa { cd, cham: c, moc: Vec::new() };
        for ten in ["quay_nguoi", "dung_nghi"] {
            let (kq, ld) = cham_de(&k, &ra, ten, Some(&de));
            println!("v4(2)/(4) {tk} chân phải nhấc 8 mm ({ten}): 2D-đế {:?} tự tính {:.1} {ld:?}", kq.tt_2d_de_mm, tu_tinh(&k, &ra, &de, 5));
            if !ld.contains(&"tt_ngoai_de_2d_de") { lot.push(format!("{tk} chân nhấc 8 mm {ten}")); }
        }
        // Khai thiếu chạm (hai chân, khung 60..=63) ở dung_nghi.
        let mut ra = bo("dung_nghi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        ra.cham = ra.cham.iter().flat_map(|c| [KhoangCham { den: 59, ..c.clone() }, KhoangCham { tu: 64, ..c.clone() }]).collect();
        let (kq, ld) = cham_de(&k, &ra, "dung_nghi", Some(&de));
        println!("v4(2) {tk} dung_nghi bỏ khai khung 60..=63: bay {} {ld:?}", kq.so_khung_bay);
        if !ld.contains(&"khung_bay") { lot.push(format!("{tk} khai thiếu")); }
    }
    assert!(lot.is_empty(), "phá thử cũ LỌT khi có đế: {lot:?}");
}

#[test]
fn v4_3_4_bat_buoc_khong_de_de_phong_to_nan() {
    let mut loi = Vec::new();
    for (tk, k, de) in cac_khung() {
        for b in danh_sach() {
            let ra = b.sinh(&k, &ThamSo::moi(30.0)).unwrap();
            let (kq, ld) = cham_de(&k, &ra, b.ten(), None);
            let (kq2, ld2) = cham_de(&k, &ra, b.ten(), Some(&de));
            println!("v4(3) {tk} {}: không đế → {ld:?}; có đế → 2D-đế {:?} (đế-đoạn {:.2}) {ld2:?}", b.ten(), kq2.tt_2d_de_mm, kq.tt_ngoai_de_2d_mm);
            if !ld.contains(&"thieu_de") { loi.push(format!("{tk} {} BatBuoc không đế mà không thieu_de", b.ten())); }
            if !ld2.is_empty() { loi.push(format!("{tk} {} mặc định có đế FAIL {ld2:?}", b.ten())); }
        }
        // Đế NaN → FAIL; đế phóng to 0,5 m (người gọi cấp sai) → in để ghi ranh giới tin cậy.
        let goc = bo("dung_nghi").sinh(&k, &ThamSo::moi(30.0)).unwrap();
        let mut nan = de;
        nan.trai[0][0] = f64::NAN;
        let (kq, ld) = cham_de(&k, &goc, "dung_nghi", Some(&nan));
        println!("v4(4) {tk} đế NaN: 2D-đế {:?} {ld:?}", kq.tt_2d_de_mm);
        if ld.is_empty() { loi.push(format!("{tk} đế NaN mà PASS")); }
        let mut to = de;
        for q in to.trai.iter_mut().chain(to.phai.iter_mut()) { q[0] *= 10.0; q[2] *= 10.0; }
        let mut ra = goc.clone();
        let n = ra.cd.so_khung;
        doi_ngang(&k, &mut ra, 0, n, 0.15);
        let (kq, ld) = cham_de(&k, &ra, "dung_nghi", Some(&to));
        let (kq0, ld0) = cham_de(&k, &ra, "dung_nghi", Some(&de));
        println!("v4(4) {tk} lệch 150 mm: đế thật {:?} {ld0:?}; đế PHÓNG TO ×10 (do người gọi cấp) {:?} {ld:?}", kq0.tt_2d_de_mm, kq.tt_2d_de_mm);
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}
