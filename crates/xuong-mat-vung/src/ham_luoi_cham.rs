//! Hình sửa tiếp xúc lưỡi khi hàm TRƯỢT (MAT-5.7; người dùng 2026-12-12: jawForward "Có, 2 mm, lượt cuối";
//! jawLeft/Right "Cho lưỡi biến dạng ≤ 1 mm"). Lưỡi đi cứng theo hàm khi trượt (A); trượt làm lưỡi đâm mặt trong răng
//! trên (jawForward: răng cửa) hoặc tam giác nối hai hàm (jawLeft/Right). Luật chung, dựng một lần cho mỗi núm:
//! - ở mỗi mốc w: dáng cứng (răng dưới + lưỡi theo núm ở w, hạ tách B), răng trên đứng yên, tam giác nối theo đỉnh;
//! - dò cặp cắt MỚI (so lưới nghỉ) lưỡi × (răng trên ∪ tam giác nối) hai chiều cạnh–tam giác; đỉnh lưỡi của cặp lùi
//!   theo hướng = pháp tuyến hướng VÀO thân lưỡi + hướng ngược chuyển động của đỉnh (chuẩn hoá), đủ để pháp tuyến
//!   tách thêm độ sâu + `BIEN`; kẹp ≤ trần của núm; lan điều hoà hẹp (`R_LAN`) trên lưới lưỡi; lặp tới hết cặp;
//! - jawForward: hướng phụ là −y (đầu lưỡi lách DƯỚI mép răng cửa trên như răng cửa dưới qua độ cắn phủ; cũ −z
//!   cần lùi ~2,3 mm > trần), lấy đối xứng gương; jawRight = gương của jawLeft;
//! - ghép tuyến tính từng đoạn qua các mốc (`ghep`): hình sửa k kích hoạt min(w / m_k, 1).

use crate::go_cai_bam::{canh_cua, cat_cap, hop};
use crate::go_cai_lan::lan_dieu_hoa;
use crate::ham_kieu::{HinhHam, ThamSoHam};
use crate::kieu::{NutArkit, Vec3};
use crate::vung_chung::DUNG_SAI_GUONG;
use std::collections::{HashMap, HashSet};
use xuong_mat::doi_xung::cap_guong;
use xuong_mat::kieu::{HinhKhung, HinhSua, Quat};
use xuong_mat_hinh::kieu::Ke;

/// Mốc w và trần độ dời (m) của từng nhóm núm (trần trong mã thấp hơn trần tiêu chuẩn 2 mm / 1 mm).
pub const MOC_TRUOC: [f32; 5] = [0.5, 0.625, 0.75, 0.875, 1.0];
pub const MOC_NGANG: [f32; 3] = [0.75, 0.875, 1.0];
pub const TRAN_TRUOC: f32 = 0.0019;
pub const TRAN_NGANG: f32 = 0.00095;
/// Biên thêm khi đẩy (m), bán kính lan (m), số vòng tối đa mỗi mốc, nới hộp bao lưỡi khi chọn tam giác (m).
const BIEN: f32 = 1.5e-4;
pub const R_LAN: f32 = 0.003;
const VONG: usize = 20;
const NOI_HOP: f32 = 0.008;

fn em(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lat(v: Vec3) -> Vec3 {
    Vec3::new(-v.x, v.y, v.z)
}

type Khoa = (bool, usize, usize);
type BienDoi<'a> = &'a dyn Fn(Vec3) -> Vec3;

struct Bo<'a> {
    nen: &'a [Vec3],
    theo: Vec<u32>,
    luoi: &'a [u32],
    la_luoi: Vec<bool>,
    tam_luoi: Vec<[u32; 3]>,
    tam_cham: Vec<[u32; 3]>,
    canh_luoi: Vec<(u32, u32)>,
    canh_cham: Vec<(u32, u32)>,
    guong: Vec<Option<u32>>,
    ke: Ke,
}

impl Bo<'_> {
    fn cap(&self, p: &[Vec3]) -> Vec<(Khoa, f32)> {
        let a = cat_cap(p, &self.canh_luoi, &self.tam_cham).into_iter().map(|(e, t, s)| ((true, e, t), s));
        let b = cat_cap(p, &self.canh_cham, &self.tam_luoi).into_iter().map(|(e, t, s)| ((false, e, t), s));
        a.chain(b).collect()
    }
    fn dinh_luoi(&self, k: Khoa) -> Vec<u32> {
        if k.0 { vec![self.canh_luoi[k.1].0, self.canh_luoi[k.1].1] } else { self.tam_luoi[k.2].to_vec() }
    }
    /// Pháp tuyến đơn vị của tam giác `t` trên dáng `p`, hướng về điểm `tam`.
    fn phap_vao(p: &[Vec3], t: [u32; 3], tam: Vec3) -> Vec3 {
        let q = t.map(|i| p[i as usize]);
        let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
        if n.dot(tam - q[0]) >= 0.0 { n } else { -n }
    }
    fn dang(&self, f: BienDoi, d: &[Vec3]) -> Vec<Vec3> {
        let mut p = self.nen.to_vec();
        self.theo.iter().for_each(|&i| p[i as usize] = f(self.nen[i as usize]));
        self.luoi.iter().for_each(|&i| p[i as usize] += d[i as usize]);
        p
    }
    /// δ của lưỡi ở một mốc: `f` = biến đổi cứng, `lui` = hướng ngược chuyển động của đỉnh (đơn vị) ở dáng cứng.
    fn mot_moc(&self, nghi: &HashSet<Khoa>, f: BienDoi, lui: BienDoi, tran: f32, doi_xung: bool, nguon: &mut HashMap<u32, Vec3>) -> Vec<Vec3> {
        let mut d = if nguon.is_empty() { vec![Vec3::ZERO; self.nen.len()] } else { self.lan(nguon, doi_xung) };
        for _ in 0..VONG {
            let p = self.dang(f, &d);
            let moi: Vec<(Khoa, f32)> = self.cap(&p).into_iter().filter(|(k, _)| !nghi.contains(k)).collect();
            if moi.is_empty() {
                break;
            }
            let tam = self.luoi.iter().map(|&i| p[i as usize]).sum::<Vec3>() / self.luoi.len().max(1) as f32;
            for (k, s) in moi {
                let n = if k.0 { Self::phap_vao(&p, self.tam_cham[k.2], tam) } else { Self::phap_vao(&p, self.tam_luoi[k.2], tam) };
                for i in self.dinh_luoi(k) {
                    let h = (n + lui(self.nen[i as usize])).try_normalize().unwrap_or(n);
                    let v = (d[i as usize] + h * ((s + BIEN) / h.dot(n).max(0.3))).clamp_length_max(tran);
                    let o = nguon.entry(i).or_insert(Vec3::ZERO);
                    if v.length() > o.length() {
                        *o = v;
                    }
                }
            }
            if doi_xung {
                let cu: Vec<(u32, Vec3)> = nguon.iter().map(|(&i, &v)| (i, v)).collect();
                for (i, v) in cu {
                    if let Some(j) = self.guong.get(i as usize).copied().flatten() {
                        let o = nguon.entry(j).or_insert(Vec3::ZERO);
                        if v.length() > o.length() {
                            *o = lat(v);
                        }
                    }
                }
            }
            d = self.lan(nguon, doi_xung);
        }
        d
    }
    fn lan(&self, nguon: &HashMap<u32, Vec3>, doi_xung: bool) -> Vec<Vec3> {
        let co: Vec<(u32, Vec3)> = nguon.iter().map(|(&i, &v)| (i, v)).collect();
        let mut d = lan_dieu_hoa(&self.ke, self.nen, &co, R_LAN);
        d.iter_mut().enumerate().filter(|(i, _)| !self.la_luoi[*i]).for_each(|(_, v)| *v = Vec3::ZERO);
        if doi_xung {
            let goc = d.clone();
            for &i in self.luoi {
                if let Some(j) = self.guong.get(i as usize).copied().flatten() {
                    d[i as usize] = 0.5 * (goc[i as usize] + lat(goc[j as usize]));
                }
            }
        }
        d
    }
    /// Các δ theo mốc của một núm.
    fn num(&self, nghi: &HashSet<Khoa>, moc: &[f32], f: &dyn Fn(f32) -> Box<dyn Fn(Vec3) -> Vec3>, lui: &dyn Fn(f32) -> Box<dyn Fn(Vec3) -> Vec3>, tran: f32, doi_xung: bool) -> Vec<Vec<Vec3>> {
        let mut nguon = HashMap::new();
        moc.iter().map(|&w| self.mot_moc(nghi, &*f(w), &*lui(w), tran, doi_xung, &mut nguon)).collect()
    }
}

/// Các hình sửa của ba núm trượt (rỗng khi không có lưỡi / răng). `tam_rang`/`tam_luoi` = tam giác lưới răng/lưỡi.
pub fn sua_cham(nen: &[Vec3], h: &HinhHam, ts: &ThamSoHam, tam_rang: &[[u32; 3]], tam_luoi: Vec<[u32; 3]>) -> Vec<HinhSua> {
    if h.rang.luoi.is_empty() || h.rang.tren.is_empty() || tam_luoi.is_empty() {
        return Vec::new();
    }
    let mut la_tren = vec![false; nen.len()];
    h.rang.tren.iter().for_each(|&i| la_tren[i as usize] = true);
    let mut la_luoi = vec![false; nen.len()];
    h.rang.luoi.iter().for_each(|&i| la_luoi[i as usize] = true);
    let (lo, hi) = hop(nen, &h.rang.luoi);
    let (lo, hi) = (lo - Vec3::splat(NOI_HOP), hi + Vec3::splat(NOI_HOP));
    // Răng trên + tam giác nối hai hàm (có đỉnh răng trên), gần lưỡi.
    let tam_cham: Vec<[u32; 3]> = tam_rang.iter().filter(|t| t.iter().any(|&i| la_tren[i as usize]) && {
        let (a, b) = hop(nen, &t[..]);
        a.cmple(hi).all() && b.cmpge(lo).all()
    }).copied().collect();
    let theo: Vec<u32> = h.rang.duoi.iter().chain(&h.rang.luoi).copied().collect();
    let ke = Ke::tu_tam(&tam_luoi, nen.len());
    let bo = Bo { nen, theo, luoi: &h.rang.luoi, la_luoi, canh_luoi: canh_cua(&tam_luoi), canh_cham: canh_cua(&tam_cham), tam_luoi, tam_cham, guong: cap_guong(nen, DUNG_SAI_GUONG), ke };
    let nghi: HashSet<Khoa> = bo.cap(nen).into_iter().map(|x| x.0).collect();
    let ha = |w: f32| Vec3::Y * ts.ha_tach * em(w / ts.ha_tach_den.max(1e-6));
    let (dua, bl, g) = (ts.dua_truoc, h.ban_le, ts.goc_ngang);
    let truoc = bo.num(&nghi, &MOC_TRUOC, &|w| { let t = Vec3::Z * dua * w - ha(w); Box::new(move |p| p + t) }, &|_| Box::new(|_| -Vec3::Y), TRAN_TRUOC, true);
    let trai = bo.num(&nghi, &MOC_NGANG, &|w| {
        let (q, t) = (Quat::from_rotation_y(g * w), ha(w));
        Box::new(move |p| bl + q * (p - bl) - t)
    }, &|_| Box::new(move |p: Vec3| -Vec3::Y.cross(p - bl).try_normalize().unwrap_or(Vec3::ZERO)), TRAN_NGANG, false);
    let phai: Vec<Vec<Vec3>> = trai.iter().map(|d| (0..nen.len()).map(|i| bo.guong[i].map_or(Vec3::ZERO, |j| lat(d[j as usize]))).collect()).collect();
    let mut ra = ghep(NutArkit::JawForward, &MOC_TRUOC, &truoc);
    ra.extend(ghep(NutArkit::JawLeft, &MOC_NGANG, &trai));
    ra.extend(ghep(NutArkit::JawRight, &MOC_NGANG, &phai));
    ra
}

/// Ghép tuyến tính từng đoạn qua (0, 0), (m_k, δ_k) thành các hình sửa dốc (kích hoạt min(w / m_k, 1)).
pub fn ghep(nut: NutArkit, m: &[f32], d: &[Vec<Vec3>]) -> Vec<HinhSua> {
    let n = d.first().map_or(0, |x| x.len());
    let doc = |k: usize, i: usize| {
        let (m0, d0) = if k == 0 { (0.0, Vec3::ZERO) } else { (m[k - 1], d[k - 1][i]) };
        (d[k][i] - d0) / (m[k] - m0)
    };
    let mut ra = Vec::new();
    for k in 0..m.len() {
        let mut hinh = HinhKhung::default();
        for i in 0..n {
            let sau = if k + 1 < m.len() { doc(k + 1, i) } else { Vec3::ZERO };
            let c = (doc(k, i) - sau) * m[k];
            if c.length_squared() > 1e-18 {
                hinh.chi_so.push(i as u32);
                hinh.delta_khung.push(c.to_array());
            }
        }
        if !hinh.chi_so.is_empty() {
            ra.push(HinhSua { ten: format!("ham.luoi_cham.{}.{k}", nut.ten()), kich: vec![(nut, m[k])], hinh });
        }
    }
    ra
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn ghep_dung_moc_va_tuyen_tinh() {
        let m = [0.5f32, 0.75, 1.0];
        let d = vec![vec![Vec3::ZERO], vec![Vec3::Z * -0.4], vec![Vec3::Z * -0.6]];
        let s = ghep(NutArkit::JawForward, &m, &d);
        let gia_tri = |w: f32| s.iter().map(|h| Vec3::from(h.hinh.delta_khung[0]) * (w / h.kich[0].1).min(1.0)).sum::<Vec3>();
        for (w, mong) in [(0.25, 0.0), (0.5, 0.0), (0.625, -0.2), (0.75, -0.4), (1.0, -0.6), (1.5, -0.6)] {
            assert!((gia_tri(w).z - mong).abs() < 1e-6, "w {w}: {}", gia_tri(w).z);
        }
    }
}
