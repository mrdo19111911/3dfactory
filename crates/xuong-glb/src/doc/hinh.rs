//! Nút gạt (morph target) THƯA hoặc ĐẶC → `Hinh` thưa (bỏ delta = 0 tuyệt đối).
//! Tên lấy từ `extras.targetNames` (của mesh, hoặc primitive đầu). Nút gạt KHÔNG tên đặt `hinh_m<mesh>_<k>`
//! nên các mesh khác nhau không bị gộp nhầm (lỗi cũ #4); cùng tên (có chủ ý) thì gộp vào một `Hinh`.
use super::Tep;
use crate::kieu::Value;
use glam::{Mat4, Vec3};
use xuong_kieu::kieu::Hinh;

/// Tạo (hoặc tìm theo tên) các nút gạt của một mesh; trả bảng k → chỉ số trong `hinh`.
pub(crate) fn dang_ky_hinh(json: &Value, luoi: &gltf::Mesh, hinh: &mut Vec<Hinh>, canh_bao: &mut Vec<String>) -> Vec<usize> {
    let so = luoi.primitives().map(|p| p.morph_targets().count()).max().unwrap_or(0);
    let m = &json["meshes"][luoi.index()];
    let ten_json = [&m["extras"]["targetNames"], &m["primitives"][0]["extras"]["targetNames"]];
    let ten_json = ten_json.into_iter().find_map(|v| v.as_array());
    let mut bang: Vec<usize> = Vec::with_capacity(so);
    for k in 0..so {
        let mut ten = ten_json
            .and_then(|a| a.get(k))
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("hinh_m{}_{k}", luoi.index()));
        // Hai target cùng tên trong MỘT mesh thì tách (không thì chỉ số đỉnh lặp lại).
        let trung = |ten: &str, hinh: &Vec<Hinh>| bang.iter().any(|&h| hinh[h].ten == ten);
        if trung(&ten, hinh) {
            let moi = format!("{ten}_m{}_{k}", luoi.index());
            canh_bao.push(format!("mesh {}: nút gạt '{ten}' lặp tên, đổi thành '{moi}'", luoi.index()));
            ten = moi;
        }
        let vi_tri = hinh.iter().position(|h| h.ten == ten).unwrap_or_else(|| {
            hinh.push(Hinh { ten, chi_so: vec![], delta: vec![] });
            hinh.len() - 1
        });
        bang.push(vi_tri);
    }
    bang
}

/// Thêm delta POSITION của mọi target của primitive (đỉnh bắt đầu ở `goc`, `n` đỉnh); lưới không skin thì
/// xoay/co delta theo phần tuyến tính của `bien_doi`.
pub(crate) fn them_delta(t: &Tep, pri: &gltf::Primitive, bang: &[usize], hinh: &mut [Hinh], goc: u32, n: usize, bien_doi: Mat4) {
    let doc = pri.reader(|b| t.bo_dem.get(b.index()).map(|d| &d.0[..]));
    for (k, (dv, _phap, _tiep)) in doc.read_morph_targets().enumerate() {
        let (Some(dv), Some(&h)) = (dv, bang.get(k)) else { continue };
        let h = &mut hinh[h];
        for (i, d) in dv.take(n).enumerate() {
            let d = Vec3::from_array(d);
            if d != Vec3::ZERO && d.is_finite() {
                h.chi_so.push(goc + i as u32);
                h.delta.push(bien_doi.transform_vector3(d));
            }
        }
    }
}
