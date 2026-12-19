//! Dạng tệp của `DuAn::tach` (`NguongTach` ở crate bang không có serde): `#[serde(default, skip_serializing_if = "Option::is_none",
//! with = "crate::tach_tep")]`. `None` không ghi khoá; ngưỡng đọc ra mà không `hop_le()` coi như `None` (không làm hỏng việc mở tệp).
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use xuong_bang::kieu::NguongTach;

#[derive(Serialize, Deserialize)]
#[serde(remote = "NguongTach")]
struct NguongTachTep {
    canh_mm: f32,
    goc_do: f32,
}

#[derive(Serialize, Deserialize)]
struct Boc(#[serde(with = "NguongTachTep")] NguongTach);

pub fn serialize<S: Serializer>(v: &Option<NguongTach>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        Some(n) => Boc(*n).serialize(s),
        None => s.serialize_none(),
    }
}

pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<NguongTach>, D::Error> {
    Ok(Option::<Boc>::deserialize(d)?.map(|b| b.0).filter(NguongTach::hop_le))
}
