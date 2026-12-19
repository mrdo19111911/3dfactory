//! Cài đặt theo tầng của dự án (GD-7.3 cách gắn da, GD-7.5 mô phỏng vải), lưu trong `DuAn::cai_dat` có kiểu rõ ràng.
//! Đổi bằng `Lenh::DatCachGanDa` / `Lenh::BatMoPhongVai` (mỗi lệnh một bước hoàn tác; `ApMau` không đụng tới).
//!
//! Tệp: `"cai_dat": { "cach_gan": "lbs" | "dqs" | "cor", "mo_phong_vai": bool }`. Vắng cả khối hoặc từng ô = mặc
//! định (LBS, tắt) để tệp cũ vẫn mở được; giá trị LẠ (vd `"cach_gan": "xyz"`) → lỗi định dạng, KHÔNG im lặng về LBS.
//! Di trú một chiều tệp cũ: khoá `@da.cach_gan` (0/1/2) và `@vai.mo_phong` (0/1) trong bảng `than` được chuyển sang
//! đây khi mở (xoá khỏi `than`); giá trị không hợp lệ → `LoiApp::DinhDang`. Ô đã có trong `cai_dat` thì thắng khoá cũ.
use crate::kieu::LoiApp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use xuong_bang::kieu::CachGanDa;

/// Khoá cũ của cách gắn da trong `than` (chỉ còn dùng để di trú tệp cũ).
const KHOA_CU_CACH_GAN: &str = "@da.cach_gan";
/// Khoá cũ của mô phỏng vải trong `than` (chỉ còn dùng để di trú tệp cũ).
const KHOA_CU_MO_PHONG: &str = "@vai.mo_phong";

/// Cài đặt tầng của dự án.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CaiDatTang {
    #[serde(with = "dang_cach_gan")]
    pub cach_gan: CachGanDa,
    pub mo_phong_vai: bool,
}

/// Dạng chữ của `CachGanDa` trong tệp (`bang` không có serde nên đổi tay; chữ lạ → lỗi).
mod dang_cach_gan {
    use super::CachGanDa;
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(c: &CachGanDa, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(match c {
            CachGanDa::Lbs => "lbs",
            CachGanDa::Dqs => "dqs",
            CachGanDa::Cor => "cor",
        })
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<CachGanDa, D::Error> {
        match String::deserialize(d)?.as_str() {
            "lbs" => Ok(CachGanDa::Lbs),
            "dqs" => Ok(CachGanDa::Dqs),
            "cor" => Ok(CachGanDa::Cor),
            khac => Err(D::Error::custom(format!("cách gắn da lạ \"{khac}\" (chỉ lbs | dqs | cor)"))),
        }
    }
}

/// Di trú một chiều khoá cũ `@…` trong `than` (JSON thô) sang `cai_dat`. Gọi trước khi đọc kiểu.
pub fn di_tru_khoa_cu(tho: &mut Value) -> Result<(), LoiApp> {
    let Some(obj) = tho.as_object_mut() else { return Ok(()) };
    // `cai_dat` chỉ nhận ĐỐI TƯỢNG (serde sẽ nuốt cả mảng `[]` / `["dqs", true]` như thể thứ tự trường).
    if let Some(c) = obj.get("cai_dat").filter(|c| !c.is_object()) {
        return Err(LoiApp::DinhDang(format!("cai_dat = {c}: phải là một đối tượng {{\"cach_gan\": …, \"mo_phong_vai\": …}}")));
    }
    let lay = |obj: &mut serde_json::Map<String, Value>, khoa: &str| {
        obj.get_mut("than").and_then(Value::as_object_mut).and_then(|t| t.remove(khoa))
    };
    let cach = lay(obj, KHOA_CU_CACH_GAN);
    let mo_phong = lay(obj, KHOA_CU_MO_PHONG);
    if cach.is_none() && mo_phong.is_none() {
        return Ok(());
    }
    let loi = |k: &str, v: &Value, can: &str| LoiApp::DinhDang(format!("than.{k} = {v}: không hợp lệ ({can})"));
    let mut moi = serde_json::Map::new();
    if let Some(v) = cach {
        let ten = match v.as_f64() {
            Some(x) if x == 0.0 => "lbs",
            Some(x) if x == 1.0 => "dqs",
            Some(x) if x == 2.0 => "cor",
            _ => return Err(loi(KHOA_CU_CACH_GAN, &v, "chỉ 0 = LBS, 1 = DQS, 2 = CoR")),
        };
        moi.insert("cach_gan".into(), ten.into());
    }
    if let Some(v) = mo_phong {
        match v.as_f64() {
            Some(x) if x == 0.0 || x == 1.0 => moi.insert("mo_phong_vai".into(), (x == 1.0).into()),
            _ => return Err(loi(KHOA_CU_MO_PHONG, &v, "chỉ 0 = tắt, 1 = bật")),
        };
    }
    let cai = obj.entry("cai_dat").or_insert_with(|| Value::Object(Default::default()));
    if let Some(c) = cai.as_object_mut() {
        for (k, v) in moi {
            c.entry(k).or_insert(v); // ô đã có trong cai_dat thắng khoá cũ
        }
    }
    Ok(())
}
