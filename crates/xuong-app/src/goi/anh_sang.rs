//! Gói đèn `anh_sang/<mã>/goi.toml`: hàm đọc và ba gói nhúng ở `xuong-anh-sang` (re-export ở đây), cách app áp gói lên cảnh ở đây.
//!
//! Dạng tệp (mọi khoá bắt buộc trừ `thu_tu` và `[[den]]`; khoá lạ là lỗi):
//! ```toml
//! ten = "1 đèn"          # tên trên hộp chọn, 1–40 ký tự
//! thu_tu = 2             # thứ tự trên hộp chọn (không ghi → xếp sau)
//! moi_truong = 0.6666667 # độ mạnh ánh môi trường, ≥ 0
//! [[den]]                # 0–8 đèn hướng; đèn đầu làm đốm sáng mắt, đèn `bong = true` đầu tiên đổ bóng
//! huong = [-0.4, -1.0, -0.6]  # hướng tia đi (từ đèn tới cảnh), 3 số, khác vectơ 0; app tự chuẩn hoá
//! cuong_do = 1.3333334   # ≥ 0
//! bong = true
//! ```
//! Luật lúc chạy: gói đang chọn đổi → tính lại đèn; gói đang chọn mất → về `deu` (nhúng, luôn có); gói mới → danh sách
//! tên cập nhật; gói hỏng → kho giữ bản tốt, app chỉ ghi dòng lỗi (`goi/mod.rs`).
use super::tham_so::{cua_goi, do_xem_den, ghi_de};
use crate::ung_dung::UngDungXuong;
// Phần đọc gói đèn nằm ở crate `xuong-anh-sang` (LOAI, MA_MAC_DINH, MAC_DINH, GoiDen, DenGoi, doc, thu_tu, AnhSangCanh).
pub use xuong_anh_sang::goi::*;

/// Đèn của gói `ma` (kèm giá trị chỉnh trong dự án nếu có); `None` = không có gói.
fn den_cua(u: &mut UngDungXuong, ma: &str) -> Option<AnhSangCanh> {
    let kho = &u.goi.anh_sang;
    let g = kho.lay(ma)?;
    let rieng = ghi_de(kho, &cua_goi(&u.du_an.tham_so, LOAI, ma), LOAI, ma, u.goi.goc.as_deref(), &mut u.nhat_ky);
    Some(AnhSangCanh::tu_goi(rieng.as_ref().unwrap_or(g)))
}

/// Áp kho đèn lên app sau khi kho (hoặc tham số chỉnh) đổi: mã đang chọn không còn → `deu`; danh sách (mã, tên) mới;
/// đèn của cảnh dựng lại; bảng tham số đổ lại.
pub(super) fn ap(u: &mut UngDungXuong) {
    let (kho, x) = (&u.goi.anh_sang, &mut u.xem.goc_nhin);
    if kho.lay(&x.anh_sang).is_none() {
        x.anh_sang = MA_MAC_DINH.into();
    }
    // hộp chọn khoá ô theo tên hiển thị: tên trùng (gói chép ra quên đổi tên) thêm mã để hai dòng khác nhau
    let ds = kho.ds_xep(thu_tu);
    let trung = |ten: &str| ds.iter().filter(|(_, g)| g.ten == ten).count() > 1;
    x.ds_anh_sang = ds.iter().map(|(m, g)| (m.to_string(), if trung(&g.ten) { format!("{} ({m})", g.ten) } else { g.ten.clone() })).collect();
    let ma = x.anh_sang.clone();
    if let Some(a) = den_cua(u, &ma) {
        u.canh.anh_sang = a;
    }
    do_xem_den(u);
}

impl UngDungXuong {
    /// `LenhXem::AnhSang(ma)`: chọn gói đèn `ma`, dựng lại đèn của cảnh. Mã không có trong kho → bỏ qua.
    pub fn chon_anh_sang(&mut self, ma: &str) {
        if let Some(a) = den_cua(self, ma) {
            self.xem.goc_nhin.anh_sang = ma.into();
            self.canh.anh_sang = a;
        }
    }
}
