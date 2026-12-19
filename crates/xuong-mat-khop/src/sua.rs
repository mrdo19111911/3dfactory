//! Hình sửa từ phần dư (MAT-6.2): phần dư = L3 − kết quả xương, lưu trong khung đỉnh để đi theo dáng.
//! Chỉ lấy ở đỉnh được chọn (da): lưới cứng (răng, nhãn cầu) không nhận hình sửa nên vẫn đi cứng theo xương.
//! Bỏ đỉnh có |dư| < `ty_le_bo` × |dư| lớn nhất của chính hình đó (ngưỡng tương đối: không phụ thuộc cỡ đầu).
//! Đưa sang dáng khác: `sua_dang::sua_theo_dang`.

use crate::kieu::{Hinh, HinhKhung, HinhSua, KhungDinh, LoiMat, NutArkit, Vec3};

/// Tỉ lệ bỏ mặc định: |dư| < 0,5 % |dư| lớn nhất (Smile 3,15 mm → bỏ < 0,016 mm) — sai số do bỏ nhỏ hơn ngưỡng
/// chấm (max 0,8 mm) hai bậc, mà cắt được đuôi dư rất nhỏ ngoài vùng.
pub const TY_LE_BO: f32 = 0.005;

/// Phần dư `dich − dat` từng đỉnh, đổi sang khung đỉnh; bỏ đỉnh có |dư| < `nguong` (mét).
pub fn hinh_sua_tu_du(nut: NutArkit, dich: &[Vec3], dat: &[Vec3], khung: &[KhungDinh], nguong: f32) -> HinhSua {
    let mut h = HinhKhung::default();
    for (i, (a, b)) in dich.iter().zip(dat).enumerate() {
        let du = *a - *b;
        if du.length() >= nguong {
            h.chi_so.push(i as u32);
            h.delta_khung.push(khung[i].ra_khung(du));
        }
    }
    HinhSua { ten: format!("{}_sua", nut.ten()), kich: vec![(nut, 1.0)], hinh: h }
}

/// Hình sửa của núm `nut` sau khớp xương: phần dư (nen + L3 `dich`) − `dat` (lưới sau xương, cùng chỉ số `nen`)
/// trên các đỉnh `chon[i]`, trong khung đỉnh `khung` (của `nen`); bỏ |dư| < `ty_le_bo` × |dư| lớn nhất.
/// Lỗi: độ dài lệch, chỉ số L3 ngoài lưới, toạ độ không hữu hạn.
pub fn sua_tu_khop(nut: NutArkit, nen: &[Vec3], dich: &Hinh, dat: &[Vec3], khung: &[KhungDinh], chon: &[bool], ty_le_bo: f32) -> Result<HinhSua, LoiMat> {
    let n = nen.len();
    for (vat, co) in [("dat", dat.len()), ("khung", khung.len()), ("chon", chon.len()), ("dich.delta", dich.delta.len())] {
        let can = if vat == "dich.delta" { dich.chi_so.len() } else { n };
        if co != can {
            return Err(LoiMat::KichThuoc { vat: vat.into(), can, co });
        }
    }
    let mut du: Vec<Vec3> = nen.iter().zip(dat).map(|(a, b)| *a - *b).collect();
    for (&i, d) in dich.chi_so.iter().zip(&dich.delta) {
        let Some(v) = du.get_mut(i as usize) else { return Err(LoiMat::KichThuoc { vat: "dich.chi_so".into(), can: n, co: i as usize + 1 }) };
        *v += *d;
    }
    if !du.iter().all(|v| v.is_finite()) {
        return Err(LoiMat::Khac("phần dư không hữu hạn".into()));
    }
    let lon = du.iter().zip(chon).filter(|(_, &c)| c).map(|(v, _)| v.length()).fold(0.0f32, f32::max);
    let nguong = (lon * ty_le_bo.max(0.0)).max(f32::MIN_POSITIVE);
    let mut h = HinhKhung::default();
    for (i, v) in du.iter().enumerate().filter(|&(i, v)| chon[i] && v.length() >= nguong) {
        h.chi_so.push(i as u32);
        h.delta_khung.push(khung[i].ra_khung(*v));
    }
    Ok(HinhSua { ten: format!("{}_sua", nut.ten()), kich: vec![(nut, 1.0)], hinh: h })
}

/// Cộng hình sửa (hệ số `k`) vào lưới `out`, đổi delta từ khung đỉnh `khung` (dáng hiện tại) ra thế giới.
pub fn ap_hinh_sua(sua: &HinhSua, k: f32, khung: &[KhungDinh], out: &mut [Vec3]) {
    for (&i, d) in sua.hinh.chi_so.iter().zip(&sua.hinh.delta_khung) {
        out[i as usize] += khung[i as usize].vao_the_gioi(*d) * k;
    }
}

#[cfg(test)]
#[path = "sua_thu.rs"]
mod thu;
