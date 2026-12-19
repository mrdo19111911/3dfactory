//! Khung xương từ skin ĐẦU TIÊN, xếp CHA TRƯỚC CON. `Xuong::nghi` = ma trận thế giới lúc nghỉ của nút joint
//! (đã gồm mọi tổ tiên, kể cả tổ tiên không phải joint); IBM của file → `BoKhung::nghich_gan`.
use super::ten::{doc_vrm, ten_duy_nhat};
use super::Tep;
use crate::kieu::LoiGlb;
use glam::{Mat4, Quat, Vec3};
use std::collections::{HashMap, HashSet};
use xuong_kieu::kieu::{BoKhung, LopXuong, Trs, Xuong};

/// Khung đã đọc + các bảng phụ cho bước lưới và hoạt ảnh.
pub(crate) struct KhungDoc {
    pub khung: BoKhung,
    /// Nút glTF → chỉ số xương (None = nút không phải xương).
    pub xuong_cua_nut: Vec<Option<usize>>,
    /// Ma trận thế giới lúc nghỉ của MỌI nút (theo cây nút, không xét scene).
    pub the_gioi: Vec<Mat4>,
    /// Cha của từng nút.
    pub cha_nut: Vec<Option<usize>>,
    /// Theo xương: tích biến đổi các tổ tiên KHÔNG phải joint nằm giữa xương và xương cha (None = không có).
    pub truoc: Vec<Option<Mat4>>,
    /// Theo xương: TRS cục bộ nguyên gốc của nút (chưa nhân `truoc`).
    pub cuc_bo: Vec<Trs>,
}

pub(crate) fn trs_nut(n: &gltf::Node) -> Trs {
    let (t, r, s) = n.transform().decomposed();
    Trs { t: Vec3::from_array(t), r: Quat::from_array(r).normalize(), s: Vec3::from_array(s) }
}

/// Cha của từng nút, và ma trận thế giới của từng nút (cây bị vòng → Err).
fn cay_nut(t: &Tep) -> Result<(Vec<Option<usize>>, Vec<Mat4>), LoiGlb> {
    let so = t.tai_lieu.nodes().count();
    let mut cha = vec![None; so];
    for n in t.tai_lieu.nodes() {
        for c in n.children() {
            cha[c.index()] = Some(n.index());
        }
    }
    let cuc_bo: Vec<Mat4> = t.tai_lieu.nodes().map(|n| Mat4::from_cols_array_2d(&n.transform().matrix())).collect();
    let mut tg = vec![Mat4::IDENTITY; so];
    for (i, o) in tg.iter_mut().enumerate() {
        let (mut m, mut k, mut dem) = (cuc_bo[i], cha[i], 0);
        while let Some(p) = k {
            m = cuc_bo[p] * m;
            k = cha[p];
            dem += 1;
            if dem > so {
                return Err(LoiGlb::Doc("cây nút bị vòng lặp".into()));
            }
        }
        *o = m;
    }
    Ok((cha, tg))
}

/// Thứ tự mới (chỉ số joint cũ) sao cho cha đứng trước con; giữ thứ tự cũ nếu đã đúng.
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

/// IBM của skin (đủ `n` cái); thiếu accessor → đơn vị (quy ước glTF); thiếu một phần → đơn vị + cảnh báo.
fn doc_ibm(t: &Tep, skin: &gltf::Skin, n: usize, canh_bao: &mut Vec<String>) -> Vec<Mat4> {
    let mut v: Vec<Mat4> = match skin.reader(|b| t.bo_dem.get(b.index()).map(|d| &d.0[..])).read_inverse_bind_matrices() {
        Some(ds) => ds.take(n).map(|m| Mat4::from_cols_array_2d(&m)).collect(),
        None => Vec::new(),
    };
    if skin.inverse_bind_matrices().is_some() && v.len() < n {
        canh_bao.push(format!("skin 0: chỉ có {} inverseBindMatrix cho {n} joint, phần thiếu = đơn vị", v.len()));
    }
    v.resize(n, Mat4::IDENTITY);
    if v.iter().any(|m| !m.is_finite()) {
        canh_bao.push("skin 0: inverseBindMatrix có NaN/inf, thay bằng đơn vị".into());
        v.iter_mut().filter(|m| !m.is_finite()).for_each(|m| *m = Mat4::IDENTITY);
    }
    v
}

pub(crate) fn doc_khung(t: &Tep, canh_bao: &mut Vec<String>) -> Result<KhungDoc, LoiGlb> {
    let (cha_nut, tg) = cay_nut(t)?;
    let so_nut = tg.len();
    let mut kd = KhungDoc { khung: BoKhung::rong(), xuong_cua_nut: vec![None; so_nut], the_gioi: tg, cha_nut, truoc: vec![], cuc_bo: vec![] };
    let Some(skin) = t.tai_lieu.skins().next() else { return Ok(kd) };
    if t.tai_lieu.skins().count() > 1 {
        canh_bao.push("có nhiều skin: chỉ skin 0 làm khung xương".into());
    }
    let khop: Vec<gltf::Node> = skin.joints().collect();
    let n = khop.len();
    if n == 0 {
        return Err(LoiGlb::Doc("skin 0 không có joint nào".into()));
    }
    let ibm = doc_ibm(t, &skin, n, canh_bao);
    let mut nut_sang_cu = HashMap::new();
    for (j, nut) in khop.iter().enumerate() {
        if nut_sang_cu.insert(nut.index(), j).is_some() {
            return Err(LoiGlb::Doc(format!("skin 0 liệt kê nút {} hai lần", nut.index())));
        }
    }
    // Tổ tiên joint gần nhất; gom ma trận các tổ tiên không-joint trên đường đi.
    let local = |k: usize| t.tai_lieu.nodes().nth(k).map(|x| Mat4::from_cols_array_2d(&x.transform().matrix()));
    let (mut cha_cu, mut truoc_cu) = (vec![None; n], vec![None; n]);
    for (j, nut) in khop.iter().enumerate() {
        let (mut gom, mut i) = (Mat4::IDENTITY, kd.cha_nut[nut.index()]);
        while let Some(k) = i {
            if let Some(&c) = nut_sang_cu.get(&k) {
                cha_cu[j] = Some(c);
                break;
            }
            gom = local(k).unwrap_or(Mat4::IDENTITY) * gom;
            i = kd.cha_nut[k];
        }
        truoc_cu[j] = Some(gom).filter(|m| !m.abs_diff_eq(Mat4::IDENTITY, 1e-7));
    }
    let thu_tu = xep_cha_truoc(&cha_cu);
    let mut cu_sang_moi = vec![0usize; n];
    thu_tu.iter().enumerate().for_each(|(moi, &cu)| cu_sang_moi[cu] = moi);
    let mut ds = Vec::with_capacity(n);
    let mut da_co = HashSet::new();
    for &cu in &thu_tu {
        let nut = &khop[cu];
        let ten = ten_duy_nhat(nut.name(), nut.index(), &mut da_co, canh_bao);
        let nghi = kd.the_gioi[nut.index()];
        ds.push(Xuong { ten, cha: cha_cu[cu].map(|c| cu_sang_moi[c]), nghi, dai: 0.0, lop: LopXuong::Chinh });
        kd.truoc.push(truoc_cu[cu]);
        kd.cuc_bo.push(trs_nut(nut));
    }
    dat_do_dai(&mut ds);
    for (&nut, &cu) in &nut_sang_cu {
        kd.xuong_cua_nut[nut] = Some(cu_sang_moi[cu]);
    }
    let vrm = doc_vrm(&t.json, &kd.xuong_cua_nut, canh_bao);
    let mut khung = BoKhung::moi(ds, vrm).map_err(|e| LoiGlb::Doc(format!("khung xương sai: {e}")))?;
    let nghich: Vec<Mat4> = thu_tu.iter().map(|&cu| ibm[cu]).collect();
    khung.dat_nghich_gan(Some(nghich)).map_err(|e| LoiGlb::Doc(format!("nghịch gắn sai: {e}")))?;
    kd.khung = khung;
    Ok(kd)
}

/// Độ dài xương = khoảng cách tới đầu xương con gần nhất; xương lá lấy độ dài của cha (gốc lá: 0).
fn dat_do_dai(ds: &mut [Xuong]) {
    let dau: Vec<Vec3> = ds.iter().map(|x| x.nghi.w_axis.truncate()).collect();
    let mut dai = vec![f32::INFINITY; ds.len()];
    for (i, x) in ds.iter().enumerate() {
        if let Some(c) = x.cha {
            dai[c] = dai[c].min(dau[i].distance(dau[c]));
        }
    }
    for i in 0..ds.len() {
        let d = if dai[i].is_finite() { dai[i] } else { ds[i].cha.map_or(0.0, |c| ds[c].dai) };
        ds[i].dai = if d.is_finite() { d } else { 0.0 };
    }
}

impl KhungDoc {
    /// Lưới KHÔNG skin ở nút `nut` (lỗi cũ #1): (biến đổi nướng vào đỉnh, xương tổ tiên gần nhất kể cả chính nút).
    /// Có xương x: q = (W_x·IBM_x)⁻¹·W_nút·p, nên khi gắn da W_x(tư thế)·IBM_x·q đi theo xương x và lúc nghỉ
    /// trùng cảnh glTF. Không có xương (hoặc ma trận suy biến) → nướng W_nút, đứng yên.
    pub(crate) fn gan_cung(&self, nut: usize) -> (Mat4, Option<u32>) {
        let w_nut = self.the_gioi[nut];
        let cha = &self.cha_nut;
        let (mut i, mut dem) = (Some(nut), 0);
        while let Some(k) = i {
            if let Some(x) = self.xuong_cua_nut[k] {
                let m = self.the_gioi[k] * self.khung.nghich_gan_cua(x);
                let det = m.determinant();
                if det.is_finite() && det.abs() > 1e-12 {
                    return (m.inverse() * w_nut, Some(x as u32));
                }
                break;
            }
            i = cha[k];
            dem += 1;
            if dem > cha.len() {
                break;
            }
        }
        (w_nut, None)
    }
}
