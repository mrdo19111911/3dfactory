//! Dữ liệu giả (XUAT-4.1): 7 GLB nhỏ dựng TRONG CODE từ JSON + byte viết tay (không dùng bộ ghi nào).
//! 1 mẫu VRM 1.0 đúng + 6 mẫu hỏng, mỗi mẫu hỏng đúng MỘT chỗ ↔ đúng một `MaLoi`, phủ cả 5 nhóm.

pub use crate::gia_bin::{bin_dung, bin_voi, dong_goi_glb, TRONG_SO_DUNG};
pub use crate::gia_json::{json_dung, NUT_LUOI, NUT_TOC};
use crate::kieu::{MaLoi, TaiLieu};
use serde_json::{json, Value};

/// Một mẫu thử: tên, byte GLB, các mã lỗi kỳ vọng (rỗng = mẫu đúng).
#[derive(Debug, Clone)]
pub struct Mau {
    pub ten: &'static str,
    pub byte: Vec<u8>,
    pub ky_vong: Vec<MaLoi>,
}

/// GLB của mẫu đúng.
pub fn mau_dung() -> Vec<u8> {
    dong_goi_glb(&json_dung(), &bin_dung())
}

/// `TaiLieu` của mẫu đúng (tiện cho test các nhóm quy tắc: sửa `json`/`bin` rồi kiểm).
pub fn tai_lieu_dung() -> TaiLieu {
    TaiLieu { json: json_dung(), bin: bin_dung() }
}

/// JSON đúng đã sửa một chỗ: đặt `gia_tri` tại JSON pointer (cha phải là object); `Value::Null` = xoá khoá.
fn sua_json(con_tro: &str, gia_tri: Value) -> Value {
    let mut g = json_dung();
    let (cha, khoa) = con_tro.rsplit_once('/').expect("con trỏ có '/'");
    let o = g.pointer_mut(cha).expect("con trỏ cha có thật");
    if gia_tri.is_null() {
        o.as_object_mut().expect("cha là object").remove(khoa).expect("khoá có thật");
    } else {
        *o.get_mut(khoa).expect("khoá có thật") = gia_tri;
    }
    g
}

fn mau_json(ten: &'static str, con_tro: &str, gia_tri: Value, ma: MaLoi) -> Mau {
    Mau { ten, byte: dong_goi_glb(&sua_json(con_tro, gia_tri), &bin_dung()), ky_vong: vec![ma] }
}

/// 7 mẫu: `mau_dung` rồi 6 mẫu hỏng (2 glTF, 1 humanoid, 1 meta, 1 biểu cảm, 1 lò xo).
pub fn mau() -> Vec<Mau> {
    let mut trong_so = TRONG_SO_DUNG;
    trong_so[1] = [0.5, 0.4, 0.0, 0.0]; // đỉnh 1: tổng 0,9
    vec![
        Mau { ten: "dung", byte: mau_dung(), ky_vong: vec![] },
        Mau { ten: "hong_gltf_tong_trong_so", byte: dong_goi_glb(&json_dung(), &bin_voi(trong_so)),
              ky_vong: vec![MaLoi::GltfTongTrongSo] },
        // indices: count 3 → 4 cần 8 byte, bufferView chỉ 6 byte.
        mau_json("hong_gltf_accessor_vuot", "/accessors/5/count", json!(4), MaLoi::GltfAccessorNgoaiBuffer),
        mau_json("hong_hum_thieu_xuong", "/extensions/VRMC_vrm/humanoid/humanBones/leftFoot", Value::Null,
                 MaLoi::HumThieuXuong),
        mau_json("hong_meta_enum", "/extensions/VRMC_vrm/meta/commercialUsage", json!("banLau"), MaLoi::MetaEnumSai),
        mau_json("hong_bc_weight", "/extensions/VRMC_vrm/expressions/preset/happy/morphTargetBinds/0/weight",
                 json!(1.5), MaLoi::BcWeight),
        mau_json("hong_lx_hit_radius", "/extensions/VRMC_springBone/springs/0/joints/0/hitRadius", json!(-0.02),
                 MaLoi::LxHitRadiusAm),
    ]
}

#[cfg(test)]
#[path = "gia_thu.rs"]
mod thu;
