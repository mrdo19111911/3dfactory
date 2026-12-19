//! KIEM-1.9 — đọc `xuong/kiem/cong/*.toml`, chạy từng cổng có hạn giờ, đọc `DO <ten>=<số>`.
//! Phần chạy lệnh có hạn giờ (giết cả cây tiến trình) nằm ở `cong_chay.rs`.
//! Chốt cách chấm:
//! - hết giờ → LUÔN `LoiChay` (kể cả lệnh đã in dòng `DO` hợp lệ trước khi bị giết);
//! - cổng `DO <ten>`: thiếu dòng `DO <ten>=<số>` → `LoiChay`; lệnh thoát mã ≠ 0 → `LoiChay` (ghi chú mã thoát);
//! - không có cổng nào để chạy (bộ lọc không khớp / thư mục trống) → cảnh báo, mã thoát 1 (xem `bang`).

use std::path::Path;
use std::time::Instant;

use crate::doc_toml;
use crate::kieu::{CachDoc, Cong, KetQuaCong, LocCong, LoiKiem, TepCong, TrangThai};

#[path = "cong_chay.rs"]
mod chay_lenh;
pub(crate) use chay_lenh::chay_lenh as chay_lenh_han;
#[path = "cong_phu.rs"]
mod phu;
pub use phu::{chuoi_nguong, duoi_stderr, env_da_thay, loc_tang};

/// KIEM-1.9: đọc một file cổng; miền = tên file không đuôi. Lỗi đọc → `LoiKiem::Io`, sai định dạng → `DinhDang`.
pub fn doc_tep(duong: &Path) -> Result<TepCong, LoiKiem> {
    let chuoi = std::fs::read_to_string(duong).map_err(|loi| LoiKiem::Io { duong: duong.to_path_buf(), loi })?;
    let mien = duong.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    doc_toml::tep_cong(&chuoi, &mien)
}

/// KIEM-1.9: đọc mọi `*.toml` trong thư mục (bỏ file bắt đầu bằng `_`), sắp theo tên miền.
/// Thư mục không có → `Ok(vec![])`.
pub fn doc_thu_muc(thu_muc: &Path) -> Result<Vec<TepCong>, LoiKiem> {
    if !thu_muc.is_dir() {
        return Ok(Vec::new());
    }
    let io = |loi| LoiKiem::Io { duong: thu_muc.to_path_buf(), loi };
    let mut tep = Vec::new();
    for muc in std::fs::read_dir(thu_muc).map_err(io)? {
        let p = muc.map_err(io)?.path();
        let ten = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let la_toml = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("toml"));
        if p.is_file() && la_toml && !ten.starts_with('_') {
            tep.push(doc_tep(&p)?);
        }
    }
    tep.sort_by(|a, b| a.mien.cmp(&b.mien));
    Ok(tep)
}

/// KIEM-1.9: tìm dòng cuối cùng dạng `DO <ten>=<số>` (bỏ khoảng trắng hai đầu) trong stdout; không có/không
/// phải số → `None`. Dòng cuối trùng tên quyết định: nếu nó không phải số hữu hạn thì trả `None`.
pub fn doc_so_do(dau_ra: &str, ten: &str) -> Option<f64> {
    let dong = dau_ra.lines().rev().find_map(|d| {
        let (k, v) = d.trim().strip_prefix("DO ")?.split_once('=')?;
        (k.trim() == ten).then_some(v)
    })?;
    dong.trim().parse::<f64>().ok().filter(|x| x.is_finite())
}

/// KIEM-1.9: chấm một cổng từ mã thoát (`None` = bị giết/hết giờ) và stdout → (trạng thái, số đo).
/// `MaThoat`: 0 → Dat, khác 0 → Truot, `None` → LoiChay. `DoSo`: mã thoát khác 0 hoặc `None` → LoiChay
/// (vẫn trả số đọc được để in); không có dòng DO → LoiChay; ngoài [toi_thieu, toi_da] → Truot; đúng biên = đạt.
pub fn danh_gia(cong: &Cong, ma_thoat: Option<i32>, dau_ra: &str) -> (TrangThai, Option<f64>) {
    match &cong.doc {
        CachDoc::MaThoat => match ma_thoat {
            None => (TrangThai::LoiChay, None),
            Some(0) => (TrangThai::Dat, None),
            Some(_) => (TrangThai::Truot, None),
        },
        CachDoc::DoSo { ten, toi_da, toi_thieu } => {
            let so = doc_so_do(dau_ra, ten);
            match so {
                _ if ma_thoat != Some(0) => (TrangThai::LoiChay, so),
                None => (TrangThai::LoiChay, None),
                Some(x) => {
                    let dat = toi_da.is_none_or(|m| x <= m) && toi_thieu.is_none_or(|m| x >= m);
                    (if dat { TrangThai::Dat } else { TrangThai::Truot }, so)
                }
            }
        }
    }
}

/// Ghi chú cho một cổng đã chạy xong (rỗng khi không có gì đáng nói).
fn ghi_chu(cong: &Cong, het_gio: bool, ma: Option<i32>, so: Option<f64>) -> String {
    match (&cong.doc, ma) {
        _ if het_gio => format!("hết giờ ({} s), đã giết tiến trình", cong.qua_gio_giay),
        (_, None) => "tiến trình bị dừng, không có mã thoát".into(),
        (CachDoc::DoSo { .. }, Some(m)) if m != 0 => format!("lệnh đo thoát mã {m} (không chấm đạt)"),
        (CachDoc::DoSo { ten, .. }, _) if so.is_none() => format!("không thấy dòng 'DO {ten}=<số>' trong đầu ra"),
        (_, Some(m)) if m != 0 => format!("mã thoát {m}"),
        _ => String::new(),
    }
}

/// KIEM-1.9: chạy một cổng trong `goc` (hoặc `goc/thu_muc`), đo giây, có hạn `qua_gio_giay`
/// (hết giờ → giết tiến trình, `LoiChay`, ghi chú "hết giờ"). Không chạy được lệnh → `LoiChay`. Không panic.
pub fn chay(cong: &Cong, goc: &Path) -> KetQuaCong {
    let mut kq = KetQuaCong {
        id: cong.id.clone(),
        ten: cong.ten.clone(),
        mien: String::new(),
        trang_thai: TrangThai::LoiChay,
        do_duoc: None,
        nguong: chuoi_nguong(cong),
        giay: 0.0,
        ghi_chu: String::new(),
        ma_thoat: None,
        stderr_cuoi: String::new(),
        stdout_cuoi: String::new(),
        tang: cong.tang,
    };
    let thu_muc = cong.thu_muc.as_ref().map_or_else(|| goc.to_path_buf(), |t| goc.join(t));
    if cong.lenh.is_empty() || !thu_muc.is_dir() {
        kq.ghi_chu = format!("lệnh rỗng hoặc không có thư mục '{}'", thu_muc.display());
        return kq;
    }
    let bat_dau = Instant::now();
    let env = env_da_thay(&cong.env, goc);
    let ket = chay_lenh::chay_lenh(&cong.lenh, &thu_muc, cong.qua_gio_giay, &env);
    kq.giay = bat_dau.elapsed().as_secs_f64();
    let da = match ket {
        Ok(x) => x,
        Err(m) => {
            kq.ghi_chu = m;
            return kq;
        }
    };
    let (tt, so) = danh_gia(cong, da.ma, &da.dau_ra);
    // Hết giờ luôn là lỗi chạy, dù lệnh đã kịp in số đo.
    kq.trang_thai = if da.het_gio { TrangThai::LoiChay } else { tt };
    kq.do_duoc = so;
    kq.ma_thoat = da.ma;
    if kq.trang_thai != TrangThai::Dat {
        kq.stderr_cuoi = duoi_stderr(&da.loi_ra);
        kq.stdout_cuoi = duoi_stderr(&da.chuan_ra); // panic của `cargo test` nằm ở stdout
    }
    kq.ghi_chu = ghi_chu(cong, da.het_gio, da.ma, so);
    kq
}

/// Cổng có khớp bộ lọc không (miền đúng tên; mục đúng ID, hoặc tiền tố kết thúc bằng `.`/`-`).
fn khop(mien: &str, id: &str, loc: &LocCong) -> bool {
    let mien_ok = loc.mien.as_deref().is_none_or(|m| m == mien);
    let muc_ok = loc.muc.as_deref().is_none_or(|m| {
        if m.ends_with('.') || m.ends_with('-') { id.starts_with(m) } else { id == m }
    });
    mien_ok && muc_ok
}

/// KIEM-1.9: chạy mọi cổng khớp `loc` (miền đúng tên; mục đúng ID hoặc theo tiền tố), điền `mien`.
/// Cổng bị lọc không có trong kết quả. Không cổng nào khớp → in cảnh báo ra stderr (bảng/mã thoát do `bang`).
pub fn chay_tat_ca(tep: &[TepCong], loc: &LocCong, goc: &Path) -> Vec<KetQuaCong> {
    let mut ra = Vec::new();
    for t in tep {
        for c in t.cong.iter().filter(|c| khop(&t.mien, &c.id, loc)) {
            let mut kq = chay(c, goc);
            kq.mien = t.mien.clone();
            ra.push(kq);
        }
    }
    if ra.is_empty() {
        let tong: usize = tep.iter().map(|t| t.cong.len()).sum();
        eprintln!(
            "xuong-kiem: CẢNH BÁO: 0 cổng được chạy (có {tong} cổng trong {} file; lọc miền={:?}, mục={:?})",
            tep.len(),
            loc.mien,
            loc.muc
        );
    }
    ra
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn doc_so_lay_dong_cuoi_va_loc_muc() {
        assert_eq!(doc_so_do("DO x=1\r\n  DO x = 2.5 \r\nDO y=9\n", "x"), Some(2.5));
        assert_eq!(doc_so_do("DO x=abc", "x"), None);
        assert_eq!(doc_so_do("DO xx=1", "x"), None);
        let loc = |muc: &str| LocCong { mien: None, muc: Some(muc.into()) };
        assert!(khop("kiem", "KIEM-1.9", &loc("KIEM-1.")) && khop("kiem", "KIEM-1.9", &loc("KIEM-1.9")));
        assert!(!khop("kiem", "KIEM-1.10", &loc("KIEM-1.1")) && !khop("kiem", "KIEM-1.9", &loc("KIEM")));
    }
}
