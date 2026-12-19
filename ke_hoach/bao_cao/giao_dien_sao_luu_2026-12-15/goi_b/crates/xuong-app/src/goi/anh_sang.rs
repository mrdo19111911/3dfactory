//! Gói đèn `anh_sang/<mã>/goi.toml`: hàm đọc (`xuong_goi::Doc<GoiDen>`), ba gói nhúng, và cách app áp gói lên cảnh.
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
use super::{doc_toml, kiem_ten, so_trong_khoang};
use crate::anh_sang::AnhSangCanh;
use crate::ung_dung::UngDungXuong;
use serde::Deserialize;
use xuong_ve::den::SO_DEN_TOI_DA;
use xuong_ve::kieu::Vec3;

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "anh_sang";
/// Gói dùng khi mở app và khi gói đang chọn biến mất.
pub const MA_MAC_DINH: &str = "deu";
/// Ba gói nhúng (mã, nội dung), bản gốc ở `goi_mac_dinh/anh_sang/`.
pub const MAC_DINH: [(&str, &str); 3] = [
    ("deu", include_str!("../../goi_mac_dinh/anh_sang/deu/goi.toml")),
    ("mot_den", include_str!("../../goi_mac_dinh/anh_sang/mot_den/goi.toml")),
    ("hai_den", include_str!("../../goi_mac_dinh/anh_sang/hai_den/goi.toml")),
];

/// Một gói đèn đã đọc.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoiDen {
    pub ten: String,
    #[serde(default)]
    pub thu_tu: Option<i32>,
    pub moi_truong: f32,
    #[serde(default)]
    pub den: Vec<DenGoi>,
    /// `[[tham_so]]` (tham số tự vẽ): kho tách riêng trước khi gọi `doc`; gọi `doc` thẳng trên tệp (gói nhúng `deu`
    /// của `AnhSangCanh::default`, test) thì bỏ qua. Kiểu `()` nên không đổi so sánh / bản sao.
    #[serde(default, rename = "tham_so", deserialize_with = "bo_qua")]
    _tham_so: (),
}

fn bo_qua<'de, D: serde::Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    serde::de::IgnoredAny::deserialize(d).map(|_| ())
}

/// Một đèn hướng của gói (chưa chuẩn hoá hướng). `huong` đọc thành `Vec` để bắt được số phần tử sai
/// (serde + toml đọc mảng cố định nhận thừa phần tử mà không báo).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DenGoi {
    pub huong: Vec<f32>,
    pub cuong_do: f32,
    pub bong: bool,
}

/// Hàm đọc gói đèn: toml → `GoiDen`, kiểm mọi giới hạn; lỗi là một dòng nêu tên khoá.
pub fn doc(_ma: &str, noi_dung: &str) -> Result<GoiDen, String> {
    let g: GoiDen = doc_toml(noi_dung)?;
    kiem_ten(&g.ten)?;
    so_trong_khoang("moi_truong", g.moi_truong, 0.0, f32::MAX)?;
    if g.den.len() > SO_DEN_TOI_DA {
        return Err(format!("khoá `den`: {} đèn, tối đa {SO_DEN_TOI_DA}", g.den.len()));
    }
    for (i, d) in g.den.iter().enumerate() {
        so_trong_khoang(&format!("den[{i}].cuong_do"), d.cuong_do, 0.0, f32::MAX)?;
        let khoa = format!("den[{i}].huong");
        if d.huong.len() != 3 {
            return Err(format!("khoá `{khoa}` phải có đúng 3 số (đang {})", d.huong.len()));
        }
        for &x in &d.huong {
            so_trong_khoang(&khoa, x, f32::MIN, f32::MAX)?;
        }
        if Vec3::from_slice(&d.huong).normalize_or_zero() == Vec3::ZERO {
            return Err(format!("khoá `{khoa}` là vectơ 0 (hoặc quá lớn, không chuẩn hoá được)"));
        }
    }
    Ok(g)
}

/// Thứ tự trên hộp chọn (cho `Kho::ds_xep`).
pub fn thu_tu(g: &GoiDen) -> Option<i32> {
    g.thu_tu
}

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
