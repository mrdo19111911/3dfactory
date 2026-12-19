//! Đọc từng primitive TRIANGLES thành `ManhDoc` (không gộp): duyệt scene cha trước con theo thứ tự mảng,
//! đỉnh nhân ma trận thế giới của nút, định thức < 0 thì đảo quấn, UV0, vật liệu, da.
//! Mọi kích cỡ lấy từ accessor đã được `kiem` chặn theo bộ đệm; thêm ngân sách tổng để file hỏng không bắt cấp phát vô hạn.
use super::da::{them_da, CachGan, DemDa};
use super::xuong::KhungDoc;
use super::Tep;
use crate::kieu::{LoiGlb, ManhDoc};
use glam::Mat4;
use xuong_kieu::kieu::{Da, Vec2, Vec3};

/// Trần tổng (số đỉnh + số chỉ số) của cả file: 2^26.
pub(super) const NGAN_SACH: usize = 1 << 26;

/// Các nút có lưới theo thứ tự duyệt scene: (chỉ số nút, ma trận thế giới).
/// Scene mặc định (hoặc scene đầu); không có scene → mọi nút gốc theo thứ tự chỉ số. Nút lặp/vòng → Err.
fn duyet(t: &Tep) -> Result<Vec<(usize, Mat4)>, LoiGlb> {
    let so = t.tai_lieu.nodes().count();
    let goc: Vec<usize> = match t.tai_lieu.default_scene().or_else(|| t.tai_lieu.scenes().next()) {
        Some(s) => s.nodes().map(|n| n.index()).collect(),
        None => {
            let mut co_cha = vec![false; so];
            t.tai_lieu.nodes().flat_map(|n| n.children().map(|c| c.index()).collect::<Vec<_>>()).for_each(|c| co_cha[c] = true);
            (0..so).filter(|&i| !co_cha[i]).collect()
        }
    };
    let nut: Vec<gltf::Node> = t.tai_lieu.nodes().collect();
    let mut da_tham = vec![false; so];
    let mut ngan_xep: Vec<(usize, Mat4)> = goc.iter().rev().map(|&i| (i, Mat4::IDENTITY)).collect();
    let mut ra = Vec::new();
    while let Some((i, cha)) = ngan_xep.pop() {
        let n = nut.get(i).ok_or_else(|| LoiGlb::DauVaoSai(format!("scene trỏ nút {i} ngoài mảng")))?;
        if std::mem::replace(&mut da_tham[i], true) {
            return Err(LoiGlb::DauVaoSai(format!("nút {i} được thăm hai lần (cây có vòng hoặc nút dùng chung)")));
        }
        let m = cha * Mat4::from_cols_array_2d(&n.transform().matrix());
        if n.mesh().is_some() {
            ra.push((i, m));
        }
        let con: Vec<usize> = n.children().map(|c| c.index()).collect();
        ngan_xep.extend(con.into_iter().rev().map(|c| (c, m)));
    }
    Ok(ra)
}

pub(crate) fn doc_manh(t: &Tep, k: &KhungDoc, canh_bao: &mut Vec<String>) -> Result<Vec<ManhDoc>, LoiGlb> {
    let mut ra = Vec::new();
    let mut con_lai = NGAN_SACH;
    let mut dem = DemDa::default();
    let nut_tat_ca: Vec<gltf::Node> = t.tai_lieu.nodes().collect();
    for (i, the_gioi) in duyet(t)? {
        let nut = &nut_tat_ca[i];
        let Some(luoi) = nut.mesh() else { continue };
        let khop: Option<Vec<Option<u32>>> =
            nut.skin().map(|s| s.joints().map(|j| k.xuong_cua_nut[j.index()].map(|x| x as u32)).collect());
        // Theo glTF: lưới có skin bỏ qua biến đổi của nút chứa nó.
        let bien_doi = if khop.is_some() { Mat4::IDENTITY } else { the_gioi };
        for pri in luoi.primitives() {
            if pri.mode() != gltf::mesh::Mode::Triangles {
                canh_bao.push(format!("mesh {} primitive {}: kiểu {:?} không phải tam giác, bỏ qua", luoi.index(), pri.index(), pri.mode()));
                continue;
            }
            let ctx = || format!("nút {i} mesh {} primitive {}", luoi.index(), pri.index());
            let mut m = doc_primitive(t, &pri, bien_doi, khop.as_deref(), &mut con_lai, &mut dem, canh_bao)
                .map_err(|e| LoiGlb::Doc(format!("{}: {e}", ctx())))?;
            // Tên nút đã có dạng "<đối tượng>|<vật liệu>" (kho quan_ao xuất từ Blender) → giữ nguyên, khớp khoá json.
            let ten_nut = nut.name().unwrap_or("");
            m.ten = if ten_nut.contains('|') { ten_nut.to_owned() } else { format!("{ten_nut}|{}", pri.material().name().unwrap_or("")) };
            (m.nut, m.luoi, m.primitive) = (i as u32, luoi.index() as u32, pri.index() as u32);
            ra.push(m);
        }
    }
    if dem.khop_ngoai > 0 {
        canh_bao.push(format!("{} ô trọng số trỏ joint ngoài skin 0, bị bỏ", dem.khop_ngoai));
    }
    Ok(ra)
}

pub(super) fn tieu(con_lai: &mut usize, so: usize) -> Result<(), String> {
    *con_lai = con_lai.checked_sub(so).ok_or("vượt ngân sách số đỉnh/chỉ số của cả file (2^26)")?;
    Ok(())
}

fn doc_primitive(
    t: &Tep,
    pri: &gltf::Primitive,
    bien_doi: Mat4,
    khop: Option<&[Option<u32>]>,
    con_lai: &mut usize,
    dem: &mut DemDa,
    canh_bao: &mut Vec<String>,
) -> Result<ManhDoc, String> {
    let doc = pri.reader(|b| t.bo_dem.get(b.index()).map(|d| &d.0[..]));
    let n = pri.get(&gltf::Semantic::Positions).ok_or("thiếu thuộc tính POSITION")?.count();
    tieu(con_lai, n)?;
    let mut dinh: Vec<Vec3> = doc.read_positions().map_or_else(Vec::new, |i| i.take(n).map(|v| bien_doi.transform_point3(Vec3::from_array(v))).collect());
    dinh.resize(n, bien_doi.transform_point3(Vec3::ZERO));
    if dinh.iter().any(|v| !v.is_finite()) {
        return Err("POSITION (sau khi nhân ma trận thế giới) có NaN/inf".into());
    }
    let chi_so: Vec<u32> = match pri.indices() {
        None => {
            tieu(con_lai, n)?;
            (0..n as u32).collect()
        }
        Some(a) => {
            tieu(con_lai, a.count())?;
            let mut v: Vec<u32> = doc.read_indices().map(|c| c.into_u32().collect()).unwrap_or_default();
            v.resize(a.count(), 0);
            v
        }
    };
    if chi_so.len() % 3 != 0 {
        canh_bao.push(format!("{} chỉ số không chia hết 3: bỏ {} chỉ số cuối", chi_so.len(), chi_so.len() % 3));
    }
    let dao = bien_doi.determinant() < 0.0;
    let mut tam = Vec::with_capacity(chi_so.len() / 3);
    for c in chi_so.chunks_exact(3) {
        if c.iter().any(|&i| i as usize >= n) {
            return Err(format!("chỉ số tam giác trỏ ra ngoài {n} đỉnh"));
        }
        tam.push(if dao { [c[0], c[2], c[1]] } else { [c[0], c[1], c[2]] });
    }
    let uv = doc_uv(pri, &doc, n)?;
    let da = khop.map(|kh| {
        let mut d = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
        them_da(&mut d, t, pri, &CachGan::Skin(kh), n, dem);
        d
    });
    Ok(ManhDoc { dinh, tam, uv, vat_lieu: pri.material().index().map(|i| i as u32), da, ..Default::default() })
}

/// TEXCOORD_0: count phải bằng số đỉnh, mọi giá trị hữu hạn; không có → rỗng.
pub(crate) fn doc_uv<'a, 's, F>(pri: &gltf::Primitive, doc: &gltf::mesh::Reader<'a, 's, F>, n: usize) -> Result<Vec<Vec2>, String>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    let Some(a) = pri.get(&gltf::Semantic::TexCoords(0)) else { return Ok(Vec::new()) };
    if a.count() != n {
        return Err(format!("TEXCOORD_0 có {} phần tử, POSITION có {n}", a.count()));
    }
    let uv: Vec<Vec2> = doc.read_tex_coords(0).map_or_else(Vec::new, |i| i.into_f32().take(n).map(Vec2::from_array).collect());
    if uv.len() != n {
        return Err(format!("TEXCOORD_0 đọc được {} phần tử, cần {n}", uv.len()));
    }
    if uv.iter().any(|u| !u.is_finite()) {
        return Err("TEXCOORD_0 có NaN/inf".into());
    }
    Ok(uv)
}
