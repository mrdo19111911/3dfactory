//! Tên xương: đặt tên duy nhất (BoKhung cấm trùng) và đọc bảng tên VRM (VRMC_vrm 1.0 hoặc VRM 0.x).
use crate::kieu::Value;
use std::collections::HashSet;
use xuong_kieu::kieu::TenVrm;

/// Tên duy nhất cho xương từ nút `nut`: tên nút, trùng/thiếu thì thêm hậu tố chỉ số nút.
pub(crate) fn ten_duy_nhat(ten: Option<&str>, nut: usize, da_co: &mut HashSet<String>, canh_bao: &mut Vec<String>) -> String {
    let goc = ten.filter(|s| !s.is_empty()).map(str::to_owned).unwrap_or_else(|| format!("xuong_{nut}"));
    let mut ra = goc.clone();
    let mut k = 0;
    while da_co.contains(&ra) {
        ra = if k == 0 { format!("{goc}_{nut}") } else { format!("{goc}_{nut}_{k}") };
        k += 1;
    }
    if ra != goc && ten.is_some() {
        canh_bao.push(format!("tên xương '{goc}' bị trùng, đổi thành '{ra}'"));
    }
    da_co.insert(ra.clone());
    ra
}

/// Cặp (tên VRM, nút glTF) trong JSON: VRMC_vrm 1.0 (`humanBones` là object) hoặc VRM 0.x (mảng {bone, node}).
fn cap_vrm(json: &Value) -> Vec<(String, u64)> {
    let mut ra = Vec::new();
    let mot = &json["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"];
    if let Some(o) = mot.as_object() {
        for (ten, v) in o {
            if let Some(n) = v["node"].as_u64() {
                ra.push((ten.clone(), n));
            }
        }
        return ra;
    }
    if let Some(a) = json["extensions"]["VRM"]["humanoid"]["humanBones"].as_array() {
        for v in a {
            if let (Some(ten), Some(n)) = (v["bone"].as_str(), v["node"].as_u64()) {
                ra.push((ten.to_owned(), n));
            }
        }
    }
    ra
}

/// Bảng TenVrm → chỉ số xương, theo thứ tự bảng VRM. Tên lạ / nút không phải xương / trùng → bỏ + cảnh báo.
pub(crate) fn doc_vrm(json: &Value, xuong_cua_nut: &[Option<usize>], canh_bao: &mut Vec<String>) -> Vec<(TenVrm, usize)> {
    let mut ra: Vec<(TenVrm, usize)> = Vec::new();
    for (ten, nut) in cap_vrm(json) {
        let Some(tv) = TenVrm::tu_ten(&ten) else {
            canh_bao.push(format!("VRM: tên xương lạ '{ten}' bị bỏ qua"));
            continue;
        };
        let Some(&Some(x)) = xuong_cua_nut.get(nut as usize) else {
            canh_bao.push(format!("VRM: '{ten}' trỏ nút {nut} không phải xương, bỏ qua"));
            continue;
        };
        if ra.iter().any(|(v, i)| *v == tv || *i == x) {
            canh_bao.push(format!("VRM: '{ten}' trùng, bỏ qua"));
            continue;
        }
        ra.push((tv, x));
    }
    ra.sort_by_key(|(v, _)| v.chi_so());
    ra
}
