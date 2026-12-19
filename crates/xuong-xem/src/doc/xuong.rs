//! Khung xương: joint của skin đầu tiên, xếp lại CHA TRƯỚC CON.
use super::Tep;
use crate::kieu::{Trs, Xuong};
use glam::{Mat4, Quat, Vec3};
use std::collections::HashMap;

/// Khung xương đã xếp lại, kèm thông tin để đổi chỉ số ở da và hoạt ảnh.
pub(crate) struct BoXuong {
    pub xuong: Vec<Xuong>,
    /// Chỉ số nút glTF → chỉ số xương (đã xếp lại).
    pub nut_sang_xuong: HashMap<usize, usize>,
    /// Biến đổi thế giới của các tổ tiên KHÔNG phải joint, đã nhân vào `nghi` (None = không có).
    pub truoc: Vec<Option<Mat4>>,
    /// TRS cục bộ nguyên gốc của nút (chưa nhân `truoc`), dùng khi hoạt ảnh chỉ có một phần kênh.
    pub cuc_bo: Vec<Trs>,
}

/// Cha của từng nút trong tài liệu.
pub(crate) fn cha_cua_nut(tl: &gltf::Document) -> Vec<Option<usize>> {
    let mut cha = vec![None; tl.nodes().count()];
    for n in tl.nodes() {
        for c in n.children() {
            cha[c.index()] = Some(n.index());
        }
    }
    cha
}

pub(crate) fn trs_nut(n: &gltf::Node) -> Trs {
    let (t, r, s) = n.transform().decomposed();
    Trs { t: Vec3::from_array(t), r: Quat::from_array(r).normalize(), s: Vec3::from_array(s) }
}

pub(crate) fn ma_tran_nut(n: &gltf::Node) -> Mat4 {
    Mat4::from_cols_array_2d(&n.transform().matrix())
}

pub(crate) fn tach(m: Mat4) -> Trs {
    let (s, r, t) = m.to_scale_rotation_translation();
    Trs { t, r, s }
}

/// Ma trận thế giới của một nút (nhân dọc chuỗi tổ tiên).
pub(crate) fn the_gioi_nut(tl: &gltf::Document, cha: &[Option<usize>], nut: usize) -> Mat4 {
    let mut m = Mat4::IDENTITY;
    let (mut i, mut dem) = (Some(nut), 0);
    while let Some(k) = i {
        let Some(n) = tl.nodes().nth(k) else { break };
        m = ma_tran_nut(&n) * m;
        i = cha.get(k).copied().flatten();
        dem += 1;
        if dem > cha.len() {
            break; // cây nút bị vòng: dừng thay vì lặp mãi
        }
    }
    m
}

/// Thứ tự mới (danh sách chỉ số joint cũ) sao cho cha luôn đứng trước con; giữ nguyên thứ tự cũ nếu đã đúng.
fn xep_cha_truoc(cha_cu: &[Option<usize>]) -> Vec<usize> {
    let n = cha_cu.len();
    let mut da_xep = vec![false; n];
    let mut thu_tu = Vec::with_capacity(n);
    for j in 0..n {
        let mut chuoi = Vec::new();
        let mut i = Some(j);
        while let Some(k) = i {
            if da_xep[k] || chuoi.len() > n {
                break;
            }
            da_xep[k] = true;
            chuoi.push(k);
            i = cha_cu[k];
        }
        thu_tu.extend(chuoi.into_iter().rev());
    }
    thu_tu
}

/// Đọc khung xương từ skin đầu tiên. File không có skin → khung rỗng.
pub(crate) fn doc_xuong(t: &Tep, cha_nut: &[Option<usize>]) -> Result<BoXuong, String> {
    let rong = BoXuong { xuong: vec![], nut_sang_xuong: HashMap::new(), truoc: vec![], cuc_bo: vec![] };
    let Some(skin) = t.tai_lieu.skins().next() else { return Ok(rong) };
    let khop: Vec<gltf::Node> = skin.joints().collect();
    let n = khop.len();
    if n == 0 {
        return Err("Skin đầu tiên không có joint nào".into());
    }
    let nghich: Vec<Mat4> = match skin.reader(|b| t.lay(b)).read_inverse_bind_matrices() {
        Some(ds) => ds.map(|m| Mat4::from_cols_array_2d(&m)).collect(),
        None => vec![],
    };
    // Nút → chỉ số joint cũ (lấy lần xuất hiện đầu nếu file lặp joint).
    let mut nut_sang_cu = HashMap::new();
    for (j, nut) in khop.iter().enumerate() {
        nut_sang_cu.entry(nut.index()).or_insert(j);
    }
    // Leo lên tìm tổ tiên joint gần nhất; gom ma trận các tổ tiên không-joint trên đường đi.
    let mut cha_cu = vec![None; n];
    let mut truoc_cu = vec![None; n];
    for (j, nut) in khop.iter().enumerate() {
        let mut gom: Option<Mat4> = None;
        let (mut i, mut dem) = (cha_nut[nut.index()], 0);
        while let Some(k) = i {
            if let Some(&c) = nut_sang_cu.get(&k) {
                cha_cu[j] = Some(c).filter(|&c| c != j);
                break;
            }
            let to_tien = t.tai_lieu.nodes().nth(k).ok_or("Cây nút tham chiếu nút không tồn tại")?;
            gom = Some(ma_tran_nut(&to_tien) * gom.unwrap_or(Mat4::IDENTITY));
            i = cha_nut[k];
            dem += 1;
            if dem > cha_nut.len() {
                return Err("Cây nút của file bị vòng lặp".into());
            }
        }
        truoc_cu[j] = gom.filter(|m| !m.abs_diff_eq(Mat4::IDENTITY, 1e-7));
    }
    let thu_tu = xep_cha_truoc(&cha_cu);
    if thu_tu.len() != n {
        return Err("Quan hệ cha–con của các joint bị vòng lặp".into());
    }
    let mut cu_sang_moi = vec![0usize; n];
    for (moi, &cu) in thu_tu.iter().enumerate() {
        cu_sang_moi[cu] = moi;
    }
    let mut bx = rong;
    for &cu in &thu_tu {
        let nut = &khop[cu];
        let cuc_bo = trs_nut(nut);
        let nghi = match truoc_cu[cu] {
            Some(m) => tach(m * cuc_bo.ma_tran()),
            None => cuc_bo,
        };
        bx.xuong.push(Xuong {
            ten: nut.name().map(str::to_owned).unwrap_or_else(|| format!("xuong_{cu}")),
            cha: cha_cu[cu].map(|c| cu_sang_moi[c]),
            nghi,
            nghich_gan: nghich.get(cu).copied().unwrap_or(Mat4::IDENTITY),
        });
        bx.truoc.push(truoc_cu[cu]);
        bx.cuc_bo.push(cuc_bo);
    }
    bx.nut_sang_xuong = nut_sang_cu.into_iter().map(|(nut, cu)| (nut, cu_sang_moi[cu])).collect();
    Ok(bx)
}

/// Lưới không skin: (biến đổi nướng vào đỉnh, xương tổ tiên gần nhất kể cả chính nút). Có xương x thì đỉnh
/// q = (W_x·IBM_x)⁻¹·W_nút·p, nên khi gắn da W_x(tư thế)·IBM_x·q = W_x(tư thế)·W_x(nghỉ)⁻¹·W_nút·p: đi theo xương,
/// và tư thế nghỉ trùng cảnh glTF kể cả khi IBM của file không khớp tư thế nghỉ. Không có xương → như cũ.
pub(crate) fn gan_cung(t: &Tep, cha_nut: &[Option<usize>], bx: &BoXuong, nut: usize) -> (Mat4, Option<u32>) {
    let w_nut = the_gioi_nut(&t.tai_lieu, cha_nut, nut);
    let (mut i, mut dem) = (Some(nut), 0);
    while let Some(k) = i {
        if let Some(x) = bx.nut_sang_xuong.get(&k).and_then(|&x| bx.xuong.get(x).map(|xg| (x, xg))) {
            let m = the_gioi_nut(&t.tai_lieu, cha_nut, k) * x.1.nghich_gan;
            let det = m.determinant();
            if det.is_finite() && det.abs() > 1e-12 {
                return (m.inverse() * w_nut, Some(x.0 as u32));
            }
            break; // ma trận suy biến: giữ hành vi cũ (đứng yên)
        }
        i = cha_nut.get(k).copied().flatten();
        dem += 1;
        if dem > cha_nut.len() {
            break; // cây nút bị vòng
        }
    }
    (w_nut, None)
}
