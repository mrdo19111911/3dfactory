//! NGUON-3.2 — `MayHinh`: P → lưới nghỉ, cộng chênh khi đổi một thanh (bản Rust của `MayNumpy`).
//!
//! Đáp án Python: `newcharmorph/may_numpy.py`; phần tư thế: `_may_numpy_hinh.py` (`TuTheNumpy`) → `tu_the_ncm`.
//! Công thức: x_nghi = nen[kieu] (f64) + Σ_m w_m·delta_m (bước 3, `thanh` cho bước 1–2).
//! - `dat_thanh(k, x)`: v[k] = x; vc_k = v[k] + cong_meta[k] (kẹp nếu kep); vc_k đổi → với mỗi morph m ∈ phu[k]
//!   tính lại w_m, w đổi thì x[chi_so_m] += (w_mới − w_cũ)·delta_m (morph có chỉ số lặp phải cộng dồn từng ô).
//! - `dat_meta`: tính lại vc toàn bộ, cập nhật các thanh có vc đổi như trên.
//! - `dat_kieu`, `dat_tham_so`, `dat_kep`: tính lại TỪ ĐẦU (xoá sai số cộng dồn). Tên lạ → lỗi, trạng thái giữ.
//! - `luoi_py(tu_the, bien_doi)`: bước 4–7 = `tu_the_ncm::dat_tu_the` (nếu có góc ≠ 0) rồi s·x + t.
//!
//! Phần tính (bước 1–3 từ đầu, cộng chênh) ở `may_tinh.rs`. Chỉ số k/e/b ngoài khoảng ở `dat_thanh`/`dat_meta`/
//! `dat_goc`: Python báo IndexError; Rust (chữ ký không trả lỗi) `debug_assert!` ở bản debug, bỏ qua im lặng ở
//! release. Nơi cần biết lỗi dùng `thu_dat_thanh`/`thu_dat_meta`/`thu_dat_goc` (trả `LoiNguon::SaiCo`).
//! Tiền điều kiện: CSR kho morph nhất quán (con_tro ≤ nnz, chỉ số đỉnh < N) — `doc_ncm::nap` đã kiểm khi nạp.
//!
//! Kiểm: golden `nguon/luoi_nghi` ≤ 1e-9 m; 1000 dat_thanh ngẫu nhiên rồi so dat_tham_so ≤ 1e-9;
//!
//! dat_thanh ≤ 1 ms, dat_tham_so ≤ 40 ms (Antonia, release).

use crate::kieu::{BangTruc, LoiNguon, NcmNhanVat};
use glam::DVec3;
use std::sync::{Arc, OnceLock};
use xuong_kieu::kieu::ThanhTruot;

#[path = "may_tinh.rs"]
mod tinh;

/// Máy thanh trượt (hệ Python, f64). Ghép trait `MayHinhNguoi` ở `may_trait` (đổi trục ở đầu ra).
#[derive(Clone, Debug)]
pub struct MayHinh {
    pub(crate) nv: Arc<NcmNhanVat>,
    pub(crate) kep: bool,
    pub(crate) truc: BangTruc,
    /// (K,) giá trị thanh trước meta và kẹp.
    pub(crate) v: Vec<f64>,
    /// (E,)
    pub(crate) meta: Vec<f64>,
    pub(crate) kieu: usize,
    /// (B,) trục-góc thế giới Python (rad); B = 0 nếu nhân vật không có xương.
    pub(crate) goc: Vec<DVec3>,
    /// Gán thẳng như Python.
    pub ti_le: f64,
    /// Gán thẳng như Python (mét, hệ Python).
    pub tinh_tien: DVec3,
    /// (K,) giá trị thanh cuối.
    pub(crate) vc: Vec<f64>,
    /// (K,) phần meta cộng vào.
    pub(crate) cong_meta: Vec<f64>,
    /// (M,) trọng số morph hiện tại.
    pub(crate) w: Vec<f64>,
    /// (N,) lưới nghỉ hiện tại.
    pub(crate) x: Vec<DVec3>,
    /// Mô tả thanh cho `MayHinhNguoi::thanh` (dựng bởi `may_trait::thanh_truot`).
    pub(crate) thanh_tt: Vec<ThanhTruot>,
    /// Ô khớp sắp theo đỉnh cho `thanh_doi_khung` (dựng lần đầu cần; `nv` không đổi nên dùng mãi).
    pub(crate) o_khop: OnceLock<Vec<(u32, usize, f64)>>,
}

impl MayHinh {
    /// Máy mới ở P mặc định (thanh = mac_dinh, meta 0, kiểu mặc định, kep = true), lưới nghỉ đã tính.
    pub fn moi(nv: Arc<NcmNhanVat>) -> Self {
        let mut v = nv.thanh.mac_dinh.clone();
        v.resize(nv.thanh.so_thanh(), 0.0);
        let b = nv.xuong.as_ref().map_or(0, |x| x.so_xuong());
        let mut may = MayHinh {
            kep: true,
            truc: BangTruc::moi(&nv.thanh, nv.kho.so_morph()),
            vc: Vec::new(),
            cong_meta: Vec::new(),
            meta: vec![0.0; nv.meta.ten.len()],
            kieu: nv.kieu_mac_dinh,
            goc: vec![DVec3::ZERO; b],
            ti_le: 1.0,
            tinh_tien: DVec3::ZERO,
            w: Vec::new(),
            x: Vec::new(),
            thanh_tt: crate::may_trait::thanh_truot(&nv),
            o_khop: OnceLock::new(),
            v,
            nv,
        };
        may.dung_lai();
        may
    }

    pub fn nv(&self) -> &NcmNhanVat {
        &self.nv
    }
    pub fn kep(&self) -> bool {
        self.kep
    }
    pub fn v(&self) -> &[f64] {
        &self.v
    }
    pub fn meta(&self) -> &[f64] {
        &self.meta
    }
    pub fn kieu(&self) -> usize {
        self.kieu
    }
    pub fn goc(&self) -> &[DVec3] {
        &self.goc
    }
    /// (K,) giá trị thanh cuối (sau meta, kẹp).
    pub fn gia_tri_cuoi(&self) -> &[f64] {
        &self.vc
    }
    pub fn cong_meta(&self) -> &[f64] {
        &self.cong_meta
    }
    /// (M,) trọng số morph hiện tại.
    pub fn trong_so(&self) -> &[f64] {
        &self.w
    }
    pub fn bang_truc(&self) -> &BangTruc {
        &self.truc
    }

    /// Bật/tắt kẹp; đổi thì tính lại từ đầu.
    pub fn dat_kep(&mut self, bat: bool) {
        if bat != self.kep {
            self.kep = bat;
            self.dung_lai();
        }
    }
    /// Đặt thanh k (trước meta và kẹp); chỉ morph phụ thuộc thanh k động tới lưới.
    pub fn dat_thanh(&mut self, k: usize, x: f64) {
        debug_assert!(k < self.v.len(), "dat_thanh: thanh {k} ngoài [0, {})", self.v.len());
        if k >= self.v.len() {
            return;
        }
        self.v[k] = x;
        let mut moi = self.v[k] + self.cong_meta[k];
        if self.kep {
            let b = &self.nv.thanh;
            let lo = b.nho_nhat.get(k).copied().unwrap_or(f64::NEG_INFINITY);
            moi = crate::thanh::kep_np(moi, lo, b.lon_nhat.get(k).copied().unwrap_or(f64::INFINITY));
        }
        // `!=` như Python: NaN luôn coi là đổi.
        if moi != self.vc[k] {
            self.vc[k] = moi;
            let ms = std::mem::take(&mut self.truc.phu[k]);
            self.cap_nhat(&ms);
            self.truc.phu[k] = ms;
        }
    }
    /// Đặt meta e; thanh bị kéo theo cập nhật kiểu cộng chênh.
    pub fn dat_meta(&mut self, e: usize, x: f64) {
        debug_assert!(e < self.meta.len(), "dat_meta: meta {e} ngoài [0, {})", self.meta.len());
        if let Some(o) = self.meta.get_mut(e) {
            *o = x;
            self.cap_nhat_meta();
        }
    }
    /// Đổi kiểu thân (chỉ số trong `kieu_ten`); ngoài khoảng → lỗi.
    pub fn dat_kieu(&mut self, l: usize) -> Result<(), LoiNguon> {
        if l >= self.nv.kieu_ten.len() || l >= self.nv.nen.len() {
            return Err(LoiNguon::TenLa { loai: "kiểu thân (chỉ số)", ten: l.to_string() });
        }
        if l != self.kieu {
            self.kieu = l;
            self.dung_lai();
        }
        Ok(())
    }
    /// Đặt trục-góc (rad, thế giới Python) của xương b.
    pub fn dat_goc(&mut self, b: usize, g: DVec3) {
        debug_assert!(b < self.goc.len(), "dat_goc: xương {b} ngoài [0, {})", self.goc.len());
        if let Some(o) = self.goc.get_mut(b) {
            *o = g;
        }
    }
    /// Lưới nghỉ sau bước 3 (bản sao, f64, hệ Python).
    pub fn luoi_nghi_py(&self) -> Vec<DVec3> {
        self.x.clone()
    }
    /// Như `luoi_nghi_py` nhưng không sao chép.
    pub fn luoi_nghi_py_ref(&self) -> &[DVec3] {
        &self.x
    }
    /// Bước 4–7: tư thế (nếu `tu_the` và có góc ≠ 0) rồi `ti_le·x + tinh_tien` (nếu `bien_doi`).
    /// Tư thế lỗi (bộ xương hỏng, lưới sai N) → bỏ IM LẶNG bước tư thế (vẫn làm bước 7). Nơi cần biết lỗi
    /// (trait, ứng dụng, xuất) PHẢI dùng `thu_luoi_py`.
    pub fn luoi_py(&self, tu_the: bool, bien_doi: bool) -> Vec<DVec3> {
        self.thu_luoi_py(tu_the, bien_doi).unwrap_or_else(|_| self.thu_luoi_py(false, bien_doi).unwrap_or_default())
    }
}

#[cfg(test)]
#[path = "may_thu.rs"]
mod thu;

#[cfg(test)]
#[path = "may_vang.rs"]
mod vang;
