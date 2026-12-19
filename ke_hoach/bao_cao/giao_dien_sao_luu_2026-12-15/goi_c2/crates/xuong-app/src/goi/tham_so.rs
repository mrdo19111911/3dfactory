//! Tham số gói tự vẽ (chặng C1): giá trị chỉnh nằm chung ở `DuAn.tham_so` (khoá "<loai>/<ma>/<khoa>"); móc mỗi khung
//! `nhip_tham_so` áp lại gói khi bảng đó đổi và đổ danh sách tham số cho bảng. (Khung — phần móc do agent A1 điền.)
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;

/// Khoá đầy đủ trong `DuAn.tham_so`: "<loai>/<ma>/<khoa>".
#[allow(dead_code)] // A1 gỡ khi nối (`toc.rs`, `anh_sang.rs`)
pub(crate) fn khoa_day_du(loai: &str, ma: &str, khoa: &str) -> String {
    format!("{loai}/{ma}/{khoa}")
}

/// Phần của gói `loai/ma` trong `tat_ca`, bỏ tiền tố "<loai>/<ma>/" (khoá gói → số), dạng `Kho::lay_voi` nhận.
#[allow(dead_code)] // A1 gỡ khi nối (`toc.rs`, `anh_sang.rs`)
pub(crate) fn cua_goi(tat_ca: &BTreeMap<String, f32>, loai: &str, ma: &str) -> BTreeMap<String, f32> {
    let tien_to = format!("{loai}/{ma}/");
    tat_ca.range(tien_to.clone()..).map_while(|(k, v)| Some((k.strip_prefix(&tien_to)?.to_owned(), *v))).collect()
}

impl UngDungXuong {
    /// Mỗi khung (trước `gui_tho`): `du_an.tham_so` đổi ⇒ áp lại gói; đổ tham số cho thẻ Tóc và nút "Chỉnh đèn".
    pub(crate) fn nhip_tham_so(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khoa_va_cua_goi_khu_hoi() {
        assert_eq!(khoa_day_du("toc", "dai", "song.0"), "toc/dai/song.0");
        let tat_ca: BTreeMap<String, f32> = [
            ("anh_sang/mot_den/den.0.cuong_do", 2.0),
            ("toc/dai/phong", 1.5),
            ("toc/dai/song.0", 0.2),
            ("toc/dai_xoan/phong", 9.0), // cùng đầu "toc/dai" nhưng khác gói
            ("toc/da/phong", 7.0),
        ]
        .map(|(k, v)| (k.to_string(), v))
        .into();
        let g = cua_goi(&tat_ca, "toc", "dai");
        assert_eq!(g, [("phong".to_string(), 1.5), ("song.0".to_string(), 0.2)].into());
        assert_eq!(cua_goi(&tat_ca, "anh_sang", "mot_den"), [("den.0.cuong_do".to_string(), 2.0)].into());
        assert!(cua_goi(&tat_ca, "anh_sang", "deu").is_empty());
        let k = khoa_day_du("toc", "dai", "phong");
        assert_eq!(cua_goi(&[(k, 3.0)].into(), "toc", "dai"), [("phong".to_string(), 3.0)].into());
    }
}
