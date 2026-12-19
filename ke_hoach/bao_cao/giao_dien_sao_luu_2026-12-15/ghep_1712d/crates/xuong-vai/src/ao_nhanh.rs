//! Một bộ đồ đi theo người — ĐƯỜNG MẶC ĐỊNH CỦA APP (THÊM, không thay `ao_khung::AoChay`):
//! - mảnh Ôm (và mảnh Rộng khi TẮT mô phỏng): bám da `manh.da` (LBS trên GPU, 0 ms CPU) — `CachDi::Da`;
//! - mảnh Cứng: mỗi mảnh rời bám MỘT xương (`cung_xuong::da_cung`: xương ở dải tiếp xúc mảnh–thân) — `CachDi::Cung`
//!   mang `Da` cứng, app vẽ bằng cùng đường LBS GPU;
//! - mảnh Rộng: lớp mô phỏng THÊM, BẬT/TẮT được: `BoRong` (vật va chạm `VatNang` + một `RongNhanh` mỗi mảnh rộng)
//!   dựng ở luồng nền (`BoRong::moi`, BLOCKING, `Send`), gắn bằng `AoNhanh::bat_mo_phong`, gỡ bằng `tat_mo_phong`.
//! Mỗi khung CPU: `VatNang::cap_nhat` + bước các mảnh rộng đang mô phỏng; không skin/dựng trường kc cả thân.
//! - mảnh Ôm: lớp đẩy THÊM, BẬT/TẮT được: `om_nhanh::DayOm` (LBS CPU + đẩy khỏi viên nang thân), gắn bằng
//!   `bat_day_om`, gỡ bằng `tat_day_om`. Mảnh nào app phải ghi đè đỉnh: `ghi_de()`.

use crate::cung_xuong::da_cung;
use crate::kieu::{BoDo, Da, LoaiManh, ThanMac, Vec3};
use crate::om_nhanh::DayOm;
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
    /// Lớp đẩy mảnh Ôm (None = tắt: mảnh Ôm vẽ bằng LBS GPU `manh.da`, 0 ms CPU).
    pub day_om: Option<DayOm>,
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
        AoNhanh { cach, mo_phong: None, day_om: None }
    }

    /// Bật mô phỏng mảnh rộng bằng `BoRong` đã dựng (thường ở luồng nền).
    pub fn bat_mo_phong(&mut self, br: BoRong) {
        self.mo_phong = Some(br);
    }

    /// Tắt mô phỏng; trả lại `BoRong` (bật lại sau sẽ chạy tiếp từ trạng thái đó).
    pub fn tat_mo_phong(&mut self) -> Option<BoRong> {
        self.mo_phong.take()
    }

    /// Bật lớp đẩy mảnh Ôm bằng `DayOm` đã dựng (thường ở luồng nền).
    pub fn bat_day_om(&mut self, d: DayOm) {
        self.day_om = Some(d);
    }

    /// Tắt lớp đẩy mảnh Ôm (mảnh Ôm quay về LBS GPU); trả lại `DayOm` để bật lại sau.
    pub fn tat_day_om(&mut self) -> Option<DayOm> {
        self.day_om.take()
    }

    /// Chỉ số mảnh (tăng dần) app phải GHI ĐÈ ĐỈNH bằng kết quả `buoc` thay vì vẽ theo `cach`.
    pub fn ghi_de(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.mo_phong.iter().flat_map(|b| b.manh.iter().map(|x| x.0)).collect();
        v.extend(self.day_om.iter().flat_map(|d| d.ghi_de()));
        v.sort_unstable();
        v
    }

    /// ĐẶT LẠI ngay về tư thế `mt` (ma trận da) khi đổi clip / tua / về dáng nghỉ / bật lại: mọi mảnh Rộng đang mô phỏng
    /// về vị trí theo da, vận tốc 0 (`RongNhanh::dat_lai`); lớp đẩy Ôm không giữ trạng thái giữa các khung nên không cần.
    /// Gọi thay cho `buoc` ở khung đặt lại (đỉnh mới đọc qua `mo_phong`), khung sau `buoc` như thường.
    pub fn dat_lai(&mut self, mt: &[Mat4]) {
        if let Some(br) = &mut self.mo_phong {
            br.vat.cap_nhat(mt);
            let vat = &br.vat;
            br.manh.iter_mut().for_each(|(_, r)| r.dat_lai(mt, vat));
        }
    }

    /// Mọi mảnh Rộng đã nghỉ ở tư thế `mt` (`RongNhanh::da_lang`): `buoc` thêm không đổi đỉnh nào của chúng.
    pub fn da_lang(&self, mt: &[Mat4]) -> bool {
        self.mo_phong.iter().all(|b| b.manh.iter().all(|m| m.1.da_lang(mt)))
    }

    /// MỘT khung dài `dt` giây (chia bước như `RongNhanh::buoc`): `mt` = ma trận da. Trả (chỉ số mảnh, đỉnh) CHỈ của mảnh trong `ghi_de()` (rộng đang mô phỏng, rồi
    /// ôm đang đẩy); mảnh khác vẽ theo `cach`.
    pub fn buoc(&mut self, mt: &[Mat4], dt: f32) -> Vec<(usize, &[Vec3])> {
        let mut ra = Vec::new();
        if let Some(br) = &mut self.mo_phong {
            br.vat.cap_nhat(mt);
            let vat = &br.vat;
            ra.extend(br.manh.iter_mut().map(|(i, r)| (*i, r.buoc(mt, vat, dt))));
        }
        if let Some(d) = &mut self.day_om {
            ra.extend(d.buoc(mt));
        }
        ra
    }

    /// Như `buoc` nhưng mảnh Rộng chạy SONG SONG trễ một khung (`RongNhanh::buoc_tre`: đẩy lưới hiển thị khung trước ở
    /// luồng thứ hai trong lúc bộ giải chạy khung này) — đỉnh mảnh Rộng trả về là của KHUNG TRƯỚC (lần đầu: lưới nghỉ),
    /// trùng bit dãy `buoc` lùi một khung. Không trộn với `buoc` trên cùng một bộ (gọi `dat_lai` khi đổi).
    pub fn buoc_tre(&mut self, mt: &[Mat4], dt: f32) -> Vec<(usize, &[Vec3])> {
        let mut ra = Vec::new();
        if let Some(br) = &mut self.mo_phong {
            br.vat.cap_nhat(mt);
            let vat = &br.vat;
            ra.extend(br.manh.iter_mut().map(|(i, r)| (*i, r.buoc_tre(mt, vat, dt))));
        }
        if let Some(d) = &mut self.day_om {
            ra.extend(d.buoc(mt));
        }
        ra
    }
}

#[cfg(test)]
mod thu {
    fn la_send<T: Send>() {}
    #[test]
    fn bo_rong_la_send() {
        la_send::<super::BoRong>();
        la_send::<super::AoNhanh>();
        la_send::<crate::om_nhanh::DayOm>();
    }
}
