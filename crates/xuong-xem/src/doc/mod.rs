//! Đọc file GLB/glTF → NhanVat.
//!   mod   — mở tệp, ghép kết quả                   xuong — khung xương (xếp cha trước con)
//!   kiem  — kiểm bộ đệm, accessor, phần thưa        luoi  — gộp lưới, da CSR, nút gạt
//!   hoat  — hoạt ảnh lấy mẫu đều                   nhip  — nhịp, trần khung / khung × kênh, kẹp mốc
//! Lưới không skin là con (cháu) của một joint thì gắn cứng vào joint tổ tiên gần nhất (trọng số 1).
//! Giới hạn: chỉ dùng skin ĐẦU TIÊN làm khung xương; lưới gắn skin khác được đổi chỉ số qua nút
//! (joint nào không thuộc skin đầu thì bỏ trọng số); gộp mọi nút có lưới, không xét scene.
mod hoat;
mod kiem;
mod luoi;
mod nhip;
mod xuong;

use crate::kieu::NhanVat;
use gltf::json::Value;
use std::path::Path;

/// Tệp đã mở: tài liệu glTF, các bộ đệm nhị phân, và JSON thô (để lấy `extras.targetNames`,
/// vì crate gltf ở cấu hình mặc định không giữ `extras`).
pub(crate) struct Tep {
    pub tai_lieu: gltf::Document,
    pub bo_dem: Vec<gltf::buffer::Data>,
    pub json: Value,
}

impl Tep {
    /// Dữ liệu của một bộ đệm, cho các `reader` của crate gltf.
    pub fn lay<'s>(&'s self, b: gltf::Buffer<'_>) -> Option<&'s [u8]> {
        self.bo_dem.get(b.index()).map(|d| &d.0[..])
    }
}

/// Đọc một file .glb/.gltf. Gộp mọi lưới thành một; đọc MỌI bộ JOINTS_n/WEIGHTS_n (không giới hạn xương mỗi đỉnh).
pub fn doc_glb(tep: &Path) -> Result<NhanVat, String> {
    let ten_tep = tep.display();
    let du_lieu = std::fs::read(tep).map_err(|e| format!("Không mở được tệp {ten_tep}: {e}"))?;
    let khong_hop_le = |e: String| format!("Tệp {ten_tep} không phải glTF/GLB hợp lệ: {e}");
    let gltf::Gltf { document, blob } = gltf::Gltf::from_slice_without_validation(&du_lieu)
        .map_err(|e| khong_hop_le(e.to_string()))?;
    kiem::kiem_json(&document).map_err(khong_hop_le)?;
    let bo_dem = gltf::import_buffers(&document, tep.parent(), blob)
        .map_err(|e| format!("Không đọc được bộ đệm nhị phân của {ten_tep}: {e}"))?;
    let t = Tep { json: doc_json(&du_lieu), tai_lieu: document, bo_dem };
    kiem::kiem_bo_dem(&t).map_err(|e| format!("Tệp {ten_tep} hỏng: {e}"))?;

    let cha_nut = xuong::cha_cua_nut(&t.tai_lieu);
    let bx = xuong::doc_xuong(&t, &cha_nut)?;
    let l = luoi::doc_luoi(&t, &cha_nut, &bx)?;
    if l.dinh.is_empty() || l.tam.is_empty() {
        return Err(format!("Tệp {ten_tep} không có lưới tam giác nào"));
    }
    let hoat_anh = hoat::doc_hoat_anh(&t, &bx, &l.hinh_cua_luoi).map_err(|e| format!("Tệp {ten_tep} hỏng: {e}"))?;
    let ten = tep.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let da = if bx.xuong.is_empty() { None } else { Some(l.da) };
    Ok(NhanVat { ten, dinh: l.dinh, tam: l.tam, xuong: bx.xuong, da, hinh: l.hinh, hoat_anh })
}

/// JSON thô của tệp (đoạn JSON của GLB, hoặc cả tệp .gltf). Hỏng thì trả Null — chỉ mất tên nút gạt.
fn doc_json(du_lieu: &[u8]) -> Value {
    let doan = if du_lieu.starts_with(b"glTF") {
        match gltf::Glb::from_slice(du_lieu) {
            Ok(g) => g.json.into_owned(),
            Err(_) => return Value::Null,
        }
    } else {
        du_lieu.to_vec()
    };
    gltf::json::deserialize::from_slice(&doan).unwrap_or(Value::Null)
}
