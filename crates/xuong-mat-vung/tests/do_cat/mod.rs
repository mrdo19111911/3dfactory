//! Đo xuyên ĐỘC LẬP với hàm tạo hình (chỉ dùng mốc khoé/giữa môi và lưới nghỉ), hai kiểu, cùng một phép cắt
//! cạnh–tam giác (Möller–Trumbore), so cặp với lưới nghỉ, TÍNH CẢ khoé:
//! - có nhãn (`DoCat::cat`): cạnh môi này × tam giác môi kia (nhãn trên/dưới bằng trắc địa riêng);
//! - không nhãn (`DoCat::tu_cat`): mọi cạnh da × mọi tam giác da gần miệng (< 45 mm) không chung đỉnh — bắt cả môi
//!   tự gập (Roll).
//!
//! Khe theo cột 1 mm (đỉnh mỗi môi cách mặt môi kia < 2,5 mm ở lưới nghỉ) + luật bỏ cột: `khe`.
#![allow(dead_code, unused_imports)] // module đo dùng chung qua #[path]/mod: mỗi test chỉ dùng một phần

mod khe;

pub use khe::R_BO;

use std::collections::HashMap;
use xuong_kieu::kieu::Vec3;
use xuong_mat_hinh::be_mat::gan_nhat_tam;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_hinh::trac_dia::khoang_cach;
use xuong_mat_vung::moi_ep_cat::cat_canh;

/// Khoá cặp cắt: (cạnh a < b, tam giác, chiều: 0 = cạnh trên/tam dưới, 1 = ngược lại, 2 = không nhãn).
pub type Cap = (u32, u32, [u32; 3], u8);

/// Bán kính quanh tâm miệng của phép đo không nhãn (m) và ô lưới băm (m).
const R_TU_CAT: f32 = 0.045;
const O_BAM: f32 = 0.003;

pub struct DoCat {
    pub tam: Vec3,
    pub truc: [Vec3; 3],
    pub nua_rong: f32,
    /// Nhãn trong vùng miệng: 1 = môi trên, 2 = môi dưới, 0 = ngoài.
    pub nhan: Vec<u8>,
    canh: [Vec<(u32, u32)>; 2],
    tam_moi: [Vec<[u32; 3]>; 2],
    tam_gan: Vec<[u32; 3]>,
    canh_gan: Vec<(u32, u32)>,
    pub gan0: Vec<bool>,
    nghi: Vec<Vec3>,
    /// x khung (m) các điểm giao cặp cắt sẵn ở lưới nghỉ (luật bỏ cột, `khe`).
    x_cai: Vec<f32>,
}

/// Khoảng cách từ `p` tới mặt `tam` trên dáng `q`.
pub fn gan_mat(p: Vec3, tam: &[[u32; 3]], q: &[Vec3]) -> f32 {
    tam.iter().map(|t| p.distance(gan_nhat_tam(p, q[t[0] as usize], q[t[1] as usize], q[t[2] as usize]).0)).fold(f32::INFINITY, f32::min)
}

/// Cạnh không trùng của tập tam giác.
fn canh_cua(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut e: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |j| (t[j].min(t[(j + 1) % 3]), t[j].max(t[(j + 1) % 3])))).collect();
    e.sort_unstable();
    e.dedup();
    e
}

impl DoCat {
    /// `khoe` = [trái, phải], `giua` = [giữa gờ trên, giữa gờ dưới] (chỉ số đỉnh), `tam` = tam giác da.
    pub fn moi(nghi: &[Vec3], tam: &[[u32; 3]], khoe: [u32; 2], giua: [u32; 2]) -> Self {
        let (pl, pr) = (nghi[khoe[0] as usize], nghi[khoe[1] as usize]);
        let ex = (pl - pr).normalize();
        let ey = (Vec3::Y - ex * ex.y).normalize();
        let (c, nua) = ((pl + pr) * 0.5, 0.5 * pl.distance(pr));
        let f = |p: Vec3| Vec3::new((p - c).dot(ex), (p - c).dot(ey), (p - c).dot(ex.cross(ey)));
        let n = nghi.len();
        let mut da = vec![false; n];
        tam.iter().flatten().for_each(|&i| da[i as usize] = true);
        let vung: Vec<bool> = (0..n).map(|i| { let q = f(nghi[i]); da[i] && q.x.abs() <= 1.1 * nua && q.y.abs() < 0.02 && q.z > -0.02 }).collect();
        let ke = Ke::tu_tam(tam, n);
        let (dt, dd) = (khoang_cach(nghi, &ke, &[giua[0]], 0.09), khoang_cach(nghi, &ke, &[giua[1]], 0.09));
        let nhan: Vec<u8> = (0..n).map(|i| if !vung[i] { 0 } else if dt[i] < dd[i] { 1 } else if dd[i] < dt[i] { 2 } else { 0 }).collect();
        let tam_moi = [1u8, 2].map(|k| tam.iter().filter(|t| t.iter().all(|&i| nhan[i as usize] == k)).copied().collect::<Vec<_>>());
        let canh = [canh_cua(&tam_moi[0]), canh_cua(&tam_moi[1])];
        let tam_gan: Vec<[u32; 3]> = tam.iter().filter(|t| t.iter().any(|&i| nghi[i as usize].distance(c) < R_TU_CAT)).copied().collect();
        let canh_gan = canh_cua(&tam_gan);
        let gan0 = (0..n).map(|i| nhan[i] > 0 && gan_mat(nghi[i], &tam_moi[2 - nhan[i] as usize], nghi) < 2.5e-3).collect();
        let mut dc = DoCat { tam: c, truc: [ex, ey, ex.cross(ey)], nua_rong: nua, nhan, canh, tam_moi, tam_gan, canh_gan, gan0, nghi: nghi.to_vec(), x_cai: Vec::new() };
        let (a, b) = (dc.cat(nghi), dc.tu_cat(nghi));
        dc.x_cai = dc.tinh_x_cai(&[&a, &b]);
        dc
    }

    /// Tam giác thuần một môi (0 = trên, 1 = dưới).
    pub fn tam_moi_cua(&self, k: usize) -> Vec<[u32; 3]> {
        self.tam_moi[k].clone()
    }

    /// u chuẩn hoá (−1 khoé phải, +1 khoé trái) của đỉnh ở lưới nghỉ.
    pub fn u(&self, i: usize) -> f32 {
        (self.nghi[i] - self.tam).dot(self.truc[0]) / self.nua_rong
    }

    /// Có nhãn: mọi cặp (cạnh môi này, tam giác môi kia) cắt nhau trên dáng `p` → độ sâu (m).
    pub fn cat(&self, p: &[Vec3]) -> HashMap<Cap, f32> {
        let mut out = HashMap::new();
        for k in 0..2 {
            for &(a, b) in &self.canh[k] {
                for t in &self.tam_moi[1 - k] {
                    if let Some(d) = cat_canh(p[a as usize], p[b as usize], t.map(|i| p[i as usize])) {
                        out.insert((a, b, *t, k as u8), d);
                    }
                }
            }
        }
        out
    }

    /// Không nhãn: mọi cạnh da × mọi tam giác da gần miệng, không chung đỉnh (lưới băm theo hộp bao trên dáng `p`).
    pub fn tu_cat(&self, p: &[Vec3]) -> HashMap<Cap, f32> {
        let o = |v: Vec3| (v / O_BAM).floor().as_ivec3();
        let hop = |ds: &[u32]| ds.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &i| (lo.min(p[i as usize]), hi.max(p[i as usize])));
        let mut bam: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
        for (k, t) in self.tam_gan.iter().enumerate() {
            let (lo, hi) = hop(t);
            let (a, b) = (o(lo), o(hi));
            for x in a.x..=b.x {
                for y in a.y..=b.y {
                    for z in a.z..=b.z {
                        bam.entry((x, y, z)).or_default().push(k);
                    }
                }
            }
        }
        let mut out = HashMap::new();
        let mut thay = vec![usize::MAX; self.tam_gan.len()];
        for (e, &(a, b)) in self.canh_gan.iter().enumerate() {
            let (lo, hi) = hop(&[a, b]);
            let (c0, c1) = (o(lo), o(hi));
            for x in c0.x..=c1.x {
                for y in c0.y..=c1.y {
                    for z in c0.z..=c1.z {
                        for &k in bam.get(&(x, y, z)).map(|v| v.as_slice()).unwrap_or(&[]) {
                            let t = self.tam_gan[k];
                            if thay[k] == e || t.contains(&a) || t.contains(&b) {
                                continue;
                            }
                            thay[k] = e;
                            if let Some(d) = cat_canh(p[a as usize], p[b as usize], t.map(|i| p[i as usize])) {
                                out.insert((a, b, t, 2), d);
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

/// Chấm TUYỆT ĐỐI (lưới nghỉ đã gỡ cặp môi cài sẵn, quyết định 2026-12-11): mọi cặp cắt trên dáng `p`, có nhãn và
/// không nhãn, KHÔNG trừ cặp nghỉ.
#[derive(Clone, Copy, Debug, Default)]
pub struct XuyenTuyetDoi {
    /// Số cặp có nhãn / không nhãn (mọi độ sâu).
    pub so_nhan: usize,
    pub so_khong: usize,
    /// Số cặp (hai kiểu cộng lại) sâu hơn ngưỡng.
    pub so_qua: usize,
    /// Sâu nhất (m).
    pub sau: f32,
}

impl DoCat {
    /// Xuyên tuyệt đối trên dáng `p` với ngưỡng `nguong` (m).
    pub fn xuyen(&self, p: &[Vec3], nguong: f32) -> XuyenTuyetDoi {
        let (a, b) = (self.cat(p), self.tu_cat(p));
        let qua = |m: &HashMap<Cap, f32>| m.values().filter(|&&d| d > nguong).count();
        let sau = a.values().chain(b.values()).fold(0.0f32, |x, &d| x.max(d));
        XuyenTuyetDoi { so_nhan: a.len(), so_khong: b.len(), so_qua: qua(&a) + qua(&b), sau }
    }
}

/// Hai cạnh lưới nghỉ cách nhau dưới mức này (m) coi là chạm suy biến — CHỈ để in số "có miễn" so với vòng 3;
/// chấm đạt/hỏng dùng số KHÔNG miễn.
const SUY_BIEN: f32 = 2.0e-5;

/// Cặp cắt mới so với lưới nghỉ: không miễn (mọi cặp mới) và có miễn ("trượt cạnh chung", chỉ để so).
#[derive(Clone, Copy, Debug, Default)]
pub struct CapMoi {
    pub so: usize,
    /// Độ sâu lớn nhất (m) của mọi cặp mới.
    pub sau: f32,
    pub so_mien: usize,
    /// Độ sâu lớn nhất (m) khi đã trừ cặp được miễn.
    pub sau_co_mien: f32,
}

impl DoCat {
    /// Cặp cắt MỚI so với lưới nghỉ. Số "có miễn" loại thêm các cặp: cạnh E đã cắt tam giác T' ở lưới nghỉ, nay cắt
    /// tam giác T kề T' qua cạnh chung F, và ở lưới nghỉ E với F gần như chạm (< `SUY_BIEN`, đường thẳng).
    pub fn cap_moi(&self, nghi: &HashMap<Cap, f32>, sau: &HashMap<Cap, f32>) -> CapMoi {
        let q = |i: u32| self.nghi[i as usize];
        let cham = |a: u32, b: u32, f: [u32; 2]| {
            let (u, v) = (q(b) - q(a), q(f[1]) - q(f[0]));
            let n = u.cross(v);
            n.length() > 1e-12 && (q(a) - q(f[0])).dot(n).abs() / n.length() < SUY_BIEN
        };
        let truot = |&(a, b, t, k): &Cap| {
            nghi.keys().filter(|c| c.0 == a && c.1 == b && c.3 == k).any(|c| {
                let chung: Vec<u32> = t.iter().copied().filter(|i| c.2.contains(i)).collect();
                chung.len() == 2 && cham(a, b, [chung[0], chung[1]])
            })
        };
        let mut r = CapMoi::default();
        for (k, &d) in sau.iter().filter(|(k, _)| !nghi.contains_key(*k)) {
            r.so += 1;
            r.sau = r.sau.max(d);
            if truot(k) {
                r.so_mien += 1;
            } else {
                r.sau_co_mien = r.sau_co_mien.max(d);
            }
        }
        r
    }
}
