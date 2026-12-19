//! Dạng tệp của `DoLot` (bảng không có serde), dùng ở `DuAn`: `#[serde(default, with = "…DoLotTep")]`; trường thiếu = mặc định.
use serde::{Deserialize, Serialize};
use xuong_bang::kieu::DoLot;

#[derive(Serialize, Deserialize)]
#[serde(remote = "DoLot", default = "DoLot::default")]
pub struct DoLotTep {
    mac: bool,
    mau: [f32; 3],
}
