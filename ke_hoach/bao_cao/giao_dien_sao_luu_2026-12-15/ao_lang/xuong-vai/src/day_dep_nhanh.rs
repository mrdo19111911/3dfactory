//! `impl DayDep` cho ĐƯỜNG NHANH (`rong_nhanh::RongNhanh`): `dinh_nhanh` cùng các bước của `dinh_ghi` (dựng → thoát →
//! khối cứng → trượt/giới hạn) kèm đo thời gian từng pha. Đường cũ (`dinh_ghi`, cổng `ba_bo`) không đổi.
//! Nhanh hơn nhờ: trượt `chay_goc_nhanh` (ứng viên cạnh, ít vòng hơn: `TRUOT_NHANH`), dự phòng `gioi_han_nhanh` (trùng bit với cùng số
//! vòng: ứng viên cạnh + cận Lipschitz bỏ truy vấn) chạy SONG SONG với trượt, và dự phòng chỉ `VONG_DU_PHONG` vòng.

use super::gioi_nhanh::gioi_han_nhanh;
use super::{thoat, thoat_vet, DayDep, DOI_KHOI_MAX, KHE_DEP, VONG_KHOI};
use crate::kieu::{MoPhongRong, Vec3};
use std::time::Instant;
use xuong_pbd::nhom_luong::NhomLuong;
use xuong_va_cham::kieu::TruongKc;

/// Số vòng tối đa của giới hạn giãn DỰ PHÒNG trên đường nhanh (đường cũ `VONG_DEP` = 64). ĐO 2026-12-16 (lượt 7,
/// `do_ao_nhanh_6` Rộng váy / công sở; `do_ao_nhanh_kb`): 64 → 89 đỉnh/19,0 mm/61,5 % · 179/12,2 mm/1566 %, squat công sở
/// dự phòng ~115 ms; 16 → 89/19,0/61,5 · 183/12,2/1533; 8 → 88/19,0/61,5 · 179/13,2/1521 (p99 509 → 503 %), dự phòng
/// ~15 ms; 0 (bỏ) → 89/19,0/79,8 · 199/13,3/2111 → chọn 8 (bản dự phòng chỉ được dùng khi giãn ít hơn bản trượt).
pub const VONG_DU_PHONG: usize = 8;

/// (Số vòng, dung sai tỉ lệ cạnh) của trượt trên đường nhanh (đường cũ 48, 1e-5). ĐO 2026-12-17 (bộ công sở, đi bộ / ngồi):
/// (48, 1e-5) → trượt 1,13 ms, dùng bản dự phòng 17/420 · 300/600 khung; (24, 5e-3) → 0,64 ms, 18 · 315; (16, 5e-3) →
/// 0,59 ms, 35/420; đồ lót lòi không đổi (0,6 · 3,5 đỉnh) → chọn (24, 5e-3).
pub const TRUOT_NHANH: (u32, f32) = (24, 5e-3);

/// ms từng pha của `dinh_nhanh`: [dựng + kc + thoát, khối cứng, trượt, kiểm giãn + dự phòng `gioi_han`].
pub type PhaDay = [f32; 4];

impl DayDep {
    /// Lưới hiển thị của `mp` đẩy khỏi trường kc `kc`; trả kèm ms từng pha. Như `dinh_voi` trừ dự phòng chỉ
    /// `VONG_DU_PHONG` vòng và trượt mức `TRUOT_NHANH` (đủ cả hai thì trùng bit, xem `dinh_nhanh_vong`). `lip` = Some(b)
    /// khi `kc` là khoảng cách có dấu 1-Lipschitz, đúng tuyệt đối dưới b và ≥ b ở xa (như `VatNang`, b = `BIEN_LUOI`):
    /// cho phép bỏ truy vấn chắc chắn ≥ `KHE_DEP` trong giới hạn giãn dự phòng (`gioi_han_nhanh`).
    /// `nhom`: nhóm luồng dùng cho phép thoát từng đỉnh (không đổi kết quả).
    pub fn dinh_nhanh(&mut self, mp: &MoPhongRong, kc: &(dyn TruongKc + Sync), lip: Option<f32>, nhom: &mut NhomLuong) -> (Vec<Vec3>, PhaDay) {
        self.dinh_nhom(mp, kc, lip, (VONG_DU_PHONG, Some(TRUOT_NHANH)), nhom)
    }

    /// Như `dinh_nhanh` với trượt đủ vòng và số vòng dự phòng `vong_dp`; `vong_dp` = `VONG_DEP` → TRÙNG BIT `dinh_voi` (test).
    pub fn dinh_nhanh_vong(&mut self, mp: &MoPhongRong, kc: &(dyn TruongKc + Sync), lip: Option<f32>, vong_dp: usize) -> (Vec<Vec3>, PhaDay) {
        self.dinh_nhom(mp, kc, lip, (vong_dp, None), &mut NhomLuong::default())
    }

    /// `muc` = (số vòng dự phòng, mức trượt).
    fn dinh_nhom(&mut self, mp: &MoPhongRong, kc: &(dyn TruongKc + Sync), lip: Option<f32>, muc: (usize, Option<(u32, f32)>), nhom: &mut NhomLuong) -> (Vec<Vec3>, PhaDay) {
        let mut pha = [0.0f32; 4];
        let t = Instant::now();
        let goc = self.dung(mp);
        let co_vet = self.truoc.len() == goc.len();
        self.kc_dung.clear();
        self.kc_dung.resize(goc.len(), (f32::NAN, Vec3::ZERO));
        let (mut dep, truoc) = (goc.clone(), &self.truoc);
        nhom.chia(&mut dep, &mut self.kc_dung, |dau, dep, kcd| {
            for (i, (p, k)) in dep.iter_mut().zip(kcd).enumerate().filter(|(_, (p, _))| p.is_finite()) {
                *k = kc.kc(*p);
                if !(k.0 >= KHE_DEP) {
                    *p = thoat_vet(kc, *p, co_vet.then(|| truoc[dau + i])).0;
                }
            }
        });
        pha[0] = t.elapsed().as_secs_f32() * 1e3;
        let t = Instant::now();
        for k in &self.khoi {
            // Mọi đỉnh đã đủ xa thân: không dời gì.
            if k.iter().all(|&i| self.kc_dung[i as usize].0 >= KHE_DEP) {
                continue;
            }
            let dai = |a: Vec3, b: Vec3| if b.length() > a.length() { b } else { a };
            let mut doi = k.iter().map(|&i| dep[i as usize] - goc[i as usize]).fold(Vec3::ZERO, dai);
            for _ in 0..VONG_KHOI {
                let them = k.iter().map(|&i| goc[i as usize] + doi).filter(|q| q.is_finite() && kc.kc(*q).0 < KHE_DEP).map(|q| thoat(kc, q) - q).fold(Vec3::ZERO, dai);
                if them == Vec3::ZERO || (doi + them).length() > DOI_KHOI_MAX {
                    break;
                }
                doi += them;
            }
            for &i in k {
                dep[i as usize] = thoat(kc, goc[i as usize] + doi);
            }
        }
        pha[1] = t.elapsed().as_secs_f32() * 1e3;
        self.truot_nhanh(&mut dep, &goc, kc, lip, muc, &mut pha, nhom);
        self.truoc.clone_from(&dep);
        (dep, pha)
    }

    /// Như `gioi_hoac_truot` (trượt; giãn max còn > `GIOI_DEP` thì lấy bản `gioi_han` dự phòng nếu giãn ít hơn). Với
    /// `lip`: dự phòng (`VONG_DU_PHONG` vòng) chạy SONG SONG với trượt ở một luồng của `nhom` (cùng đầu vào sau khối cứng, không
    /// chung dữ liệu ghi → tất định), chỉ dùng kết quả khi cần như bản gốc. Ghi ms pha 2 (trượt), 3 (chờ dự phòng + chọn).
    fn truot_nhanh(&mut self, dep: &mut [Vec3], goc: &[Vec3], kc: &(dyn TruongKc + Sync), lip: Option<f32>, (vong_dp, bot): (usize, Option<(u32, f32)>), pha: &mut PhaDay, nhom: &mut NhomLuong) {
        let t = Instant::now();
        if !self.dung_truot || self.truot.is_none() {
            match lip {
                Some(l) => self.gioi_han_nhanh(dep, goc, kc, l, super::VONG_DEP),
                None => self.gioi_han(dep, kc),
            }
            pha[3] = t.elapsed().as_secs_f32() * 1e3;
            return;
        }
        let mut b = std::mem::take(&mut self.nho_khoi);
        (b.clear(), b.extend_from_slice(dep));
        let (truot, canh, kc_dung, truoc) = (self.truot.as_mut().expect("trượt"), &self.canh, &self.kc_dung, &self.truoc);
        let (so, mut t2, bm) = (&mut self.so_truot, t, &mut b);
        nhom.hai(
            || (*so, t2) = (truot.chay_goc_nhanh(dep, goc, kc_dung, truoc, kc, bot), Instant::now()),
            || _ = lip.map(|l| gioi_han_nhanh(canh, kc_dung, bm, goc, kc, l, vong_dp)),
        );
        pha[2] = (t2 - t).as_secs_f32() * 1e3;
        let g_truot = gian_max(&self.canh, dep);
        if g_truot > super::GIOI_DEP * (1.0 + 1e-4) {
            if lip.is_none() {
                self.gioi_han(&mut b, kc);
            }
            if gian_max(&self.canh, &b) < g_truot {
                dep.copy_from_slice(&b);
                self.so_truot.chon_gioi_han = true;
            }
        }
        self.nho_khoi = b;
        pha[3] = t2.elapsed().as_secs_f32() * 1e3;
    }
}

/// Giãn max (tỉ lệ) của `x` trên `canh` (như `DayDep::gian_max`); đỉnh không hữu hạn → ∞.
fn gian_max(canh: &[(u32, u32, f32)], x: &[Vec3]) -> f32 {
    canh.iter().map(|&(a, b, l0)| {
        let l = x[a as usize].distance(x[b as usize]);
        if l.is_finite() { l / l0 - 1.0 } else { f32::INFINITY }
    }).fold(0.0, f32::max)
}
