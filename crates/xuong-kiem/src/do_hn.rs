//! KIEM-1.7 — đo hiệu năng (`do` là từ khoá Rust nên module tên `do_hn`).
//! Tiêu chuẩn pass KIEM-1.7: trung vị/p90 trên N lần; ghi JSON; trượt khi trung vị > 1,2× mốc
//! ([`crate::kieu::nguong::TI_LE_MOC`]).
//!
//! Quy ước số đo của một lần chạy (đơn vị luôn là **giây**):
//! - mặc định = thời gian tường từ lúc khởi chạy tiến trình tới lúc nó thoát;
//! - nếu stdout của lệnh có dòng `DO giay=<số>` thì dùng `<số>` (giây);
//! - nếu có dòng `DO ms=<số>` thì dùng `<số>/1000` (giây).
//!
//! Dòng `DO …` hợp lệ CUỐI CÙNG trong stdout thắng; dòng `DO` có số hỏng bị bỏ qua (về thời gian tường).
//! Cách này cho phép lệnh tự đo phần lõi, bỏ thời gian khởi động tiến trình.

use std::path::Path;
use std::process::Command;
use std::time::Instant;

use serde::Deserialize;

use crate::kieu::nguong::TI_LE_MOC;
use crate::kieu::{BaiDo, KetQuaDo, LoiKiem};

/// Hình TOML của file bài đo (chặn trường lạ).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TepTho {
    #[serde(default)]
    bai: Vec<BaiTho>,
}

/// Hình TOML của một `[[bai]]`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BaiTho {
    ten: String,
    lenh: Vec<String>,
    #[serde(default = "mac_dinh_khoi_dong")]
    khoi_dong: u32,
    #[serde(default = "mac_dinh_so_lan")]
    so_lan: u32,
    moc: Option<f64>,
    thu_muc: Option<String>,
}

fn mac_dinh_khoi_dong() -> u32 {
    1
}

fn mac_dinh_so_lan() -> u32 {
    5
}

fn sai(duong: &Path, mo_ta: String) -> LoiKiem {
    LoiKiem::DinhDang { nguon: duong.display().to_string(), mo_ta }
}

/// KIEM-1.7: đọc file bài đo `xuong/kiem/do/<mien>.toml`: mỗi `[[bai]]` có `ten`, `lenh` (mảng chuỗi),
/// `khoi_dong` (mặc định 1), `so_lan` (mặc định 5), `moc` (giây, tuỳ chọn), `thu_muc` (tuỳ chọn).
/// Lỗi `DinhDang` khi: TOML hỏng, trường lạ, không có `[[bai]]`, `ten` rỗng, `lenh` rỗng (hoặc chương
/// trình rỗng), `so_lan = 0`, `moc` không dương/không hữu hạn.
pub fn doc_tep(duong: &Path) -> Result<Vec<BaiDo>, LoiKiem> {
    let chu = std::fs::read_to_string(duong).map_err(|loi| LoiKiem::Io { duong: duong.to_path_buf(), loi })?;
    let tep: TepTho = toml::from_str(&chu).map_err(|e| sai(duong, e.to_string()))?;
    if tep.bai.is_empty() {
        return Err(sai(duong, "không có [[bai]] nào".into()));
    }
    let mut ds = Vec::with_capacity(tep.bai.len());
    for b in tep.bai {
        if b.ten.trim().is_empty() {
            return Err(sai(duong, "bài có `ten` rỗng".into()));
        }
        if b.lenh.first().map_or(true, |c| c.trim().is_empty()) {
            return Err(sai(duong, format!("bài '{}': `lenh` rỗng", b.ten)));
        }
        if b.so_lan == 0 {
            return Err(sai(duong, format!("bài '{}': `so_lan` phải ≥ 1", b.ten)));
        }
        if let Some(m) = b.moc.filter(|m| !(m.is_finite() && *m > 0.0)) {
            return Err(sai(duong, format!("bài '{}': `moc` = {m} phải là số dương", b.ten)));
        }
        ds.push(BaiDo { ten: b.ten, lenh: b.lenh, khoi_dong: b.khoi_dong, so_lan: b.so_lan, moc: b.moc, thu_muc: b.thu_muc });
    }
    Ok(ds)
}

/// Tìm số đo tự báo trong stdout theo quy ước đầu module (đổi ra giây).
fn so_tu_bao(stdout: &str) -> Option<f64> {
    let mut kq = None;
    for dong in stdout.lines() {
        let Some(sau) = dong.trim().strip_prefix("DO ") else { continue };
        let sau = sau.trim();
        let (gia, chia) = if let Some(v) = sau.strip_prefix("giay=") {
            (v, 1.0)
        } else if let Some(v) = sau.strip_prefix("ms=") {
            (v, 1000.0)
        } else {
            continue;
        };
        if let Ok(x) = gia.trim().parse::<f64>() {
            if x.is_finite() {
                kq = Some(x / chia);
            }
        }
    }
    kq
}

/// Chạy lệnh một lần, trả số đo (giây). Không chạy được / mã thoát ≠ 0 → `ChayLenh`.
fn chay_mot_lan(bai: &BaiDo, thu_muc: &Path) -> Result<f64, LoiKiem> {
    let bat_dau = Instant::now();
    let ra = Command::new(&bai.lenh[0])
        .args(&bai.lenh[1..])
        .current_dir(thu_muc)
        .output()
        .map_err(|e| LoiKiem::ChayLenh(format!("bài '{}': {:?}: {e}", bai.ten, bai.lenh)))?;
    let tuong = bat_dau.elapsed().as_secs_f64();
    if !ra.status.success() {
        let loi = String::from_utf8_lossy(&ra.stderr);
        let duoi: String = loi.trim().chars().rev().take(300).collect::<Vec<_>>().into_iter().rev().collect();
        return Err(LoiKiem::ChayLenh(format!("bài '{}': {:?} thoát {}: {duoi}", bai.ten, bai.lenh, ra.status)));
    }
    Ok(so_tu_bao(&String::from_utf8_lossy(&ra.stdout)).unwrap_or(tuong))
}

/// KIEM-1.7: chạy `khoi_dong` lần làm nóng (bỏ) rồi `so_lan` lần đo (giây, xem quy ước đầu module)
/// trong `goc`/`thu_muc` (thiếu `thu_muc` = `goc`). Lệnh chạy thẳng, không qua shell.
/// Lệnh không chạy được hoặc thoát ≠ 0 (kể cả lúc làm nóng) → `LoiKiem::ChayLenh`.
/// `so_lan = 0` hoặc `lenh` rỗng → `LoiKiem::ThamSo`.
pub fn do_lenh(bai: &BaiDo, goc: &Path) -> Result<KetQuaDo, LoiKiem> {
    if bai.so_lan == 0 {
        return Err(LoiKiem::ThamSo(format!("bài '{}': so_lan = 0", bai.ten)));
    }
    if bai.lenh.is_empty() {
        return Err(LoiKiem::ThamSo(format!("bài '{}': lenh rỗng", bai.ten)));
    }
    let thu_muc = match &bai.thu_muc {
        Some(t) => goc.join(t),
        None => goc.to_path_buf(),
    };
    for _ in 0..bai.khoi_dong {
        chay_mot_lan(bai, &thu_muc)?;
    }
    let mut mau = Vec::with_capacity(bai.so_lan as usize);
    for _ in 0..bai.so_lan {
        mau.push(chay_mot_lan(bai, &thu_muc)?);
    }
    let (trung_vi, p90) = thong_ke(&mau);
    Ok(KetQuaDo { trung_vi, p90, so_lan: bai.so_lan, moc: bai.moc, dat: dat_moc(trung_vi, bai.moc) })
}

/// KIEM-1.7: (trung vị, p90) của dãy số (không cần đã sắp). Rỗng → (NaN, NaN), không panic.
/// Sắp tăng dần (`f64::total_cmp`) thành x₁ ≤ … ≤ xₙ, rồi:
/// - trung vị: n lẻ → x₍ₙ₊₁₎/₂; n chẵn → (xₙ/₂ + xₙ/₂₊₁) / 2;
/// - p90 = x_k với k = ⌈0,9·n⌉ (hạng gần nhất, đếm từ 1; k tối thiểu 1). Vd n = 5 → k = 5, n = 10 → k = 9.
pub fn thong_ke(mau: &[f64]) -> (f64, f64) {
    if mau.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let mut s = mau.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    let trung_vi = if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 };
    // ⌈0,9·n⌉ tính bằng số nguyên: ⌈9n/10⌉ = (9n + 9) / 10, tránh sai số dấu phẩy động.
    let k = ((9 * n + 9) / 10).max(1);
    (trung_vi, s[k - 1])
}

/// KIEM-1.7: đạt khi không có mốc hoặc `trung_vi ≤ TI_LE_MOC × moc`. Trung vị NaN có mốc → trượt.
pub fn dat_moc(trung_vi: f64, moc: Option<f64>) -> bool {
    match moc {
        None => true,
        Some(m) => trung_vi <= TI_LE_MOC * m,
    }
}

/// KIEM-1.7: JSON một kết quả đo kèm tên bài: `{"ten":…, "trung_vi":…, "p90":…, "so_lan":…, "moc":…, "dat":…}`.
/// Thời gian theo giây; số không hữu hạn (NaN) và mốc thiếu ghi `null`.
pub fn json(ten: &str, kq: &KetQuaDo) -> String {
    serde_json::json!({
        "ten": ten,
        "trung_vi": kq.trung_vi,
        "p90": kq.p90,
        "so_lan": kq.so_lan,
        "moc": kq.moc,
        "dat": kq.dat,
    })
    .to_string()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn so_tu_bao_dong_cuoi_thang() {
        assert_eq!(so_tu_bao("a\nDO ms=12.5\n"), Some(0.0125));
        assert_eq!(so_tu_bao("DO giay=2\nDO giay=3\n"), Some(3.0));
        assert_eq!(so_tu_bao("DO ms=hong\nDO khac=1\n"), None);
    }
}
