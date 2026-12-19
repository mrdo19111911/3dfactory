//! Kiểm độc lập DONG-8.1 VÒNG 2 — QUAY NGƯỜI (hình học riêng, FK riêng): trọng tâm theo pha trong bao lồi các chân ĐANG
//! CHẠM THẬT (theo khoảng chạm, không theo thước 10 mm), chân trụ không trượt/xoay, giới hạn khớp, góc cuối, thời lượng
//! so tham số `giay`, đối xứng trái/phải; và chân vung thấp < 10 mm có bị thước 10 mm "tính là tì" để che lỗi không.
mod kiem_8_1_chung;
mod kiem_8_1_v2_chung;
use kiem_8_1_chung::*;
use kiem_8_1_v2_chung::*;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::kieu::{bang_gioi_han, ds_vuot};
use xuong_dong_tac::kieu::*;

fn cac_khung() -> Vec<(&'static str, BoKhung)> {
    vec![("giả", khung_gia(0, true, &[])), ("A45", khung(Kh::That45).clone()), ("A0", khung(Kh::That0).clone()), ("md45", khung(Kh::MacDinh45).clone())]
}

fn meta(ra: &DongTacRa, k: &str) -> f64 {
    meta_so(&ra.cd, k).unwrap_or(f64::NAN)
}

/// Đo một clip quay; trả lỗi (rỗng = đạt).
fn do_quay(tk: &str, k: &BoKhung, ts: &ThamSo, goc: f64) -> Vec<String> {
    let ra = bo("quay_nguoi").sinh(k, ts).unwrap();
    let (kq, ld) = cham(k, &ra, "quay_nguoi");
    let tg = fk_all(k, &ra.cd);
    let n = ra.cd.so_khung;
    let (mut ngoai_max, mut ngoai_vung, mut so_vung_thap, mut vung_thap_ngoai) = (0.0f64, 0.0f64, 0usize, 0.0f64);
    for f in 0..n {
        let (o, _, _) = tt_de(k, &ra, &tg[f], f).unwrap();
        ngoai_max = ngoai_max.max(o);
        for ben in [Ben::Trai, Ben::Phai] {
            if !dang_cham(&ra, ben, f) {
                ngoai_vung = ngoai_vung.max(o);
                let thap = diem_tuc(k, ben).iter().map(|(x, c)| tg[f][*x].transform_point3(*c).y).fold(f64::MAX, f64::min);
                if thap * 1000.0 <= 10.0 {
                    so_vung_thap += 1;
                    vung_thap_ngoai = vung_thap_ngoai.max(o);
                }
            }
        }
    }
    // Chân trụ: xoay bàn chân (độ) trong mỗi khoảng chạm.
    let mut xoay_tru = 0.0f64;
    for kc in &ra.cham {
        let i = bat(k, theo_ben(kc.ben, TenVrm::LeftFoot)).unwrap();
        for f in kc.tu..=kc.den.min(n - 1) {
            xoay_tru = xoay_tru.max(goc_m3(M3::from_mat4(tg[kc.tu][i]), M3::from_mat4(tg[f][i])));
        }
    }
    let c = do_cham(k, &ra, &tg);
    let ih = bat(k, TenVrm::Hips).unwrap();
    let yaw_cuoi = yaw(delta_tg(k, &tg[n - 1], ih));
    let sai_goc = ((yaw_cuoi - goc + 540.0).rem_euclid(360.0) - 180.0).abs();
    let giay = (n - 1) as f64 / ra.cd.fps as f64;
    let mut xs: Vec<String> = ds_vuot(k, &ra.cd, &bang_gioi_han(), 0.5).iter().map(|v| k.xuong[v.xuong].ten.clone()).collect();
    xs.sort();
    xs.dedup();
    println!(
        "{tk:<5} góc {goc:+5} {} n{n} {giay:.2}s (giay_xin {} giay_thuc {}) bước {}/{} | tt ngoài (chạm thật) max {ngoai_max:.3} mm, lúc một chân {ngoai_vung:.3}; vung thấp ≤10mm {so_vung_thap} khung, tt ngoài lúc đó {vung_thap_ngoai:.3} | trượt {:.3} xoay trụ {xoay_tru:.3}° chìm {:.3} | yaw cuối {yaw_cuoi:.2} (sai {sai_goc:.3}°) | vượt {:?} {xs:?} | cổng tt2d {:.3} giật {:.3} {ld:?}",
        if ld.is_empty() { "PASS" } else { "FAIL" }, meta(&ra, "giay_xin"), meta(&ra, "giay_thuc"), meta(&ra, "so_buoc"), meta(&ra, "so_buoc_xin"),
        c.truot_mm, c.chim_mm, kq.vuot_gioi_han, kq.tt_ngoai_de_2d_mm, kq.giat_than_30
    );
    let mut loi = Vec::new();
    let mut e = |dk: bool, s: String| if !dk { loi.push(format!("{tk} góc {goc}: {s}")) };
    e(ld.is_empty(), format!("cổng FAIL {ld:?}"));
    e(ngoai_max <= 0.01, format!("trọng tâm ngoài đế (chạm thật) {ngoai_max:.3} mm"));
    e(c.truot_mm <= 1.0 && c.chim_mm >= -0.5, format!("chân trụ trượt {:.3} / chìm {:.3}", c.truot_mm, c.chim_mm));
    e(xoay_tru <= 0.5, format!("chân trụ xoay {xoay_tru:.3}° khi tì"));
    e(sai_goc <= 1.0, format!("góc cuối {yaw_cuoi:.2} ≠ {goc}"));
    e((giay - meta(&ra, "giay_thuc")).abs() < 1e-9, format!("meta giay_thuc {} ≠ độ dài {giay}", meta(&ra, "giay_thuc")));
    loi
}

#[test]
fn quay_mac_dinh_cac_goc() {
    let mut loi = Vec::new();
    for (tk, k) in cac_khung() {
        for goc in [45.0, -45.0, 90.0, -90.0, 180.0, -180.0] {
            loi.extend(do_quay(tk, &k, &ThamSo::moi(30.0).dat("goc", goc), goc));
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

#[test]
fn quay_giay_nguoi_goi_truyen() {
    // Tham số `giay` người gọi truyền: được tôn trọng hay âm thầm bị kéo dài? (in; chỉ đỏ nếu meta sai).
    let k = khung(Kh::That45);
    let mut loi = Vec::new();
    for (goc, giay, sb) in [(90.0, 1.5, 3.0), (90.0, 2.3, 3.0), (90.0, 4.0, 3.0), (45.0, 0.6, 1.0), (180.0, 2.3, 3.0), (180.0, 4.0, 4.0)] {
        let ra = bo("quay_nguoi").sinh(k, &ThamSo::moi(30.0).dat("goc", goc).dat("giay", giay).dat("so_buoc", sb)).unwrap();
        let thuc = (ra.cd.so_khung - 1) as f64 / 30.0;
        println!("A45 góc {goc} giay {giay} so_buoc {sb}: clip {thuc:.3} s ({:.2}×), meta giay_xin {} giay_thuc {}, bước {}/{}",
                 thuc / giay, meta(&ra, "giay_xin"), meta(&ra, "giay_thuc"), meta(&ra, "so_buoc"), meta(&ra, "so_buoc_xin"));
        if meta(&ra, "giay_xin") != giay || (meta(&ra, "giay_thuc") - thuc).abs() > 1e-9 {
            loi.push(format!("góc {goc} giay {giay}: meta sai"));
        }
    }
    let ra = bo("quay_nguoi").sinh(k, &ThamSo::moi(30.0)).unwrap();
    println!("mặc định (không truyền giay): clip {:.3} s, giay_xin {}", (ra.cd.so_khung - 1) as f64 / 30.0, meta(&ra, "giay_xin"));
    assert!(loi.is_empty(), "{loi:?}");
}

#[test]
fn quay_doi_xung_trai_phai() {
    // +góc vs −góc: hông phản chiếu (x → −x), yaw đổi dấu; cổ chân trái(+) ↔ phải(−) phản chiếu.
    let mut loi = Vec::new();
    for (tk, k) in [("giả", khung_gia(0, true, &[])), ("A45", khung(Kh::That45).clone())] {
        for goc in [90.0, 180.0] {
            let a = bo("quay_nguoi").sinh(&k, &ThamSo::moi(30.0).dat("goc", goc)).unwrap();
            let b = bo("quay_nguoi").sinh(&k, &ThamSo::moi(30.0).dat("goc", -goc)).unwrap();
            if a.cd.so_khung != b.cd.so_khung {
                loi.push(format!("{tk} ±{goc}: số khung {} ≠ {}", a.cd.so_khung, b.cd.so_khung));
                continue;
            }
            let (ta, tb) = (fk_all(&k, &a.cd), fk_all(&k, &b.cd));
            let ih = bat(&k, TenVrm::Hips).unwrap();
            let (il, ir) = (bat(&k, TenVrm::LeftFoot).unwrap(), bat(&k, TenVrm::RightFoot).unwrap());
            let lat = |v: V3| V3::new(-v.x, v.y, v.z);
            let (mut dh, mut dy, mut dc) = (0.0f64, 0.0f64, 0.0f64);
            for f in 0..a.cd.so_khung {
                dh = dh.max((ta[f][ih].w_axis.truncate() - lat(tb[f][ih].w_axis.truncate())).length());
                dy = dy.max((yaw(delta_tg(&k, &ta[f], ih)) + yaw(delta_tg(&k, &tb[f], ih))).abs().min(360.0 - (yaw(delta_tg(&k, &ta[f], ih)) + yaw(delta_tg(&k, &tb[f], ih))).abs()));
                dc = dc.max((ta[f][il].w_axis.truncate() - lat(tb[f][ir].w_axis.truncate())).length());
            }
            println!("{tk} ±{goc}: hông lệch phản chiếu {:.3} mm, yaw {dy:.3}°, cổ chân {:.3} mm", dh * 1000.0, dc * 1000.0);
            let tol = if tk == "giả" { 0.01 } else { 2.0 };
            if dh * 1000.0 > tol || dc * 1000.0 > tol || dy > 0.5 {
                loi.push(format!("{tk} ±{goc}: hông {:.3} mm yaw {dy:.3} cổ chân {:.3} mm", dh * 1000.0, dc * 1000.0));
            }
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}
