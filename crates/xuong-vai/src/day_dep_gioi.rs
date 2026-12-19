//! Bước giới hạn giãn của `day_dep` (tách tệp cho ≤ 300 dòng; mô-đun con, không sửa `lib.rs`): `gioi_han` cũ (vòng 6)
//! hoặc "thoát trượt" (`day_truot`, vòng 2) khi cờ `TRUOT` bật.

use super::{thoat_theo_vet, DayDep, GIOI_DEP, KHE_DEP, TRUOT, VONG_DEP};
use crate::day_truot::{DayTruot, SoTruot, ThamSoTruot};
use crate::kieu::Vec3;
use xuong_va_cham::kieu::TruongKc;

/// Mặc định theo hằng cờ `TRUOT` (không đọc biến môi trường; đo bật/tắt dùng builder `DayDep::truot(bool)`).
pub(super) fn truot_mac_dinh() -> bool {
    TRUOT
}

/// Máy trượt cho lưới hiển thị nghỉ `goc`, `tam` với vỏ cứng `khoi` (tham số theo `GIOI_DEP`, `KHE_DEP`).
pub(super) fn dung_truot(goc: &[Vec3], tam: &[[u32; 3]], khoi: &[Vec<u32>]) -> DayTruot {
    DayTruot::moi(goc, tam, khoi, ThamSoTruot { gioi: GIOI_DEP, khe: KHE_DEP, ..Default::default() })
}

impl DayDep {
    /// Bật/tắt thoát trượt (cần `voi_canh`; tắt = `gioi_han` cũ).
    pub fn truot(mut self, bat: bool) -> DayDep {
        self.dung_truot = bat;
        self
    }

    /// Dựng lại máy trượt với tham số `ts` cho lưới nghỉ `goc`, `tam` (đo/thử tham số; mặc định dựng ở `voi_canh`).
    pub fn truot_voi(mut self, goc: &[Vec3], tam: &[[u32; 3]], ts: ThamSoTruot) -> DayDep {
        self.truot = Some(DayTruot::moi(goc, tam, &self.khoi, ts));
        self
    }

    /// Số đo lần trượt gần nhất (mặc định nếu chưa chạy).
    pub fn so_truot(&self) -> SoTruot {
        self.so_truot
    }

    /// Bước cuối của `dinh_ghi`: trượt (nếu bật và đã có máy) hoặc `gioi_han`; trả tên giai đoạn để chụp.
    /// DỰ PHÒNG (đo vòng 2: trượt có khung tệ hơn, ví dụ do_chien xổm 5,4 % > 4,5 %): trượt xong mà giãn max còn
    /// > `GIOI_DEP` thì chạy thêm `gioi_han` từ cùng lưới sau khối cứng, lấy bản giãn max nhỏ hơn (hoà → trượt).
    pub(super) fn gioi_hoac_truot(&mut self, dep: &mut [Vec3], goc: &[Vec3], kc: &dyn TruongKc) -> &'static str {
        if !self.dung_truot || self.truot.is_none() {
            self.gioi_han(dep, kc);
            return "gioi_han";
        }
        self.nho_khoi.clear();
        self.nho_khoi.extend_from_slice(dep);
        if let Some(tr) = self.truot.as_mut() {
            self.so_truot = tr.chay_goc(dep, goc, &self.kc_dung, &self.truoc, kc);
        }
        let g_truot = self.gian_max(dep);
        if g_truot > GIOI_DEP * (1.0 + 1e-4) {
            let mut b = std::mem::take(&mut self.nho_khoi);
            self.gioi_han(&mut b, kc);
            if self.gian_max(&b) < g_truot {
                dep.copy_from_slice(&b);
                self.so_truot.chon_gioi_han = true;
            }
            self.nho_khoi = b;
        }
        "truot"
    }

    /// Giãn max (tỉ lệ) của lưới `x` trên cạnh `canh`; đỉnh không hữu hạn → ∞.
    fn gian_max(&self, x: &[Vec3]) -> f32 {
        self.canh.iter().map(|&(a, b, l0)| {
            let l = x[a as usize].distance(x[b as usize]);
            if l.is_finite() { l / l0 - 1.0 } else { f32::INFINITY }
        }).fold(0.0, f32::max)
    }

    /// Giới hạn giãn lưới hiển thị: xen kẽ chiếu cạnh vượt l0·(1 + `GIOI_DEP`) về đúng mức đó (hai đầu dời đều, quét
    /// xuôi + ngược) và `thoat` đỉnh vừa dời; tối đa `VONG_DEP` vòng, dừng khi không còn cạnh vượt. Bước cuối luôn
    /// là `thoat`. Đỉnh không hữu hạn bỏ qua.
    pub(super) fn gioi_han(&self, dep: &mut [Vec3], kc: &dyn TruongKc) {
        let he = (1.0 + GIOI_DEP) * (1.0 + GIOI_DEP);
        let mut doi = vec![false; dep.len()];
        let mut cu = dep.to_vec();
        for _ in 0..VONG_DEP {
            cu.copy_from_slice(dep);
            let mut vuot = false;
            let mut mot = |&(a, b, l0): &(u32, u32, f32)| {
                let (a, b) = (a as usize, b as usize);
                let d = dep[a] - dep[b];
                let (l2, lim2) = (d.length_squared(), l0 * l0 * he);
                if l2 > lim2 && l2.is_finite() {
                    let l = l2.sqrt();
                    let k = 0.5 * (l - lim2.sqrt()) / l;
                    (dep[a] -= d * k, dep[b] += d * k);
                    (doi[a], doi[b], vuot) = (true, true, true);
                }
            };
            self.canh.iter().for_each(&mut mot);
            self.canh.iter().rev().for_each(&mut mot);
            for ((p, d), &c) in dep.iter_mut().zip(doi.iter_mut()).zip(&cu).filter(|x| *x.0 .1) {
                if kc.kc(*p).0 < KHE_DEP {
                    *p = thoat_theo_vet(kc, *p, Some(c));
                }
                *d = false;
            }
            if !vuot {
                break;
            }
        }
    }
}
