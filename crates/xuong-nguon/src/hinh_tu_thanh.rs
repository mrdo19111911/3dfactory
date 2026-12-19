//! NGUON-5.2 — thanh tuyến tính → `Hinh` thưa (morph target glTF) cho MAT/XUAT.
//!
//! Đáp án: `KhoMorph` + `BangThanh` của `newcharmorph/kieu.py` (không có hàm Python tương đương trực tiếp).
//! Công thức với thanh k (kiểu thân mặc định, chỉ morph `bat[kieu_mac_dinh][m]`; morph theo `BangTruc::phu[k]`):
//! - Morph DON trục k: Hinh "<tên>" = Σ delta các morph, cộng f64 theo đỉnh (gộp chỉ số trùng), chỉ số tăng dần.
//! - DUONG/AM: tách hai Hinh "<tên>+" (morph DUONG, giá trị nút = max(v, 0)) và "<tên>−" (morph AM, giá trị nút
//!   = max(−v, 0); delta giữ dấu của morph). Thứ tự ra: "<tên>", "<tên>+", "<tên>−" (chỉ nhóm có morph).
//! - Thanh không có morph nào bật → một Hinh "<tên>" rỗng (giữ 1 tên ↔ ít nhất 1 Hinh).
//! - Thanh có morph TO_HOP (bật) → `LoiNguon::KhongHoTro`; tên lạ → `LoiNguon::TenLa { loai: "thanh" }`;
//!   chỉ số đỉnh ≥ N → `LoiKieu::ChiSoNgoai`.
//! - Delta đổi trục bằng `doi_truc::huong_d` rồi ép f32; bỏ ô có delta f32 = 0.
//! - KHÔNG kẹp: Hinh chỉ là delta ứng với giá trị nút = 1, không mang [nho_nhat, lon_nhat] hay meta của thanh.
//!   Bên dùng (MAT/XUAT, trình xem) PHẢI tự kẹp giá trị nút vào khoảng của thanh (như `MayHinh` khi `kep`), không
//!   thì kéo quá khoảng sẽ ra lưới mà máy hình không bao giờ sinh.
//!
//! Kiểm: thanh DON: delta = Σ delta morph ≤ 1e-7; (lưới máy hình tại v = a) − (tại v = b), đổi trục,
//! = (a − b)·Hinh ≤ 1e-6 trên cả 385 thanh Antonia; DUONG/AM tách 2 Hinh; TO_HOP → lỗi rõ.

use crate::doi_truc::huong_d;
use crate::kieu::{BangTruc, LoiNguon, NcmNhanVat, AM, DON, DUONG, TO_HOP};
use glam::DVec3;
use std::collections::BTreeMap;
use xuong_kieu::kieu::{Hinh, LoiKieu};

/// Hậu tố Hinh phần dương của thanh DUONG/AM.
pub const HAU_TO_DUONG: &str = "+";
/// Hậu tố Hinh phần âm (dấu trừ U+2212).
pub const HAU_TO_AM: &str = "−";

/// Các Hinh (hệ glTF) cho danh sách tên thanh, theo thứ tự tên. Giá trị nút KHÔNG được kẹp: bên dùng tự kẹp
/// vào [nho_nhat, lon_nhat] của thanh (xem chú thích đầu file).
pub fn hinh(nv: &NcmNhanVat, ten_thanh: &[&str]) -> Result<Vec<Hinh>, LoiNguon> {
    let truc = BangTruc::moi(&nv.thanh, nv.kho.so_morph());
    let mut ra = Vec::new();
    for &ten in ten_thanh {
        let k = nv.thanh.ten.iter().position(|t| t == ten).ok_or_else(|| LoiNguon::TenLa { loai: "thanh", ten: ten.to_string() })?;
        ra.extend(hinh_mot(nv, &truc, k, ten)?);
    }
    Ok(ra)
}

/// Các Hinh của thanh k (xem chú thích đầu file).
fn hinh_mot(nv: &NcmNhanVat, truc: &BangTruc, k: usize, ten: &str) -> Result<Vec<Hinh>, LoiNguon> {
    let bat = nv.bat.get(nv.kieu_mac_dinh);
    // 0 = DON, 1 = DUONG, 2 = AM.
    let mut nhom: [Vec<usize>; 3] = Default::default();
    for &m in truc.phu.get(k).map_or(&[][..], Vec::as_slice) {
        let m = m as usize;
        if !bat.and_then(|h| h.get(m)).copied().unwrap_or(false) {
            continue;
        }
        match truc.loai.get(m).copied() {
            Some(DON) => nhom[0].push(m),
            Some(DUONG) => nhom[1].push(m),
            Some(AM) => nhom[2].push(m),
            Some(TO_HOP) => {
                let tm = nv.kho.ten.get(m).map_or("?", String::as_str);
                return Err(LoiNguon::KhongHoTro(format!("thanh '{ten}' có morph TO_HOP '{tm}' (không tuyến tính)")));
            }
            _ => {}
        }
    }
    let mut ra = Vec::new();
    for (ms, hau_to) in nhom.iter().zip(["", HAU_TO_DUONG, HAU_TO_AM]) {
        if !ms.is_empty() {
            ra.push(cong_morph(nv, ms, format!("{ten}{hau_to}"))?);
        }
    }
    if ra.is_empty() {
        ra.push(Hinh { ten: ten.to_string(), ..Hinh::default() });
    }
    Ok(ra)
}

/// Σ delta (f64) của các morph `ms` theo đỉnh → Hinh glTF (chỉ số tăng, bỏ ô 0).
fn cong_morph(nv: &NcmNhanVat, ms: &[usize], ten: String) -> Result<Hinh, LoiNguon> {
    let kho = &nv.kho;
    let n = nv.n_dinh();
    let mut tong: BTreeMap<u32, DVec3> = BTreeMap::new();
    for &m in ms {
        let (Some(&a), Some(&e)) = (kho.con_tro.get(m), kho.con_tro.get(m + 1)) else {
            return Err(LoiNguon::SaiCo { vat: "kho.con_tro".into(), can: m + 2, co: kho.con_tro.len() });
        };
        if a > e || e > kho.chi_so.len() || e > kho.delta.len() {
            return Err(LoiNguon::SaiCo { vat: format!("kho.chi_so/delta (morph {m})"), can: e, co: kho.chi_so.len().min(kho.delta.len()) });
        }
        for (&i, d) in kho.chi_so[a..e].iter().zip(&kho.delta[a..e]) {
            if i as usize >= n {
                return Err(LoiKieu::ChiSoNgoai { vat: format!("kho.chi_so (morph {m})"), chi_so: i as usize, gioi_han: n }.into());
            }
            *tong.entry(i).or_insert(DVec3::ZERO) += DVec3::new(f64::from(d[0]), f64::from(d[1]), f64::from(d[2]));
        }
    }
    let mut h = Hinh { ten, chi_so: Vec::with_capacity(tong.len()), delta: Vec::with_capacity(tong.len()) };
    for (i, d) in tong {
        let g = huong_d(d).as_vec3();
        if g != glam::Vec3::ZERO {
            h.chi_so.push(i);
            h.delta.push(g);
        }
    }
    Ok(h)
}

#[cfg(test)]
#[path = "hinh_tu_thanh_thu.rs"]
mod thu;
