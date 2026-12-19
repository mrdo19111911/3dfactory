//! Một bộ đồ đi theo người — ĐƯỜNG MẶC ĐỊNH CỦA APP (THÊM, không thay `ao_khung::AoChay`):
//! - mảnh Ôm (và mảnh Rộng khi TẮT mô phỏng): bám da `manh.da` (LBS trên GPU, 0 ms CPU) — `CachDi::Da`;
//! - mảnh Cứng: mỗi mảnh rời bám MỘT xương (`cung_xuong::da_cung`: xương ở dải tiếp xúc mảnh–thân) — `CachDi::Cung`
//!   mang `Da` cứng, app vẽ bằng cùng đường LBS GPU;
//! - mảnh Rộng: lớp mô phỏng THÊM, BẬT/TẮT được: `BoRong` (vật va chạm `VatNang` + một `RongNhanh` mỗi mảnh rộng)
//!   dựng ở luồng nền (`BoRong::moi`, BLOCKING, `Send`), gắn bằng `AoNhanh::bat_mo_phong`, gỡ bằng `tat_mo_phong`.
//! Mỗi khung CPU: `VatNang::cap_nhat` + bước các mảnh rộng đang mô phỏng; không skin/dựng trường kc cả thân.

use crate::cung_xuong::da_cung;
use crate::kieu::{BoDo, Da, LoaiManh, ThanMac, Vec3};
use crate::rong_nhanh::RongNhanh;
use crate::vat_nang::VatNang;
use xuong_kieu::kieu::Mat4;
use xuong_va_cham::kc_luoi::KcLuoi;

/// Cách một mảnh đi theo người khi không mô phỏng.
#[derive(Clone, Debug, PartialEq)]
pub enum CachDi {
    /// LBS bằng `manh.da` (GPU).
    Da,
    /// Cứng: LBS bằng `da` cứng (mỗi đỉnh một xương, trọng số 1; `cung_xuong::da_cung`); `xuong` = xương mỗi mảnh rời.
    Cung { da: Da, xuong: Vec<u32> },
}

/// Lớp mô phỏng mảnh rộng của một bộ. Tự sở hữu, `Send`: dựng ở luồng nền rồi chuyển về luồng chính.
pub struct BoRong {
    pub vat: VatNang,
    /// (chỉ số mảnh trong `BoDo::manh`, bộ chạy).
    pub manh: Vec<(usize, RongNhanh)>,
}

impl BoRong {
    /// BLOCKING (suy viên nang + lắng nghỉ mỗi mảnh rộng). `bo` ĐÃ qua `mac_nghi`. Không có mảnh rộng → rỗng.
    pub fn moi(bo: &BoDo, than_nghi: &ThanMac) -> BoRong {
        let rong: Vec<usize> = (0..bo.manh.len()).filter(|&i| bo.manh[i].loai == LoaiManh::Rong).collect();
        if rong.is_empty() {
            return BoRong { vat: VatNang::default(), manh: Vec::new() };
        }
        let vung: Vec<Vec3> = rong.iter().flat_map(|&i| bo.manh[i].dinh.iter().copied()).collect();
        let vat = VatNang::moi(than_nghi, &vung);
        let manh = rong.into_iter().map(|i| (i, RongNhanh::moi(&bo.manh[i], than_nghi, &vat))).collect();
        BoRong { vat, manh }
    }
}

/// Một bộ đồ theo đường nhanh.
pub struct AoNhanh {
    /// Cách đi mặc định từng mảnh, cùng thứ tự `BoDo::manh`.
    pub cach: Vec<CachDi>,
    /// Lớp mô phỏng mảnh rộng (None = tắt: mảnh rộng đi theo `cach` = da).
    pub mo_phong: Option<BoRong>,
}

impl AoNhanh {
    /// Tức thì (không mô phỏng). `bo` ĐÃ qua `mac_nghi_co_da`.
    pub fn moi(bo: &BoDo, than_nghi: &ThanMac) -> AoNhanh {
        let kc = bo.manh.iter().any(|m| m.loai == LoaiManh::Cung).then(|| KcLuoi::moi(than_nghi.dinh, than_nghi.tam));
        let cach = bo.manh.iter().map(|m| match &kc {
            Some(kc) if m.loai == LoaiManh::Cung => {
                let (da, xuong) = da_cung(m, than_nghi, kc);
                CachDi::Cung { da, xuong }
            }
            _ => CachDi::Da,
        }).collect();
        AoNhanh { cach, mo_phong: None }
    }

    /// Bật mô phỏng mảnh rộng bằng `BoRong` đã dựng (thường ở luồng nền).
    pub fn bat_mo_phong(&mut self, br: BoRong) {
        self.mo_phong = Some(br);
    }

    /// Tắt mô phỏng; trả lại `BoRong` (bật lại sau sẽ chạy tiếp từ trạng thái đó).
    pub fn tat_mo_phong(&mut self) -> Option<BoRong> {
        self.mo_phong.take()
    }

    /// MỘT khung: `mt` = ma trận da. Trả (chỉ số mảnh, đỉnh) CHỈ của mảnh đang mô phỏng; mảnh khác vẽ theo `cach`.
    pub fn buoc(&mut self, mt: &[Mat4], dt: f32) -> Vec<(usize, &[Vec3])> {
        let Some(br) = &mut self.mo_phong else { return Vec::new() };
        br.vat.cap_nhat(mt);
        let vat = &br.vat;
        br.manh.iter_mut().map(|(i, r)| (*i, r.buoc(mt, vat, dt))).collect()
    }
}

#[cfg(test)]
mod thu {
    fn la_send<T: Send>() {}
    #[test]
    fn bo_rong_la_send() {
        la_send::<super::BoRong>();
        la_send::<super::AoNhanh>();
    }
}
