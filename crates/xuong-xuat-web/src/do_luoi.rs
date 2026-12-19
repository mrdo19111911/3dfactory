//! XUAT-5.4 (phần 1c) — đo LỆCH LƯỚI của hoạt ảnh đã rút khoá so với hoạt ảnh gốc, bằng da LBS trên một MẪU đỉnh.
//!
//! Mẫu đỉnh (tất định): mỗi đỉnh thứ `BUOC_MAU` + với mỗi xương, đỉnh có "tay đòn" w·(khoảng cách tới khớp) lớn
//! nhất (đầu chi, đỉnh đầu... — nơi sai số xoay cộng dồn dọc chuỗi xương lộ ra nhiều nhất). Hai hoạt ảnh phải
//! cùng trục thời gian. Chi phí: F khung × (B xương + mẫu × ô da) — vài ms cho người thật.

use glam::Mat4;
use xuong_kieu::kieu::{ma_tran_da, the_gioi, NhanVat, TuThe, Vec3};
use xuong_xuat::kieu::HoatAnhXuat;

/// Lấy mỗi đỉnh thứ `BUOC_MAU` làm mẫu nền.
pub const BUOC_MAU: usize = 16;

/// Bộ đo: mẫu đỉnh + tư thế nghỉ dùng chung.
pub struct DoLuoi<'a> {
    nv: &'a NhanVat,
    pub dinh: Vec<u32>,
    nghi: TuThe,
}

impl<'a> DoLuoi<'a> {
    /// None khi nhân vật không có da hoặc không có đỉnh (không đo được lưới).
    pub fn moi(nv: &'a NhanVat) -> Option<Self> {
        let da = nv.da.as_ref()?;
        let (n, nb) = (nv.dinh.len(), nv.khung.so_xuong());
        if n == 0 || nb == 0 {
            return None;
        }
        let khop: Vec<Vec3> = nv.khung.xuong.iter().map(|x| x.nghi.w_axis.truncate()).collect();
        let mut tot = vec![(-1.0f32, u32::MAX); nb];
        let mut chon = vec![false; n];
        for i in 0..n {
            chon[i] = i % BUOC_MAU == 0;
            let (xs, ws) = da.hang(i);
            for (&b, &w) in xs.iter().zip(ws) {
                let diem = w * (nv.dinh[i] - khop[b as usize]).length();
                if diem > tot[b as usize].0 {
                    tot[b as usize] = (diem, i as u32);
                }
            }
        }
        for &(_, i) in tot.iter().filter(|t| t.1 != u32::MAX) {
            chon[i as usize] = true;
        }
        let dinh = (0..n as u32).filter(|&i| chon[i as usize]).collect();
        Some(DoLuoi { nv, dinh, nghi: nv.tu_the_nghi() })
    }

    /// Vị trí các đỉnh mẫu ở khung `f` của `ha` (kênh không có = tư thế nghỉ).
    fn vi_tri(&self, ha: &HoatAnhXuat, f: usize, tt: &mut TuThe, tg: &mut Vec<Mat4>, md: &mut Vec<Mat4>, ra: &mut Vec<Vec3>) {
        tt.cuc_bo.clone_from(&self.nghi.cuc_bo);
        for (b, q) in &ha.xoay {
            tt.cuc_bo[*b as usize].r = q[f];
        }
        for (b, t) in &ha.tinh_tien {
            tt.cuc_bo[*b as usize].t = t[f];
        }
        the_gioi(&self.nv.khung, tt, tg);
        ma_tran_da(&self.nv.khung, tg, md);
        let da = self.nv.da.as_ref().expect("DoLuoi chỉ dựng khi có da");
        ra.clear();
        ra.extend(self.dinh.iter().map(|&i| {
            let (xs, ws) = da.hang(i as usize);
            let x = self.nv.dinh[i as usize];
            if xs.is_empty() {
                return x;
            }
            xs.iter().zip(ws).fold(Vec3::ZERO, |s, (&b, &w)| s + w * md[b as usize].transform_point3(x))
        }));
    }

    /// Lệch lớn nhất (mm) giữa `goc` và `rut` qua mọi khung và mọi đỉnh mẫu. Hai hoạt ảnh cùng trục thời gian.
    pub fn lech_mm(&self, goc: &HoatAnhXuat, rut: &HoatAnhXuat) -> f64 {
        let (mut tt, mut tg, mut md) = (TuThe::default(), Vec::new(), Vec::new());
        let (mut a, mut b) = (Vec::new(), Vec::new());
        let mut lon = 0.0f32;
        for f in 0..goc.thoi_gian.len() {
            self.vi_tri(goc, f, &mut tt, &mut tg, &mut md, &mut a);
            self.vi_tri(rut, f, &mut tt, &mut tg, &mut md, &mut b);
            lon = a.iter().zip(&b).map(|(x, y)| x.distance(*y)).fold(lon, f32::max);
        }
        lon as f64 * 1000.0
    }
}
