//! Gói dữ liệu nạp nóng phía app: mỗi loại gói một kho `xuong_goi::Kho<T>` + một tệp trong `goi/` (hàm đọc, gói nhúng,
//! hàm `ap` áp kho lên app). Mỗi `CHU_KY` (gọi trong `khung()`, cạnh tự lưu) dò đĩa một nhịp; lỗi gói → một dòng
//! `LoiApp::Tep` (đường dẫn tệp) trong nhật ký; app không bao giờ tắt vì gói hỏng.
//!
//! Thư mục gói trên đĩa do NƠI GỌI đưa vào (`dat_goc_goi`); chỉ `ung_dung_chay::dung_app` đọc `XUONG_GOI`. App dựng
//! trong test chỉ có gói nhúng, trừ khi test tự gọi `dat_goc_goi`.
//!
//! Thêm một loại gói `x`: tệp `goi/x.rs` tự giữ `TrangThai` (kho + thứ riêng của loại đó) và `pub(super) fn nhip(u, mo)`
//! (gọi `nhip_kho` rồi áp lên app); ở đây chỉ thêm một trường `x: x::TrangThai` (khởi tạo ở `Goi::nhung`) và một dòng
//! `x::nhip(self, mo)` trong `nhip_goi`. (`anh_sang` viết trước nên giữ kho thẳng trong `Goi`.)
pub mod anh_sang;
pub mod bo_do;
pub mod mau;
pub mod shader;
pub mod toc;

use crate::kieu::LoiApp;
use crate::loi::NhatKy;
use crate::ung_dung::UngDungXuong;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_goi::{Doc, Kho, ThayDoi};

/// Chu kỳ dò đĩa.
pub const CHU_KY: Duration = Duration::from_millis(500);

/// Mọi kho gói của app.
pub struct Goi {
    /// Thư mục gói trên đĩa (`<goc>/<loai>/<ma>/goi.toml`); `None` = chỉ gói nhúng.
    pub goc: Option<PathBuf>,
    pub anh_sang: Kho<anh_sang::GoiDen>,
    pub toc: toc::TrangThai,
    pub mau: mau::TrangThai,
    pub bo_do: bo_do::TrangThai,
    /// Dò tệp `.wgsl` cho bản thử (không phải gói; dùng chung nhịp dò).
    pub shader: shader::DoShader,
    /// Lúc dò đĩa gần nhất (`None` = chưa dò lần nào).
    lan_do: Option<Instant>,
}

impl Goi {
    /// Chỉ gói nhúng; app áp lên mình bằng `dat_goc_goi`.
    pub fn nhung() -> Goi {
        Goi {
            goc: None,
            anh_sang: Kho::tu_noi_dung(&anh_sang::MAC_DINH, anh_sang::doc),
            toc: toc::TrangThai::nhung(),
            mau: mau::TrangThai::nhung(),
            bo_do: bo_do::TrangThai::nhung(),
            shader: shader::DoShader::tat(),
            lan_do: None,
        }
    }
}

/// Độ dài tối đa của khoá `ten` (ký tự).
const TEN_TOI_DA: usize = 40;

/// Đọc toml thành `T`; lỗi là một dòng `toml dòng N: …`.
fn doc_toml<T: serde::de::DeserializeOwned>(noi_dung: &str) -> Result<T, String> {
    toml::from_str(noi_dung).map_err(|e| {
        let dong = e.span().map_or(0, |s| noi_dung[..s.start.min(noi_dung.len())].matches('\n').count() + 1);
        // thông điệp ngắn có thể rỗng (một số lỗi cú pháp): khi đó lấy dòng đầu của bản đầy đủ (dòng, cột)
        let day_du = e.to_string();
        let ly_do = Some(e.message().trim()).filter(|m| !m.is_empty()).or(day_du.lines().next()).unwrap_or("");
        format!("toml dòng {dong}: {}", ly_do.replace(['\n', '\r'], " "))
    })
}

/// Khoá `ten` phải có 1–`TEN_TOI_DA` ký tự (tên toàn dấu cách coi là rỗng).
fn kiem_ten(ten: &str) -> Result<(), String> {
    let so_chu = ten.chars().count();
    if ten.trim().is_empty() || so_chu > TEN_TOI_DA {
        return Err(format!("khoá `ten` phải có 1–{TEN_TOI_DA} ký tự (đang {so_chu})"));
    }
    Ok(())
}

/// Số `x` của khoá `khoa` phải hữu hạn và nằm trong [`tu`, `den`]; lỗi là một dòng nêu tên khoá.
fn so_trong_khoang(khoa: &str, x: f32, tu: f32, den: f32) -> Result<f32, String> {
    if !x.is_finite() {
        return Err(format!("khoá `{khoa}` = {x} không phải số hữu hạn"));
    }
    if x < tu || x > den {
        let khoang = if den == f32::MAX { format!("≥ {tu}") } else { format!("trong [{tu}, {den}]") };
        return Err(format!("khoá `{khoa}` = {x} phải {khoang}"));
    }
    Ok(x)
}

/// Ghi một `ThayDoi::Loi` vào nhật ký (thay đổi khác: không làm gì).
pub fn ghi_loi(nk: &mut NhatKy, t: &ThayDoi) {
    if let ThayDoi::Loi { duong, noi_dung } = t {
        nk.ghi(&LoiApp::Tep { duong: duong.display().to_string(), noi_dung: format!("gói hỏng: {noi_dung}") });
    }
}

/// Một nhịp của một kho: `mo` = mở lại từ đầu với thư mục `goc`, không thì dò đĩa. Lỗi vào nhật ký.
/// Trả true khi app cần áp lại kho (vừa mở lại, hoặc có thay đổi).
fn nhip_kho<T>(kho: &mut Kho<T>, mo: bool, goc: Option<&Path>, loai: &str, mac_dinh: &[(&str, &str)], doc: Doc<T>, nk: &mut NhatKy) -> bool {
    let td = if mo {
        let (k, loi) = Kho::mo(loai, mac_dinh, goc, doc);
        *kho = k;
        loi
    } else {
        kho.xem_lai()
    };
    td.iter().for_each(|t| ghi_loi(nk, t));
    mo || !td.is_empty()
}

impl UngDungXuong {
    /// Đặt thư mục gói trên đĩa (`None` = chỉ gói nhúng) và mở lại mọi kho; lỗi lúc mở vào nhật ký.
    pub fn dat_goc_goi(&mut self, goc: Option<PathBuf>) {
        self.goi.goc = goc;
        self.nhip_goi(true);
    }

    /// Việc định kỳ trong `khung()`: đủ `CHU_KY` kể từ lần dò trước thì dò một nhịp.
    pub fn buoc_goi(&mut self, bay_gio: Instant) {
        if self.goi.lan_do.is_some_and(|t| bay_gio.saturating_duration_since(t) < CHU_KY) {
            return;
        }
        self.goi.lan_do = Some(bay_gio);
        self.nhip_goi(false);
    }

    /// Một nhịp cho mọi loại gói (`mo` = mở lại kho từ đầu). Test gọi thẳng để khỏi chờ đồng hồ.
    pub fn nhip_goi(&mut self, mo: bool) {
        // mỗi loại một dòng (mượn riêng từng trường nên các dòng độc lập nhau)
        let g = &mut self.goi;
        if nhip_kho(&mut g.anh_sang, mo, g.goc.as_deref(), anh_sang::LOAI, &anh_sang::MAC_DINH, anh_sang::doc, &mut self.nhat_ky) {
            anh_sang::ap(self);
        }
        toc::nhip(self, mo);
        mau::nhip(self, mo);
        bo_do::nhip(self, mo);
    }
}

#[cfg(test)]
mod test {
    use std::collections::BTreeMap;
    use std::path::Path;

    /// (loại, gói nhúng) của các loại có gói nhúng nằm trong `goi_mac_dinh/` của crate này (gói tóc nhúng ở `xuong-toc`).
    const LOAI: [(&str, &[(&str, &str)]); 3] = [
        (super::anh_sang::LOAI, &super::anh_sang::MAC_DINH),
        (super::mau::LOAI, &super::mau::MAC_DINH),
        (super::bo_do::LOAI, &super::bo_do::MAC_DINH),
    ];

    /// Tên các thư mục con của `p`, xếp tăng.
    fn thu_muc_con(p: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(p)
            .unwrap()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn danh_sach_nhung_khop_thu_muc() {
        let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("goi_mac_dinh");
        let mut loai: Vec<String> = LOAI.iter().map(|(l, _)| l.to_string()).collect();
        loai.sort();
        assert_eq!(thu_muc_con(&goc), loai, "mỗi thư mục loại trong goi_mac_dinh/ có một dòng trong LOAI và ngược lại");
        for (l, nhung) in LOAI {
            let dia: BTreeMap<String, String> = thu_muc_con(&goc.join(l))
                .into_iter()
                .map(|m| {
                    let nd = std::fs::read_to_string(goc.join(l).join(&m).join(xuong_goi::TEN_TEP)).unwrap();
                    (m, nd)
                })
                .collect();
            let nhung: BTreeMap<String, String> = nhung.iter().map(|(m, nd)| (m.to_string(), nd.to_string())).collect();
            assert_eq!(dia, nhung, "loại {l}: gói nhúng phải trùng từng byte với thư mục");
        }
    }
}
