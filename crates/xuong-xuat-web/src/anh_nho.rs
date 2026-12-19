//! XUAT-5.4 (phần 2) — thu nhỏ ảnh để cạnh dài ≤ `TuyChonWeb::anh_canh_toi_da`.
//! Pass (07 mục 5): ảnh ≤ 2048 cạnh.
//!
//! Kích thước đọc thẳng từ đầu tệp (IHDR của PNG, SOF của JPEG) nên ảnh đã đủ nhỏ KHÔNG bị giải mã lại.
//! Ảnh lớn: thô → `mip::thu_nho` (lọc hộp theo diện tích) → PNG; PNG → giải mã → thu → PNG; JPEG lớn → GIỮ
//! NGUYÊN + cảnh báo (`xuong-anh` chưa giải mã JPEG; không làm hỏng cả lần xuất).

use crate::kieu::LoiXuat;
use xuong_anh::{mip, png};
use xuong_kieu::kieu::Anh;

const CHU_KY_PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

fn doc_u32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

/// (rộng, cao) của PNG từ khối IHDR (byte 16..24).
fn co_png(b: &[u8]) -> Option<(u32, u32)> {
    (b.get(..8)? == CHU_KY_PNG).then_some(())?;
    Some((doc_u32(b, 16)?, doc_u32(b, 20)?))
}

/// (rộng, cao) của JPEG: duyệt các marker tới khối SOFn (C0..CF trừ C4, C8, CC).
fn co_jpeg(b: &[u8]) -> Option<(u32, u32)> {
    if b.get(..2)? != [0xFF, 0xD8] {
        return None;
    }
    let mut o = 2;
    while o + 4 <= b.len() {
        if b[o] != 0xFF {
            return None;
        }
        let m = b[o + 1];
        if m == 0xFF {
            o += 1; // byte đệm
            continue;
        }
        if (0xC0..=0xCF).contains(&m) && !matches!(m, 0xC4 | 0xC8 | 0xCC) {
            let (cao, rong) = (b.get(o + 5..o + 7)?, b.get(o + 7..o + 9)?);
            return Some((u16::from_be_bytes(rong.try_into().ok()?) as u32, u16::from_be_bytes(cao.try_into().ok()?) as u32));
        }
        o += 2 + u16::from_be_bytes(b.get(o + 2..o + 4)?.try_into().ok()?) as usize;
    }
    None
}

/// Kích thước ảnh mà không giải mã; None nếu không đọc được.
fn co_anh(a: &Anh) -> Option<(u32, u32)> {
    match a {
        Anh::Tho(t) => Some((t.rong, t.cao)),
        Anh::Ma { byte, mime } if mime == "image/png" => co_png(byte),
        Anh::Ma { byte, .. } => co_jpeg(byte),
    }
}

fn loi(e: impl std::fmt::Display) -> LoiXuat {
    LoiXuat::DauVaoSai(format!("thu ảnh: {e}"))
}

/// Thu một ảnh: cạnh dài ≤ `canh_toi_da` → trả bản sao NGUYÊN (không giải mã lại, `false`); lớn hơn → thu nhỏ
/// và mã hoá lại PNG (`true`). Ảnh JPEG lớn chưa giải mã được → giữ nguyên (`false`); xem `khong_thu_duoc`.
pub fn thu_anh(anh: &Anh, canh_toi_da: u32) -> Result<(Anh, bool), LoiXuat> {
    if canh_toi_da == 0 {
        return Err(loi("canh_toi_da = 0"));
    }
    if co_anh(anh).is_some_and(|(r, c)| r.max(c) <= canh_toi_da) {
        return Ok((anh.clone(), false));
    }
    let nho = match anh {
        Anh::Tho(t) => mip::thu_nho(t, canh_toi_da),
        Anh::Ma { .. } if khong_thu_duoc(anh, canh_toi_da) => return Ok((anh.clone(), false)),
        _ => {
            let tho = png::ra_rgba8(anh).map_err(loi)?;
            if tho.rong.max(tho.cao) <= canh_toi_da {
                return Ok((anh.clone(), false));
            }
            mip::thu_nho(&tho, canh_toi_da)
        }
    };
    Ok((png::thanh_png(&nho).map_err(loi)?, true))
}

/// Ảnh mã hoá KHÔNG phải PNG (JPEG...) mà cạnh dài > `canh_toi_da` hoặc không đọc được cỡ: chưa có bộ giải
/// mã nên không thu được (`thu_anh` giữ nguyên).
pub fn khong_thu_duoc(anh: &Anh, canh_toi_da: u32) -> bool {
    match anh {
        Anh::Ma { mime, .. } if mime != "image/png" => co_anh(anh).is_none_or(|(r, c)| r.max(c) > canh_toi_da),
        _ => false,
    }
}

/// Thu mọi ảnh (giữ thứ tự để `MoTaVatLieu::anh_*` vẫn đúng); trả (ảnh mới, số ảnh đã thu, cảnh báo cho
/// từng ảnh không thu được).
pub fn thu_tat_ca(anh: &[Anh], canh_toi_da: u32) -> Result<(Vec<Anh>, u32, Vec<String>), LoiXuat> {
    let mut ra = Vec::with_capacity(anh.len());
    let (mut so, mut canh_bao) = (0, Vec::new());
    for (i, a) in anh.iter().enumerate() {
        let (moi, thu) = thu_anh(a, canh_toi_da).map_err(|e| LoiXuat::DauVaoSai(format!("ảnh {i}: {e}")))?;
        if khong_thu_duoc(a, canh_toi_da) {
            let kich = co_anh(a).map_or("không rõ cỡ".to_string(), |(r, c)| format!("{r}x{c}"));
            canh_bao.push(format!("ảnh {i}: JPEG {kich} > {canh_toi_da} nhưng chưa có bộ giải mã JPEG, giữ nguyên"));
        }
        so += thu as u32;
        ra.push(moi);
    }
    Ok((ra, so, canh_bao))
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::anh_gia;

    #[test]
    fn thu_nho_va_giu_nguyen() {
        let a = anh_gia(64, 32);
        let (nho, da_thu) = thu_anh(&a, 16).unwrap();
        assert!(da_thu);
        assert_eq!(co_anh(&nho), Some((16, 8)));
        assert_eq!(thu_anh(&a, 64).unwrap(), (a.clone(), false));
        let (v, so, cb) = thu_tat_ca(&[a.clone(), nho], 16).unwrap();
        assert_eq!((v.len(), so, cb.len()), (2, 1, 0));
        assert!(thu_anh(&a, 0).is_err());
    }
}
