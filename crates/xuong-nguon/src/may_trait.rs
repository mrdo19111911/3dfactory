//! NGUON-3.4 — `impl MayHinhNguoi for MayHinh`: GD/ứng dụng chỉ thấy trait; đổi trục ở đầu ra.
//!
//! Đáp án: `MayHinh` (may.rs) + `doi_truc`. Công thức:
//! - `thanh()`: K `ThanhTruot` theo thứ tự `nv.thanh.ten`; nho_nhat/lon_nhat/mac_dinh ép f32;
//!   `nhom` theo luật `newcharmorph/blender/nhom.py::ten_nhom` (`nhom_thanh_nguon`): CharMorph lấy phần trước `_`
//!   đầu tiên, không có `_` thì từ đầu tiên ("Breast big left" → "Breast"); "NM <vùng> …" → "Nét · <vùng>".
//! - `luoi_nghi(ra)` = `doi_truc::nhieu_diem(luoi_nghi_py)` (f64 → đổi trục → f32).
//! - `thanh_doi_xuong(k)`: true nếu một morph phụ thuộc thanh k (`BangTruc::phu[k]`), BẬT ở kiểu thân hiện tại,
//!   dời một khớp j: max_j |Σ_ô k_trong_so·delta| > `NGUONG_DOI_KHOP` (1 nm / đơn vị trọng số) — đổi thanh đó làm
//!   khung bẩn. Tính theo khớp (không theo đỉnh) vì morph đối xứng có thể dời hai đỉnh của một khớp triệt nhau
//!   (vd. "MR ngang than tren 2/5"). Nhân vật không xương → false. k ngoài khoảng ở `dat_thanh` → bỏ qua.
//! - `dung_nhan_vat(tc)` = `dung::tu_newcharmorph(nv, tham_so(), tc).nv` (LoiNguon → LoiKieu).
//!
//! Kiểm: qua `dyn MayHinhNguoi`, luoi_nghi = doi_truc(golden luoi_nghi) ≤ 1e-6; trùng bit với gọi thẳng `MayHinh`;
//! thanh() đủ 385, khoảng trùng Python; thanh_doi_xuong = (khớp có đổi khi kéo thanh) trên gia + Antonia.

use crate::kieu::{MayHinh, NcmNhanVat, NGUON_CHARMORPH};
use glam::DVec3;
use xuong_kieu::kieu::{LoiKieu, MayHinhNguoi, NhanVat, ThanhTruot, TuyChonDung, Vec3};

#[path = "may_trait_nhom.rs"]
mod nhom;
pub use nhom::nhom_thanh_nguon;

/// Mô tả K thanh trượt của nhân vật (gọi một lần trong `MayHinh::moi`).
pub fn thanh_truot(nv: &NcmNhanVat) -> Vec<ThanhTruot> {
    let b = &nv.thanh;
    let lay = |v: &[f64], k: usize, mac: f64| v.get(k).copied().unwrap_or(mac) as f32;
    b.ten
        .iter()
        .enumerate()
        .map(|(k, ten)| ThanhTruot {
            ten: ten.clone(),
            nho_nhat: lay(&b.nho_nhat, k, f64::NEG_INFINITY),
            lon_nhat: lay(&b.lon_nhat, k, f64::INFINITY),
            mac_dinh: lay(&b.mac_dinh, k, 0.0),
            nhom: nhom_thanh_nguon(ten, b.nguon.get(k).map_or(NGUON_CHARMORPH, String::as_str)),
        })
        .collect()
}

/// Nhóm hiển thị của một thanh chỉ theo tên: "NM …" coi là thanh nét mặt, còn lại nguồn CharMorph.
pub fn nhom_thanh(ten: &str) -> String {
    let nguon = if ten.starts_with("NM ") { "net_mat" } else { NGUON_CHARMORPH };
    nhom_thanh_nguon(ten, nguon)
}

/// Ngưỡng: khớp dời ≤ 1 nm cho mỗi đơn vị trọng số morph coi như không dời (delta đối xứng triệt nhau).
pub const NGUONG_DOI_KHOP: f64 = 1e-9;

/// Các ô khớp (đỉnh, khớp, trọng số ≠ 0), sắp theo đỉnh.
fn o_khop(nv: &NcmNhanVat) -> Vec<(u32, usize, f64)> {
    let Some(x) = &nv.xuong else { return Vec::new() };
    let mut o: Vec<(u32, usize, f64)> = Vec::with_capacity(x.k_chi_so.len());
    for (j, c) in x.k_con_tro.windows(2).enumerate() {
        for q in c[0]..c[1].min(x.k_chi_so.len()).min(x.k_trong_so.len()) {
            if x.k_trong_so[q] != 0.0 {
                o.push((x.k_chi_so[q], j, x.k_trong_so[q]));
            }
        }
    }
    o.sort_by_key(|t| t.0);
    o
}

/// Khớp dời nhiều nhất (m) khi trọng số morph m tăng 1: max_j |Σ w·delta| trên các ô khớp.
fn khop_doi_max(nv: &NcmNhanVat, m: usize, o: &[(u32, usize, f64)], tong: &mut [DVec3]) -> f64 {
    let kho = &nv.kho;
    let (Some(&a), Some(&e)) = (kho.con_tro.get(m), kho.con_tro.get(m + 1)) else { return 0.0 };
    tong.iter_mut().for_each(|t| *t = DVec3::ZERO);
    for q in a..e.min(kho.chi_so.len()).min(kho.delta.len()) {
        let (i, d) = (kho.chi_so[q], kho.delta[q]);
        if d == [0.0; 3] {
            continue;
        }
        let d = DVec3::from_array(d.map(f64::from));
        let dau = o.partition_point(|t| t.0 < i);
        for &(_, j, w) in o[dau..].iter().take_while(|t| t.0 == i) {
            if let Some(t) = tong.get_mut(j) {
                *t += d * w;
            }
        }
    }
    tong.iter().map(|t| t.abs().max_element()).fold(0.0, f64::max)
}

impl MayHinh {
    /// Thanh k có làm khung bẩn không: một morph BẬT (kiểu hiện tại) phụ thuộc thanh k dời một khớp
    /// > `NGUONG_DOI_KHOP` mỗi đơn vị trọng số.
    pub fn thanh_doi_khung(&self, k: usize) -> bool {
        let nv = self.nv();
        let Some(phu) = self.bang_truc().phu.get(k) else { return false };
        let o = self.o_khop.get_or_init(|| o_khop(nv));
        if o.is_empty() {
            return false;
        }
        let mut tong = vec![DVec3::ZERO; nv.xuong.as_ref().map_or(0, |x| x.so_khop())];
        let bat = nv.bat.get(self.kieu());
        phu.iter().map(|&m| m as usize).any(|m| {
            bat.and_then(|h| h.get(m)).copied().unwrap_or(false) && khop_doi_max(nv, m, o, &mut tong) > NGUONG_DOI_KHOP
        })
    }
}

impl MayHinhNguoi for MayHinh {
    fn thanh(&self) -> &[ThanhTruot] {
        &self.thanh_tt
    }
    fn gia_tri(&self, k: usize) -> f32 {
        self.v().get(k).map_or(0.0, |&x| x as f32)
    }
    /// k ngoài khoảng → bỏ qua (không panic, kể cả bản debug).
    fn dat_thanh(&mut self, k: usize, x: f32) {
        if k < self.v().len() {
            MayHinh::dat_thanh(self, k, f64::from(x));
        }
    }
    fn thanh_doi_xuong(&self, k: usize) -> bool {
        self.thanh_doi_khung(k)
    }
    fn tam(&self) -> &[[u32; 3]] {
        &self.nv().tam
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        crate::doi_truc::nhieu_diem(self.luoi_nghi_py_ref(), ra);
    }
    fn dung_nhan_vat(&self, tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        Ok(crate::dung::tu_newcharmorph(self.nv(), &self.tham_so(), tc)?.nv)
    }
}

#[cfg(test)]
#[path = "may_trait_thu.rs"]
mod thu;
