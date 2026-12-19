//! Gói bảng màu `mau/<mã>/goi.toml`: tám mã cố định (da, mat, may, moi, mong, nguc, toc, do_lot), mỗi mã một bảng ô
//! màu trên giao diện. Dạng tệp (khoá lạ là lỗi):
//! ```toml
//! [[mau]]                # 1–24 ô, theo thứ tự hiện
//! ten = "Sáng"           # 1–40 ký tự
//! rgb = [0.66, 0.4, 0.29] # đúng 3 số RGB tuyến tính trong 0..1; gói `da`: phải nằm trong khoảng màu da người thật
//! ```
//! Luật lúc chạy: kho đổi → `ap` dựng lại bản chụp `BangMau` (chỉ ô trên bảng đổi; màu đang dùng của nhân vật giữ
//! nguyên, kể cả khi ô nó từng chọn biến mất); `UngDungXuong::dong_bo_xem` gán bản chụp vào `xem` mỗi khung.
use super::{doc_toml, kiem_ten, nhip_kho, so_trong_khoang};
use crate::ung_dung::UngDungXuong;
use serde::Deserialize;
use std::sync::Arc;
use xuong_bang::ngoai_hinh::{BangMau, OMau, SO_O_TOI_DA};
use xuong_bang::vung_da::trong_vung_da;
use xuong_goi::Kho;

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "mau";
/// Tám gói nhúng (mã, nội dung), bản gốc ở `goi_mac_dinh/mau/`. Mã = tên trường của `BangMau`.
pub const MAC_DINH: [(&str, &str); 8] = [
    ("da", include_str!("../../goi_mac_dinh/mau/da/goi.toml")),
    ("mat", include_str!("../../goi_mac_dinh/mau/mat/goi.toml")),
    ("may", include_str!("../../goi_mac_dinh/mau/may/goi.toml")),
    ("moi", include_str!("../../goi_mac_dinh/mau/moi/goi.toml")),
    ("mong", include_str!("../../goi_mac_dinh/mau/mong/goi.toml")),
    ("nguc", include_str!("../../goi_mac_dinh/mau/nguc/goi.toml")),
    ("toc", include_str!("../../goi_mac_dinh/mau/toc/goi.toml")),
    ("do_lot", include_str!("../../goi_mac_dinh/mau/do_lot/goi.toml")),
];

/// Một gói bảng màu đã đọc: các ô (tên, RGB tuyến tính 0..1) theo thứ tự trong tệp.
#[derive(Clone, Debug, PartialEq)]
pub struct GoiMau {
    pub o: Vec<OMau>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TepMau {
    #[serde(default)]
    mau: Vec<OTep>,
}

/// `rgb` đọc thành `Vec` để bắt được số phần tử sai (serde + toml đọc mảng cố định nhận thừa phần tử mà không báo).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OTep {
    ten: String,
    rgb: Vec<f32>,
}

/// Hàm đọc gói bảng màu: kiểm mã, số ô, tên, RGB (gói `da`: trong khoảng da người); lỗi là một dòng nêu tên khoá.
pub fn doc(ma: &str, noi_dung: &str) -> Result<GoiMau, String> {
    if !MAC_DINH.iter().any(|(m, _)| *m == ma) {
        return Err(format!("mã gói `{ma}` không có bảng màu nào dùng (chỉ nhận: da, mat, may, moi, mong, nguc, toc, do_lot)"));
    }
    let t: TepMau = doc_toml(noi_dung)?;
    if t.mau.is_empty() || t.mau.len() > SO_O_TOI_DA {
        return Err(format!("khoá `mau`: {} ô, phải có 1–{SO_O_TOI_DA} ô", t.mau.len()));
    }
    let mut o = Vec::with_capacity(t.mau.len());
    for (i, x) in t.mau.into_iter().enumerate() {
        kiem_ten(&x.ten).map_err(|e| format!("mau[{i}]: {e}"))?;
        let khoa = format!("mau[{i}].rgb");
        if x.rgb.len() != 3 {
            return Err(format!("khoá `{khoa}` phải có đúng 3 số (đang {})", x.rgb.len()));
        }
        for &c in &x.rgb {
            so_trong_khoang(&khoa, c, 0.0, 1.0)?;
        }
        let rgb = [x.rgb[0], x.rgb[1], x.rgb[2]];
        if ma == "da" && !trong_vung_da(rgb) {
            return Err(format!("khoá `{khoa}` = {rgb:?} nằm ngoài khoảng màu da người thật"));
        }
        o.push((x.ten, rgb));
    }
    Ok(GoiMau { o })
}

/// Bản chụp tám bảng từ kho (mã không có trong kho → bảng rỗng; không xảy ra vì gói nhúng luôn có).
fn chup(kho: &Kho<GoiMau>) -> Arc<BangMau> {
    let l = |ma: &str| kho.lay(ma).map(|g| g.o.clone()).unwrap_or_default();
    let (da, mat, may, moi, mong, nguc, toc, do_lot) = (l("da"), l("mat"), l("may"), l("moi"), l("mong"), l("nguc"), l("toc"), l("do_lot"));
    Arc::new(BangMau { da, mat, may, moi, mong, nguc, toc, do_lot })
}

/// Trạng thái gói bảng màu của app.
pub struct TrangThai {
    pub kho: Kho<GoiMau>,
    /// Bản chụp tám bảng ô màu; `dong_bo_xem` gán (rẻ: chỉ sao `Arc`) vào `xem.tao_than.bang_mau` mỗi khung.
    pub chup: Arc<BangMau>,
}

impl TrangThai {
    /// Chỉ gói nhúng.
    pub fn nhung() -> Self {
        let kho = Kho::tu_noi_dung(&MAC_DINH, doc);
        TrangThai { chup: chup(&kho), kho }
    }
}

/// Một nhịp của kho bảng màu (`mo` = mở lại từ đầu); kho đổi thì áp lên app.
pub(super) fn nhip(u: &mut UngDungXuong, mo: bool) {
    let g = &mut u.goi;
    if nhip_kho(&mut g.mau.kho, mo, g.goc.as_deref(), LOAI, &MAC_DINH, doc, &mut u.nhat_ky) {
        ap(u);
    }
}

/// Áp kho bảng màu lên app sau khi kho đổi: chỉ dựng lại bản chụp; ngoại hình nhân vật không đổi.
fn ap(u: &mut UngDungXuong) {
    u.goi.mau.chup = chup(&u.goi.mau.kho);
}
