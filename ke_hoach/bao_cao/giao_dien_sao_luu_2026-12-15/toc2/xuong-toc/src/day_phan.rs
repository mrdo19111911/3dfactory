//! Một PHẦN của bộ đẩy tóc nhanh (TOC-3.6): lưới vùng (`ThanVung`), đỉnh vùng khung hiện tại, dữ liệu chỗ lõm
//! (`NghiNgo`, có cây tư thế nghỉ) và — với phần TAY — viên nang bao để loại nhanh đỉnh tóc xa.
//!
//! Viên nang bao (phần tay): lúc dựng lấy trục chính của đỉnh vùng (lặp luỹ thừa trên hiệp phương sai), hai
//! nhóm đỉnh "neo" ở 5 % hai đầu theo trục. Mỗi khung: đầu đoạn = trọng tâm mỗi nhóm neo, bán kính = xa đoạn
//! nhất của mọi đỉnh vùng (O(số đỉnh vùng)). Viên nang lồi chứa mọi đỉnh ⇒ chứa mọi tam giác ⇒
//! kc(p, đoạn) − R là CẬN DƯỚI THẬT của kc tới phần đó (không cần chặn `TRAN`).
//! Phần tay coi gần cứng: đỉnh tóc không được đo ở khung trước (tam giác nhớ đã cũ) → tìm lại tam giác bằng
//! cây tư thế nghỉ qua khung cứng của tam giác nhớ (`NghiNgo::tim_lai`) rồi mới đi bộ.

use crate::day_nghi::NghiNgo;
use crate::kieu::{ThanVung, Vec3};
use xuong_kieu::kieu::DVec3;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_va_cham::vien_nang::diem_gan_doan;

/// Tỉ lệ đỉnh mỗi đầu làm neo viên nang.
const TI_LE_NEO: f32 = 0.05;

/// Nhóm đỉnh neo hai đầu viên nang (chỉ số đỉnh vùng).
#[derive(Clone, Debug, Default)]
pub(crate) struct VienPhan {
    dau: Vec<u32>,
    duoi: Vec<u32>,
}

/// Một phần đẩy.
#[derive(Clone, Debug)]
pub struct PhanDay {
    pub vung: ThanVung,
    pub(crate) than: Vec<Vec3>,
    pub(crate) nghi: NghiNgo,
    pub(crate) vien: Option<VienPhan>,
}

/// Số liệu một khung của một phần: tâm `v` + nửa chéo `r` hộp độ dời; viên nang (a, b, R) nếu có.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct KhungPhan {
    pub v: Vec3,
    /// |v|.
    pub v_dai: f32,
    pub r: f32,
    pub vien: Option<(Vec3, Vec3, f32)>,
}

/// Trục chính (lặp luỹ thừa 32 lần, f64) của tập điểm; suy biến → +Y.
fn truc_chinh(ds: &[Vec3]) -> Vec3 {
    let n = ds.len().max(1) as f64;
    let g = ds.iter().fold(DVec3::ZERO, |s, p| s + p.as_dvec3()) / n;
    let mut c = [[0.0f64; 3]; 3];
    for p in ds {
        let d = (p.as_dvec3() - g).to_array();
        for (i, ci) in c.iter_mut().enumerate() {
            for (j, cij) in ci.iter_mut().enumerate() {
                *cij += d[i] * d[j];
            }
        }
    }
    let mut v = [1.0f64, 1.0, 1.0];
    for _ in 0..32 {
        let w: Vec<f64> = (0..3).map(|i| (0..3).map(|j| c[i][j] * v[j]).sum()).collect();
        let l = w.iter().map(|x| x * x).sum::<f64>().sqrt();
        if !(l > 0.0) {
            return Vec3::Y;
        }
        v = [w[0] / l, w[1] / l, w[2] / l];
    }
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

impl PhanDay {
    /// Dựng phần từ `vung` + toàn bộ đỉnh thân gốc `than` (tư thế hiện tại); `co_vien` = phần tay. Trả kèm
    /// tam giác bám đầu của mỗi đỉnh tóc `toc` (gần nhất qua cây, một lần). Vùng rỗng → panic.
    pub(crate) fn moi(vung: ThanVung, than: &[Vec3], toc: &[Vec3], co_vien: bool) -> (PhanDay, Vec<u32>) {
        assert!(!vung.tam.is_empty(), "DayTocNhanh: vùng thân rỗng");
        let tv: Vec<Vec3> = vung.goc.iter().map(|&g| than[g as usize]).collect();
        let kc = KcLuoi::moi(&tv, &vung.tam);
        let tam = toc.iter().map(|&p| if p.is_finite() { kc.diem_gan(p).1 } else { 0 }).collect();
        let vien = co_vien.then(|| {
            let truc = truc_chinh(&tv);
            let mut thu: Vec<(f32, u32)> = tv.iter().enumerate().map(|(i, p)| (p.dot(truc), i as u32)).collect();
            thu.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let k = ((thu.len() as f32 * TI_LE_NEO).ceil() as usize).clamp(1, thu.len());
            VienPhan { dau: thu[..k].iter().map(|x| x.1).collect(), duoi: thu[thu.len() - k..].iter().map(|x| x.1).collect() }
        });
        let nghi = NghiNgo::dung(&vung, &tv, kc);
        (PhanDay { vung, than: tv, nghi, vien }, tam)
    }

    /// Cập nhật đỉnh vùng từ thân `than` của khung này; trả số liệu khung. Không hữu hạn → r = ∞ (đo lại hết),
    /// không viên nang.
    pub(crate) fn cap_nhat(&mut self, than: &[Vec3]) -> KhungPhan {
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        let mut nan = false;
        for (k, &g) in self.vung.goc.iter().enumerate() {
            let q = than[g as usize];
            let d = q - self.than[k];
            nan |= !d.is_finite();
            (lo, hi) = (lo.min(d), hi.max(d));
            self.than[k] = q;
        }
        let v = 0.5 * (lo + hi);
        if nan || !v.is_finite() {
            return KhungPhan { v: Vec3::ZERO, v_dai: 0.0, r: f32::INFINITY, vien: None };
        }
        let vien = self.vien.as_ref().map(|vp| {
            let tb = |ds: &[u32]| ds.iter().fold(Vec3::ZERO, |s, &i| s + self.than[i as usize]) / ds.len() as f32;
            let (a, b) = (tb(&vp.dau), tb(&vp.duoi));
            let r2 = self.than.iter().map(|&p| p.distance_squared(diem_gan_doan(p, a, b))).fold(0.0f32, f32::max);
            (a, b, r2.sqrt())
        });
        KhungPhan { v, v_dai: v.length(), r: 0.5 * (hi - lo).length(), vien }
    }
}

/// Cận dưới kc từ `p` tới phần có viên nang `vien` (không có → −∞).
#[inline]
pub(crate) fn can_vien(p: Vec3, vien: Option<(Vec3, Vec3, f32)>) -> f32 {
    match vien {
        Some((a, b, r)) => p.distance(diem_gan_doan(p, a, b)) - r,
        None => f32::NEG_INFINITY,
    }
}
