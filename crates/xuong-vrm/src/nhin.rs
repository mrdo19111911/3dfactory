//! XUAT-3.6 — `VRMC_vrm.lookAt` + `VRMC_vrm.firstPerson`.

use crate::kieu::{BoKhung, ChuThichNguoiDau, DaiNhin, KieuNhin, LoiXuat, NhinVrm, TenVrm, Value};
use crate::so_json::{so, vec3};
use glam::Vec3;
use serde_json::{json, Map};
use std::collections::HashSet;

fn loi<T>(s: String) -> Result<T, LoiXuat> {
    Err(LoiXuat::DauVaoSai(s))
}

/// Dải `rangeMap`: `inputMaxValue` ∈ (0, 180], `outputScale` hữu hạn.
fn dai_json(d: &DaiNhin, ten: &str) -> Result<Value, LoiXuat> {
    if !(d.vao_toi_da.is_finite() && d.vao_toi_da > 0.0 && d.vao_toi_da <= 180.0) {
        return loi(format!("lookAt.{ten}.inputMaxValue = {} ngoài (0, 180]", d.vao_toi_da));
    }
    if !d.ti_le_ra.is_finite() {
        return loi(format!("lookAt.{ten}.outputScale = {} không hữu hạn", d.ti_le_ra));
    }
    Ok(json!({ "inputMaxValue": so(d.vao_toi_da), "outputScale": so(d.ti_le_ra) }))
}

/// Dựng object `lookAt`: `offsetFromHeadBone` [x,y,z], `type` (`KieuNhin::ten`), `rangeMapHorizontalInner/Outer`,
/// `rangeMapVerticalDown/Up` = `{"inputMaxValue", "outputScale"}`.
///
/// `offsetFromHeadBone` ở HỆ XƯƠNG ĐẦU (cục bộ nút head), cùng hệ với `nhin_mac_dinh`.
///
/// Lỗi (`LoiXuat::DauVaoSai`): kiểu "bone" mà khung thiếu leftEye hoặc rightEye; số NaN; inputMaxValue ∉ (0, 180].
///
/// **XUAT-3.6 — pass:** kiem-vrm 0 lỗi; lookAt kiểu bone khi có leftEye/rightEye.
pub fn nhin_json(nhin: &NhinVrm, khung: &BoKhung) -> Result<Value, LoiXuat> {
    if !nhin.lech_dau.is_finite() {
        return loi(format!("lookAt.offsetFromHeadBone không hữu hạn: {:?}", nhin.lech_dau));
    }
    if nhin.kieu == KieuNhin::Xuong {
        let thieu: Vec<&str> = [TenVrm::LeftEye, TenVrm::RightEye]
            .into_iter()
            .filter(|&t| khung.vrm_xuong(t).is_none())
            .map(TenVrm::ten)
            .collect();
        if !thieu.is_empty() {
            return loi(format!("lookAt kiểu bone cần leftEye và rightEye; khung thiếu: {}", thieu.join(", ")));
        }
    }
    let mut o = Map::new();
    o.insert("offsetFromHeadBone".into(), vec3(nhin.lech_dau));
    o.insert("type".into(), json!(nhin.kieu.ten()));
    o.insert("rangeMapHorizontalInner".into(), dai_json(&nhin.ngang_trong, "rangeMapHorizontalInner")?);
    o.insert("rangeMapHorizontalOuter".into(), dai_json(&nhin.ngang_ngoai, "rangeMapHorizontalOuter")?);
    o.insert("rangeMapVerticalDown".into(), dai_json(&nhin.doc_xuong, "rangeMapVerticalDown")?);
    o.insert("rangeMapVerticalUp".into(), dai_json(&nhin.doc_len, "rangeMapVerticalUp")?);
    Ok(Value::Object(o))
}

/// lookAt mặc định khi `ThemVrm::nhin` = None: kiểu Xuong nếu khung có đủ hai mắt, không thì BieuCam; lệch đầu =
/// trung điểm hai mắt − đầu xương head, biểu diễn trong HỆ XƯƠNG ĐẦU (nghịch đảo `nghi` của head; f64) — không
/// phải hệ thế giới. Thiếu mắt hoặc thiếu head: (0, 0.06, 0.07) (mét, hệ head).
///
/// **XUAT-3.6.**
pub fn nhin_mac_dinh(khung: &BoKhung) -> NhinVrm {
    let dai = |vao, ra| DaiNhin { vao_toi_da: vao, ti_le_ra: ra };
    let mat = |t| khung.vrm_xuong(t);
    let (kieu, lech_dau) = match (mat(TenVrm::LeftEye), mat(TenVrm::RightEye), khung.vrm_xuong(TenVrm::Head)) {
        (Some(t), Some(p), Some(h)) => {
            let giua = (khung.dau(t).as_dvec3() + khung.dau(p).as_dvec3()) * 0.5;
            let cuc_bo = khung.xuong[h].nghi.as_dmat4().inverse().transform_point3(giua);
            (KieuNhin::Xuong, cuc_bo.as_vec3())
        }
        (Some(_), Some(_), None) => (KieuNhin::Xuong, Vec3::new(0.0, 0.06, 0.07)),
        _ => (KieuNhin::BieuCam, Vec3::new(0.0, 0.06, 0.07)),
    };
    NhinVrm {
        lech_dau,
        kieu,
        ngang_trong: dai(90.0, 10.0),
        ngang_ngoai: dai(90.0, 10.0),
        doc_xuong: dai(90.0, 10.0),
        doc_len: dai(90.0, 10.0),
    }
}

/// Dựng object `firstPerson` = `{"meshAnnotations": [{"node", "type"}]}` (danh sách rỗng được phép).
///
/// Lỗi: hai chú thích cùng nút → `LoiXuat::DauVaoSai`.
///
/// **XUAT-3.6 — pass:** kiem-vrm 0 lỗi.
pub fn nguoi_dau_json(chu_thich: &[ChuThichNguoiDau]) -> Result<Value, LoiXuat> {
    let mut da_co = HashSet::with_capacity(chu_thich.len());
    let mut ds = Vec::with_capacity(chu_thich.len());
    for c in chu_thich {
        if !da_co.insert(c.nut_luoi) {
            return loi(format!("firstPerson: nút lưới {} có hai chú thích", c.nut_luoi));
        }
        ds.push(json!({ "node": c.nut_luoi, "type": c.kieu.ten() }));
    }
    Ok(json!({ "meshAnnotations": ds }))
}
