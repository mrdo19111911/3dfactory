//! Độ gồ mỏm: đỉnh trong 7 cm (lúc nghỉ) quanh tâm khớp xa/gần tâm thêm bao nhiêu so với nghỉ (mm).
//! Chuyển từ Python `_sinh_da_do_chi_so.loi_lom` (gốc `khuyu.py::do`): r0 = |đỉnh nghỉ − tâm nghỉ|,
//! r1 = |đỉnh mới − tâm mới|, chỉ đỉnh r0 < bán kính; lồi = max(r1 − r0)·1000, lõm = min(r1 − r0)·1000;
//! không đỉnh nào → NaN. Golden: tâm mới (và tâm nghỉ) lấy của biến thể BẬT cho cả hai biến thể.

use xuong_kieu::kieu::*;

/// Bán kính vùng xét quanh tâm khớp lúc nghỉ (m).
pub const BAN_KINH_MOM: f32 = 0.07;

/// Bản f64: (lồi mm, lõm mm) trên các đỉnh `chon`; không đỉnh nào có r0 < `ban_kinh` → (NaN, NaN).
pub fn loi_lom_mm_f64(
    dinh_nghi: &[DVec3],
    dinh_moi: &[DVec3],
    chon: &[u32],
    tam_nghi: DVec3,
    tam_moi: DVec3,
    ban_kinh: f64,
) -> (f64, f64) {
    let (mut loi, mut lom, mut co) = (f64::NEG_INFINITY, f64::INFINITY, false);
    for &i in chon {
        let r0 = (dinh_nghi[i as usize] - tam_nghi).length();
        if !(r0 < ban_kinh) {
            continue;
        }
        let d = (dinh_moi[i as usize] - tam_moi).length() - r0;
        (loi, lom, co) = (loi.max(d), lom.min(d), true);
    }
    if co { (loi * 1000.0, lom * 1000.0) } else { (f64::NAN, f64::NAN) }
}

/// (lồi mm = max(r1 − r0), lõm mm = min(r1 − r0)) trên các đỉnh `chon` có r0 < `ban_kinh`;
/// r0 = |đỉnh nghỉ − tâm nghỉ|, r1 = |đỉnh mới − tâm mới|. Không đỉnh nào → (NaN, NaN) như Python.
/// Tính f64 bên trong (bán kính f32 đổi sang f64).
pub fn loi_lom_mm(
    dinh_nghi: &[Vec3],
    dinh_moi: &[Vec3],
    chon: &[u32],
    tam_nghi: Vec3,
    tam_moi: Vec3,
    ban_kinh: f32,
) -> (f32, f32) {
    let lay = |d: &[Vec3]| -> Vec<DVec3> { d.iter().map(|p| p.as_dvec3()).collect() };
    let (a, b) = loi_lom_mm_f64(
        &lay(dinh_nghi),
        &lay(dinh_moi),
        chon,
        tam_nghi.as_dvec3(),
        tam_moi.as_dvec3(),
        ban_kinh as f64,
    );
    (a as f32, b as f32)
}

/// Đỉnh duy nhất (đã sắp) của một tập tam giác — tập đỉnh xét lồi/lõm của một nhóm (`np.unique(tam)`).
pub fn dinh_duy_nhat(tam: &[[u32; 3]]) -> Vec<u32> {
    let mut v: Vec<u32> = tam.iter().flatten().copied().collect();
    v.sort_unstable();
    v.dedup();
    v
}
