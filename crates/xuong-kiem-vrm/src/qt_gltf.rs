//! Nhóm quy tắc glTF lõi — mục XUAT-4.2, viết theo đặc tả glTF 2.0, độc lập bộ ghi. Quy tắc ↔ mã:
//! `asset.version`=="2.0" → GltfPhienBan; mọi chỉ số trỏ phần tử có thật → GltfChiSo; bufferView trong buffer
//! (buffer GLB ≤ BIN) → GltfViewNgoaiBuffer; accessor trong bufferView → GltfAccessorNgoaiBuffer; căn lề theo cỡ
//! thành phần, thuộc tính đỉnh bội 4, byteStride bội 4 trong [4, 252] → GltfLechCan; JOINTS_n < số joints →
//! GltfJointVuot; Σ WEIGHTS mỗi đỉnh = 1 ± 2e-3 → GltfTongTrongSo; cây nút có vòng → GltfNutVong, nút 2 cha →
//! GltfNutNhieuCha; input thời gian sampler không tăng ngặt → GltfThoiGian. `duong_dan` là JSON pointer.
//! Chỉ gọi `doc_f64` cho accessor đã qua kiểm biên/căn và không sparse (tránh cấp phát khổng lồ, tràn số).


mod bo_nho;
mod chi_so;
mod da_cay;

use bo_nho::{kiem_accessor, kiem_view};
use chi_so::{chi_so_du_lieu, chi_so_nut};
use da_cay::{kiem_cay, kiem_da, kiem_thoi_gian};

use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;

const RONG: &[Value] = &[];

fn mang<'a>(v: &'a Value, k: &str) -> &'a [Value] { v.get(k).and_then(Value::as_array).map_or(RONG, Vec::as_slice) }
fn so(v: &Value, k: &str) -> Option<u64> { v.get(k).and_then(Value::as_u64) }
fn esc(k: &str) -> String { k.replace('~', "~0").replace('/', "~1") }

/// Đẩy lỗi, bỏ trùng (cùng mã + cùng đường dẫn).
fn bao(ra: &mut Vec<LoiVrm>, ma: MaLoi, dd: String, mt: String) {
    if !ra.iter().any(|l| l.ma == ma && l.duong_dan == dd) { ra.push(LoiVrm::moi(ma, dd, mt)); }
}

/// Kiểm nhóm glTF lõi, đẩy lỗi vào `ra`.
pub fn kiem(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) {
    let j = &tl.json;
    let v = j.pointer("/asset/version").unwrap_or(&Value::Null);
    if v.as_str() != Some("2.0") { bao(ra, MaLoi::GltfPhienBan, "/asset/version".into(), format!("{v}, cần \"2.0\"")); }
    chi_so_nut(j, ra);
    chi_so_du_lieu(j, ra);
    let view_ok = kiem_view(tl, ra);
    let acc_ok = kiem_accessor(tl, ra, &view_ok);
    kiem_da(tl, ra, &acc_ok);
    kiem_cay(j, ra);
    kiem_thoi_gian(tl, ra, &acc_ok);
}
