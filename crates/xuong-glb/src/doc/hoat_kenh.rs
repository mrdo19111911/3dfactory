//! Đọc một kênh hoạt ảnh glTF: mốc thời gian + giá trị (CUBICSPLINE: chỉ giữ giá trị giữa, bỏ tiếp tuyến).
use super::Tep;
use glam::{Quat, Vec3};
use gltf::animation::util::ReadOutputs;
use gltf::animation::Interpolation;

pub(crate) enum GiaTri {
    Doi(Vec<Vec3>),
    Xoay(Vec<Quat>),
    Co(Vec<Vec3>),
    /// Trọng số nút gạt: `so` giá trị mỗi mốc.
    NutGat { gt: Vec<f32>, so: usize },
}

pub(crate) struct Kenh {
    pub nut: usize,
    pub moc: Vec<f32>,
    /// true = STEP (giữ giá trị mốc trước).
    pub buoc: bool,
    pub bac_ba: bool,
    pub gt: GiaTri,
}

/// CUBICSPLINE: mỗi mốc có (tiếp tuyến vào, giá trị, tiếp tuyến ra) — chỉ giữ giá trị.
fn giua<T: Copy>(v: Vec<T>, nhom: usize, bac_ba: bool) -> Vec<T> {
    if !bac_ba || nhom == 0 {
        return v;
    }
    v.chunks_exact(3 * nhom).flat_map(|c| c[nhom..2 * nhom].iter().copied()).collect()
}

/// Kênh đọc được; Err(lý do) nếu kênh hỏng (bị bỏ, ghi cảnh báo ở nơi gọi).
pub(crate) fn doc_kenh(t: &Tep, k: &gltf::animation::Channel) -> Result<Kenh, String> {
    let doc = k.reader(|b| t.bo_dem.get(b.index()).map(|d| &d.0[..]));
    let moc: Vec<f32> = doc.read_inputs().ok_or("không đọc được mốc thời gian")?.collect();
    let so_moc = moc.len();
    if so_moc == 0 || moc.iter().any(|x| !x.is_finite()) {
        return Err("mốc thời gian rỗng hoặc NaN/inf".into());
    }
    if moc.windows(2).any(|c| c[1] < c[0]) {
        return Err("mốc thời gian không tăng dần".into());
    }
    let noi = k.sampler().interpolation();
    let bac_ba = noi == Interpolation::CubicSpline;
    let v3 = |a: [f32; 3]| Vec3::from_array(a);
    let (co, gt) = match doc.read_outputs().ok_or("không đọc được giá trị")? {
        ReadOutputs::Translations(i) => {
            let v = giua(i.map(v3).collect(), 1, bac_ba);
            (v.len(), GiaTri::Doi(v))
        }
        ReadOutputs::Scales(i) => {
            let v = giua(i.map(v3).collect(), 1, bac_ba);
            (v.len(), GiaTri::Co(v))
        }
        ReadOutputs::Rotations(i) => {
            let v = giua(i.into_f32().map(|q| Quat::from_array(q).normalize()).collect(), 1, bac_ba);
            (v.len(), GiaTri::Xoay(v))
        }
        ReadOutputs::MorphTargetWeights(i) => {
            let v: Vec<f32> = i.into_f32().collect();
            let so = v.len() / (so_moc * if bac_ba { 3 } else { 1 });
            if so == 0 {
                return Err("kênh weights không có giá trị".into());
            }
            (so_moc, GiaTri::NutGat { gt: giua(v, so, bac_ba), so })
        }
    };
    if co < so_moc {
        return Err(format!("có {co} giá trị cho {so_moc} mốc"));
    }
    let hop_le = match &gt {
        GiaTri::Doi(v) | GiaTri::Co(v) => v.iter().all(|x| x.is_finite()),
        GiaTri::Xoay(v) => v.iter().all(|q| q.is_finite()),
        GiaTri::NutGat { gt, .. } => gt.iter().all(|x| x.is_finite()),
    };
    if !hop_le {
        return Err("giá trị NaN/inf".into());
    }
    Ok(Kenh { nut: k.target().node().index(), moc, buoc: noi == Interpolation::Step, bac_ba, gt })
}
