//! Phép đo ĐỘC LẬP cho `phoi_that` (MAT-6.3), không dùng mã của bộ sinh: cặp tam giác da cắt nhau (`do_vung`,
//! cạnh–tam giác), "thêm" = không có ở lưới nghỉ và không chạm tam giác lót khuất; giãn cạnh da so nghỉ; tam giác lật;
//! đo trên cả lưới w trung gian của combo (song song theo điểm lưới, tất định).

use crate::{do_cat, do_mat, do_vung, nap_phoi};
use std::collections::HashSet;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{canh_gian_toi_da, XUYEN_MOI_MM};
use xuong_mat::bang_arkit::doi_ben;
use xuong_mat::kieu::{HinhSua, NutArkit, VaoVung};
use xuong_mat_khop::phoi_do::canh_cua;
use xuong_mat_khop::phoi_luoi::{DiemLuoi, MOC};
use xuong_mat_khop::MatGhep;
use xuong_mat_vung::moi::dung_moi;
use xuong_mat_vung::moi_kieu::ThamSoMoi;

/// Số đo một dáng.
#[derive(Clone, Debug, Default)]
pub struct Dong {
    pub tuyet: usize,
    pub them: usize,
    pub them_sau: usize,
    pub sau_them: f32,
    pub gian: f32,
    pub qua: usize,
    pub lat: usize,
    /// Điểm lưới (a, b) nơi giãn lớn nhất / nơi sâu nhất (khi gộp lưới).
    pub o_gian: (f32, f32),
    pub o_sau: (f32, f32),
}

pub struct Bo {
    pub nen: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub khuat: Vec<bool>,
    pub nghi: HashSet<(usize, usize)>,
    pub canh: Vec<(u32, u32)>,
}

impl Bo {
    /// Số đo dáng `p`; `nguong_gian` = ngưỡng giãn cạnh của ca (`bien_do::canh_gian_toi_da`: há hàm 5×, không 2×).
    pub fn do_p(&self, p: &[Vec3], nguong_gian: f32) -> Dong {
        let mut r = Dong::default();
        for &(a, b) in &do_vung::cap_cat(p, &self.tam, &vec![true; p.len()]) {
            r.tuyet += 1;
            if !self.nghi.contains(&(a, b)) && !self.khuat[a] && !self.khuat[b] {
                let s = do_vung::do_sau(p, self.tam[a], self.tam[b]) * 1e3;
                r.them += 1;
                r.them_sau += usize::from(s > XUYEN_MOI_MM);
                r.sau_them = r.sau_them.max(s);
            }
        }
        let q = |i: u32| self.nen[i as usize];
        for &(a, b) in &self.canh {
            let g = p[a as usize].distance(p[b as usize]) / q(a).distance(q(b)).max(1e-12);
            r.gian = r.gian.max(g);
            r.qua += usize::from(g > nguong_gian);
        }
        let n = |t: &[u32; 3], v: &[Vec3]| (v[t[1] as usize] - v[t[0] as usize]).cross(v[t[2] as usize] - v[t[0] as usize]);
        r.lat = self.tam.iter().filter(|t| n(t, p).dot(n(t, &self.nen)) < 0.0).count();
        r
    }

    /// Đo mọi điểm lưới (dáng tính tuần tự, đo song song), gộp: max từng cột, ghi điểm của giãn / độ sâu lớn nhất.
    /// Ngưỡng giãn theo tổ hợp của điểm cuối lưới (`canh_gian_toi_da`).
    pub fn do_luoi(&self, mat: &MatGhep, ds: &[DiemLuoi], sua: &[HinhSua]) -> (Dong, Vec<Dong>) {
        let ng = ds.last().map_or(canh_gian_toi_da(&[]), |d| canh_gian_toi_da(&d.nut));
        let dang: Vec<Vec<Vec3>> = ds.iter().map(|d| mat.dang_doi(&d.nut, sua)).collect();
        let tung: Vec<Dong> = std::thread::scope(|s| {
            let h: Vec<_> = dang.iter().map(|p| s.spawn(move || self.do_p(p, ng))).collect();
            h.into_iter().map(|x| x.join().expect("luồng đo")).collect()
        });
        let mut g = Dong::default();
        for (d, r) in ds.iter().zip(&tung) {
            (g.tuyet, g.them, g.them_sau, g.qua, g.lat) = (g.tuyet.max(r.tuyet), g.them.max(r.them), g.them_sau.max(r.them_sau), g.qua.max(r.qua), g.lat.max(r.lat));
            if r.gian > g.gian {
                (g.gian, g.o_gian) = (r.gian, (d.a, d.b));
            }
            if r.sau_them > g.sau_them {
                (g.sau_them, g.o_sau) = (r.sau_them, (d.a, d.b));
            }
        }
        (g, tung)
    }
}

/// Mốc NGOÀI lưới sinh (người kiểm đợt 16): lưới dày = `MOC` ∪ các điểm này.
pub const NGOAI: [f32; 4] = [0.125, 0.375, 0.625, 0.875];

/// Lưới dày của combo (tự dựng, không dùng mã bộ sinh): mọi (a, b) ∈ (MOC ∪ NGOAI)² (combo một nhóm: a, b = a);
/// núm nhóm A (núm đầu + gương của nó) × a, nhóm B × b.
pub fn diem_day(combo: &[(NutArkit, f32)]) -> Vec<DiemLuoi> {
    let dau = combo.first().map(|x| x.0);
    let la: Vec<bool> = combo.iter().map(|(n, _)| dau.is_some_and(|d| *n == d || *n == doi_ben(d))).collect();
    let co_b = la.iter().any(|x| !x);
    let w: Vec<f32> = MOC.iter().chain(&NGOAI).copied().collect();
    let mut ds = Vec::new();
    for &a in &w {
        for &b in if co_b { &w[..] } else { &w[..1] } {
            let b = if co_b { b } else { a };
            ds.push(DiemLuoi { a, b, nut: combo.iter().zip(&la).map(|(&(n, x), &l)| (n, x * if l { a } else { b })).collect() });
        }
    }
    ds
}

/// Tâm cầu mắt và bán kính lớn nhất (từ đỉnh mảnh cầu).
fn cau(nen: &[Vec3], t: &[[u32; 3]]) -> (Vec3, f32) {
    let mut v: Vec<u32> = t.iter().flatten().copied().collect();
    v.sort_unstable();
    v.dedup();
    let c = v.iter().map(|&i| nen[i as usize]).sum::<Vec3>() / v.len() as f32;
    (c, v.iter().map(|&i| nen[i as usize].distance(c)).fold(0.0, f32::max))
}

/// Bộ đo + mặt nạ đỉnh da + bộ đo khe môi trên lưới nghỉ. Lót khuất: đỉnh da trong 1,6 × bán kính cầu mà nằm trong
/// nhãn cầu ở nghỉ (như MAT-5.2); tam giác lót khuất = cả 3 đỉnh lót khuất.
pub fn chuan_bi(du: &nap_phoi::DuLieuPhoi, vao: &VaoVung) -> (Bo, Vec<bool>, do_cat::DoCat) {
    let nen = &du.du.nv.dinh;
    let n = nen.len();
    let tam = du.du.nv.tam[..du.so_da].to_vec();
    let mut la_da = vec![false; n];
    tam.iter().flatten().for_each(|&i| la_da[i as usize] = true);
    let md = [do_mat::MatDo::moi(nen, &du.cau[0]), do_mat::MatDo::moi(nen, &du.cau[1])];
    let cc = [cau(nen, &du.cau[0]), cau(nen, &du.cau[1])];
    let lun: Vec<bool> = (0..n).map(|i| la_da[i] && (0..2).any(|b| nen[i].distance(cc[b].0) < 1.6 * cc[b].1 && md[b].kc(nen[i]) < 0.0)).collect();
    let khuat: Vec<bool> = tam.iter().map(|t| t.iter().all(|&i| lun[i as usize])).collect();
    let (_, h) = dung_moi(vao, &ThamSoMoi::default()).expect("dựng môi");
    let dc = do_cat::DoCat::moi(nen, &tam, h.khoe, [h.giua_tren, h.giua_duoi]);
    let bo = Bo { nghi: do_vung::cap_cat(nen, &tam, &vec![true; n]), canh: canh_cua(&tam), nen: nen.clone(), tam, khuat };
    println!("{} tam giác da, {} cạnh, {} tam giác lót khuất; lưới nghỉ: {} cặp cắt sẵn (ghi tồn)", bo.tam.len(), bo.canh.len(), bo.khuat.iter().filter(|x| **x).count(), bo.nghi.len());
    (bo, la_da, dc)
}
