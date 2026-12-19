//! Hoạt ảnh glTF → HoatAnh lấy mẫu ĐỀU (khung k ở thời điểm đầu + k / fps).
use super::nhip::{lay_mau, nhip, so_kenh, Nhip, TRAN_KHUNG_KENH};
use super::xuong::{tach, BoXuong};
use super::Tep;
use crate::kieu::{HoatAnh, KenhXuong, Trs};
use glam::{Quat, Vec3};
use gltf::animation::util::ReadOutputs;
use gltf::animation::Interpolation;
use std::collections::{BTreeMap, HashMap};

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
    pub gt: GiaTri,
}

/// CUBICSPLINE: mỗi mốc có (tiếp tuyến vào, giá trị, tiếp tuyến ra) — chỉ giữ giá trị.
fn giua<T: Copy>(v: Vec<T>, nhom: usize, bac_ba: bool) -> Vec<T> {
    if !bac_ba || nhom == 0 {
        return v;
    }
    v.chunks_exact(3 * nhom).flat_map(|c| c[nhom..2 * nhom].iter().copied()).collect()
}

fn doc_kenh(t: &Tep, k: &gltf::animation::Channel) -> Option<Kenh> {
    let doc = k.reader(|b| t.lay(b));
    let moc: Vec<f32> = doc.read_inputs()?.collect();
    let so_moc = moc.len();
    if so_moc == 0 || moc.iter().any(|x| !x.is_finite()) {
        return None;
    }
    let noi = k.sampler().interpolation();
    let bac_ba = noi == Interpolation::CubicSpline;
    let v3 = |a: [f32; 3]| Vec3::from_array(a);
    let (co, gt) = match doc.read_outputs()? {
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
                return None;
            }
            (so_moc, GiaTri::NutGat { gt: giua(v, so, bac_ba), so })
        }
    };
    if co < so_moc {
        return None; // thiếu giá trị so với số mốc: bỏ kênh hỏng
    }
    Some(Kenh { nut: k.target().node().index(), moc, buoc: noi == Interpolation::Step, gt })
}

/// Joint có tổ tiên không-joint: nhân biến đổi đó vào từng khung (cần đủ cả t, r, s).
fn nhan_truoc(kx: &mut KenhXuong, bx: &BoXuong, so_khung: usize) {
    let Some(truoc) = bx.truoc[kx.xuong] else { return };
    let goc = bx.cuc_bo[kx.xuong];
    let (mut t, mut r, mut s) = (vec![], vec![], vec![]);
    for k in 0..so_khung {
        let cb = Trs {
            t: kx.t.as_ref().map_or(goc.t, |v| v[k]),
            r: kx.r.as_ref().map_or(goc.r, |v| v[k]),
            s: kx.s.as_ref().map_or(goc.s, |v| v[k]),
        };
        let moi = tach(truoc * cb.ma_tran());
        t.push(moi.t);
        r.push(moi.r);
        s.push(moi.s);
    }
    (kx.t, kx.r, kx.s) = (Some(t), Some(r), Some(s));
}

/// Một hoạt ảnh đã đọc kênh và tính nhịp, chưa lấy mẫu (None = không có kênh dùng được).
type ChuanBi = (String, Vec<Kenh>, Option<Nhip>);

fn lay_mau_hoat_anh(t: &Tep, bx: &BoXuong, hinh_cua_luoi: &HashMap<usize, Vec<usize>>, cb: ChuanBi) -> HoatAnh {
    let (ten, kenh, nh) = cb;
    let Some(nh) = nh else { return HoatAnh { ten, fps: 30.0, so_khung: 0, kenh: vec![], hinh: vec![] } };
    let (fps, so_khung) = (nh.fps as f32, nh.so_khung);
    let luoi_tg = nh.thoi_diem();
    let mut theo_xuong: BTreeMap<usize, KenhXuong> = BTreeMap::new();
    let mut hinh: Vec<(usize, Vec<f32>)> = Vec::new();
    for k in &kenh {
        if let GiaTri::NutGat { gt, so } = &k.gt {
            // Kênh weights: nút phải mang một mesh đã đọc.
            let luoi = t.tai_lieu.nodes().nth(k.nut).and_then(|n| n.mesh()).map(|m| m.index());
            let Some(bang) = luoi.and_then(|m| hinh_cua_luoi.get(&m)) else { continue };
            for (j, &h) in bang.iter().enumerate().take(*so) {
                let cot: Vec<f32> = gt.iter().skip(j).step_by(*so).copied().collect();
                let mau = lay_mau(k, &cot, &luoi_tg, |x, y, u| x + (y - x) * u);
                hinh.retain(|(cu, _)| *cu != h);
                hinh.push((h, mau));
            }
            continue;
        }
        // Kênh trỏ vào nút không phải joint thì bỏ qua.
        let Some(&x) = bx.nut_sang_xuong.get(&k.nut) else { continue };
        let kx = theo_xuong.entry(x).or_insert(KenhXuong { xuong: x, t: None, r: None, s: None });
        match &k.gt {
            GiaTri::Doi(v) => kx.t = Some(lay_mau(k, v, &luoi_tg, |x, y, u| x.lerp(y, u))),
            GiaTri::Co(v) => kx.s = Some(lay_mau(k, v, &luoi_tg, |x, y, u| x.lerp(y, u))),
            GiaTri::Xoay(v) => kx.r = Some(lay_mau(k, v, &luoi_tg, |x, y, u| x.slerp(y, u).normalize())),
            GiaTri::NutGat { .. } => {}
        }
    }
    let mut kenh_ra: Vec<KenhXuong> = theo_xuong.into_values().collect();
    kenh_ra.iter_mut().for_each(|kx| nhan_truoc(kx, bx, so_khung));
    hinh.sort_by_key(|(h, _)| *h);
    HoatAnh { ten, fps, so_khung, kenh: kenh_ra, hinh }
}

/// Hai lượt: (1) đọc kênh + tính nhịp mọi hoạt ảnh, cộng dồn khung × kênh của cả file và kiểm trần
/// TRƯỚC khi cấp phát; (2) lấy mẫu.
pub(crate) fn doc_hoat_anh(t: &Tep, bx: &BoXuong, hinh_cua_luoi: &HashMap<usize, Vec<usize>>) -> Result<Vec<HoatAnh>, String> {
    let mut tong = 0usize;
    let mut ds: Vec<ChuanBi> = Vec::new();
    for a in t.tai_lieu.animations() {
        let ten = a.name().map(str::to_owned).unwrap_or_else(|| format!("hoat_anh_{}", a.index()));
        let kenh: Vec<Kenh> = a.channels().filter_map(|k| doc_kenh(t, &k)).collect();
        let nh = if kenh.is_empty() { None } else { Some(nhip(&kenh).map_err(|e| format!("hoạt ảnh '{ten}': {e}"))?) };
        tong = tong.saturating_add(nh.as_ref().map_or(0, |n| n.so_khung).saturating_mul(so_kenh(&kenh)));
        if tong > TRAN_KHUNG_KENH {
            return Err(format!("hoạt ảnh '{ten}': tổng khung × kênh của file = {tong}, vượt trần {TRAN_KHUNG_KENH}"));
        }
        ds.push((ten, kenh, nh));
    }
    Ok(ds.into_iter().map(|cb| lay_mau_hoat_anh(t, bx, hinh_cua_luoi, cb)).collect())
}
