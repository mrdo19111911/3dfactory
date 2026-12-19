//! Gói đèn `anh_sang/<mã>/goi.toml`: hàm đọc, ba gói nhúng, `AnhSangCanh` (chép từ xuong-app goi/anh_sang.rs 1–91 + anh_sang.rs).
//!
//! Dạng tệp (mọi khoá bắt buộc trừ `thu_tu` và `[[den]]`; khoá lạ là lỗi): `ten`, `thu_tu`, `moi_truong`, `[[den]]`
//! với `huong` (3 số, khác 0), `cuong_do` (≥ 0), `bong`.
use crate::den::{Den, SO_DEN_TOI_DA};
use glam::Vec3;
use serde::Deserialize;
use xuong_goi::{doc_toml, kiem_ten, so_trong_khoang};

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "anh_sang";
/// Gói dùng khi mở app và khi gói đang chọn biến mất.
pub const MA_MAC_DINH: &str = "deu";
/// Ba gói nhúng (mã, nội dung), bản gốc ở `goi_mac_dinh/anh_sang/`.
pub const MAC_DINH: [(&str, &str); 3] = [
    ("deu", include_str!("../goi_mac_dinh/anh_sang/deu/goi.toml")),
    ("mot_den", include_str!("../goi_mac_dinh/anh_sang/mot_den/goi.toml")),
    ("hai_den", include_str!("../goi_mac_dinh/anh_sang/hai_den/goi.toml")),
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
    /// `[[tham_so]]`: kho tách riêng trước khi gọi `doc`; gọi `doc` thẳng thì bỏ qua.
    #[serde(default, rename = "tham_so", deserialize_with = "bo_qua")]
    _tham_so: (),
}

fn bo_qua<'de, D: serde::Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    serde::de::IgnoredAny::deserialize(d).map(|_| ())
}

/// Một đèn hướng của gói (chưa chuẩn hoá hướng). `huong` đọc thành `Vec` để bắt được số phần tử sai.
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

/// Ánh sáng của cảnh theo gói đèn đang chọn.
#[derive(Clone, Debug, PartialEq)]
pub struct AnhSangCanh {
    pub den: Vec<Den>,
    /// Độ mạnh ánh môi trường (`Canh::moi_truong`).
    pub moi_truong: f32,
}

impl AnhSangCanh {
    /// Đèn của gói `g`: hướng chuẩn hoá bằng `normalize()` (như `Den::default`), màu trắng, đèn hướng (không điểm).
    pub fn tu_goi(g: &GoiDen) -> Self {
        let den = g
            .den
            .iter()
            .map(|d| Den { huong: Vec3::from_slice(&d.huong).normalize(), cuong_do: d.cuong_do, bong: d.bong, ..Den::default() })
            .collect();
        AnhSangCanh { den, moi_truong: g.moi_truong }
    }
}

impl Default for AnhSangCanh {
    /// Gói nhúng `deu`.
    fn default() -> Self {
        let nd = MAC_DINH.iter().find(|(m, _)| *m == MA_MAC_DINH).map(|(_, nd)| *nd).unwrap_or_default();
        AnhSangCanh::tu_goi(&doc(MA_MAC_DINH, nd).expect("gói nhúng deu đọc được (test goi)"))
    }
}
