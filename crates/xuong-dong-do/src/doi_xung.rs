//! Đo đối xứng: khớp bên trái so với phản chiếu (x → −x) của khớp bên phải, lệch pha `lech_pha` chu kỳ.
//!
//! Định nghĩa: s = round(lech_pha · F) khung. Với mọi cặp xương (TenVrm trái, `doi_ben()`) có đủ hai bên, mọi khung f:
//! - vị trí: |p_trái(f) − M(p_phải(f + s) − d·s/F)|, M = phản chiếu qua x = 0; khung f + s ≥ F lấy vòng (cần `lap`,
//!   cộng `d` mỗi vòng, d = `lap_kin::dich_chu_ky`: đi tới thì trừ quãng đường nửa chu kỳ). Clip không lặp: bỏ cặp
//!   khung vượt cuối.
//! - hướng: góc giữa hướng đầu→đuôi (cột Y thế giới) bên trái và phản chiếu bên phải.
//! Kết quả (mm, độ) = max. Xương giữa (không bên) không tính. Điểm không hữu hạn → NaN (clip hỏng không PASS).

use crate::gia_toc::vi_tri_khop;
use crate::kieu::{BoKhung, ChuyenDong, TenVrm, Ben, M4, V3};
use crate::lap_kin::dich_chu_ky;
use xuong_dong::xoay_tg::the_gioi_d;

fn guong(v: V3) -> V3 {
    V3::new(-v.x, v.y, v.z)
}

/// Các cặp chỉ số (trái, phải) có mặt trong khung.
pub fn cap_doi_xung(k: &BoKhung) -> Vec<(usize, usize)> {
    TenVrm::TAT_CA
        .into_iter()
        .filter(|t| t.ben() == Some(Ben::Trai))
        .filter_map(|t| Some((k.vrm_xuong(t)?, k.vrm_xuong(t.doi_ben())?)))
        .collect()
}

/// (lệch vị trí lớn nhất mm, lệch hướng xương lớn nhất độ). `lech_pha` = 0,5 cho đi/chạy, 0 cho động tác
/// đối xứng tức thời. Clip rỗng / không có cặp → (0, 0); `lech_pha` không hữu hạn → (NaN, NaN).
/// MẶC ĐỊNH từ 2026-12-12 (cũ → mới, người dùng duyệt): `KieuDoiXung::default()` = `ChuanHoaDai`; mọi lời gọi
/// (báo cáo, bộ kiểm) đi qua đây. Công thức gốc (không chuẩn hoá dài) = `do_doi_xung_cu`.
pub fn do_doi_xung(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64) -> (f64, f64) {
    do_doi_xung_tuy(k, cd, lech_pha, KieuDoiXung::default())
}

/// Công thức GỐC (khung phải đối xứng tuyệt đối, chưa chuẩn hoá chiều dài liên kết). Giữ làm tuỳ chọn `Cu` để so.
pub fn do_doi_xung_cu(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64) -> (f64, f64) {
    let n = cd.so_khung;
    let cap = cap_doi_xung(k);
    if n == 0 || cap.is_empty() {
        return (0.0, 0.0);
    }
    if !lech_pha.is_finite() {
        return (f64::NAN, f64::NAN);
    }
    let s = (lech_pha * n as f64).round().rem_euclid(n as f64) as usize;
    let d = if cd.lap { dich_chu_ky(cd, &vi_tri_khop(k, cd), k.so_xuong()) } else { V3::ZERO };
    let w: Vec<Vec<M4>> = (0..n).map(|f| the_gioi_d(k, cd, f)).collect();
    let (mut mp, mut mh) = (0.0f64, 0.0f64);
    let mut hong = false;
    for f in 0..n {
        let g = f + s;
        if g >= n && !cd.lap {
            continue;
        }
        let (wl, wr) = (&w[f], &w[g % n]);
        let bu = d * ((g / n) as f64 - s as f64 / n as f64);
        for &(i, j) in &cap {
            let lp = (wl[i].w_axis.truncate() - guong(wr[j].w_axis.truncate() + bu)).length();
            let (a, b) = (wl[i].y_axis.truncate(), guong(wr[j].y_axis.truncate()));
            let lh = a.cross(b).length().atan2(a.dot(b));
            hong |= !(lp.is_finite() && lh.is_finite());
            mp = mp.max(lp);
            mh = mh.max(lh);
        }
    }
    if hong {
        return (f64::NAN, f64::NAN);
    }
    (mp * 1000.0, mh.to_degrees())
}

#[path = "doi_xung_moi.rs"]
mod moi;

/// Cách chấm đối xứng (ngưỡng giữ 1 mm / 0,5°). MẶC ĐỊNH = `ChuanHoaDai` (cũ → mới, người dùng duyệt 2026-12-12).
/// `Cu` giữ để so; `SoGocKhop` chỉ để chẩn đoán (điều phối cấm làm mặc định).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KieuDoiXung {
    /// Công thức gốc (khung phải đối xứng tuyệt đối).
    Cu,
    /// (a) Chuẩn hoá chiều dài liên kết trái/phải về trung bình rồi chấm công thức cũ (mm; hướng độ như cũ).
    #[default]
    ChuanHoaDai,
    /// (b) mm = lệch vị trí xương gốc đã lật gương; độ = lệch xoay cục bộ trái so với gương phải.
    SoGocKhop,
}

/// Như `do_doi_xung` nhưng chọn cách chấm. `Cu` gọi thẳng `do_doi_xung_cu` (trùng bit); các trường hợp rỗng /
/// NaN cũng đi nhánh cũ (kết quả (0,0) / NaN như nhau).
pub fn do_doi_xung_tuy(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64, kieu: KieuDoiXung) -> (f64, f64) {
    if kieu == KieuDoiXung::Cu || cd.so_khung == 0 || cap_doi_xung(k).is_empty() || !lech_pha.is_finite() {
        return do_doi_xung_cu(k, cd, lech_pha);
    }
    match kieu {
        KieuDoiXung::ChuanHoaDai => moi::chuan_hoa_dai(k, cd, lech_pha),
        _ => moi::so_goc_khop(k, cd, lech_pha),
    }
}
