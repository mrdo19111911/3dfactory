//! Gộp mọi primitive tam giác thành một lưới; da CSR từ mọi bộ JOINTS_n/WEIGHTS_n; nút gạt thưa.
//! Lưới không skin dưới một joint thì gắn cứng vào joint đó (`gan_cung`).
use super::xuong::{gan_cung, BoXuong};
use super::Tep;
use crate::kieu::{Da, Hinh};
use glam::{Mat4, Vec3};
use gltf::Semantic;
use std::collections::HashMap;

pub(crate) struct Luoi {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub da: Da,
    pub hinh: Vec<Hinh>,
    /// Chỉ số mesh glTF → (morph target thứ k → chỉ số trong `hinh`), cho kênh weights của hoạt ảnh.
    pub hinh_cua_luoi: HashMap<usize, Vec<usize>>,
}

/// Một primitive cần thêm, cùng cách biến đổi của nút chứa nó.
struct Phan<'a, 'b> {
    pri: &'b gltf::Primitive<'a>,
    /// Biến đổi nướng vào đỉnh (đơn vị nếu lưới có skin).
    bien_doi: Mat4,
    /// Chỉ số joint trong skin của nút → chỉ số xương mới (None = lưới không skin).
    khop: Option<&'b [Option<u32>]>,
    /// Lưới không skin gắn cứng vào xương này (trọng số 1); None = đứng yên.
    cung: Option<u32>,
    /// Morph target thứ k → chỉ số trong `Luoi::hinh`.
    hinh: &'b [usize],
}

pub(crate) fn doc_luoi(t: &Tep, cha_nut: &[Option<usize>], bx: &BoXuong) -> Result<Luoi, String> {
    let da = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
    let mut l = Luoi { dinh: vec![], tam: vec![], da, hinh: vec![], hinh_cua_luoi: HashMap::new() };
    let ten_cac = ten_cac_luoi(t);
    for nut in t.tai_lieu.nodes() {
        let Some(luoi) = nut.mesh() else { continue };
        let khop: Option<Vec<Option<u32>>> = nut.skin().map(|s| {
            s.joints().map(|j| bx.nut_sang_xuong.get(&j.index()).map(|&x| x as u32)).collect()
        });
        // Theo glTF: lưới có skin thì bỏ qua biến đổi của nút chứa nó.
        let (bien_doi, cung) = match khop {
            Some(_) => (Mat4::IDENTITY, None),
            None => gan_cung(t, cha_nut, bx, nut.index()),
        };
        let hinh = dang_ky_hinh(&mut l, t, &luoi, &ten_cac[luoi.index()]);
        for pri in luoi.primitives() {
            if pri.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let p = Phan { pri: &pri, bien_doi, khop: khop.as_deref(), cung, hinh: &hinh };
            them_primitive(&mut l, t, &p)
                .map_err(|e| format!("Lưới {} (primitive {}): {e}", luoi.index(), pri.index()))?;
        }
    }
    Ok(l)
}

/// Tên từng mesh để đặt tên mặc định cho nút gạt: tên của mesh nếu có và không trùng mesh khác; không thì
/// `luoi_<chỉ số>`, thêm `~` tới khi không trùng tên THẬT của mesh nào (mesh tên "luoi_1" ≠ mesh không tên số 1).
fn ten_cac_luoi(t: &Tep) -> Vec<String> {
    let mut dem: HashMap<&str, usize> = HashMap::new();
    t.tai_lieu.meshes().filter_map(|m| m.name()).for_each(|n| *dem.entry(n).or_default() += 1);
    t.tai_lieu
        .meshes()
        .map(|m| match m.name() {
            Some(ten) if dem[ten] == 1 => ten.to_owned(),
            _ => {
                let mut ten = format!("luoi_{}", m.index());
                while dem.contains_key(ten.as_str()) {
                    ten.push('~');
                }
                ten
            }
        })
        .collect()
}

/// Tạo (hoặc tìm theo tên) các nút gạt của một mesh; trả bảng k → chỉ số trong `l.hinh`.
fn dang_ky_hinh(l: &mut Luoi, t: &Tep, luoi: &gltf::Mesh, ten_luoi: &str) -> Vec<usize> {
    let so = luoi.primitives().map(|p| p.morph_targets().count()).max().unwrap_or(0);
    let m = &t.json["meshes"][luoi.index()];
    let ten_json = [&m["extras"]["targetNames"], &m["primitives"][0]["extras"]["targetNames"]];
    let ten_json = ten_json.into_iter().find_map(|v| v.as_array());
    let mut bang = Vec::with_capacity(so);
    for k in 0..so {
        let ten = ten_json
            .and_then(|a| a.get(k))
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            // nút gạt không tên: tên riêng theo lưới để không gộp nhầm giữa các lưới (cùng tên thì gộp là chủ ý)
            .unwrap_or_else(|| format!("{ten_luoi}_hinh_{k}"));
        let vi_tri = l.hinh.iter().position(|h| h.ten == ten).unwrap_or_else(|| {
            l.hinh.push(Hinh { ten, chi_so: vec![], delta: vec![] });
            l.hinh.len() - 1
        });
        bang.push(vi_tri);
    }
    l.hinh_cua_luoi.insert(luoi.index(), bang.clone());
    bang
}

fn them_primitive(l: &mut Luoi, t: &Tep, p: &Phan) -> Result<(), String> {
    let doc = p.pri.reader(|b| t.lay(b));
    let goc = u32::try_from(l.dinh.len()).map_err(|_| "quá nhiều đỉnh (vượt 2^32)")?;
    let vi_tri: Vec<Vec3> = match doc.read_positions() {
        Some(i) => i.map(|v| p.bien_doi.transform_point3(Vec3::from_array(v))).collect(),
        None => vec![p.bien_doi.transform_point3(Vec3::ZERO); toan_0(p.pri.get(&Semantic::Positions)).ok_or("thiếu thuộc tính POSITION")?],
    };
    let n = vi_tri.len();
    let chi_so: Vec<u32> = match (p.pri.indices(), doc.read_indices()) {
        (None, _) => (0..n as u32).collect(),
        (Some(_), Some(c)) => c.into_u32().collect(),
        (Some(a), None) => vec![0; toan_0(Some(a)).ok_or("không đọc được chỉ số tam giác")?],
    };
    for c in chi_so.chunks_exact(3) {
        if c.iter().any(|&i| i as usize >= n) {
            return Err(format!("chỉ số tam giác trỏ ra ngoài {n} đỉnh"));
        }
        l.tam.push([goc + c[0], goc + c[1], goc + c[2]]);
    }
    l.dinh.extend(vi_tri);
    them_da(l, t, p, n);
    // Nút gạt: chỉ lấy POSITION, bỏ delta 0; lưới không skin thì xoay/co delta theo nút.
    for (k, (dv, _phap, _tiep)) in doc.read_morph_targets().enumerate() {
        let (Some(dv), Some(&h)) = (dv, p.hinh.get(k)) else { continue };
        let h = &mut l.hinh[h];
        for (i, d) in dv.take(n).enumerate() {
            let d = Vec3::from_array(d);
            if d != Vec3::ZERO && d.is_finite() {
                h.chi_so.push(goc + i as u32);
                h.delta.push(p.bien_doi.transform_vector3(d));
            }
        }
    }
    Ok(())
}

/// Accessor không có view và không thưa = toàn 0 (count đã được `kiem` chặn trần): trả số phần tử.
fn toan_0(a: Option<gltf::Accessor>) -> Option<usize> {
    a.filter(|a| a.view().is_none() && a.sparse().is_none()).map(|a| a.count())
}

/// Thêm `n` hàng CSR cho primitive: gom MỌI bộ JOINTS_k/WEIGHTS_k, bỏ ô trọng số 0,
/// cộng dồn ô trùng xương, chuẩn hoá tổng về 1. Lưới không skin → một xương gắn cứng (`cung`) hoặc hàng rỗng.
fn them_da(l: &mut Luoi, t: &Tep, p: &Phan, n: usize) {
    if let Some(x) = p.cung {
        for _ in 0..n {
            l.da.xuong.push(x);
            l.da.trong_so.push(1.0);
            l.da.con_tro.push(l.da.xuong.len() as u32);
        }
        return;
    }
    let doc = p.pri.reader(|b| t.lay(b));
    let mut bo: Vec<(Vec<[u16; 4]>, Vec<[f32; 4]>)> = Vec::new();
    if p.khop.is_some() {
        for k in 0u32.. {
            match (doc.read_joints(k), doc.read_weights(k)) {
                (Some(j), Some(w)) => bo.push((j.into_u16().collect(), w.into_f32().collect())),
                _ => break,
            }
        }
    }
    let khop = p.khop.unwrap_or(&[]);
    let da = &mut l.da;
    for i in 0..n {
        let dau = da.xuong.len();
        for (j, w) in &bo {
            let (Some(j), Some(w)) = (j.get(i), w.get(i)) else { continue };
            for c in 0..4 {
                let ts = w[c];
                if !(ts > 0.0) || !ts.is_finite() {
                    continue;
                }
                let Some(&Some(x)) = khop.get(j[c] as usize) else { continue };
                match da.xuong[dau..].iter().position(|&cu| cu == x) {
                    Some(vt) => da.trong_so[dau + vt] += ts,
                    None => {
                        da.xuong.push(x);
                        da.trong_so.push(ts);
                    }
                }
            }
        }
        let tong: f32 = da.trong_so[dau..].iter().sum();
        if tong > 0.0 {
            da.trong_so[dau..].iter_mut().for_each(|w| *w /= tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
}
