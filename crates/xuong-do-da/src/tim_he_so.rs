//! Dò hệ số xương phụ theo nhiều chỉ số (DA-2.9). Đặt ở đây (không ở xuong-phu) để phá vòng xuong-phu ↔ xuong-do-da
//! (KIEN_TRUC §5 #17). Python tham khảo: vòng dò tay `_thu/soi_py/soi/thu2.py` (chỉ dò theo V).
//!
//! Hai tầng:
//! - Chung (file này): dò lưới trên các `KhoangDo` với hàm đo bất kỳ, mục tiêu `muc_tieu` trên `ChiSo` một ô.
//! - Xương phụ thật (`chay`, `tong`, `bang`): lưới (K_TRAN, RONG, SO_VONG, nới vùng trộn) → dựng xương phụ bằng Rust
//!   (`xuong_phu::cau_hinh`), chạy cổng `chay_cong_k` (k = 6), gom `TongChiSo`, so nền theo tiêu chuẩn
//!   "≥ 3 chỉ số tốt hơn, không chỉ số nào tệ hơn > 5 %" (`tong::so_voi_nen`), in bảng Markdown (`bang`).
//! Lúc dò (DA-2.9) chỉ ĐỀ XUẤT; DA-5.2 đã chốt mặc định = #14 (`CauHinhPhu::default()`). Nền so sánh của bộ dò = `CauHinhPhu::V1`
//! (hằng cũ, #39); cột "ô N" tính theo nền cổng đang dùng (v5 từ DA-5.2; trước đó v4).

pub mod bang;
pub mod chay;
pub mod tong;

pub use chay::{do_cau_hinh, DongDo, LuoiDo};
pub use tong::{so_voi_nen, tong_hop, DanhGia, TongChiSo, CHI_TIEU};

use crate::kieu::ChiSo;

/// Khoảng dò của một hệ số: `so_buoc` điểm đều từ `tu` tới `den` (1 bước → chỉ `tu`).
#[derive(Clone, Debug, PartialEq)]
pub struct KhoangDo {
    pub ten: String,
    pub tu: f32,
    pub den: f32,
    pub so_buoc: usize,
}

impl KhoangDo {
    /// Các giá trị của khoảng (rỗng khi `so_buoc` = 0).
    pub fn diem(&self) -> Vec<f32> {
        match self.so_buoc {
            0 => vec![],
            1 => vec![self.tu],
            n => (0..n).map(|i| self.tu + (self.den - self.tu) * i as f32 / (n - 1) as f32).collect(),
        }
    }
}

/// Kết quả dò: hệ số tốt nhất, chỉ số tại đó, điểm mục tiêu (nhỏ hơn = tốt hơn).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaDo {
    pub he_so: Vec<f32>,
    pub chi_so: ChiSo,
    pub diem: f32,
}

/// Thay đổi tương đối theo hướng XẤU (dương = tệ hơn) của một chỉ số "nhỏ = tốt", mẫu số ≥ `san`.
fn doi(nen: f32, moi: f32, san: f32) -> f32 {
    (moi - nen) / nen.abs().max(san)
}

/// Mục tiêu nhiều chỉ số của MỘT ô so với nền (nhỏ hơn = tốt hơn; 0 = như nền): tổng thay đổi tương đối của
/// |V − 1|, lật, xuyên, nếp, lồi, giãn>2 (mẫu số có sàn: 1e-3 cho V, 1 cho số đếm và mm). NaN → +∞.
pub fn muc_tieu(nen: &ChiSo, moi: &ChiSo) -> f32 {
    let d = [
        doi((nen.v_v0 - 1.0).abs(), (moi.v_v0 - 1.0).abs(), 1e-3),
        doi(nen.lat as f32, moi.lat as f32, 1.0),
        doi(nen.xuyen_them as f32, moi.xuyen_them as f32, 1.0),
        doi(nen.nep_moi as f32, moi.nep_moi as f32, 1.0),
        doi(nen.loi_mm.max(0.0), moi.loi_mm.max(0.0), 1.0),
        doi(nen.gian2 as f32, moi.gian2 as f32, 1.0),
    ];
    let s: f32 = d.iter().sum();
    if s.is_nan() { f32::INFINITY } else { s }
}

/// Tích Đề-các các điểm của mọi khoảng (thứ tự: khoảng cuối đổi nhanh nhất). Không khoảng → một điểm rỗng.
pub fn diem_luoi(khoang: &[KhoangDo]) -> Vec<Vec<f32>> {
    let mut ra = vec![Vec::new()];
    for k in khoang {
        let d = k.diem();
        ra = ra.iter().flat_map(|p| d.iter().map(move |&x| [p.as_slice(), &[x]].concat())).collect();
    }
    ra
}

/// Dò lưới trên các khoảng; `ham_do(he_so)` trả chỉ số đo được với bộ hệ số ấy. Trả điểm có `muc_tieu` nhỏ nhất
/// (hoà → điểm đầu tiên). Lưới rỗng → `KetQuaDo::default()`.
pub fn do_luoi<F: FnMut(&[f32]) -> ChiSo>(khoang: &[KhoangDo], nen: &ChiSo, mut ham_do: F) -> KetQuaDo {
    let mut tot: Option<KetQuaDo> = None;
    for p in diem_luoi(khoang) {
        let cs = ham_do(&p);
        let diem = muc_tieu(nen, &cs);
        if tot.as_ref().is_none_or(|t| diem < t.diem) {
            tot = Some(KetQuaDo { he_so: p, chi_so: cs, diem });
        }
    }
    tot.unwrap_or_default()
}
