//! Số đo hình học của một mảnh so với thân (VAI-2.2 vòng 3): chung cho luật `lop_hinh` và bảng chẩn đoán trên
//! kho thật. Chỉ dựa hình học (không dùng tên). Lấy mẫu đỉnh bước đều ≤ `MAU_TOI_DA`; xác định.

use crate::kieu::{Manh, ThanMac, TruongKc, Vec3};
use crate::lop_hinh::hop;
use crate::phan_loai_manh::MAU_TOI_DA;

/// Số đo của mảnh.
#[derive(Clone, Copy, Debug, Default)]
pub struct DoHinh {
    pub so_dinh: usize,
    /// Đường chéo hộp bao (m).
    pub cheo: f32,
    /// Đáy / đỉnh mảnh theo phần trăm chiều cao thân (0 = đáy thân, 1 = đỉnh thân; có thể ngoài [0, 1]).
    pub y_thap: f32,
    pub y_cao: f32,
    /// Bề ngang |x| lớn nhất của mảnh / nửa bề ngang thân (tay dang → > 1).
    pub x_rong: f32,
    /// Trung vị kc có dấu tới thân (m; âm = trong thân) và trung vị |kc|.
    pub kc_trung_vi: f32,
    pub kc_tuyet_doi: f32,
    /// Phân vị 10 của |kc| (m) và độ lệch chuẩn của |kc| (m): mảnh "treo đều" cách thân có p10 lớn, độ lệch nhỏ.
    pub kc_p10: f32,
    pub kc_lech_chuan: f32,
    /// Tỉ lệ đỉnh mẫu có |kc| ≤ 5 mm (trùng da thân) và ≤ `SAT_THAN`.
    pub ti_le_da: f32,
    pub ti_le_sat: f32,
    /// Tỉ lệ đỉnh mẫu nằm TRONG thân (kc < −2 mm).
    pub ti_le_trong_than: f32,
}

/// Đo mảnh `m` so với thân; mảnh rỗng → None.
pub fn do_hinh(m: &Manh, than: &ThanMac, kc: &dyn TruongKc) -> Option<DoHinh> {
    let (lo, hi) = hop(&m.dinh)?;
    let (tlo, thi) = hop(than.dinh)?;
    let cao = (thi.y - tlo.y).max(1e-6);
    let nua_rong = (thi.x.max(-tlo.x)).max(1e-6);
    let buoc = m.dinh.len().div_ceil(MAU_TOI_DA).max(1);
    let mut kcs: Vec<f32> = m.dinh.iter().step_by(buoc).map(|&p: &Vec3| kc.kc(p).0).filter(|d| d.is_finite()).collect();
    let n = kcs.len().max(1) as f32;
    let dem = |f: &dyn Fn(f32) -> bool| kcs.iter().filter(|&&d| f(d)).count() as f32 / n;
    let (da, sat, trong) = (dem(&|d| d.abs() <= 0.005), dem(&|d| d.abs() <= crate::phan_loai_manh::SAT_THAN), dem(&|d| d < -0.002));
    let tv = |v: &mut Vec<f32>| {
        v.sort_by(|a, b| a.total_cmp(b));
        v.get(v.len() / 2).copied().unwrap_or(f32::INFINITY)
    };
    let kc_trung_vi = tv(&mut kcs);
    kcs.iter_mut().for_each(|d| *d = d.abs());
    let kc_tuyet_doi = tv(&mut kcs);
    // `kcs` đã sắp tăng sau `tv`: phân vị 10 lấy theo chỉ số; độ lệch chuẩn quanh trung bình |kc|.
    let kc_p10 = kcs.get(kcs.len() / 10).copied().unwrap_or(f32::INFINITY);
    let tb = kcs.iter().sum::<f32>() / n;
    let kc_lech_chuan = (kcs.iter().map(|d| (d - tb) * (d - tb)).sum::<f32>() / n).sqrt();
    Some(DoHinh {
        so_dinh: m.dinh.len(),
        cheo: (hi - lo).length(),
        y_thap: (lo.y - tlo.y) / cao,
        y_cao: (hi.y - tlo.y) / cao,
        x_rong: hi.x.max(-lo.x) / nua_rong,
        kc_trung_vi,
        kc_tuyet_doi,
        kc_p10,
        kc_lech_chuan,
        ti_le_da: da,
        ti_le_sat: sat,
        ti_le_trong_than: trong,
    })
}
