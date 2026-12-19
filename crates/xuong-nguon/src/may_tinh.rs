//! Phần tính của `MayHinh` (con của `may.rs`): bước 1–3 từ đầu, cộng chênh, đặt/đọc ThamSo, bước 4–7.
//! Thứ tự cộng trùng `MayNumpy`: morph tăng dần, trong morph theo thứ tự ô; d = f64(delta)·dw rồi x += d.

use super::MayHinh;
use crate::kieu::{LoiNguon, ThamSo};
use crate::thanh::{gia_tri_cuoi, giai_tham_so, trong_so};
use glam::DVec3;
use std::collections::BTreeMap;

/// i < n, không thì `SaiCo { vat: "chỉ số <loai> i", can: n, co: i + 1 }`.
fn kiem_chi_so(loai: &str, i: usize, n: usize) -> Result<(), LoiNguon> {
    if i < n {
        return Ok(());
    }
    Err(LoiNguon::SaiCo { vat: format!("chỉ số {loai} {i} (cần < số phần tử)"), can: n, co: i + 1 })
}

impl MayHinh {
    /// Bước 1–3 từ đầu theo trạng thái hiện tại (`_dung_lai`).
    pub(super) fn dung_lai(&mut self) {
        let (vc, cong) = gia_tri_cuoi(&self.nv, &self.v, &self.meta, self.kep);
        self.vc = vc;
        self.cong_meta = cong;
        let nen = self.nv.nen.get(self.kieu);
        self.x = nen.map_or_else(Vec::new, |n| n.iter().map(|p| DVec3::from(p.map(f64::from))).collect());
        let m_so = self.nv.kho.so_morph();
        self.w = vec![0.0; m_so];
        let ms: Vec<u32> = (0..m_so as u32).collect();
        self.cap_nhat(&ms);
    }

    /// Tính lại w của các morph `ms`; morph nào w đổi thì cộng phần chênh vào lưới nghỉ (`_cap_nhat`).
    pub(super) fn cap_nhat(&mut self, ms: &[u32]) {
        let mut w_moi = Vec::with_capacity(ms.len());
        trong_so(&self.nv, &self.truc, &self.vc, self.kieu, ms, &mut w_moi);
        for (&m, &wm) in ms.iter().zip(&w_moi) {
            let m = m as usize;
            let cu = self.w[m];
            if wm != cu {
                self.cong(m, wm - cu);
            }
            self.w[m] = wm;
        }
    }

    /// x[chi_so của morph m] += dw·delta (f64), cộng dồn từng ô (đúng cả khi chỉ số lặp).
    /// Tiền điều kiện (đã kiểm ở `doc_ncm::nap`): CSR kho nhất quán; vi phạm → `debug_assert!`, release bỏ ô hỏng.
    fn cong(&mut self, m: usize, dw: f64) {
        let kho = &self.nv.kho;
        let (Some(&a), Some(&e)) = (kho.con_tro.get(m), kho.con_tro.get(m + 1)) else {
            debug_assert!(false, "kho morph: thiếu con_tro cho morph {m}");
            return;
        };
        debug_assert!(a <= e && e <= kho.chi_so.len() && e <= kho.delta.len(), "kho morph {m}: con_tro hỏng");
        debug_assert!(kho.chi_so.get(a..e).is_none_or(|s| s.iter().all(|&i| (i as usize) < self.x.len())));
        let e = e.min(kho.chi_so.len()).min(kho.delta.len());
        if a >= e {
            return;
        }
        for (&i, d) in kho.chi_so[a..e].iter().zip(&kho.delta[a..e]) {
            if let Some(o) = self.x.get_mut(i as usize) {
                *o += DVec3::new(f64::from(d[0]) * dw, f64::from(d[1]) * dw, f64::from(d[2]) * dw);
            }
        }
    }

    /// Sau khi đổi meta: tính lại vc, cập nhật morph của các thanh có vc đổi (hợp, sắp tăng như np.unique).
    pub(super) fn cap_nhat_meta(&mut self) {
        let (vc, cong) = gia_tri_cuoi(&self.nv, &self.v, &self.meta, self.kep);
        let mut ms: Vec<u32> = Vec::new();
        for (k, (a, b)) in vc.iter().zip(&self.vc).enumerate() {
            if a != b {
                ms.extend_from_slice(self.truc.phu.get(k).map_or(&[][..], |p| p.as_slice()));
            }
        }
        self.vc = vc;
        self.cong_meta = cong;
        if !ms.is_empty() {
            ms.sort_unstable();
            ms.dedup();
            self.cap_nhat(&ms);
        }
    }

    /// Như `dat_thanh` nhưng chỉ số ngoài khoảng → `LoiNguon::SaiCo` (như IndexError Python), trạng thái giữ.
    pub fn thu_dat_thanh(&mut self, k: usize, x: f64) -> Result<(), LoiNguon> {
        kiem_chi_so("thanh", k, self.v.len())?;
        self.dat_thanh(k, x);
        Ok(())
    }

    /// Như `dat_meta` nhưng chỉ số ngoài khoảng → `LoiNguon::SaiCo`.
    pub fn thu_dat_meta(&mut self, e: usize, x: f64) -> Result<(), LoiNguon> {
        kiem_chi_so("meta", e, self.meta.len())?;
        self.dat_meta(e, x);
        Ok(())
    }

    /// Như `dat_goc` nhưng chỉ số ngoài khoảng → `LoiNguon::SaiCo`.
    pub fn thu_dat_goc(&mut self, b: usize, g: DVec3) -> Result<(), LoiNguon> {
        kiem_chi_so("xương", b, self.goc.len())?;
        self.dat_goc(b, g);
        Ok(())
    }

    /// Đặt cả trạng thái từ P rồi tính lại từ đầu; tên lạ → lỗi, trạng thái giữ nguyên.
    pub fn dat_tham_so(&mut self, p: &ThamSo) -> Result<(), LoiNguon> {
        let (v, meta, kieu) = giai_tham_so(&self.nv, p)?;
        if kieu >= self.nv.nen.len() {
            return Err(LoiNguon::TenLa { loai: "kiểu thân (thiếu nền)", ten: p.kieu.clone() });
        }
        let mut goc = vec![DVec3::ZERO; self.goc.len()];
        if !p.tu_the.is_empty() {
            let x = self.nv.xuong.as_ref().ok_or_else(|| LoiNguon::KhongCoXuong(self.nv.ten.clone()))?;
            for (ten, g) in &p.tu_the {
                let b = x.ten.iter().position(|t| t == ten).ok_or_else(|| LoiNguon::TenLa { loai: "xương", ten: ten.clone() })?;
                goc[b] = DVec3::from_array(*g);
            }
        }
        self.v = v;
        self.meta = meta;
        self.goc = goc;
        self.kieu = kieu;
        self.ti_le = p.ti_le;
        self.tinh_tien = DVec3::from_array(p.tinh_tien);
        self.dung_lai();
        Ok(())
    }

    /// Trạng thái dạng ThamSo: bỏ thanh = mặc định, meta 0, góc 0; kiểu mặc định ghi "".
    pub fn tham_so(&self) -> ThamSo {
        let nv = &self.nv;
        let mac = &nv.thanh.mac_dinh;
        let gia_tri: BTreeMap<String, f64> = nv
            .thanh
            .ten
            .iter()
            .zip(&self.v)
            .enumerate()
            .filter(|(k, (_, &x))| mac.get(*k) != Some(&x))
            .map(|(_, (t, &x))| (t.clone(), x))
            .collect();
        let meta = nv.meta.ten.iter().zip(&self.meta).filter(|(_, &x)| x != 0.0).map(|(t, &x)| (t.clone(), x)).collect();
        let ten_xuong = nv.xuong.as_ref().map_or(&[][..], |x| x.ten.as_slice());
        let tu_the =
            ten_xuong.iter().zip(&self.goc).filter(|(_, g)| **g != DVec3::ZERO).map(|(t, g)| (t.clone(), g.to_array())).collect();
        let kieu = if self.kieu == nv.kieu_mac_dinh { String::new() } else { nv.kieu_ten.get(self.kieu).cloned().unwrap_or_default() };
        ThamSo { gia_tri, meta, kieu, ti_le: self.ti_le, tinh_tien: self.tinh_tien.to_array(), tu_the }
    }

    /// Bước 4–7 có báo lỗi: tư thế (nếu `tu_the`, có bộ xương và có góc ≠ 0) rồi `ti_le·x + tinh_tien`
    /// (nếu `bien_doi` và s ≠ 1 hoặc t ≠ 0). f64, hệ Python (Python ép f32 ở cuối; Rust để người gọi ép).
    pub fn thu_luoi_py(&self, tu_the: bool, bien_doi: bool) -> Result<Vec<DVec3>, LoiNguon> {
        let mut x = match &self.nv.xuong {
            Some(xg) if tu_the && self.goc.iter().any(|g| *g != DVec3::ZERO) => {
                crate::tu_the_ncm::dat_tu_the(xg, &self.x, &self.goc)?
            }
            _ => self.x.clone(),
        };
        let (s, t) = (self.ti_le, self.tinh_tien);
        if bien_doi && (s != 1.0 || t != DVec3::ZERO) {
            for p in &mut x {
                *p = DVec3::new(s * p.x, s * p.y, s * p.z) + t;
            }
        }
        Ok(x)
    }
}
