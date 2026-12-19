//! Nâng tệp dự án phiên bản cũ lên phiên bản hiện tại (GD-4.2), làm trên JSON thô TRƯỚC khi serde đọc.
//!
//! Cơ chế: một chuỗi bước `buoc[i]` nâng v(i+1) → v(i+2). Tệp phiên bản `p` chạy lần lượt các bước
//! `buoc[p-1..]`; sau mỗi bước, cơ chế (không phải bước) ghi `phien_ban` = phiên bản mới, nên bước chỉ lo đổi
//! khoá/giá trị. Tệp mới hơn bản app (`p > dich`) → lỗi rõ "hãy cập nhật app"; thiếu/sai `phien_ban` → lỗi.
//!
//! Hiện app mới có phiên bản 1 (`PHIEN_BAN_DU_AN`) nên chuỗi bước thật RỖNG; đường nâng v1 → v2 được chứng minh
//! bằng một bước MẪU THỬ giả định trong `tests/nang_cap.rs`. Khi đổi định dạng: tăng `PHIEN_BAN_DU_AN` và THÊM
//! một hàm vào `BUOC_THAT` (không sửa bước cũ) — `const` dưới đây bắt quên.
use crate::kieu::{LoiApp, PHIEN_BAN_DU_AN};
use serde_json::{Map, Value};

/// Một bước nâng: sửa đối tượng gốc của tệp tại chỗ; lỗi = chuỗi mô tả (cơ chế thêm số phiên bản).
pub type BuocNangCap = fn(&mut Map<String, Value>) -> Result<(), String>;

/// Các bước thật của app (`BUOC_THAT[i]`: v(i+1) → v(i+2)).
pub const BUOC_THAT: &[BuocNangCap] = &[];

const _: () = assert!(BUOC_THAT.len() as u32 + 1 == PHIEN_BAN_DU_AN, "mỗi lần tăng phiên bản phải thêm 1 bước");

/// Bảng nâng: phiên bản đích + chuỗi bước (`buoc.len() == dich - 1`).
#[derive(Clone, Copy, Debug)]
pub struct BangNangCap<'a> {
    pub dich: u32,
    pub buoc: &'a [BuocNangCap],
}

impl BangNangCap<'static> {
    /// Bảng của app hiện tại.
    pub fn hien_tai() -> Self {
        BangNangCap { dich: PHIEN_BAN_DU_AN, buoc: BUOC_THAT }
    }
}

/// Nâng `json` lên phiên bản hiện tại của app.
pub fn nang_cap(json: Value) -> Result<Value, LoiApp> {
    nang_cap_theo(json, &BangNangCap::hien_tai())
}

/// Nâng `json` lên `bang.dich` theo chuỗi bước của `bang`.
pub fn nang_cap_theo(mut json: Value, bang: &BangNangCap) -> Result<Value, LoiApp> {
    if bang.buoc.len() as u64 + 1 != u64::from(bang.dich) {
        return Err(loi(format!("bảng nâng hỏng: đích {} cần {} bước, có {}", bang.dich, bang.dich.saturating_sub(1), bang.buoc.len())));
    }
    let goc = json.as_object_mut().ok_or_else(|| loi("tệp dự án phải là một đối tượng JSON".into()))?;
    let pb = phien_ban_cua(goc)?;
    if pb > bang.dich {
        return Err(loi(format!("phiên bản {pb} mới hơn bản app đọc được ({}): hãy cập nhật app", bang.dich)));
    }
    for (i, buoc) in bang.buoc.iter().enumerate().skip(pb as usize - 1) {
        let (tu, den) = (i as u32 + 1, i as u32 + 2);
        buoc(goc).map_err(|e| loi(format!("nâng phiên bản {tu} → {den}: {e}")))?;
        goc.insert("phien_ban".into(), Value::from(den));
    }
    Ok(json)
}

/// Đọc `phien_ban` (số nguyên ≥ 1).
pub fn phien_ban_cua(goc: &Map<String, Value>) -> Result<u32, LoiApp> {
    let v = goc.get("phien_ban").ok_or_else(|| loi("thiếu khoá phien_ban".into()))?;
    match v.as_u64() {
        Some(p) if p >= 1 => u32::try_from(p).map_err(|_| loi(format!("phiên bản {p} quá lớn: hãy cập nhật app"))),
        _ => Err(loi(format!("phien_ban phải là số nguyên ≥ 1, gặp {v}"))),
    }
}

fn loi(s: String) -> LoiApp {
    LoiApp::DinhDang(s)
}
