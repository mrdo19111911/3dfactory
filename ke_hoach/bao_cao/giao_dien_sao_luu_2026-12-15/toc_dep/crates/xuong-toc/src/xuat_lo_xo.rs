//! KetQuaToc ↔ kiểu lò xo/va chạm của lõi (chỉ VRMC_springBone 1.0; XUAT-3.5 ghi JSON) — mục TOC-3.7.
//!
//! Miền VRMC_springBone 1.0 (joint): hitRadius ≥ 0, stiffness ≥ 0, gravityPower ≥ 0, gravityDir đơn vị,
//! dragForce ∈ [0, 1]; mặc định spec: 0, 1, 0, (0, −1, 0), 0,5. Collider: radius ≥ 0, offset/tail hữu hạn.
//! Spring: joints là một dây xương cha → con liên tiếp; một xương không thuộc hai spring.

use crate::kieu::{BoKhung, BoVaCham, ChuoiLoXo, Da, KetQuaToc, KhopLoXo, Vec3, XuatLoXo};
use xuong_kieu::kieu::HinhVaCham;

/// Mặc định của spec cho giá trị NaN/±Inf.
const CUNG_MD: f32 = 1.0;
const LUC_TRONG_MD: f32 = 0.0;
const CAN_MD: f32 = 0.5;
const R_CHAM_MD: f32 = 0.0;
/// Dung sai độ dài gravityDir coi là đơn vị.
const DUNG_SAI_DON_VI: f32 = 1e-5;

/// Kẹp tham số một khớp vào miền VRMC_springBone 1.0: cung ≥ 0, luc_trong ≥ 0, can ∈ [0, 1], r_cham ≥ 0,
/// huong_trong chuẩn hoá (véc-tơ 0 / không hữu hạn → −Y). Không hữu hạn → giá trị mặc định của spec.
pub fn kep_mien(k: &KhopLoXo) -> KhopLoXo {
    let kep = |x: f32, md: f32, hi: f32| if x.is_finite() { x.clamp(0.0, hi) } else { md };
    let h = k.huong_trong;
    let huong = if h.is_finite() && h.length_squared() > 1e-24 {
        if (h.length() - 1.0).abs() <= DUNG_SAI_DON_VI { h } else { h.normalize() }
    } else {
        Vec3::NEG_Y
    };
    KhopLoXo {
        xuong: k.xuong,
        r_cham: kep(k.r_cham, R_CHAM_MD, f32::MAX),
        cung: kep(k.cung, CUNG_MD, f32::MAX),
        luc_trong: kep(k.luc_trong, LUC_TRONG_MD, f32::MAX),
        huong_trong: huong,
        can: kep(k.can, CAN_MD, 1.0),
    }
}

/// Tham số đã ở trong miền (đúng như `kep_mien` không đổi gì; gravityDir đơn vị trong `DUNG_SAI_DON_VI`).
pub fn trong_mien(k: &KhopLoXo) -> bool {
    let m = kep_mien(k);
    m.r_cham == k.r_cham && m.cung == k.cung && m.luc_trong == k.luc_trong && m.can == k.can && m.huong_trong == k.huong_trong
}

/// (xương, tâm/a, b, r) của một hình.
fn mo_hinh(h: &HinhVaCham) -> (u32, Vec3, Vec3, f32) {
    match h {
        HinhVaCham::Cau(c) => (c.xuong, c.tam, c.tam, c.r),
        HinhVaCham::VienNang(v) => (v.xuong, v.a, v.b, v.r),
    }
}

/// Kiểm: mọi `KhopLoXo::xuong` < `so_xuong`, mọi `Cau/VienNang::xuong` < `so_xuong`, `nhom_va_cham` < số
/// nhóm, chỉ số hình trong nhóm < số hình, tham số trong miền (như `kep_mien` không đổi gì), chuỗi khác rỗng,
/// hình hữu hạn với r ≥ 0. Lỗi đầu tiên → `Err` mô tả.
pub fn kiem_mien(chuoi: &[ChuoiLoXo], bo: &BoVaCham, so_xuong: usize) -> Result<(), String> {
    for (i, c) in chuoi.iter().enumerate() {
        if c.khop.is_empty() {
            return Err(format!("chuỗi {i} rỗng"));
        }
        for (j, k) in c.khop.iter().enumerate() {
            if k.xuong >= so_xuong {
                return Err(format!("chuỗi {i} khớp {j}: xương {} ≥ {so_xuong}", k.xuong));
            }
            if !trong_mien(k) {
                return Err(format!("chuỗi {i} khớp {j}: tham số ngoài miền VRMC_springBone 1.0: {k:?}"));
            }
        }
        if let Some(&g) = c.nhom_va_cham.iter().find(|&&g| g as usize >= bo.nhom.len()) {
            return Err(format!("chuỗi {i}: nhóm va chạm {g} ≥ {}", bo.nhom.len()));
        }
        if c.tam.is_some_and(|t| t >= so_xuong) {
            return Err(format!("chuỗi {i}: xương tâm ngoài khung"));
        }
    }
    for (i, h) in bo.hinh.iter().enumerate() {
        let (x, a, b, r) = mo_hinh(h);
        if x as usize >= so_xuong {
            return Err(format!("hình {i}: xương {x} ≥ {so_xuong}"));
        }
        if !(a.is_finite() && b.is_finite() && r.is_finite() && r >= 0.0) {
            return Err(format!("hình {i}: hình học không hợp lệ {h:?}"));
        }
    }
    for (ten, ds) in &bo.nhom {
        if let Some(&k) = ds.iter().find(|&&k| k as usize >= bo.hinh.len()) {
            return Err(format!("nhóm '{ten}': hình {k} ≥ {}", bo.hinh.len()));
        }
    }
    Ok(())
}

/// Kiểm theo khung: khớp k+1 là CON trực tiếp của khớp k; không xương nào thuộc hai khớp; collider chỉ trỏ
/// xương thân (< `so_xuong_than`), khớp chỉ trỏ xương tóc (≥ `so_xuong_than`).
pub fn kiem_khung(chuoi: &[ChuoiLoXo], bo: &BoVaCham, khung: &BoKhung, so_xuong_than: usize) -> Result<(), String> {
    let mut da_dung = vec![false; khung.so_xuong()];
    for (i, c) in chuoi.iter().enumerate() {
        for (j, k) in c.khop.iter().enumerate() {
            if k.xuong < so_xuong_than {
                return Err(format!("chuỗi {i} khớp {j}: trỏ xương thân {}", k.xuong));
            }
            if std::mem::replace(&mut da_dung[k.xuong], true) {
                return Err(format!("xương {} thuộc hai khớp", khung.xuong[k.xuong].ten));
            }
            if j > 0 && khung.xuong[k.xuong].cha != Some(c.khop[j - 1].xuong) {
                return Err(format!("chuỗi {i} khớp {j}: '{}' không là con của khớp trước", khung.xuong[k.xuong].ten));
            }
        }
    }
    match bo.hinh.iter().map(mo_hinh).position(|h| h.0 as usize >= so_xuong_than) {
        Some(i) => Err(format!("hình {i} trỏ xương không thuộc thân")),
        None => Ok(()),
    }
}

/// Gộp khung thân + `kq.xuong_moi` thành một `BoKhung` (giữ `ten_vrm` của thân), kiểm bằng `kiem_mien` và
/// `kiem_khung`.
pub fn xuat(kq: &KetQuaToc, khung_than: &BoKhung) -> Result<XuatLoXo, String> {
    let mut xs = khung_than.xuong.clone();
    xs.extend(kq.xuong_moi.iter().cloned());
    let mut khung = BoKhung::moi(xs, khung_than.ten_vrm.clone()).map_err(|e| format!("gộp khung tóc: {e:?}"))?;
    if let Some(ng) = &khung_than.nghich_gan {
        let mut ng = ng.clone();
        ng.extend(kq.xuong_moi.iter().map(|x| x.nghi.inverse()));
        khung.dat_nghich_gan(Some(ng)).map_err(|e| format!("nghịch gắn: {e:?}"))?;
    }
    kiem_mien(&kq.chuoi, &kq.va_cham, khung.so_xuong())?;
    kiem_khung(&kq.chuoi, &kq.va_cham, &khung, khung_than.so_xuong())?;
    Ok(XuatLoXo { khung, chuoi: kq.chuoi.clone(), va_cham: kq.va_cham.clone() })
}

/// Ngược của `xuat`: tách các xương từ `so_xuong_than` trở đi thành `xuong_moi`; `da` gắn nguyên.
/// Khứ hồi `nhap(xuat(kq)) == kq`.
pub fn nhap(x: &XuatLoXo, so_xuong_than: usize, da: Da) -> KetQuaToc {
    let xuong_moi = x.khung.xuong.get(so_xuong_than..).map(|s| s.to_vec()).unwrap_or_default();
    KetQuaToc { xuong_moi, da, chuoi: x.chuoi.clone(), va_cham: x.va_cham.clone() }
}
