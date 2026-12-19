//! Rải xương cách đều theo độ dài cung THẬT (đa tuyến điểm của đường) của một đường trên da (MAT-4.3). Đầu xương =
//! điểm trên đường, chiếu xuống tam giác da (tổ hợp 3 đỉnh, đi theo dáng); đuôi = điểm trên đường cách đầu nửa
//! bước về phía trước, nên xương nằm dọc đường như chuỗi xương mí/môi của rigify (chờ người dùng: đuôi theo pháp
//! tuyến hay tiếp tuyến). Đường đã sạch (dựng trên da hở, `khe`) nên không còn "cung hiệu dụng" co vòng khe.

use crate::be_mat::BeMat;
use crate::duong::vi_tri_be_mat;
use crate::duong_sach::{TRUNG_TOI_DA, VONG_TOI_DA};
use crate::rai_day::can_day;
use crate::kieu::{CachRai, DuongBeMat, KhopDinh, LoiMat, TrenDuong, Vec3};

/// Số xương tối đa trên một đường (chặn bảng hỏng / số cực lớn chạy mãi).
pub const SO_XUONG_TOI_DA: usize = 256;
/// Đường ngắn hơn mức này (mét) coi là suy biến.
pub const DAI_TOI_THIEU: f32 = 1.0e-6;

/// Một xương rải được: đầu, đuôi, chỗ đầu trên đường.
#[derive(Clone, Debug, PartialEq)]
pub struct XuongRai {
    pub dau: KhopDinh,
    pub duoi: KhopDinh,
    pub cho: TrenDuong,
}

/// Các vòng (i, j) rời nhau, lớn nhất: i < j, |p_i − p_j| < `VONG_TOI_DA`, cung i → j > 3 × dây (đường kín:
/// cung i → j còn phải ngắn hơn nửa vòng). Chỉ dùng để ĐO (góc nhọn quanh mốc khoé, đường quay lại); không dùng
/// khi rải.
pub fn vong_khe(p: &[Vec3], kin: bool) -> Vec<(usize, usize)> {
    let cum = cung_tich_luy(p, false);
    let tong = cung_tich_luy(p, kin).last().copied().unwrap_or(0.0);
    let (mut ra, mut i) = (Vec::new(), 0);
    while i < p.len() {
        let j = (i + 2..p.len()).rev().find(|&j| {
            let (kc, cung) = (p[i].distance(p[j]), cum[j] - cum[i]);
            kc < VONG_TOI_DA && cung > 3.0 * kc + TRUNG_TOI_DA && !(kin && 2.0 * cung > tong)
        });
        match j {
            Some(j) => {
                ra.push((i, j));
                i = j;
            }
            None => i += 1,
        }
    }
    ra
}

/// Cung thật tích luỹ: phần tử k = độ dài đa tuyến tới điểm k (vòng kín thêm phần tử cuối = cả vòng).
pub fn cung_tich_luy(p: &[Vec3], kin: bool) -> Vec<f32> {
    let mut cum = vec![0.0f32];
    for w in p.windows(2) {
        cum.push(cum[cum.len() - 1] + w[0].distance(w[1]));
    }
    if let (true, Some(a), Some(b)) = (kin && p.len() > 2, p.first(), p.last()) {
        cum.push(cum[cum.len() - 1] + b.distance(*a));
    }
    cum
}

/// (đoạn, t) của độ dài `s` trên `cum` (kẹp vào [0, tổng]).
pub fn tim_doan(cum: &[f32], s: f32) -> (usize, f32) {
    let so_doan = cum.len().saturating_sub(1).max(1);
    let k = cum.partition_point(|&c| c <= s).saturating_sub(1).min(so_doan - 1);
    let den = cum.get(k + 1).map_or(0.0, |c| c - cum[k]);
    (k, if den > 0.0 { ((s - cum[k]) / den).clamp(0.0, 1.0) } else { 0.0 })
}

/// Độ dài cung (theo `cum`) của chỗ (đoạn, t).
pub fn s_cua(cum: &[f32], doan: usize, t: f32) -> f32 {
    let a = cum.get(doan).copied().unwrap_or(0.0);
    a + t * (cum.get(doan + 1).copied().unwrap_or(a) - a)
}

/// Tam giác có đúng 3 đỉnh của `k` (mọi thứ tự).
fn tim_tam(be: &BeMat, k: &KhopDinh) -> Option<u32> {
    let mut can: [u32; 3] = k.chi_so.as_slice().try_into().ok()?;
    can.sort_unstable();
    be.tam_quanh(can[0]).iter().copied().find(|&t| {
        let mut x = be.tam[t as usize];
        x.sort_unstable();
        x == can
    })
}

/// Điểm tại (đoạn, t) trên đường, chiếu xuống da quanh tam giác của điểm đầu đoạn; không tìm được tam giác →
/// tổ hợp tuyến tính hai khớp (vẫn đi theo dáng, lệch da ≤ lệch dây cung).
fn diem_tai(be: &BeMat, d: &DuongBeMat, p: &[Vec3], doan: usize, t: f32) -> KhopDinh {
    let n = p.len();
    let (a, b) = (&d.diem[doan % n], &d.diem[(doan + 1) % n]);
    match tim_tam(be, a) {
        Some(tg) => be.chieu_lan(p[doan % n].lerp(p[(doan + 1) % n], t), tg, None).khop(be.tam),
        None => KhopDinh {
            chi_so: a.chi_so.iter().chain(&b.chi_so).copied().collect(),
            trong_so: a.trong_so.iter().map(|w| w * (1.0 - t)).chain(b.trong_so.iter().map(|w| w * t)).collect(),
            lech: a.lech.lerp(b.lech, t),
        },
    }
}

/// Kiểm đầu vào: mỗi khớp có ≥ 1 đỉnh, trọng số hữu hạn, vị trí hữu hạn; ≥ 2 điểm; dài ≥ `DAI_TOI_THIEU`;
/// 1 ≤ `so` ≤ `SO_XUONG_TOI_DA` (CaHaiDau: ≥ 2). Trả vị trí điểm trên lưới nghỉ.
fn kiem_dau_vao(be: &BeMat, d: &DuongBeMat, so: usize, cach: CachRai) -> Result<Vec<Vec3>, LoiMat> {
    let loi = |v: String| Err(LoiMat::ThieuDuLieu(format!("{}: {v}", d.ten)));
    if so == 0 || so > SO_XUONG_TOI_DA || (cach == CachRai::CaHaiDau && so < 2) {
        return loi(format!("{so} xương (cho phép 1–{SO_XUONG_TOI_DA}, CaHaiDau ≥ 2)"));
    }
    if let Some(k) = d.diem.iter().position(|k| k.chi_so.is_empty() || k.trong_so.iter().any(|w| !w.is_finite())) {
        return loi(format!("khớp điểm {k} rỗng hoặc trọng số không hữu hạn"));
    }
    let p = vi_tri_be_mat(d, be.dinh)?;
    let dai = cung_tich_luy(&p, d.kin).last().copied().unwrap_or(0.0);
    if p.len() < 2 || !(dai >= DAI_TOI_THIEU) {
        return loi(format!("{} điểm, dài {dai} m", p.len()));
    }
    Ok(p)
}

/// Rải `so` xương trên đường `d` (lưới nghỉ = `be.dinh`) theo `cach`, cách đều theo cung thật (đường hở: tinh chỉnh
/// cho dây 3D đều hơn, lệch cung ≤ `rai_day::LECH_CUNG_TOI_DA`). Đầu vào hỏng
/// (`kiem_dau_vao`) hoặc cách rải không hợp đường kín/hở → `LoiMat`.
pub fn rai_duong(be: &BeMat, d: &DuongBeMat, so: usize, cach: CachRai) -> Result<Vec<XuongRai>, LoiMat> {
    let p = kiem_dau_vao(be, d, so, cach)?;
    let kin = d.kin;
    if kin != (cach == CachRai::Vong) {
        return Err(LoiMat::Khac(format!("{}: cách rải {cach:?} không hợp đường kín = {kin}", d.ten)));
    }
    let cum = cung_tich_luy(&p, kin);
    let l = cum[cum.len() - 1];
    let (buoc, s0) = match cach {
        CachRai::Trong => (l / (so + 1) as f32, l / (so + 1) as f32),
        CachRai::CaHaiDau => (l / (so - 1) as f32, 0.0),
        CachRai::Vong => (l / so as f32, 0.5 * l / so as f32),
    };
    let tai = |s: f32| {
        let (k, t) = tim_doan(&cum, s);
        (diem_tai(be, d, &p, k, t), k, t)
    };
    let mut ds: Vec<f32> = (0..so).map(|k| s0 + buoc * k as f32).collect();
    if !kin {
        can_day(&p, &cum, &mut ds);
    }
    ds.into_iter()
        .map(|s| {
            // Đuôi nửa bước phía trước; cuối đường hở thì lùi (xương quay ngược, vẫn dọc đường).
            let s_duoi = if kin { (s + 0.5 * buoc) % l } else if s + 0.5 * buoc <= l { s + 0.5 * buoc } else { s - 0.5 * buoc };
            let ((dau, doan, t), (duoi, _, _)) = (tai(s), tai(s_duoi));
            Ok(XuongRai { dau, duoi, cho: TrenDuong { duong: d.ten.clone(), doan, t } })
        })
        .collect()
}

#[cfg(test)]
#[path = "rai_thu.rs"]
mod thu;
