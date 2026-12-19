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
use super::so_trong_khoang;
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
/// Độ dài tối đa của `ten` (ký tự).
const TEN_TOI_DA: usize = 40;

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
    let g: GoiDen = toml::from_str(noi_dung).map_err(|e| {
        let dong = e.span().map_or(0, |s| noi_dung[..s.start.min(noi_dung.len())].matches('\n').count() + 1);
        // thông điệp ngắn có thể rỗng (một số lỗi cú pháp): khi đó lấy dòng đầu của bản đầy đủ (dòng, cột)
        let day_du = e.to_string();
        let ly_do = Some(e.message().trim()).filter(|m| !m.is_empty()).or(day_du.lines().next()).unwrap_or("");
        format!("toml dòng {dong}: {}", ly_do.replace(['\n', '\r'], " "))
    })?;
    let so_chu = g.ten.chars().count();
    if g.ten.trim().is_empty() || so_chu > TEN_TOI_DA {
        return Err(format!("khoá `ten` phải có 1–{TEN_TOI_DA} ký tự (đang {so_chu})"));
    }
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

/// Áp kho đèn lên app sau khi kho đổi: mã đang chọn không còn → `deu`; danh sách (mã, tên) mới; đèn của cảnh dựng lại.
pub(super) fn ap(u: &mut UngDungXuong) {
    let (kho, x) = (&u.goi.anh_sang, &mut u.xem.goc_nhin);
    if kho.lay(&x.anh_sang).is_none() {
        x.anh_sang = MA_MAC_DINH.into();
    }
    x.ds_anh_sang = kho.ds_xep(thu_tu).into_iter().map(|(m, g)| (m.to_string(), g.ten.clone())).collect();
    if let Some(g) = kho.lay(&x.anh_sang) {
        u.canh.anh_sang = AnhSangCanh::tu_goi(g);
    }
}

impl UngDungXuong {
    /// `LenhXem::AnhSang(ma)`: chọn gói đèn `ma`, dựng lại đèn của cảnh. Mã không có trong kho → bỏ qua.
    pub fn chon_anh_sang(&mut self, ma: &str) {
        if let Some(g) = self.goi.anh_sang.lay(ma) {
            self.xem.goc_nhin.anh_sang = ma.into();
            self.canh.anh_sang = AnhSangCanh::tu_goi(g);
        }
    }
}
