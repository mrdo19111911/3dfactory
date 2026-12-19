//! Dựng MẶT PHIM toàn phần cho test MAT-7.1 (Antonia, dáng gốc): 8 vùng (`xuong-mat-vung`, mức phim) + nguồn L3
//! (Smile/Frown L/R: xương MAT-4.3, trọng số 4.4, khớp 6.1, hình sửa 6.2 — `nguon_l3`) + hình sửa phối hợp 6.3 sinh
//! trên chính mặt 9 nguồn bằng cách của `phoi_that` (combo có mouthClose giữ các cặp chính combo đã khép).

use crate::{dung::CaThat, nap_phoi};
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{HinhSua, NutArkit, RaVung, VungMat};
use xuong_mat_khop::mat_ca::dung_ra;
use xuong_mat_khop::mat_phoi::sinh_phoi;
use xuong_mat_khop::MatGhep;

/// 9 nguồn: 8 vùng + nguồn L3 (cuối) — lõi ở `src/mat_ca.rs`.
pub fn vung9() -> [&'static dyn VungMat; 9] {
    xuong_mat_khop::mat_ca::vung9()
}

pub struct MatPhim {
    pub ca: CaThat,
    pub nen: Vec<Vec3>,
    pub ra: Vec<RaVung>,
    pub phoi: Vec<HinhSua>,
    /// Lệch lưới nghỉ giữa hai bộ nạp (m) — phải ≈ 0.
    pub lech_nen: f32,
    /// Lệch (m) giữa đường L3 ở mọi núm = 0 (LBS gốc + lớp nền gỡ cài) và lưới đã gỡ — phải ≤ 1e-6.
    pub lech_nghi_l3: f32,
    /// Dáng đường L3 ở w = 1 của 4 núm nguồn (gốc + khớp + sửa 6.2 + lớp nền gỡ cài).
    pub duong: Vec<(NutArkit, Vec<Vec3>)>,
}

pub fn dung_mat() -> Option<MatPhim> {
    let du = nap_phoi::nap()?;
    let ca = CaThat::dung()?;
    let nen = du.du.nv.dinh.clone();
    // Lưới nghỉ của `nap_moi` đã GỠ CÀI môi (2026-12-11); bộ nạp `nap_mat` (golden, crate xuong-mat-xuong) giữ lưới
    // gốc → so sau khi cộng cùng delta gỡ cài.
    let go = &du.du.go.delta;
    let lech_nen = nen.iter().zip(&ca.du.dang[0]).enumerate().map(|(i, (a, b))| a.distance(*b + go.get(i).copied().unwrap_or(Vec3::ZERO))).fold(0.0f32, f32::max);
    assert_eq!(nen.len(), ca.du.dang[0].len(), "hai bộ nạp khác số đỉnh");
    // 8 vùng + nguồn L3 (khớp 6.1 + sửa 6.2 trên lưới GỐC, delta gỡ cài cộng SAU): lõi dời ra `src/mat_ca.rs`.
    let mr = dung_ra(&ca, &ca.du.dang[0], &du.du.nv, go, &du.du.nhom, &du.du.khop).expect("8 vùng + nguồn L3");
    let (ra, duong, lech_nghi_l3) = (mr.ra, mr.duong, mr.lech_nghi_l3);
    let vung = vung9();
    let phoi = sinh_phoi(&MatGhep { vung: &vung, ra: &ra, nen: &nen }, &du.du.nv.tam[..du.so_da], &du.cau).expect("hình sửa phối hợp");
    Some(MatPhim { ca, nen, ra, phoi, lech_nen, lech_nghi_l3, duong })
}
