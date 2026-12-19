//! Cơ sở cho `kiem_lat_mot_o.rs`: dựng 17 tư thế (cắt k = 6, LBS, xương phụ mặc định) + ba luật gán THAM CHIẾU độc lập
//! với `cong::gan_lat` (A = tâm khớp gần nhất; B = xương trọng số lớn nhất; C = khoảng cách tới ĐOẠN xương).
use crate::chung_cong::{antonia, lbs};
use std::collections::{HashMap, HashSet};
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the, VungDo};
use xuong_do_da::{lat, tu_the_chuan};
use xuong_kieu::kieu::*;
use xuong_phu::cau_hinh::them_mac_dinh;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

pub type Tam = [u32; 3];

pub struct Tt {
    pub ten: String,
    pub vds: Vec<VungDo>,
    pub moi: Vec<Vec3>,
    pub m: Vec<Mat4>,
}

pub fn cau_hinh() -> Vec<(&'static str, NhanVat)> {
    let nvp = them_mac_dinh(&antonia()).expect("dựng #14");
    let gg = them_vao(&nvp, &CauHinhNgon::GOC_GON).expect("GOC_GON");
    let gk = them_vao(&nvp, &CauHinhNgon::GOC_KE).expect("GOC_KE");
    vec![("mac_dinh", nvp), ("goc_gon", gg), ("goc_ke", gk)]
}

/// (nvk = nhân vật đã cắt k = 6, 17 tư thế) đúng như cổng dùng.
pub fn dung(nv: &NhanVat) -> (NhanVat, Vec<Tt>) {
    let nvk = cat_nhan_vat(nv, 6);
    let g = lbs(&nvk);
    let phu = xuong_phu::chuoi::mac_dinh();
    let tts = tu_the_chuan::bo_17(&nvk)
        .unwrap()
        .iter()
        .map(|t| {
            let (moi, _, m) = gan_tu_the(&nvk, g.as_ref(), &phu, t).unwrap();
            Tt { ten: t.ten.clone(), vds: t.vung.iter().map(|v| chuan_bi_vung(&nvk, v)).collect(), moi, m }
        })
        .collect();
    (nvk, tts)
}

pub fn hop(vds: &[VungDo]) -> Vec<Tam> {
    let mut h: Vec<Tam> = vds.iter().flat_map(|v| v.tam_nhom.iter().copied()).collect();
    h.sort_unstable();
    h.dedup();
    h
}

/// Tập tam giác (trong `tris`) lật ở lưới `moi`.
pub fn lat_set(nvk: &NhanVat, m: &[Mat4], moi: &[Vec3], tris: &[Tam]) -> HashSet<Tam> {
    lat::mat_na_lat(nvk, m, moi, tris).iter().zip(tris).filter(|x| *x.0).map(|x| *x.1).collect()
}

pub fn ten(nvk: &NhanVat, i: usize) -> String {
    nvk.khung.xuong.get(i).map(|x| x.ten.clone()).unwrap_or_default()
}

pub fn cen(d: &[Vec3], t: &Tam) -> DVec3 {
    (d[t[0] as usize].as_dvec3() + d[t[1] as usize].as_dvec3() + d[t[2] as usize].as_dvec3()) / 3.0
}

pub fn d_doan(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let ab = b - a;
    let s = if ab.length_squared() < 1e-24 { 0.0 } else { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) };
    p.distance(a + ab * s)
}

/// Ứng viên (chỉ số ô) chứa tam giác `t` trong nhóm đếm.
fn ung_vien(sets: &[HashSet<Tam>], t: &Tam) -> Vec<usize> {
    (0..sets.len()).filter(|&j| sets[j].contains(t)).collect()
}

fn chon<F: Fn(usize) -> f64>(uv: &[usize], f: F) -> Option<usize> {
    uv.iter().copied().min_by(|&a, &b| f(a).total_cmp(&f(b)))
}

/// Xương có tổng trọng số da lớn nhất của 3 đỉnh (hoà → chỉ số nhỏ).
pub fn xuong_chu(nvk: &NhanVat, t: &Tam) -> usize {
    let da = nvk.da.as_ref().unwrap();
    let mut w: HashMap<u32, f64> = HashMap::new();
    for &v in t {
        let (xs, ws) = da.hang(v as usize);
        for (x, wi) in xs.iter().zip(ws) {
            *w.entry(*x).or_default() += *wi as f64;
        }
    }
    let mut l: Vec<(u32, f64)> = w.into_iter().collect();
    l.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    l[0].0 as usize
}

/// Luật `r`: 'A' tâm khớp (Euclid đến đầu xương), 'B' xương chủ → ô của nó hoặc tổ tiên gần nhất là ô ứng viên,
/// 'C' khoảng cách tới đoạn xương, 'D' = B rồi A. Hoà → ô đứng trước. Trả tam giác → ô (None nếu luật B không có ô nào).
pub fn chu(nvk: &NhanVat, vds: &[VungDo], r: char) -> HashMap<Tam, Option<usize>> {
    if r == 'D' {
        // D = B, không có ô thì rơi về A (luật bảo toàn đủ)
        let a = chu(nvk, vds, 'A');
        return chu(nvk, vds, 'B').into_iter().map(|(t, j)| (t, j.or(a[&t]))).collect();
    }
    let sets: Vec<HashSet<Tam>> = vds.iter().map(|v| v.tam_nhom.iter().copied().collect()).collect();
    let k = &nvk.khung;
    hop(vds)
        .into_iter()
        .map(|t| {
            let uv = ung_vien(&sets, &t);
            let c = cen(&nvk.dinh, &t);
            let j = match r {
                'A' => chon(&uv, |j| c.distance_squared(k.dau(vds[j].vung.xuong).as_dvec3())),
                'C' => chon(&uv, |j| {
                    let i = vds[j].vung.xuong;
                    d_doan(c, k.dau(i).as_dvec3(), k.duoi(i).as_dvec3())
                }),
                _ => {
                    let mut b = Some(xuong_chu(nvk, &t));
                    let mut ra = None;
                    while let Some(x) = b {
                        if let Some(&j) = uv.iter().find(|&&j| vds[j].vung.xuong == x) {
                            ra = Some(j);
                            break;
                        }
                        b = k.xuong[x].cha;
                    }
                    ra
                }
            };
            (t, j)
        })
        .collect()
}
