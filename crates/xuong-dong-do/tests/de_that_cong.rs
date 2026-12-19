//! Chấm bao lồi 2D với ĐẾ THẬT (`tt_2d_de_mm`) + yêu cầu đế (`YeuCauDe`): lệch NGANG ra ngoài đế (z vẫn trong) → FAIL;
//! trong đế → PASS; không đế + TuyChon → như cũ (không chấm 2D); không đế + BatBuoc → FAIL `thieu_de`.
use xuong_dong::gia::{khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::bao_cao::{do_tat_ca_co_de, ly_do_co_yeu_cau, YeuCauDe};
use xuong_dong_do::chim::diem_ti;
use xuong_dong_do::gia::{cham_ca_clip, ra_nghi_gia};
use xuong_dong_do::kieu::*;
use xuong_dong_do::trong_tam::trong_tam_the_gioi;

const N: usize = 4;
const DONG_TAC: [&str; 4] = ["dung_nghi", "tho", "ngoi", "quay_nguoi"];

/// Đế chữ nhật nửa ngang `nx`, nửa dọc `nz` (m) quanh điểm tì gót chân phải TRÊN SÀN, hệ cục bộ Foot (xương Foot của khung
/// giả xoay lệch trục thế giới nên đổi từ toạ độ thế giới sang cục bộ qua nghịch đảo ma trận Foot).
fn de_phai(k: &BoKhung, ra: &DongTacRa, nx: f64, nz: f64) -> DeChan {
    let rf = k.vrm_xuong(TenVrm::RightFoot).unwrap();
    let tg = the_gioi_d(k, &ra.cd, 0);
    let got = tg[rf].transform_point3(diem_ti(k, Ben::Phai)[0].cuc_bo);
    let inv = tg[rf].inverse();
    let c = |dx: f64, dz: f64| {
        let q = inv.transform_point3(V3::new(got.x + dx, 0.0, got.z + dz));
        [q.x, q.y, q.z]
    };
    let r = [c(-nx, -nz), c(nx, -nz), c(-nx, nz), c(nx, nz)];
    DeChan { trai: r, phai: r }
}

/// Chân trái nhấc (không chạm), chân phải đứng tách ngang sao cho trọng tâm cách chân phải `lech_m` theo x.
fn clip(k: &BoKhung, lech_m: f64) -> DongTacRa {
    let mut ra = ra_nghi_gia(k, N);
    ra.cham = cham_ca_clip(k, Ben::Trai, N);
    ra.cham.extend(cham_ca_clip(k, Ben::Phai, N));
    let (lf, rf) = (k.vrm_xuong(TenVrm::LeftFoot).unwrap(), k.vrm_xuong(TenVrm::RightFoot).unwrap());
    for f in 0..N {
        let o = ra.cd.o(f, lf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, lf, V3::Y * 0.1);
    }
    let tg = the_gioi_d(k, &ra.cd, 0);
    let (tt, fx) = (trong_tam_the_gioi(k, &tg), tg[rf].transform_point3(diem_ti(k, Ben::Phai)[0].cuc_bo).x);
    let dx = tt.x + lech_m - fx;
    for f in 0..N {
        let o = ra.cd.o(f, rf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, rf, V3::X * dx);
    }
    ra
}

fn ten_nguong(t: &str) -> Nguong {
    nguong_cho(t)
}

#[test]
fn lech_ngang_ra_ngoai_de_fail_ca_bon_dong_tac() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 0.08);
    // Đế hẹp ±20 mm (ngang) × ±60 mm (dọc): trọng tâm lệch ngang ~60 mm ra ngoài; z vẫn trong đoạn gót–mũi.
    let de = de_phai(&k, &ra, 0.02, 0.06);
    for t in DONG_TAC {
        let n = ten_nguong(t);
        let (kq, dat) = do_tat_ca_co_de(&k, &ra, &n, Some(&de), YeuCauDe::BatBuoc);
        let v = kq.tt_2d_de_mm.expect("có đế phải có số");
        assert!((50.0..70.0).contains(&v), "{t}: 2D đế thật {v} mm");
        assert!(!dat && ly_do_co_yeu_cau(&kq, &n, YeuCauDe::BatBuoc).contains(&"tt_ngoai_de_2d_de"), "{t}: {kq:?}");
        assert!(kq.tt_ngoai_de_mm == 0.0, "{t}: trục z vẫn trong, nhưng là {}", kq.tt_ngoai_de_mm);
    }
}

#[test]
fn lech_ngang_trong_de_pass_2d() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 0.08);
    let de = de_phai(&k, &ra, 0.15, 0.06);
    for t in DONG_TAC {
        let n = ten_nguong(t);
        let (kq, _) = do_tat_ca_co_de(&k, &ra, &n, Some(&de), YeuCauDe::BatBuoc);
        assert_eq!(kq.tt_2d_de_mm, Some(0.0), "{t}: {kq:?}");
        assert!(!ly_do_co_yeu_cau(&kq, &n, YeuCauDe::BatBuoc).contains(&"tt_ngoai_de_2d_de"), "{t}");
    }
}

#[test]
fn khong_de_tuy_chon_nhu_cu_khong_cham_2d() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 0.08);
    for t in DONG_TAC {
        let n = ten_nguong(t);
        let (kq, dat) = do_tat_ca_co_de(&k, &ra, &n, None, YeuCauDe::TuyChon);
        let (kq0, dat0) = do_tat_ca(&k, &ra, &n);
        assert_eq!((&kq, dat), (&kq0, dat0), "{t}: TuyChon+None phải trùng do_tat_ca");
        assert!(kq.tt_2d_de_mm.is_none());
        let ld = ly_do_co_yeu_cau(&kq, &n, YeuCauDe::TuyChon);
        assert!(!ld.contains(&"thieu_de") && !ld.contains(&"tt_ngoai_de_2d_de"), "{t}: {ld:?}");
        // quay_nguoi không đế: vẫn chấm 2D đế đoạn như cũ (không dễ hơn).
        assert_eq!(ld.contains(&"tt_ngoai_de_2d"), t == "quay_nguoi" && kq.tt_ngoai_de_2d_mm > xuong_dong_do::nguong::TT_EPS_MM, "{t}");
    }
}

#[test]
fn khong_de_bat_buoc_fail_thieu_de() {
    let k = khung_gia(0, true, &[]);
    let ra = ra_nghi_gia(&k, N);
    let n = nguong_cho("dung_nghi");
    let (kq, dat) = do_tat_ca_co_de(&k, &ra, &n, None, YeuCauDe::BatBuoc);
    assert!(!dat && ly_do_co_yeu_cau(&kq, &n, YeuCauDe::BatBuoc) == vec!["thieu_de"], "{kq:?}");
    assert!(do_tat_ca_co_de(&k, &ra, &n, None, YeuCauDe::TuyChon).1, "TuyChon + None: clip nghỉ phải PASS");
}

#[test]
fn bang_co_cot_moi_va_dong_khong_de() {
    let k = khung_gia(0, true, &[]);
    let ra = ra_nghi_gia(&k, N);
    let (kq, dat) = do_tat_ca_co_de(&k, &ra, &nguong_cho("tho"), None, YeuCauDe::TuyChon);
    let s = bang_bao_cao(&[DongBaoCao { ten: "tho".into(), ket_qua: kq, dat }]);
    assert!(s.contains("tt_2d_de") && s.contains("n/a") && s.contains("không có đế — 2D không chấm"), "{s}");
}

use xuong_dong_do::bao_cao::do_tat_ca;
