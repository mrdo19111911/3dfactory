//! KIỂM ĐỘC LẬP DONG-8.1 trên KHUNG THẬT A (antonia_e + tham_so_makima, hạ tay 45°): phá thử bản lề + thước đối xứng.
//! Chỉ test của người kiểm; không chạy cả bộ xuong-dong-tac.

#[path = "../../xuong-dong/tests/chung_8_1/mod.rs"]
mod chung_8_1;

use std::path::{Path, PathBuf};
use xuong_dong::gioi_han::kiem_chuyen_dong_voi;
use xuong_dong_do::bao_cao::lech_pha;
use xuong_dong_do::doi_xung::{do_doi_xung_cu, do_doi_xung_tuy, KieuDoiXung};
use xuong_dong_do::gioi_han_do::ds_vuot_voi;
use xuong_dong_do::kieu::{nguong_cho, ChuyenDong};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_dong::kieu::*;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn khung_that(ha_tay_do: f32) -> BoKhung {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp antonia_e");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph").join("du_lieu").join("tham_so_makima.json")).expect("tham số");
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do, so_xuong_moi_dinh: 0 }).expect("dựng khung").nv.khung
}

fn sinh(k: &BoKhung, ten: &str) -> ChuyenDong {
    let bs = danh_sach().into_iter().find(|b| b.ten() == ten).unwrap();
    bs.sinh(k, &ThamSo::moi(30.0)).unwrap().cd
}

fn vrm(k: &BoKhung, t: TenVrm) -> usize {
    k.vrm_xuong(t).unwrap()
}

type Kq = (f64, f64);
fn ba(k: &BoKhung, cd: &ChuyenDong) -> (Kq, Kq, Kq) {
    let lp = lech_pha(cd);
    (
        do_doi_xung_tuy(k, cd, lp, KieuDoiXung::Cu),
        do_doi_xung_tuy(k, cd, lp, KieuDoiXung::ChuanHoaDai),
        do_doi_xung_tuy(k, cd, lp, KieuDoiXung::SoGocKhop),
    )
}

/// Nhân góc xoay của xương `i` với `h` (quanh cùng trục).
fn nhan_goc(cd: &mut ChuyenDong, i: usize, h: f64) {
    for f in 0..cd.so_khung {
        let o = cd.o(f, i);
        let mut q = q_sang_d(cd.xoay[o]);
        if q.w < 0.0 {
            q = -q;
        }
        let (ax, ang) = q.to_axis_angle();
        if ax.is_finite() && ang > 1e-12 {
            cd.xoay[o] = q_sang_f(Q::from_axis_angle(ax, ang * h));
        }
    }
}

fn dich_pha(cd: &mut ChuyenDong, i: usize, s: usize) {
    let goc: Vec<_> = (0..cd.so_khung).map(|f| cd.xoay[cd.o(f, i)]).collect();
    for f in 0..cd.so_khung {
        let o = cd.o(f, i);
        cd.xoay[o] = goc[(f + s) % cd.so_khung];
    }
}

fn do_lech_vi_tri(k: &BoKhung, a: &ChuyenDong, b: &ChuyenDong, i: usize) -> f64 {
    (0..a.so_khung).map(|f| (the_gioi_d(k, a, f)[i].w_axis.truncate() - the_gioi_d(k, b, f)[i].w_axis.truncate()).length()).fold(0.0, f64::max)
}

#[test]
fn c_ban_le_tren_khung_that() {
    let k = khung_that(45.0);
    for bl in chung_8_1::cac_ban_le(&k) {
        println!("khung thật: {:?} g0 nghỉ = {:+.3}°", bl.t, bl.g0);
    }
    let so = chung_8_1::pha_thu(&k, "that");
    let so2 = chung_8_1::kep_thu(&k, "that", 1, 400);
    println!("C that: {so} ca phá thử + {so2} ca kẹp");
    // clip thật: kẹp xong đo lại (f32) nằm trong biên; kẹp lần 2 không đổi
    let bang = bang_gioi_han();
    for ten in ["di_bo", "chay", "thu_bien_do", "ngoi"] {
        let mut cd = sinh(&k, ten);
        let truoc = kiem_chuyen_dong_voi(&k, &cd, &bang, chung_8_1::MOI);
        let max_truoc = truoc.iter().map(|v| v.do_vuot).fold(0.0, f64::max);
        kep_chuyen_dong(&k, &mut cd, &bang);
        let sau = kiem_chuyen_dong_voi(&k, &cd, &bang, chung_8_1::MOI);
        let max_sau = sau.iter().map(|v| v.do_vuot).fold(0.0, f64::max);
        let c1 = cd.clone();
        kep_chuyen_dong(&k, &mut cd, &bang);
        println!("{ten}: vượt trước kẹp {max_truoc:.3}° ({} ô) → sau {max_sau:.2e}°; kẹp 2 lần giống nhau: {}", truoc.len(), c1.xoay == cd.xoay);
        assert!(max_sau <= 1e-4, "{ten}: sau kẹp còn vượt {max_sau}");
        assert!(c1.xoay == cd.xoay, "{ten}: kẹp lần 2 đổi clip");
    }
}

#[test]
fn d_doi_xung_tren_khung_that() {
    let k = khung_that(45.0);
    for ten in ["di_bo", "chay"] {
        let cd = sinh(&k, ten);
        let (cu, moi, b) = ba(&k, &cd);
        println!("--- {ten} (lệch pha {}) ---", lech_pha(&cd));
        println!("{:<34} cũ {:>8.4} mm {:>7.4}° | mới(a) {:>8.4} mm {:>7.4}° | (b) {:>8.4} mm {:>7.4}°", "chuẩn", cu.0, cu.1, moi.0, moi.1, b.0, b.1);
        let n = nguong_cho(ten);
        assert!(moi.0 <= n.doi_xung_mm && moi.1 <= n.doi_xung_do, "{ten} chuẩn phải qua: {moi:?}");
        let mut bao = |nhan: &str, c: &ChuyenDong, dm: f64| {
            let (cu, moi, b) = ba(&k, c);
            println!("{nhan:<34} cũ {:>8.4} mm {:>7.4}° | mới(a) {:>8.4} mm {:>7.4}° | (b) {:>8.4} mm {:>7.4}°  [dịch thật {dm:.2} mm]", cu.0, cu.1, moi.0, moi.1, b.0, b.1);
            assert!(moi.0 > n.doi_xung_mm || moi.1 > n.doi_xung_do, "{ten}: LỌT '{nhan}': {moi:?}");
        };
        let ua = vrm(&k, TenVrm::RightUpperArm);
        // tay phải biên độ +10 %, -10 %
        for h in [1.1, 0.9] {
            let mut c = cd.clone();
            nhan_goc(&mut c, ua, h);
            bao(&format!("tay P biên độ ×{h}"), &c, do_lech_vi_tri(&k, &cd, &c, vrm(&k, TenVrm::RightHand)) * 1000.0);
        }
        for s in [1usize, 2] {
            let mut c = cd.clone();
            dich_pha(&mut c, ua, s);
            bao(&format!("tay P lệch pha {s} khung"), &c, do_lech_vi_tri(&k, &cd, &c, vrm(&k, TenVrm::RightHand)) * 1000.0);
        }
        // chân phải bước ngắn: giảm biên độ đùi tới khi mũi chân lệch ≥ 1 cm
        let (ul, ft) = (vrm(&k, TenVrm::RightUpperLeg), vrm(&k, TenVrm::RightFoot));
        let mut h = 1.0;
        let mut c = cd.clone();
        loop {
            h -= 0.002;
            c = cd.clone();
            nhan_goc(&mut c, ul, h);
            if do_lech_vi_tri(&k, &cd, &c, ft) >= 0.01 || h < 0.3 {
                break;
            }
        }
        bao(&format!("chân P ngắn ≥ 1 cm (×{h:.3})"), &c, do_lech_vi_tri(&k, &cd, &c, ft) * 1000.0);
        // hông lệch ngang 3 mm
        let mut c = cd.clone();
        let hp = vrm(&k, TenVrm::Hips);
        for f in 0..c.so_khung {
            let o = c.o(f, hp);
            c.tinh_tien[o].x += 0.003;
        }
        bao("hông lệch ngang 3 mm", &c, 3.0);
    }
}

/// Phần còn lại sau khi trừ lệch tĩnh trên khung thật: nếu > 0 là do bộ sinh (điều phối dặn sửa bộ sinh).
#[test]
fn d_phan_con_lai_khung_that() {
    let k = khung_that(45.0);
    for ten in ["di_bo", "chay"] {
        let cd = sinh(&k, ten);
        let moi = do_doi_xung_tuy(&k, &cd, lech_pha(&cd), KieuDoiXung::ChuanHoaDai);
        let cu = do_doi_xung_cu(&k, &cd, lech_pha(&cd));
        println!("{ten}: cũ {:.4} mm {:.4}° → còn lại sau trừ lệch dài {:.4} mm {:.4}°", cu.0, cu.1, moi.0, moi.1);
        // lệch TĨNH còn lại của chính khung (đứng nghỉ, lệch pha 0): nếu ≈ phần còn lại của clip thì KHÔNG do bộ sinh
        let nghi = ChuyenDong::nghi(&k, 8, 30.0, "nghi");
        let r = do_doi_xung_tuy(&k, &nghi, 0.0, KieuDoiXung::ChuanHoaDai);
        let rc = do_doi_xung_tuy(&k, &nghi, 0.0, KieuDoiXung::Cu);
        println!("   đứng nghỉ (lệch tĩnh khung): cũ {:.4} mm {:.4}° | mới(a) {:.4} mm {:.4}°; hips.x = {:.5} mm", rc.0, rc.1, r.0, r.1, k.dau(vrm(&k, TenVrm::Hips)).x * 1000.0);
        let v = ds_vuot_voi(&k, &cd, &bang_gioi_han(), 0.5, chung_8_1::MOI);
        println!("   (giới hạn khớp: {} ô vượt > 0,5° theo cách mới)", v.len());
    }
}
