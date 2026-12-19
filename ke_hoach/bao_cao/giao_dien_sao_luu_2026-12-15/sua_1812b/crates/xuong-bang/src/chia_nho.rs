//! Popup "Chỉnh chia nhỏ" của dải Góc nhìn: thanh "Ngưỡng góc", thanh "Số lượt", dòng "<trước> → <sau> tam giác".
//! Lệnh xem: phát thẳng `LenhXem::ChiaNhoGoc / ChiaNhoLuot` (không vào hoàn tác, không bọc kéo).
use crate::kieu::{Lenh, LenhXem};
use crate::kieu_xem::{ChiaNhoXem, CHIA_NHO_GOC, CHIA_NHO_LUOT};
use crate::thanh_keo::{hang_thanh, DangSo};
use egui::{Id, Ui};

/// Số nguyên có dấu chấm ngăn nghìn: 1234567 → "1.234.567".
pub fn so_cham(n: usize) -> String {
    let s = n.to_string();
    let mut ra = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            ra.push('.');
        }
        ra.push(c);
    }
    ra
}

pub fn ve_chia_nho(ui: &mut Ui, c: &ChiaNhoXem, ra: &mut Vec<Lenh>) {
    let (gmin, gmax, gmd) = CHIA_NHO_GOC;
    let r = hang_thanh(ui, Id::unique("chia_nho_goc"), "Ngưỡng góc", c.goc_do, gmin..=gmax, c.goc_do != gmd, DangSo::DO);
    if let Some(v) = r.moi {
        ra.push(Lenh::Xem(LenhXem::ChiaNhoGoc(v.clamp(gmin, gmax))));
    }
    let (lmin, lmax, lmd) = CHIA_NHO_LUOT;
    let dang = DangSo { so_le: 0, hau_to: "", phan_tram: false, vuot: 1.0 };
    let r = hang_thanh(ui, Id::unique("chia_nho_luot"), "Số lượt", c.so_luot as f32, lmin as f32..=lmax as f32, c.so_luot != lmd, dang);
    if let Some(v) = r.moi {
        let n = (v.round() as u8).clamp(lmin, lmax);
        if n != c.so_luot {
            ra.push(Lenh::Xem(LenhXem::ChiaNhoLuot(n)));
        }
    }
    ui.small(format!("{} → {} tam giác", so_cham(c.so_tam.0), so_cham(c.so_tam.1)));
}
