//! Kiểu của một LUỒNG: danh sách bước, bước sau dùng file ra của bước trước.
//!
//! File luồng viết bằng TOML:
//!
//! ```toml
//! ten = "ghe_co_anh"
//!
//! [[buoc]]
//! id = "hinh"
//! dung = "sculta.eval"            # plugin.lenh
//! ra = { mesh = "ghe.glb" }       # cổng ra → tên file (đặt trong thư mục kết quả của luồng)
//! tham_so = { code = "ghe = box(0.4, 0.4, 0.45)" }
//!
//! [[buoc]]
//! id = "anh"
//! dung = "jolteon.render"
//! vao = { mesh = "${hinh.mesh}" } # ${id.cong} = file ra của bước khác; không có ${} = đường dẫn file có sẵn
//! ra = { anh = "ghe.png" }
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buoc {
    /// tên bước, duy nhất trong luồng (a-z, 0-9, _)
    pub id: String,
    /// "plugin.lenh"
    pub dung: String,
    #[serde(default)]
    pub vao: BTreeMap<String, String>,
    #[serde(default)]
    pub ra: BTreeMap<String, String>,
    /// giá trị có thể chứa ${ten} lấy từ `Luong::bien`
    #[serde(default)]
    pub tham_so: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Luong {
    pub ten: String,
    #[serde(default)]
    pub mo_ta: String,
    /// biến dùng chung, thay vào `${ten}` trong `tham_so` (dòng lệnh có thể ghi đè)
    #[serde(default)]
    pub bien: BTreeMap<String, String>,
    #[serde(default)]
    pub buoc: Vec<Buoc>,
    /// các "id.cong" đưa lên trang xem sống sau khi chạy xong (cái cuối cùng là cái hiện)
    #[serde(default)]
    pub xem: Vec<String>,
}
