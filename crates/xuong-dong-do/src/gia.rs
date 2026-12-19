//! Dữ liệu giả của `xuong-dong-do` (DONG-0.3): các `DongTacRa` có lỗi biết trước để thử từng phép đo.
//! Mọi clip dựng trên khung giả của `xuong-dong` (cha của xương bị sửa luôn đứng nghỉ ⇒ có đáp án đóng).

use crate::kieu::{Ben, BoKhung, ChuyenDong, DongTacRa, KhoangCham, TenVrm, DIEM_DAU_NGON, DIEM_DE, DIEM_GOT, Q, TRAI, TRUOC, V3};
use xuong_dong::gia::{chuyen_dong_nghi_gia, delta_tu_xoay_tg_nghi, tinh_tien_tu_doi_tg_nghi};

/// Quãng trượt của clip `ra_truot_gia` (mét).
pub const TRUOT_M: f64 = 0.030;
/// Độ chìm của clip `ra_chim_gia` (mét).
pub const CHIM_M: f64 = 0.005;
/// Độ cao cú nhảy một khung của clip `ra_gai_gia` (mét).
pub const GAI_M: f64 = 0.05;
/// Độ lệch của bản đối xứng lệch (mét).
pub const LECH_DOI_XUNG_M: f64 = 0.005;

fn xuong(k: &BoKhung, ben: Ben, t_trai: TenVrm) -> Option<usize> {
    k.vrm_xuong(xuong_dong::tra_xuong::theo_ben(ben, t_trai))
}

/// Khoảng chạm phủ cả clip [0, so_khung − 1] của chân `ben`: gót, đế, và đầu ngón khi có Toes.
pub fn cham_ca_clip(k: &BoKhung, ben: Ben, so_khung: usize) -> Vec<KhoangCham> {
    let den = so_khung.saturating_sub(1);
    let mut diem = vec![DIEM_GOT, DIEM_DE];
    if xuong(k, ben, TenVrm::LeftToes).is_some() {
        diem.push(DIEM_DAU_NGON);
    }
    diem.into_iter().map(|d| KhoangCham { ben, diem: d, tu: 0, den }).collect()
}

fn cham_hai_chan(k: &BoKhung, so_khung: usize) -> Vec<KhoangCham> {
    let mut c = cham_ca_clip(k, Ben::Trai, so_khung);
    c.extend(cham_ca_clip(k, Ben::Phai, so_khung));
    c
}

fn ra(cd: ChuyenDong, cham: Vec<KhoangCham>) -> DongTacRa {
    DongTacRa { cd, cham, moc: Vec::new() }
}

/// Đứng nghỉ `so_khung` khung, không khoảng chạm.
pub fn ra_nghi_gia(k: &BoKhung, so_khung: usize) -> DongTacRa {
    ra(chuyen_dong_nghi_gia(k, so_khung, 30.0), Vec::new())
}

/// "Trượt chân 30 mm": bàn chân TRÁI (Foot, kéo theo Toes) dời theo TRUOC tuyến tính từ 0 (khung 0) tới đúng
/// `TRUOT_M` (khung cuối), trong khi khoảng chạm của chân trái phủ cả clip; chân phải đứng yên, cũng chạm.
pub fn ra_truot_gia(k: &BoKhung, so_khung: usize) -> DongTacRa {
    let mut cd = chuyen_dong_nghi_gia(k, so_khung, 30.0);
    cd.ten = "truot_gia".into();
    cd.lap = false;
    if let Some(i) = xuong(k, Ben::Trai, TenVrm::LeftFoot) {
        for f in 0..so_khung {
            let s = if so_khung > 1 { f as f64 / (so_khung - 1) as f64 } else { 0.0 };
            let o = cd.o(f, i);
            cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, i, TRUOC * (TRUOT_M * s));
        }
    }
    ra(cd, cham_hai_chan(k, so_khung))
}

/// "Chìm sàn 5 mm": xương gốc hạ `CHIM_M` theo −y ở MỌI khung (cả người, kể cả đế chân, chìm 5 mm).
pub fn ra_chim_gia(k: &BoKhung, so_khung: usize) -> DongTacRa {
    let mut cd = chuyen_dong_nghi_gia(k, so_khung, 30.0);
    cd.ten = "chim_gia".into();
    for f in 0..so_khung {
        let o = cd.o(f, 0);
        cd.tinh_tien[o] = glam::Vec3::new(0.0, -CHIM_M as f32, 0.0);
    }
    ra(cd, cham_hai_chan(k, so_khung))
}

/// Gai gia tốc: đứng nghỉ, riêng khung `so_khung / 2` cả người nhảy lên `GAI_M` (một khung). Không khoảng chạm.
pub fn ra_gai_gia(k: &BoKhung, so_khung: usize) -> DongTacRa {
    let mut cd = chuyen_dong_nghi_gia(k, so_khung, 30.0);
    cd.ten = "gai_gia".into();
    if so_khung > 0 {
        let o = cd.o(so_khung / 2, 0);
        cd.tinh_tien[o] = glam::Vec3::new(0.0, GAI_M as f32, 0.0);
    }
    ra(cd, Vec::new())
}

/// Hai cánh tay vung quanh TRAI (trục x) cùng góc 0,5·sin(2π·t) rad — phép xoay quanh x giao hoán với phản
/// chiếu qua x nên clip đối xứng trái/phải đúng. `lech_m` > 0: dời thêm cánh tay PHẢI (UpperArm, kéo cả tay)
/// `lech_m` theo TRUOC ở mọi khung ⇒ bản lệch (dùng `LECH_DOI_XUNG_M` = 5 mm). Hai chân chạm cả clip.
pub fn ra_doi_xung_gia(k: &BoKhung, so_khung: usize, lech_m: f64) -> DongTacRa {
    let mut cd = chuyen_dong_nghi_gia(k, so_khung, 30.0);
    cd.ten = if lech_m > 0.0 { "doi_xung_lech_gia" } else { "doi_xung_gia" }.into();
    let (trai, phai) = (xuong(k, Ben::Trai, TenVrm::LeftUpperArm), xuong(k, Ben::Phai, TenVrm::LeftUpperArm));
    for f in 0..so_khung {
        let goc = 0.5 * (std::f64::consts::TAU * f as f64 / so_khung.max(1) as f64).sin();
        for i in [trai, phai].into_iter().flatten() {
            let o = cd.o(f, i);
            cd.xoay[o] = delta_tu_xoay_tg_nghi(k, i, Q::from_axis_angle(TRAI, goc));
        }
        if let Some(i) = phai {
            let o = cd.o(f, i);
            cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, i, TRUOC * lech_m);
        }
    }
    ra(cd, cham_hai_chan(k, so_khung))
}

/// Điểm thế giới `p` phản chiếu qua mặt x = 0 (dùng khi kiểm đối xứng).
pub fn phan_chieu(p: V3) -> V3 {
    V3::new(-p.x, p.y, p.z)
}
