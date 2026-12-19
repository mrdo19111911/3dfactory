//! Đọc chuỗi TOML → `TepCong` / `BienBan` (KIEM-1.2: định dạng file là một phần interface).
//!
//! File cổng `xuong/kiem/cong/<mien>.toml`:
//! ```toml
//! [[cong]]
//! id = "KIEM-1.9"                 # = ID mục checklist
//! mo_ta = "4 cổng giả: 3 đạt 1 trượt"
//! lenh = ["cargo", "test", "-p", "xuong-kiem"]
//! doc = "ma_thoat"                # hoặc "DO <ten>" — lệnh in dòng `DO <ten>=<số>`
//! toi_da = 2.0                    # tuỳ chọn, chỉ dùng với "DO <ten>"
//! toi_thieu = 0.5                 # tuỳ chọn
//! qua_gio_giay = 600              # tuỳ chọn, mặc định 600
//! tang = "cham"                   # tuỳ chọn (KIEM-4.2): "nhanh" (mặc định) hoặc "cham"
//! thu_muc = "crates/xuong-kiem"   # tuỳ chọn, tương đối với gốc `xuong/`
//! ten = "clippy"                  # tuỳ chọn: nhiều [[cong]] cùng `id` được phép nếu khác `ten` (khoá = (id, ten))
//! env = { XUONG_VANG_BAT_BUOC = "1", PYTHONPATH = "{goc}/.." }   # tuỳ chọn; `{goc}` = thư mục gốc `xuong/`
//! ```

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::kieu::{BienBan, CachDoc, Cong, KetLuan, LoiKiem, Tang, TepCong};

/// Hạn giờ mặc định khi `[[cong]]` không ghi `qua_gio_giay`.
pub const QUA_GIO_MAC_DINH: u32 = 600;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TepTho {
    #[serde(default)]
    cong: Vec<CongTho>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CongTho {
    id: String,
    #[serde(default)]
    ten: String,
    #[serde(default)]
    mo_ta: String,
    #[serde(default)]
    env: BTreeMap<String, String>,
    lenh: Vec<String>,
    doc: String,
    toi_da: Option<f64>,
    toi_thieu: Option<f64>,
    qua_gio_giay: Option<u32>,
    thu_muc: Option<String>,
    tang: Option<String>,
}

fn sai(nguon: &str, mo_ta: impl Into<String>) -> LoiKiem {
    LoiKiem::DinhDang { nguon: nguon.to_string(), mo_ta: mo_ta.into() }
}

/// Đọc ô `doc`: `"ma_thoat"` hoặc `"DO <ten>"` (tên khác rỗng, không có dấu cách).
pub fn cach_doc(doc: &str, toi_da: Option<f64>, toi_thieu: Option<f64>) -> Result<CachDoc, String> {
    let doc = doc.trim();
    if doc == "ma_thoat" {
        if toi_da.is_some() || toi_thieu.is_some() {
            return Err("doc = \"ma_thoat\" không dùng toi_da/toi_thieu".into());
        }
        return Ok(CachDoc::MaThoat);
    }
    match doc.strip_prefix("DO ") {
        Some(ten) if !ten.trim().is_empty() && !ten.trim().contains(' ') => {
            Ok(CachDoc::DoSo { ten: ten.trim().to_string(), toi_da, toi_thieu })
        }
        _ => Err(format!("doc = \"{doc}\": cần \"ma_thoat\" hoặc \"DO <ten>\"")),
    }
}

/// Chuỗi TOML của một file cổng → `TepCong` (miền do người gọi đưa, thường = tên file).
/// Lỗi: cú pháp, thiếu `id`/`lenh`/`doc`, `lenh` rỗng, `doc` sai, trùng (`id`, `ten`).
pub fn tep_cong(chuoi: &str, mien: &str) -> Result<TepCong, LoiKiem> {
    let nguon = format!("{mien}.toml");
    let tho: TepTho = toml::from_str(chuoi).map_err(|e| sai(&nguon, e.to_string()))?;
    let mut cong = Vec::with_capacity(tho.cong.len());
    for c in tho.cong {
        if c.lenh.is_empty() {
            return Err(sai(&nguon, format!("cổng {}: lenh rỗng", c.id)));
        }
        if cong.iter().any(|x: &Cong| x.id == c.id && x.ten == c.ten) {
            let ten = if c.ten.is_empty() { String::new() } else { format!(" (ten = \"{}\")", c.ten) };
            return Err(sai(&nguon, format!("trùng id {}{ten}", c.id)));
        }
        let doc = cach_doc(&c.doc, c.toi_da, c.toi_thieu).map_err(|m| sai(&nguon, format!("cổng {}: {m}", c.id)))?;
        let tang = match c.tang.as_deref() {
            None => Tang::Nhanh,
            Some(t) => Tang::tu_chuoi(t).ok_or_else(|| sai(&nguon, format!("cổng {}: tang = \"{t}\": cần \"nhanh\" hoặc \"cham\"", c.id)))?,
        };
        cong.push(Cong {
            id: c.id,
            ten: c.ten,
            mo_ta: c.mo_ta,
            lenh: c.lenh,
            doc,
            qua_gio_giay: c.qua_gio_giay.unwrap_or(QUA_GIO_MAC_DINH),
            thu_muc: c.thu_muc,
            env: c.env.into_iter().collect(),
            tang,
        });
    }
    Ok(TepCong { mien: mien.to_string(), cong })
}

fn gia_tri_thanh_chuoi(v: Option<&toml::Value>, noi: &str) -> String {
    match v {
        None => String::new(),
        Some(toml::Value::String(s)) => s.clone(),
        Some(toml::Value::Array(a)) if a.iter().all(|x| x.is_str()) => {
            a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(noi)
        }
        Some(khac) => khac.to_string(),
    }
}

/// Chuỗi TOML của một biên bản → `BienBan`. Đọc khoan dung: trường lạ bị bỏ qua, `so_do`/`ly_do`/`ngay`/`nguoi_kiem`
/// có kiểu TOML nào cũng nhận (đổi thành chuỗi); thiếu `id` thì lấy tên file không đuôi (`nguon`).
/// Chỉ `ket_luan` bắt buộc và phải là `"dat"`, `"truot"` hoặc `"khong_dat"`.
pub fn bien_ban(chuoi: &str, nguon: &str) -> Result<BienBan, LoiKiem> {
    let t: toml::Table = toml::from_str(chuoi).map_err(|e| sai(nguon, e.to_string()))?;
    let ket_luan = match t.get("ket_luan") {
        Some(toml::Value::String(k)) => match k.trim() {
            "dat" => KetLuan::Dat,
            "truot" => KetLuan::Truot,
            "khong_dat" => KetLuan::KhongDat,
            k => return Err(sai(nguon, format!("ket_luan = \"{k}\": cần \"dat\", \"truot\" hoặc \"khong_dat\""))),
        },
        Some(_) => return Err(sai(nguon, "ket_luan không phải chuỗi")),
        None => return Err(sai(nguon, "thiếu ket_luan")),
    };
    let id = match t.get("id") {
        Some(toml::Value::String(i)) if !i.trim().is_empty() => i.trim().to_string(),
        _ => nguon.strip_suffix(".toml").unwrap_or(nguon).to_string(),
    };
    Ok(BienBan {
        id,
        ket_luan,
        so_do: gia_tri_thanh_chuoi(t.get("so_do"), ", "),
        ly_do: gia_tri_thanh_chuoi(t.get("ly_do"), "; "),
        ngay: gia_tri_thanh_chuoi(t.get("ngay"), ", "),
        nguoi_kiem: gia_tri_thanh_chuoi(t.get("nguoi_kiem"), ", "),
    })
}
