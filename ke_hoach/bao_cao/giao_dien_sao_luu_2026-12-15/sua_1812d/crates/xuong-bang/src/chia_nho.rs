//! Popup "Chỉnh chia nhỏ" của dải Góc nhìn: thanh "Ngưỡng góc", thanh "Số lượt", dòng "<trước> → <sau> tam giác".
//! Lệnh xem: phát thẳng `LenhXem::ChiaNhoGoc / ChiaNhoLuot` (không vào hoàn tác, không bọc kéo); kéo thanh chỉ phát một lệnh lúc thả tay.
use crate::kieu::{Lenh, LenhXem};
use crate::kieu_xem::{ChiaNhoXem, CHIA_NHO_GOC, CHIA_NHO_LUOT};
use crate::thanh_keo::{hang_thanh, DangSo};
use egui::{Id, Ui};
use std::ops::RangeInclusive;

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

/// Thanh phát giá trị mới ĐÚNG MỘT lần: đang kéo chỉ giữ giá trị tạm (`ui.data`) cho thanh chạy theo tay, thả tay mới trả
/// giá trị. Đổi không qua kéo (bấm một lần nhả ngay) cũng ra đúng một lần, ở khung nhả.
fn thanh_tha(ui: &mut Ui, id: Id, ten: &str, gia_tri: f32, khoang: RangeInclusive<f32>, dam: bool, dang: DangSo) -> Option<f32> {
    let tam: Option<f32> = ui.data(|d| d.get_temp(id));
    let r = hang_thanh(ui, id, ten, tam.unwrap_or(gia_tri), khoang, dam, dang);
    let v = r.moi.or(tam);
    if r.giu {
        if let Some(v) = v {
            ui.data_mut(|d| d.insert_temp(id, v));
        }
        return None;
    }
    ui.data_mut(|d| d.remove_temp::<f32>(id));
    v.filter(|v| *v != gia_tri)
}

pub fn ve_chia_nho(ui: &mut Ui, c: &ChiaNhoXem, ra: &mut Vec<Lenh>) {
    let (gmin, gmax, gmd) = CHIA_NHO_GOC;
    let r = thanh_tha(ui, Id::unique("chia_nho_goc"), "Ngưỡng góc", c.goc_do, gmin..=gmax, c.goc_do != gmd, DangSo::DO);
    if let Some(v) = r {
        ra.push(Lenh::Xem(LenhXem::ChiaNhoGoc(v.clamp(gmin, gmax))));
    }
    let (lmin, lmax, lmd) = CHIA_NHO_LUOT;
    let dang = DangSo { so_le: 0, hau_to: "", phan_tram: false, vuot: 1.0 };
    let r = thanh_tha(ui, Id::unique("chia_nho_luot"), "Số lượt", c.so_luot as f32, lmin as f32..=lmax as f32, c.so_luot != lmd, dang);
    if let Some(v) = r {
        let n = (v.round() as u8).clamp(lmin, lmax);
        if n != c.so_luot {
            ra.push(Lenh::Xem(LenhXem::ChiaNhoLuot(n)));
        }
    }
    ui.small(format!("{} → {} tam giác", so_cham(c.so_tam.0), so_cham(c.so_tam.1)));
}
