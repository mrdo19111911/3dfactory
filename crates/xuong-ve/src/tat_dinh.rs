//! Bộ biến môi trường chụp chung (KIEN_TRUC §5 #9) — phần đọc/phân tích THUẦN (nhận chuỗi, không cần cửa sổ).
//! Giá trị sai cú pháp → một dòng cảnh báo (in ra stderr một lần) và coi như không đặt; không bao giờ panic.
//! Bảng đầy đủ các biến và luật chụp theo số khung: xem doc đầu `vong.rs`.

use crate::kieu::LenhCam;
use crate::quay::{phan_tich_quay, CauHinhQuay};
use std::path::PathBuf;
use std::sync::OnceLock;

/// Khi nào tự thoát (và chụp, nếu có `XUONG_XEM_CHUP`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ThoatSau {
    /// Sau ngần này giây: đồng hồ thật, hoặc thời gian giả lập nếu có `XUONG_XEM_DT`.
    Giay(f32),
    /// Đúng khung thứ n (đếm từ 1) là khung cuối.
    Khung(u64),
}

/// Toàn bộ cấu hình chụp đọc từ biến môi trường. `Default` = không đặt biến nào = hành vi cũ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CauHinhChup {
    pub dt: Option<f32>,
    pub giay: Option<f32>,
    pub goc: Option<LenhCam>,
    pub co: Option<(u32, u32)>,
    pub an_bang: bool,
    pub an_cua_so: bool,
    pub chup: Option<PathBuf>,
    pub thoat_sau: Option<ThoatSau>,
    pub khong_vsync: bool,
    /// `XUONG_XEM_QUAY=<thư mục>;<fps>;<giây>` (XEM-7.2).
    pub quay: Option<CauHinhQuay>,
}

fn so_duong(s: &str) -> Option<f32> {
    let v = s.trim().parse::<f32>().ok()?;
    (v.is_finite() && v > 0.0).then_some(v)
}

/// `0.016666667` hoặc `1/60` → giây, phải dương.
pub fn phan_tich_dt(s: &str) -> Result<f32, String> {
    let v = match s.split_once('/') {
        Some((tu, mau)) => so_duong(tu).zip(so_duong(mau)).map(|(a, b)| a / b),
        None => so_duong(s),
    };
    v.filter(|x| x.is_finite() && *x > 0.0).ok_or_else(|| format!("cần số giây dương, ví dụ 0.016666667 hoặc 1/60, nhận '{s}'"))
}

/// Thời điểm hoạt ảnh, giây, ≥ 0.
pub fn phan_tich_giay(s: &str) -> Result<f32, String> {
    match s.trim().parse::<f32>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
        _ => Err(format!("cần số giây ≥ 0, ví dụ 0.25, nhận '{s}'")),
    }
}

/// `truoc` | `ben` | `sau` (không phân biệt hoa thường).
pub fn phan_tich_goc(s: &str) -> Result<LenhCam, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "truoc" => Ok(LenhCam::Truoc),
        "ben" => Ok(LenhCam::Ben),
        "sau" => Ok(LenhCam::Sau),
        _ => Err(format!("cần truoc|ben|sau, nhận '{s}'")),
    }
}

/// `WxH` (hoặc `W×H`), điểm ảnh vật lý, mỗi cạnh 16..=8192.
pub fn phan_tich_co(s: &str) -> Result<(u32, u32), String> {
    let t = s.trim().to_ascii_lowercase().replace('×', "x");
    let cap = t.split_once('x').and_then(|(w, h)| Some((w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?)));
    cap.filter(|&(w, h)| (16..=8192).contains(&w) && (16..=8192).contains(&h)).ok_or_else(|| format!("cần WxH (16..8192), ví dụ 640x400, nhận '{s}'"))
}

/// `<giây>` (ví dụ `0.5`) hoặc `<n>k` = n khung (ví dụ `30k`).
pub fn phan_tich_thoat_sau(s: &str) -> Result<ThoatSau, String> {
    let t = s.trim();
    let loi = || format!("cần số giây ≥ 0 (ví dụ 0.5) hoặc số khung dạng <n>k (ví dụ 30k), nhận '{s}'");
    if let Some(n) = t.strip_suffix(['k', 'K']) {
        return n.trim().parse::<u64>().ok().filter(|&n| n >= 1).map(ThoatSau::Khung).ok_or_else(loi);
    }
    match t.parse::<f32>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(ThoatSau::Giay(v)),
        _ => Err(loi()),
    }
}

/// Cờ bật/tắt: rỗng, `0`, `false`, `khong` = tắt; còn lại = bật.
pub fn phan_tich_co_bat(s: &str) -> bool {
    !matches!(s.trim().to_ascii_lowercase().as_str(), "" | "0" | "false" | "khong" | "no" | "off")
}

/// Ghi giá trị đã phân tích vào `ra`, hoặc thêm cảnh báo.
fn nhan<T>(ten: &str, gia_tri: Option<String>, ham: impl Fn(&str) -> Result<T, String>, ra: &mut Option<T>, canh_bao: &mut Vec<String>) {
    let Some(s) = gia_tri else { return };
    match ham(&s) {
        Ok(v) => *ra = Some(v),
        Err(e) => canh_bao.push(format!("xuong-ve: CẢNH BÁO {ten}: {e} — bỏ qua biến này")),
    }
}

impl CauHinhChup {
    /// Đọc từ một hàm tra biến (test truyền bảng giả). Trả (cấu hình, các dòng cảnh báo).
    pub fn doc_tu(lay: impl Fn(&str) -> Option<String>) -> (Self, Vec<String>) {
        let mut c = CauHinhChup::default();
        let mut cb = Vec::new();
        nhan("XUONG_XEM_DT", lay("XUONG_XEM_DT"), phan_tich_dt, &mut c.dt, &mut cb);
        nhan("XUONG_XEM_GIAY", lay("XUONG_XEM_GIAY"), phan_tich_giay, &mut c.giay, &mut cb);
        nhan("XUONG_XEM_GOC", lay("XUONG_XEM_GOC"), phan_tich_goc, &mut c.goc, &mut cb);
        nhan("XUONG_XEM_CO", lay("XUONG_XEM_CO"), phan_tich_co, &mut c.co, &mut cb);
        nhan("XUONG_XEM_THOAT_SAU", lay("XUONG_XEM_THOAT_SAU"), phan_tich_thoat_sau, &mut c.thoat_sau, &mut cb);
        nhan("XUONG_XEM_QUAY", lay("XUONG_XEM_QUAY"), phan_tich_quay, &mut c.quay, &mut cb);
        c.an_bang = lay("XUONG_XEM_AN_BANG").is_some_and(|s| phan_tich_co_bat(&s));
        c.an_cua_so = lay("XUONG_XEM_AN_CUA_SO").is_some_and(|s| phan_tich_co_bat(&s));
        // giữ đúng hành vi cũ: có biến (kể cả rỗng) là tắt vsync; CHUP rỗng = không chụp
        c.khong_vsync = lay("XUONG_XEM_KHONG_VSYNC").is_some();
        c.chup = lay("XUONG_XEM_CHUP").filter(|s| !s.is_empty()).map(PathBuf::from);
        (c, cb)
    }

    /// Đọc biến môi trường thật của tiến trình và in cảnh báo ra stderr.
    pub fn tu_moi_truong() -> Self {
        let (c, cb) = Self::doc_tu(|ten| std::env::var_os(ten).map(|v| v.to_string_lossy().into_owned()));
        for dong in cb {
            eprintln!("{dong}");
        }
        c
    }

    /// Số khung cuối (đếm từ 1) nếu thời điểm thoát xác định theo khung: `<n>k`, hoặc giây khi đã có `dt`.
    pub fn khung_cuoi(&self) -> Option<u64> {
        match (self.thoat_sau?, self.dt) {
            (ThoatSau::Khung(n), _) => Some(n),
            (ThoatSau::Giay(g), Some(dt)) => Some(((g / dt) - 1e-4).ceil().max(1.0) as u64),
            (ThoatSau::Giay(_), None) => None,
        }
    }
}

/// Cấu hình của tiến trình, đọc (và cảnh báo) đúng một lần.
pub fn cau_hinh() -> &'static CauHinhChup {
    static C: OnceLock<CauHinhChup> = OnceLock::new();
    C.get_or_init(CauHinhChup::tu_moi_truong)
}
