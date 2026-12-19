//! Cây nút xương glTF (Python: `_glb_xuong.nut_xuong`). Nút 0..B−1 = B xương (chỉ số nút = chỉ số xương);
//! nhiều gốc thì thêm nút `goc_chung` (TRS đơn vị) ở chỉ số B.
//!
//! Dữ liệu vào đã ở hệ glTF (quy ước Rust) nên không đổi trục. TRS nghỉ tính bằng f64 (nghịch đảo + nhân +
//! trực chuẩn hoá + quaternion) rồi mới hạ f32. Danh sách con dựng một lượt O(B) (con thêm theo chỉ số tăng).

use crate::doi_ten::ten_unity;
use crate::kieu::{BangTen, CayNut, LoiXuat, NutXuong, TEN_GOC_CHUNG};
use glam::{DMat3, DMat4, DQuat, DVec3};
use serde_json::{json, Map, Value};
use xuong_kieu::kieu::{BoKhung, Quat, Trs, Vec3};

/// Ma trận 3×3 (f64, gần trực chuẩn) → quaternion w ≥ 0. Trực chuẩn hoá Gram–Schmidt theo cột Y rồi Z
/// (như `toan::ma_tran_thanh_q` của lõi) nhưng giữ f64 tới cuối.
fn q_f64(m: &DMat3) -> DQuat {
    let Some(y) = m.y_axis.try_normalize() else {
        return DQuat::IDENTITY;
    };
    let z = (m.z_axis - m.z_axis.dot(y) * y).try_normalize().or_else(|| m.x_axis.cross(y).try_normalize());
    let Some(z) = z else {
        return DQuat::IDENTITY;
    };
    let q = DQuat::from_mat3(&DMat3::from_cols(y.cross(z), y, z)).normalize();
    if q.w < 0.0 {
        -q
    } else {
        q
    }
}

/// TRS nghỉ của xương `b` so với cha: `nghi_cha⁻¹ · nghi` (gốc: `nghi`), s = 1. Tính f64.
pub(crate) fn trs_nghi_f64(khung: &BoKhung, b: usize) -> (DVec3, DQuat) {
    let x = &khung.xuong[b];
    let nghi: DMat4 = x.nghi.as_dmat4();
    let l = match x.cha.and_then(|c| khung.xuong.get(c)) {
        Some(c) => c.nghi.as_dmat4().inverse() * nghi,
        None => nghi,
    };
    (l.w_axis.truncate(), q_f64(&DMat3::from_mat4(l)))
}

fn trs_f32(t: DVec3, q: DQuat) -> Trs {
    Trs { t: t.as_vec3(), r: Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32), s: Vec3::ONE }
}

/// XUAT-2.2 — dựng cây nút, TRS = tư thế nghỉ so với cha (`nghi_cha⁻¹ · nghi`; gốc: `nghi`), `con` theo thứ tự
/// chỉ số. Tên nút theo `bang` (Unity: xương có tên VRM đổi bằng `doi_ten::ten_unity`).
/// Pass: 8 ca golden: tên + children + scene giống hệt Python; TRS lệch ≤ 1e-6. Khung 0 xương → `DauVaoSai`.
pub fn dung(khung: &BoKhung, bang: BangTen) -> Result<CayNut, LoiXuat> {
    let b = khung.so_xuong();
    if b == 0 {
        return Err(LoiXuat::DauVaoSai("bộ khung không có xương nào".into()));
    }
    let mut ten: Vec<&str> = khung.xuong.iter().map(|x| x.ten.as_str()).collect();
    if bang == BangTen::Unity {
        for &(t, i) in &khung.ten_vrm {
            if let Some(o) = ten.get_mut(i) {
                *o = ten_unity(t);
            }
        }
    }
    let mut nut: Vec<NutXuong> = Vec::with_capacity(b + 1);
    let mut goc: Vec<u32> = Vec::new();
    for (i, x) in khung.xuong.iter().enumerate() {
        let (t, q) = trs_nghi_f64(khung, i);
        if !(t.is_finite() && q.is_finite()) {
            return Err(LoiXuat::DauVaoSai(format!("xương {}: tư thế nghỉ không hữu hạn", x.ten)));
        }
        nut.push(NutXuong { ten: ten[i].to_string(), trs: trs_f32(t, q), con: Vec::new() });
        match x.cha {
            // BoKhung bảo đảm cha < i nên nút cha đã có; con thêm theo i tăng = thứ tự `np.where` của Python.
            Some(c) if c < i => nut[c].con.push(i as u32),
            Some(c) => return Err(LoiXuat::DauVaoSai(format!("xương {i}: cha {c} không đứng trước"))),
            None => goc.push(i as u32),
        }
    }
    if goc.len() == 1 {
        return Ok(CayNut { nut, goc_scene: goc, goc_chung: None });
    }
    let chi_so = b as u32;
    nut.push(NutXuong { ten: TEN_GOC_CHUNG.to_string(), trs: Trs::DON_VI, con: goc });
    Ok(CayNut { nut, goc_scene: vec![chi_so], goc_chung: Some(chi_so) })
}

fn so(x: f32) -> Value {
    json!(x as f64)
}

/// XUAT-2.2 — đổi cây nút thành mảng `nodes` JSON glTF (name, translation, rotation, children; không ghi scale
/// khi = 1, không ghi children rỗng — như Python). Pass: JSON trùng phần `nodes[0..B(+1)]` của golden.
/// Nút `goc_chung` có TRS đơn vị → chỉ ghi name + children (như Python). Giá trị không hữu hạn → `DauVaoSai`.
pub fn sang_json(cay: &CayNut) -> Result<Vec<Value>, LoiXuat> {
    let n = cay.nut.len() as u32;
    let mut ra = Vec::with_capacity(cay.nut.len());
    for (i, x) in cay.nut.iter().enumerate() {
        let Trs { t, r, s } = x.trs;
        if !(t.is_finite() && r.is_finite() && s.is_finite()) {
            return Err(LoiXuat::DauVaoSai(format!("nút {}: TRS không hữu hạn", x.ten)));
        }
        if let Some(&c) = x.con.iter().find(|&&c| c >= n || c as usize == i) {
            return Err(LoiXuat::DauVaoSai(format!("nút {}: con {c} sai", x.ten)));
        }
        let mut o = Map::new();
        o.insert("name".into(), json!(x.ten));
        let don_vi = cay.goc_chung == Some(i as u32) && x.trs == Trs::DON_VI;
        if !don_vi {
            o.insert("translation".into(), Value::Array(t.to_array().map(so).to_vec()));
            o.insert("rotation".into(), Value::Array(r.to_array().map(so).to_vec()));
        }
        if s != Vec3::ONE {
            o.insert("scale".into(), Value::Array(s.to_array().map(so).to_vec()));
        }
        if !x.con.is_empty() {
            o.insert("children".into(), json!(x.con));
        }
        ra.push(Value::Object(o));
    }
    Ok(ra)
}
