//! Gói dữ liệu nạp nóng phía app: mỗi loại gói một kho `xuong_goi::Kho<T>` + một tệp trong `goi/` (hàm đọc, gói nhúng,
//! hàm `ap` áp kho lên app). Mỗi `CHU_KY` (gọi trong `khung()`, cạnh tự lưu) dò đĩa một nhịp; lỗi gói → một dòng
//! `LoiApp::Tep` (đường dẫn tệp) trong nhật ký; app không bao giờ tắt vì gói hỏng.
//!
//! Thư mục gói trên đĩa do NƠI GỌI đưa vào (`dat_goc_goi`); chỉ `ung_dung_chay::dung_app` đọc `XUONG_GOI`. App dựng
//! trong test chỉ có gói nhúng, trừ khi test tự gọi `dat_goc_goi`.
//!
//! Thêm một loại gói `x`: tệp `goi/x.rs` (kiểu `T`, `LOAI`, `MAC_DINH`, `doc: Doc<T>`, `pub(super) fn ap(u)`), một
//! trường `x: Kho<T>` trong `Goi` (khởi tạo ở `Goi::nhung`), và một dòng `nhip_kho(..)` trong `nhip_goi`.
pub mod anh_sang;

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
    /// Lúc dò đĩa gần nhất (`None` = chưa dò lần nào).
    lan_do: Option<Instant>,
}

impl Goi {
    /// Chỉ gói nhúng; app áp lên mình bằng `dat_goc_goi`.
    pub fn nhung() -> Goi {
        Goi { goc: None, anh_sang: Kho::tu_noi_dung(&anh_sang::MAC_DINH, anh_sang::doc), lan_do: None }
    }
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
    }
}

#[cfg(test)]
mod test {
    use std::collections::BTreeMap;
    use std::path::Path;

    /// (loại, gói nhúng). Thêm loại gói = thêm một dòng.
    const LOAI: [(&str, &[(&str, &str)]); 1] = [(super::anh_sang::LOAI, &super::anh_sang::MAC_DINH)];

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
