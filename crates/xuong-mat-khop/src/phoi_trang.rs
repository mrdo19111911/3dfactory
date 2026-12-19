//! Trạng thái đo của một điểm lưới (MAT-6.3, tăng tốc bộ sinh): dáng + danh sách cặp cắt + tỉ số giãn từng cạnh, và
//! cập nhật GIA TĂNG khi chỉ một tập đỉnh dời (cộng hình sửa mới): cặp không chạm đỉnh dời giữ nguyên, cặp chạm đỉnh
//! dời dò lại bằng `cap_cat_loc` (băm theo hộp bao vùng dời), cạnh chạm đỉnh dời tính lại. Kết quả trùng từng bit với
//! đo lại toàn bộ (`BoDoPhoi::do_dang`) ở các trường bộ sinh dùng (cặp thêm sâu, cạnh quá giãn, giãn lớn nhất).

use crate::kieu::Vec3;
use crate::phoi_do::BoDoPhoi;
use crate::phoi_kieu::DoPhoiHop;

/// Trạng thái một điểm lưới.
#[derive(Clone, Debug)]
pub struct TrangThai {
    pub dang: Vec<Vec3>,
    /// Cặp cắt (k < m, sâu m), xếp theo (k, m).
    pub cap: Vec<(u32, u32, f32)>,
    pub gian: Vec<f32>,
    /// Số đo gộp (p99 và tam giác lật không tính — bộ sinh không dùng).
    pub so: DoPhoiHop,
}

impl BoDoPhoi {
    /// Đo một dáng thành trạng thái. Trùng từng bit với đo lại toàn bộ (`cap_cat` + `gian`) nhưng chỉ dò phần đỉnh
    /// khác lưới nghỉ: tam giác không chạm đỉnh dời ở đúng chỗ nghỉ nên cặp giữa chúng = cặp nghỉ (`cap0`, cùng độ
    /// sâu), cạnh không chạm đỉnh dời = giãn nghỉ (`gian0`). Combo chỉ dời một vùng mặt → nhanh hơn nhiều.
    pub fn trang_thai(&self, dang: Vec<Vec3>, sau_cham: f32, gian_toi_da: f32) -> TrangThai {
        if dang.len() != self.nen.len() || self.gian0.len() != self.canh.len() {
            let (cap, gian) = (self.cap_cat(&dang), self.gian(&dang));
            let so = self.tong_hop(&cap, &gian, sau_cham, gian_toi_da);
            return TrangThai { dang, cap, gian, so };
        }
        let doi: Vec<bool> = dang.iter().zip(&self.nen).map(|(a, b)| a.to_array().map(f32::to_bits) != b.to_array().map(f32::to_bits)).collect();
        let cu = TrangThai { dang: Vec::new(), cap: self.cap0.clone(), gian: self.gian0.clone(), so: DoPhoiHop::default() };
        self.do_phan_doi(&cu, dang, &doi, sau_cham, gian_toi_da)
    }

    /// Trạng thái sau khi cộng `he_so × delta` (đỉnh, dời) vào dáng của `cu`; chỉ đo lại phần chạm đỉnh dời.
    pub fn cap_nhat(&self, cu: &TrangThai, delta: &[(u32, Vec3)], he_so: f32, sau_cham: f32, gian_toi_da: f32) -> TrangThai {
        let mut dang = cu.dang.clone();
        let mut doi = vec![false; dang.len()];
        for &(i, d) in delta {
            if let Some(p) = dang.get_mut(i as usize) {
                *p += d * he_so;
                doi[i as usize] = true;
            }
        }
        self.do_phan_doi(cu, dang, &doi, sau_cham, gian_toi_da)
    }

    /// Trạng thái của `dang` biết `cu` (cặp + giãn) đúng cho mọi tam giác / cạnh không chạm đỉnh `doi`.
    fn do_phan_doi(&self, cu: &TrangThai, dang: Vec<Vec3>, doi: &[bool], sau_cham: f32, gian_toi_da: f32) -> TrangThai {
        let cham = |t: u32| self.tam[t as usize].iter().any(|&i| doi[i as usize]);
        let mut cap: Vec<(u32, u32, f32)> = cu.cap.iter().copied().filter(|c| !cham(c.0) && !cham(c.1)).collect();
        cap.extend(self.cap_cat_loc(&dang, Some(doi)));
        cap.sort_unstable_by_key(|c| (c.0, c.1));
        let mut gian = cu.gian.clone();
        for (e, &(a, b)) in self.canh.iter().enumerate() {
            if doi[a as usize] || doi[b as usize] {
                gian[e] = dang[a as usize].distance(dang[b as usize]) / self.dai0[e].max(1e-12);
            }
        }
        let so = self.tong_hop(&cap, &gian, sau_cham, gian_toi_da);
        TrangThai { dang, cap, gian, so }
    }

    /// Gộp số đo từ danh sách cặp và tỉ số giãn (cùng quy tắc `do_dang`).
    fn tong_hop(&self, cap: &[(u32, u32, f32)], gian: &[f32], sau_cham: f32, gian_toi_da: f32) -> DoPhoiHop {
        let mut r = DoPhoiHop { cap_tuyet_doi: cap.len(), ..Default::default() };
        for &(a, b, s) in cap {
            r.sau_tuyet_doi_mm = r.sau_tuyet_doi_mm.max(s * 1e3);
            if self.la_them(a, b) {
                r.cap_them += 1;
                r.cap_them_sau += usize::from(s > sau_cham);
                r.sau_them_mm = r.sau_them_mm.max(s * 1e3);
            }
        }
        if let Some((k, &m)) = gian.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1)) {
            (r.gian_max, r.canh_max) = (m, self.canh[k]);
        }
        r.so_canh_qua = gian.iter().filter(|&&x| x > gian_toi_da).count();
        r
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::phoi_kieu::VaoPhoiHop;

    /// Cập nhật gia tăng trùng đo lại toàn bộ (cặp, giãn, số gộp).
    #[test]
    fn gia_tang_trung_toan_bo() {
        let nen = vec![
            Vec3::new(0.0, 0.0, 0.0), Vec3::new(1e-3, 0.0, 0.0), Vec3::new(0.0, 1e-3, 0.0),
            Vec3::new(2e-4, 2e-4, 5e-4), Vec3::new(2e-4, 2e-4, 9e-4), Vec3::new(3e-4, 5e-4, 9e-4),
            Vec3::new(5e-3, 0.0, 0.0), Vec3::new(6e-3, 0.0, 0.0), Vec3::new(5e-3, 1e-3, 0.0),
        ];
        let tam = [[0, 1, 2], [3, 4, 5], [6, 7, 8]];
        let (bo_tam, dong) = ([false; 3], [true; 9]);
        let bo = BoDoPhoi::moi(&VaoPhoiHop { nen: &nen, tam: &tam, bo_tam: &bo_tam, dong: &dong });
        let t0 = bo.trang_thai(nen.clone(), 5e-5, 2.0);
        assert_eq!(t0.so.cap_tuyet_doi, 0);
        let delta = vec![(3u32, Vec3::new(0.0, 0.0, -6e-4)), (7, Vec3::new(3e-3, 0.0, 0.0))];
        let t1 = bo.cap_nhat(&t0, &delta, 1.0, 5e-5, 2.0);
        let mut p = nen.clone();
        delta.iter().for_each(|(i, d)| p[*i as usize] += *d);
        let t2 = bo.trang_thai(p, 5e-5, 2.0);
        assert_eq!(t2.cap, bo.cap_cat(&t2.dang), "đo phần dời trùng đo toàn bộ");
        assert_eq!(t2.gian, bo.gian(&t2.dang));
        assert_eq!(t1.cap, t2.cap);
        assert_eq!(t1.gian, t2.gian);
        assert_eq!(t1.so, t2.so);
        assert_eq!(t1.so.cap_them_sau, 1);
        assert!(t1.so.so_canh_qua >= 2);
    }
}
