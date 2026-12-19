//! Thêm/bỏ hình sửa của `BoTron` (tách khỏi `tron_bo.rs`; truy cập thẳng trường riêng của cha).

use super::{BoTron, HeSua, SuaPhang};
use crate::kieu::{HinhSua, LoiMat};
use xuong_kieu::kieu::Vec3;

impl BoTron<'_> {
    /// Thêm hình sửa (vd 6.2 theo khung đỉnh, 6.3 phối hợp hệ thế giới). Lỗi thì không thêm gì.
    pub fn them_sua(&mut self, sua: &[HinhSua], he: HeSua) -> Result<(), LoiMat> {
        let n = self.nen.len();
        for s in sua {
            let h = &s.hinh;
            if h.chi_so.len() != h.delta_khung.len() {
                return Err(LoiMat::KichThuoc { vat: format!("{}.delta_khung", s.ten), can: h.chi_so.len(), co: h.delta_khung.len() });
            }
            if let Some(&i) = h.chi_so.iter().find(|&&i| i as usize >= n) {
                return Err(LoiMat::KichThuoc { vat: format!("{}.chi_so", s.ten), can: n, co: i as usize + 1 });
            }
        }
        for s in sua {
            let k0 = self.kich.len();
            self.kich.extend(s.kich.iter().map(|(nut, m)| (nut.chi_so(), if *m > 0.0 { *m } else { 1.0 })));
            let d0 = self.sua_dinh.len();
            for (&i, d) in s.hinh.chi_so.iter().zip(&s.hinh.delta_khung) {
                self.sua_dinh.push(i);
                self.sua_delta.push(match &he {
                    HeSua::TheGioi => Vec3::from(*d),
                    HeSua::Khung(f) => f(i, *d),
                });
            }
            self.sua.push(SuaPhang { kich: k0..self.kich.len(), dinh: d0..self.sua_dinh.len() });
        }
        Ok(())
    }

    /// Bỏ mọi hình sửa thêm bằng `them_sua` (giữ hình sửa của vùng).
    pub fn bo_sua_them(&mut self) {
        if let Some(s) = self.sua.get(self.so_sua_vung) {
            let (k, d) = (s.kich.start, s.dinh.start);
            self.kich.truncate(k);
            self.sua_dinh.truncate(d);
            self.sua_delta.truncate(d);
            self.sua.truncate(self.so_sua_vung);
        }
    }
}
