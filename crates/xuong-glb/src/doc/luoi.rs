//! Gộp mọi primitive tam giác của mọi nút có lưới thành một lưới (cộng dồn chỉ số), mỗi primitive một
//! `NhomLuoi`; đọc NORMAL (nếu mọi primitive có), TEXCOORD_0 (nếu mọi primitive có); da CSR (`da.rs`);
//! nút gạt (`hinh.rs`). Các primitive của một nút dùng chung bộ đỉnh (cùng accessor) thì chỉ đọc đỉnh một lần. Lưới không skin là con của xương thì gắn cứng vào xương đó (lỗi cũ #1).
use super::da::{them_da, CachGan, DemDa};
use super::hinh::{dang_ky_hinh, them_delta};
use super::manh::{tieu, NGAN_SACH};
use super::xuong::KhungDoc;
use super::Tep;
use crate::kieu::LoiGlb;
use glam::{Mat3, Mat4};
use std::collections::HashMap;
use xuong_kieu::kieu::{Da, Hinh, LoaiBe, NhomLuoi, Vec2, Vec3};

/// Chỉ số vật liệu tạm của primitive không có vật liệu (đổi ở `doc()`).
pub(crate) const MAC_DINH: u32 = u32::MAX;

/// Lưới đã gộp.
pub(crate) struct LuoiDoc {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub uv: Option<Vec<Vec2>>,
    pub phap: Option<Vec<Vec3>>,
    pub nhom: Vec<NhomLuoi>,
    pub da: Option<Da>,
    pub hinh: Vec<Hinh>,
    /// mesh glTF → chỉ số `Hinh` của từng morph target (để đọc kênh weights).
    pub hinh_cua_luoi: HashMap<usize, Vec<usize>>,
}

/// Bộ gom trong lúc đọc (uv/phap: None khi đã gặp một primitive thiếu).
struct Gom {
    l: LuoiDoc,
    uv: Option<Vec<Vec2>>,
    phap: Option<Vec<Vec3>>,
    da: Da,
    dem: DemDa,
    /// Ngân sách (đỉnh + chỉ số) còn lại của cả tệp, chung với `doc_bo`.
    con_lai: usize,
}

pub(crate) fn doc_luoi(t: &Tep, k: &KhungDoc, canh_bao: &mut Vec<String>) -> Result<LuoiDoc, LoiGlb> {
    let l = LuoiDoc { dinh: vec![], tam: vec![], uv: None, phap: None, nhom: vec![], da: None, hinh: vec![], hinh_cua_luoi: HashMap::new() };
    let da = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
    let mut g = Gom { l, uv: Some(vec![]), phap: Some(vec![]), da, dem: DemDa::default(), con_lai: NGAN_SACH };
    for nut in t.tai_lieu.nodes() {
        let Some(luoi) = nut.mesh() else { continue };
        let khop: Option<Vec<Option<u32>>> = nut.skin().map(|s| s.joints().map(|j| k.xuong_cua_nut[j.index()].map(|x| x as u32)).collect());
        if nut.skin().is_some_and(|s| s.index() != 0) {
            canh_bao.push(format!("nút {} dùng skin khác skin 0: đổi chỉ số qua nút, joint ngoài skin 0 bị bỏ", nut.index()));
        }
        // Theo glTF: lưới có skin bỏ qua biến đổi của nút chứa nó.
        let (bien_doi, gan) = match &khop {
            Some(kh) => (Mat4::IDENTITY, CachGan::Skin(kh)),
            None => match k.gan_cung(nut.index()) {
                (m, Some(x)) => (m, CachGan::Cung(x)),
                (m, None) => (m, CachGan::Khong),
            },
        };
        let bang = dang_ky_hinh(&t.json, &luoi, &mut g.l.hinh, canh_bao);
        g.l.hinh_cua_luoi.insert(luoi.index(), bang.clone());
        let mut da_doc: HashMap<String, u32> = HashMap::new(); // bộ đỉnh → chỗ bắt đầu trong lưới gộp
        for pri in luoi.primitives() {
            if pri.mode() != gltf::mesh::Mode::Triangles {
                canh_bao.push(format!("mesh {} primitive {}: kiểu {:?} không phải tam giác, bỏ qua", luoi.index(), pri.index(), pri.mode()));
                continue;
            }
            let j = &t.json["meshes"][luoi.index()]["primitives"][pri.index()];
            let khoa = format!("{} {}", j["attributes"], j["targets"]);
            let goc = match da_doc.get(&khoa) {
                Some(&goc) => Ok(goc),
                None => them_dinh(&mut g, t, &pri, bien_doi, &gan, &bang).inspect(|&goc| _ = da_doc.insert(khoa, goc)),
            };
            goc.and_then(|goc| them_tam(&mut g, t, &pri, goc))
                .map_err(|e| LoiGlb::Doc(format!("mesh {} primitive {}: {e}", luoi.index(), pri.index())))?;
        }
    }
    if g.dem.dinh_toan_0 > 0 {
        canh_bao.push(format!("{} đỉnh có skin nhưng toàn trọng số 0 (đứng yên)", g.dem.dinh_toan_0));
    }
    if g.dem.khop_ngoai > 0 {
        canh_bao.push(format!("{} ô trọng số trỏ joint ngoài skin 0, bị bỏ", g.dem.khop_ngoai));
    }
    if g.l.dinh.is_empty() {
        canh_bao.push("tệp không có lưới tam giác nào".into());
    }
    let co_dinh = !g.l.dinh.is_empty();
    g.l.uv = g.uv.filter(|_| co_dinh);
    g.l.phap = g.phap.filter(|_| co_dinh);
    g.l.da = (k.khung.so_xuong() > 0).then_some(g.da);
    Ok(g.l)
}

/// Thêm bộ đỉnh của `pri`; trả chỉ số đỉnh đầu.
fn them_dinh(g: &mut Gom, t: &Tep, pri: &gltf::Primitive, bien_doi: Mat4, gan: &CachGan, bang: &[usize]) -> Result<u32, String> {
    let doc = pri.reader(|b| t.bo_dem.get(b.index()).map(|d| &d.0[..]));
    let goc = u32::try_from(g.l.dinh.len()).map_err(|_| "quá nhiều đỉnh (vượt 2^32)")?;
    let a_vt = pri.get(&gltf::Semantic::Positions).ok_or("thiếu thuộc tính POSITION")?;
    let n = a_vt.count();
    tieu(&mut g.con_lai, n)?;
    let mut vi_tri: Vec<Vec3> = match doc.read_positions() {
        Some(i) => i.take(n).map(|v| bien_doi.transform_point3(Vec3::from_array(v))).collect(),
        None => Vec::new(),
    };
    vi_tri.resize(n, bien_doi.transform_point3(Vec3::ZERO));
    if vi_tri.iter().any(|v| !v.is_finite()) {
        return Err("POSITION có NaN/inf".into());
    }
    g.l.dinh.extend(vi_tri);
    them_phu(g, pri, &doc, n, bien_doi)?;
    them_da(&mut g.da, t, pri, gan, n, &mut g.dem);
    them_delta(t, pri, bang, &mut g.l.hinh, goc, n, bien_doi);
    Ok(goc)
}

/// Thêm tam giác + nhóm của `pri`, đỉnh bắt đầu ở `goc`.
fn them_tam(g: &mut Gom, t: &Tep, pri: &gltf::Primitive, goc: u32) -> Result<(), String> {
    let doc = pri.reader(|b| t.bo_dem.get(b.index()).map(|d| &d.0[..]));
    let n = pri.get(&gltf::Semantic::Positions).map_or(0, |a| a.count());
    let chi_so: Vec<u32> = match pri.indices() {
        None => {
            tieu(&mut g.con_lai, n)?;
            (0..n as u32).collect()
        }
        Some(a) => {
            tieu(&mut g.con_lai, a.count())?;
            let mut v: Vec<u32> = doc.read_indices().map(|c| c.into_u32().collect()).unwrap_or_default();
            v.resize(a.count(), 0);
            v
        }
    };
    let dau_tam = g.l.tam.len() as u32;
    for c in chi_so.chunks_exact(3) {
        if c.iter().any(|&i| i as usize >= n) {
            return Err(format!("chỉ số tam giác trỏ ra ngoài {n} đỉnh"));
        }
        g.l.tam.push([goc + c[0], goc + c[1], goc + c[2]]);
    }
    // Không có vật liệu → MAC_DINH (mod.rs đổi thành vật liệu mặc định thêm cuối danh sách).
    let vat_lieu = pri.material().index().map_or(MAC_DINH, |i| i as u32);
    g.l.nhom.push(NhomLuoi { tam: dau_tam..g.l.tam.len() as u32, vat_lieu, loai: LoaiBe::Da });
    Ok(())
}

/// Pháp tuyến và UV0: chỉ giữ khi MỌI primitive có (thiếu ở một primitive → bỏ cả mảng).
fn them_phu<'a, 's, F>(g: &mut Gom, pri: &gltf::Primitive, doc: &gltf::mesh::Reader<'a, 's, F>, n: usize, bien_doi: Mat4) -> Result<(), String>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    let phap_mt = Mat3::from_mat4(bien_doi).inverse().transpose();
    let phap: Option<Vec<Vec3>> = doc.read_normals().map(|i| {
        i.take(n).map(|p| don_vi(phap_mt * Vec3::from_array(p))).collect()
    });
    match (g.phap.as_mut(), phap) {
        (Some(v), Some(p)) if p.len() == n => v.extend(p),
        _ => g.phap = None,
    }
    // UV0 sai count / NaN → Err (file hỏng); thiếu ở một primitive → bỏ cả mảng.
    let uv = super::manh::doc_uv(pri, doc, n)?;
    match (g.uv.as_mut(), uv.is_empty()) {
        (Some(v), false) => v.extend(uv),
        _ => g.uv = None,
    }
    Ok(())
}

/// Chuẩn hoá; vector 0/NaN → (0, 1, 0).
fn don_vi(v: Vec3) -> Vec3 {
    let u = v.normalize_or_zero();
    if u == Vec3::ZERO || !u.is_finite() { Vec3::Y } else { u }
}
