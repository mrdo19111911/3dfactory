//! Tham số gói tự vẽ (chặng C1): giá trị chỉnh nằm chung ở `DuAn.tham_so` (khoá "<loai>/<ma>/<khoa>"); móc mỗi khung
//! `nhip_tham_so` áp lại gói khi bảng đó đổi và đổ danh sách tham số cho bảng.
//!
//! Áp: `toc::chep` / `anh_sang::ap` / `chon_anh_sang` lấy bản gói qua `ghi_de` (gói có ghi đè → `Kho::lay_voi`, không
//! thì đường cũ `Kho::lay`), nên đường nạp nóng (`nhip_goi` → `ap`) và đổi nguồn (`noi_goi` → `chep`) tự mang ghi đè.
use super::{anh_sang, toc};
use crate::kieu::LoiApp;
use crate::loi::NhatKy;
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::path::Path;
use xuong_bang::kieu::{KieuThamSoXem, ThamSoXem};
use xuong_goi::{KieuThamSo, Kho, ThamSo};

/// Khoá đầy đủ trong `DuAn.tham_so`: "<loai>/<ma>/<khoa>".
pub(crate) fn khoa_day_du(loai: &str, ma: &str, khoa: &str) -> String {
    format!("{loai}/{ma}/{khoa}")
}

/// Phần của gói `loai/ma` trong `tat_ca`, bỏ tiền tố "<loai>/<ma>/" (khoá gói → số), dạng `Kho::lay_voi` nhận.
pub(crate) fn cua_goi(tat_ca: &BTreeMap<String, f32>, loai: &str, ma: &str) -> BTreeMap<String, f32> {
    let tien_to = format!("{loai}/{ma}/");
    tat_ca.range(tien_to.clone()..).map_while(|(k, v)| Some((k.strip_prefix(&tien_to)?.to_owned(), *v))).collect()
}

/// Những gì `nhip_tham_so` đã áp / đã đổ lần trước (so để biết có gì đổi; chỉ cấp phát khi đổi).
#[derive(Default)]
pub struct DaAp {
    tham_so: BTreeMap<String, f32>,
    toc: Option<String>,
    den: String,
}

/// Bản gói `loai/ma` sau ghi đè; `None` = gói không có ghi đè nào trong `tat_ca` (hoặc không có gói) → nơi gọi dùng
/// `kho.lay(ma)` như cũ. Ghi đè lỗi → `None` + một dòng lỗi (chỉ gọi khi có gì đổi, nên không lặp mỗi khung).
pub(crate) fn ghi_de<T: Clone>(kho: &Kho<T>, tat_ca: &BTreeMap<String, f32>, loai: &str, ma: &str, goc: Option<&Path>, nk: &mut NhatKy) -> Option<T> {
    if tat_ca.is_empty() {
        return None;
    }
    let rieng = cua_goi(tat_ca, loai, ma);
    if rieng.is_empty() {
        return None;
    }
    match kho.lay_voi(ma, &rieng)? {
        Ok(t) => Some(t),
        Err(e) => {
            let duong = goc.map_or_else(|| format!("{loai}/{ma} (gói nhúng)"), |g| g.join(loai).join(ma).join(xuong_goi::TEN_TEP).display().to_string());
            nk.ghi(&LoiApp::Tep { duong, noi_dung: format!("tham số gói không áp được, dùng giá trị trong tệp: {e}") });
            None
        }
    }
}

/// Giá trị ghi đè `v` như kho sẽ áp: kẹp `[min, max]`, `nguyen` thì làm tròn; bật-tắt → 1 / 0.
fn kep(k: KieuThamSo, v: f32) -> f32 {
    match k {
        KieuThamSo::So { min, max, nguyen, .. } => {
            let v = v.clamp(min, max);
            if nguyen {
                v.round()
            } else {
                v
            }
        }
        KieuThamSo::BatTat => f32::from(u8::from(v >= 0.5)),
    }
}

/// Danh sách tham số của gói `loai/ma` cho bảng (gói không có / không khai → rỗng).
fn xem_cua(ds: &[ThamSo], tat_ca: &BTreeMap<String, f32>, loai: &str, ma: &str) -> Vec<ThamSoXem> {
    ds.iter()
        .map(|t| {
            let khoa = khoa_day_du(loai, ma, &t.khoa);
            let gia_tri = tat_ca.get(&khoa).copied().filter(|v| v.is_finite()).map(|v| kep(t.kieu, v));
            let kieu = match t.kieu {
                KieuThamSo::So { min, max, buoc, nguyen } => KieuThamSoXem::So { min, max, buoc, nguyen },
                KieuThamSo::BatTat => KieuThamSoXem::BatTat,
            };
            ThamSoXem { khoa, ten: t.ten.clone(), kieu, mac_dinh: t.mac_dinh, gia_tri }
        })
        .collect()
}

/// Đổ tham số của kiểu tóc đang đội (không đội → rỗng) vào thẻ Tóc.
pub(super) fn do_xem_toc(u: &mut UngDungXuong) {
    u.xem.chon_toc.tham_so = match u.du_an.toc.as_deref() {
        Some(ma) => xem_cua(u.goi.toc.kho.tham_so(ma), &u.du_an.tham_so, toc::LOAI, ma),
        None => Vec::new(),
    };
}

/// Đổ tham số của gói đèn đang chọn vào nút "Chỉnh đèn".
pub(super) fn do_xem_den(u: &mut UngDungXuong) {
    let ma = &u.xem.goc_nhin.anh_sang;
    u.xem.goc_nhin.tham_so = xem_cua(u.goi.anh_sang.tham_so(ma), &u.du_an.tham_so, anh_sang::LOAI, ma);
}

impl UngDungXuong {
    /// Mỗi khung (trước `gui_tho`): `du_an.tham_so` đổi (lệnh, hoàn tác, làm lại, mở dự án, đổi nguồn) ⇒ áp lại tóc và
    /// đèn (hai hàm áp tự đổ lại bảng); kiểu tóc / gói đèn đang chọn đổi ⇒ đổ lại bảng tương ứng. Không gì đổi: chỉ so
    /// sánh, không cấp phát. `pub` để test gọi thẳng (như `nhip_goi`).
    pub fn nhip_tham_so(&mut self) {
        if self.du_an.tham_so != self.goi.da_ap.tham_so {
            self.goi.da_ap.tham_so.clone_from(&self.du_an.tham_so);
            toc::ap(self);
            anh_sang::ap(self);
        }
        if self.du_an.toc != self.goi.da_ap.toc {
            self.goi.da_ap.toc.clone_from(&self.du_an.toc);
            do_xem_toc(self);
        }
        if self.xem.goc_nhin.anh_sang != self.goi.da_ap.den {
            self.goi.da_ap.den.clone_from(&self.xem.goc_nhin.anh_sang);
            do_xem_den(self);
        }
    }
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

    #[test]
    fn kep_nhu_kho() {
        let so = KieuThamSo::So { min: 20.0, max: 600.0, buoc: Some(10.0), nguyen: true };
        assert_eq!((kep(so, 1000.0), kep(so, 5.0), kep(so, 33.6)), (600.0, 20.0, 34.0));
        assert_eq!((kep(KieuThamSo::BatTat, 0.7), kep(KieuThamSo::BatTat, 0.2)), (1.0, 0.0));
    }
}
