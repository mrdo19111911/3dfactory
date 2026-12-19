//! Nạp nóng shader: nguồn WGSL đi qua THAM SỐ (`NguonShader`), không đọc tệp, không đọc biến môi trường.
//! Lần dựng đầu luôn dùng bản nhúng; `BoVe::dung_lai_shader` dựng lại đủ 6 ống vật liệu + nền/sàn bằng nguồn
//! đưa vào, mọi lời tạo shader/ống nằm trong error scope (`bat_loi`) → nguồn hỏng = `Err`, ống cũ giữ nguyên.

use std::collections::BTreeMap;

use crate::bang_vl::{MoTaVl, DON};

/// Tên (không đuôi) 12 tệp shader nạp nóng được (3 tệp `den_*` là đoạn đèn của crate `xuong-anh-sang`).
pub const SHADER_NONG: [&str; 12] = ["da", "toc", "toc_soi", "vai", "mat", "don", "nen", "chung", "bong", "den_kieu", "den_ham", "den_toc"];

/// Nguồn WGSL thay cho bản nhúng: tên không đuôi → nội dung. Tên vắng mặt → dùng bản nhúng.
pub type NguonShader = BTreeMap<String, String>;

/// Nguồn nhúng của một tệp trong `SHADER_NONG` (tên không đuôi); tên khác → None.
pub fn nguon_nhung(ten: &str) -> Option<&'static str> {
    Some(match ten {
        "da" => crate::vl_da::MO_TA.wgsl,
        "toc" => crate::toc_the::MO_TA.wgsl,
        "toc_soi" => crate::vl_toc::MO_TA.wgsl,
        "vai" => crate::vl_vai::MO_TA.wgsl,
        "mat" => crate::vl_mat::MO_TA.wgsl,
        "don" => DON.wgsl,
        "nen" => include_str!("nen.wgsl"),
        "chung" => include_str!("chung.wgsl"),
        "bong" => include_str!("bong.wgsl"),
        "den_kieu" => xuong_anh_sang::WGSL_KIEU,
        "den_ham" => xuong_anh_sang::WGSL_HAM,
        "den_toc" => xuong_anh_sang::WGSL_TOC,
        _ => return None,
    })
}

/// Thay mỗi dòng đánh dấu `//#chen <tên>` (cả ký tự xuống dòng, `\n` hoặc `\r\n`) bằng nguồn tệp `<tên>` — đoạn đèn ở đúng vị trí cũ.
pub(crate) fn chen_den(nguon: &NguonShader, s: String) -> String {
    ["den_kieu", "den_ham", "den_toc"].iter().fold(s, |s, t| {
        let (d, can) = (format!("//#chen {t}"), lay(nguon, t));
        s.replace(&format!("{d}\r\n"), can).replace(&format!("{d}\n"), can)
    })
}

/// Tên tệp (không đuôi) chứa đoạn vật liệu của ống `m` (ống "toc_the" dùng `toc.wgsl`).
pub(crate) fn tep_vl(m: &MoTaVl) -> &'static str {
    match m.ten {
        "toc_the" | "toc_dac" | "toc_mep" => "toc",
        t => t,
    }
}

/// Nguồn của tệp `ten`: bản trong `nguon` nếu có, không thì bản nhúng (tên lạ → chuỗi rỗng).
pub(crate) fn lay<'a>(nguon: &'a NguonShader, ten: &str) -> &'a str {
    nguon.get(ten).map(String::as_str).or_else(|| nguon_nhung(ten)).unwrap_or("")
}

/// Tên các tệp trong `tep` mà `nguon` khác bản nhúng (để chỉ ra tệp gây lỗi); không tệp nào đổi → cả `tep`.
fn tep_nghi(nguon: &NguonShader, tep: &[&str]) -> String {
    let doi: Vec<String> = tep.iter().filter(|t| nguon.get(**t).is_some_and(|s| Some(s.as_str()) != nguon_nhung(t))).map(|t| format!("{t}.wgsl")).collect();
    if doi.is_empty() { tep.iter().map(|t| format!("{t}.wgsl")).collect::<Vec<_>>().join(", ") } else { doi.join(", ") }
}

/// Chạy `f` (tạo shader module + ống) trong error scope đủ ba loại (hết bộ nhớ, validation, nội bộ) ở luồng gọi.
/// Lỗi → `Err("<tệp nghi>: <thông điệp wgpu gọn một dòng>")`; lỗi đã bắt KHÔNG tới `on_uncaptured_error`.
pub(crate) fn bat_loi<T>(may: &wgpu::Device, nguon: &NguonShader, tep: &[&str], f: impl FnOnce() -> T) -> Result<T, String> {
    use wgpu::ErrorFilter::{Internal, OutOfMemory, Validation};
    let pham_vi = [may.push_error_scope(OutOfMemory), may.push_error_scope(Validation), may.push_error_scope(Internal)];
    let ra = f();
    // gỡ ngược thứ tự đã đẩy; giữ lỗi đầu tiên gặp
    let mut loi = None;
    for p in pham_vi.into_iter().rev() {
        if let Some(e) = pollster::block_on(p.pop()) {
            loi.get_or_insert(e);
        }
    }
    match loi {
        None => Ok(ra),
        Some(e) => {
            let dong: String = e.to_string().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect();
            Err(format!("{}: {dong}", tep_nghi(nguon, tep)))
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn chen_den_nhan_ca_lf_va_crlf() {
        let mut n = NguonShader::new();
        n.insert("den_kieu".into(), "K\n".into());
        let lf = chen_den(&n, "a\n//#chen den_kieu\nb\n".into());
        assert_eq!(lf, "a\nK\nb\n");
        let crlf = chen_den(&n, "a\r\n//#chen den_kieu\r\nb\r\n".into());
        assert_eq!(crlf, "a\r\nK\nb\r\n");
    }

    #[test]
    fn du_12_nguon_nhung_va_lay_uu_tien_nguon_dua_vao() {
        assert!(SHADER_NONG.iter().all(|t| nguon_nhung(t).is_some_and(|s| !s.is_empty())));
        assert_eq!(nguon_nhung("luoi"), None);
        assert_eq!(tep_vl(&crate::toc_the::MO_TA), "toc");
        let mut n = NguonShader::new();
        assert_eq!(lay(&n, "nen"), nguon_nhung("nen").unwrap());
        n.insert("nen".into(), "x".into());
        assert_eq!(lay(&n, "nen"), "x");
        assert_eq!(tep_nghi(&n, &["chung", "nen"]), "nen.wgsl");
    }
}
