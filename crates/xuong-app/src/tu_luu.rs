//! Tự lưu dự án mỗi `chu_ky` (mặc định 60 s) vào `~/.xuong/tu_luu/` (GD-4.2).
//!
//! - Đồng hồ do nơi gọi đưa vào (`buoc(bay_gio, ..)`): app truyền `Instant::now()` mỗi khung, test truyền đồng hồ
//!   giả → không ngủ thật. Lần gọi đầu chỉ bắt đầu tính giờ và lấy dự án lúc đó làm "đã lưu".
//! - Chỉ lưu khi đã đủ `chu_ky` kể từ lần lưu trước (hoặc lúc bắt đầu) VÀ dự án khác bản đã lưu; dự án chưa đổi
//!   thì chờ, lưu ngay khung đầu tiên nó đổi → nhiều nhất 1 tệp mỗi chu kỳ.
//! - Mỗi lần lưu một tệp mới `tu_luu_<ms unix 15 chữ số>_<số 6 chữ số>.xuong.json` (một cặp hàm `ten_tep`/`doc_ten`
//!   sinh và nhận tên), ghi nguyên tử qua `tep::luu`; tên luôn xếp sau mọi tệp tự lưu đang có (kể cả mốc tương lai).
//!   Chỉ giữ `giu` tệp mới nhất: chỉ xoá tệp thường khớp ĐÚNG mẫu tên, không bao giờ xoá tệp vừa ghi.
//! - Ghi lỗi: vẫn tính là một lượt (thử lại sau một chu kỳ, không thử mỗi khung), trả lỗi cho bảng lỗi.
use crate::kieu::{DuAn, LoiApp};
use crate::tep;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Chu kỳ tự lưu mặc định.
pub const CHU_KY: Duration = Duration::from_secs(60);
/// Số tệp tự lưu giữ lại mặc định.
pub const GIU: usize = 20;
const DAU_TEN: &str = "tu_luu_";

#[derive(Clone, Debug)]
pub struct TuLuu {
    pub thu_muc: PathBuf,
    pub chu_ky: Duration,
    /// Số tệp tự lưu mới nhất giữ lại (≥ 1).
    pub giu: usize,
    lan_cuoi: Option<Instant>,
    da_luu: Option<DuAn>,
}

impl TuLuu {
    pub fn moi(thu_muc: PathBuf, chu_ky: Duration) -> Self {
        TuLuu { thu_muc, chu_ky, giu: GIU, lan_cuoi: None, da_luu: None }
    }

    /// `~/.xuong/tu_luu/` (None nếu không biết thư mục nhà: thiếu cả `USERPROFILE` lẫn `HOME`).
    pub fn thu_muc_mac_dinh() -> Option<PathBuf> {
        let nha = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).filter(|n| !n.is_empty())?;
        Some(PathBuf::from(nha).join(".xuong").join("tu_luu"))
    }

    /// Báo dự án vừa được lưu/mở bằng tay: lấy làm "đã lưu" (chưa đổi thì không tự lưu).
    pub fn dat_da_luu(&mut self, du_an: &DuAn) {
        self.da_luu = Some(du_an.clone());
    }

    /// Gọi mỗi khung: đủ chu kỳ và dự án đã đổi thì ghi một tệp, trả đường dẫn tệp vừa ghi.
    pub fn buoc(&mut self, bay_gio: Instant, du_an: &DuAn) -> Result<Option<PathBuf>, LoiApp> {
        let Some(lan_cuoi) = self.lan_cuoi else {
            self.lan_cuoi = Some(bay_gio);
            self.da_luu.get_or_insert_with(|| du_an.clone());
            return Ok(None);
        };
        if bay_gio.saturating_duration_since(lan_cuoi) < self.chu_ky || self.da_luu.as_ref() == Some(du_an) {
            return Ok(None);
        }
        self.lan_cuoi = Some(bay_gio);
        let duong = self.ghi(du_an)?;
        self.da_luu = Some(du_an.clone());
        self.don_cu(&duong);
        Ok(Some(duong))
    }

    /// Dự án khác bản đã lưu (chỉ khi đã bắt đầu tính giờ; chưa có "đã lưu" = chưa bẩn).
    pub fn ban(&self, du_an: &DuAn) -> bool {
        self.da_luu.as_ref().is_some_and(|d| d != du_an)
    }

    /// Lưu NGAY nếu bẩn, bỏ qua chu kỳ (vd lúc thoát app). Trả đường dẫn tệp vừa ghi (None = không bẩn).
    pub fn luu_ngay(&mut self, bay_gio: Instant, du_an: &DuAn) -> Result<Option<PathBuf>, LoiApp> {
        if !self.ban(du_an) {
            return Ok(None);
        }
        self.lan_cuoi = Some(bay_gio);
        let duong = self.ghi(du_an)?;
        self.da_luu = Some(du_an.clone());
        self.don_cu(&duong);
        Ok(Some(duong))
    }

    /// Ghi một tệp tự lưu mới (tạo thư mục nếu chưa có). Tên luôn xếp SAU mọi tệp tự lưu đang có (kể cả tệp
    /// mốc tương lai do đồng hồ bị chỉnh lùi) → tệp vừa ghi là "mới nhất"; cũng tránh trùng tên với phiên khác.
    fn ghi(&mut self, du_an: &DuAn) -> Result<PathBuf, LoiApp> {
        std::fs::create_dir_all(&self.thu_muc).map_err(|e| LoiApp::Tep {
            duong: self.thu_muc.display().to_string(),
            noi_dung: e.to_string(),
        })?;
        let bay_gio = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let bay_gio = u64::try_from(bay_gio).unwrap_or(u64::MAX).min(MAX_MOC);
        let lon_nhat = tep_tu_luu(&self.thu_muc).last().and_then(|p| ten_cua(p).and_then(doc_ten));
        let (moc, so) = moc_ke_tiep(bay_gio, lon_nhat);
        let mut duong = self.thu_muc.join(ten_tep(moc, so));
        // Phòng hờ (phiên khác vừa ghi đúng tên này): lùi sang số thứ tự kế tiếp còn trống.
        let mut s = so;
        while duong.exists() && s < MAX_SO {
            s += 1;
            duong = self.thu_muc.join(ten_tep(moc, s));
        }
        tep::luu(du_an, &duong)?;
        Ok(duong)
    }

    /// Xoá các tệp tự lưu cũ, chỉ giữ `giu` tệp mới nhất (tên có mốc thời gian nên xếp tên = xếp thời gian).
    /// Chỉ xoá tệp đúng mẫu tên do module này sinh và KHÔNG BAO GIỜ xoá tệp `vua_ghi` của lượt này.
    fn don_cu(&self, vua_ghi: &Path) {
        let ds = tep_tu_luu(&self.thu_muc);
        let thua = ds.len().saturating_sub(self.giu.max(1));
        for p in ds.into_iter().take(thua).filter(|p| p != vua_ghi) {
            let kq = std::fs::remove_file(&p);
            xuong_nhat_ky::buoc!("tep", "XOÁ tệp tự lưu cũ {} (giữ {} tệp mới nhất): {kq:?}", p.display(), self.giu.max(1));
        }
    }
}

/// Số chữ số của mốc ms và của số thứ tự trong tên tệp tự lưu.
const SO_CHU_SO_MOC: usize = 15;
const SO_CHU_SO_THU_TU: usize = 6;
const MAX_MOC: u64 = 999_999_999_999_999;
const MAX_SO: u64 = 999_999;

/// Sinh tên tệp tự lưu: `tu_luu_<15 chữ số mốc ms>_<6 chữ số thứ tự>.xuong.json` (cặp với `doc_ten`).
fn ten_tep(moc: u64, so: u64) -> String {
    format!("{DAU_TEN}{:0w1$}_{:0w2$}{}", moc.min(MAX_MOC), so.min(MAX_SO), tep::DUOI, w1 = SO_CHU_SO_MOC, w2 = SO_CHU_SO_THU_TU)
}

/// Nhận tên tệp tự lưu: chỉ khớp ĐÚNG mẫu `ten_tep` sinh ra (đúng số chữ số, chỉ chữ số ASCII), trả (mốc, số).
fn doc_ten(ten: &str) -> Option<(u64, u64)> {
    let giua = ten.strip_prefix(DAU_TEN)?.strip_suffix(tep::DUOI)?;
    let (moc, so) = giua.split_once('_')?;
    let la_so = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    if !la_so(moc, SO_CHU_SO_MOC) || !la_so(so, SO_CHU_SO_THU_TU) {
        return None;
    }
    let cap = (moc.parse().ok()?, so.parse().ok()?);
    // Kiểm vòng: tên phải đúng y chuỗi do `ten_tep` sinh lại.
    (ten_tep(cap.0, cap.1) == ten).then_some(cap)
}

/// (mốc, số) cho tệp mới: xếp sau tệp lớn nhất đang có; không còn chỗ thì dùng mốc hiện tại (don_cu vẫn giữ tệp).
fn moc_ke_tiep(bay_gio: u64, lon_nhat: Option<(u64, u64)>) -> (u64, u64) {
    match lon_nhat {
        Some((m, s)) if m >= bay_gio && s < MAX_SO => (m, s + 1),
        Some((m, _)) if m >= bay_gio && m < MAX_MOC => (m + 1, 1),
        _ => (bay_gio, 1),
    }
}

fn ten_cua(p: &Path) -> Option<&str> {
    p.file_name().and_then(|t| t.to_str())
}

/// Các tệp tự lưu (đúng mẫu tên, chỉ tệp thường — không thư mục, không liên kết) trong `thu_muc`, cũ → mới.
pub fn tep_tu_luu(thu_muc: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(thu_muc) else { return Vec::new() };
    let mut ds: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        // file_type() của DirEntry không đi theo liên kết → liên kết/junction không phải is_file().
        .filter(|e| e.file_type().is_ok_and(|k| k.is_file()))
        .map(|e| e.path())
        .filter(|p| ten_cua(p).and_then(doc_ten).is_some())
        .collect();
    ds.sort();
    ds
}
