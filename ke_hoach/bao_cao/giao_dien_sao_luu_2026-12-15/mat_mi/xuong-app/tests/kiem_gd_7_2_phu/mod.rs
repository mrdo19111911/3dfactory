//! Hàm phụ của `kiem_gd_7_2` (chỉ dời từ file gốc).

use std::time::Duration;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::chon::{chieu_px, tia};
use xuong_ve::gia::BoVeGia;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, Truc};
use xuong_ve::kieu::{LoaiChuot, MayQuay, NutChuot, SuKienChuot, UngDung, Vec2, Vec3};

pub const VUNG: [u32; 4] = [300, 0, 980, 800];

pub fn app() -> (UngDungXuong, BoVeGia) {
    let mut u = UngDungXuong::gia(0);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let mut bv = BoVeGia::default();
    let _ = u.khung(1.0 / 60.0, &mut bv);
    (u, bv)
}

pub fn hop_doan(doan: &[Doan]) -> (Vec3, Vec3) {
    doan.iter().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(a, b), d| (a.min(d.0).min(d.1), b.max(d.0).max(d.1)))
}

pub fn may(huong: f32, nghieng: f32, doan: &[Doan]) -> MayQuay {
    let mut m = MayQuay::default();
    m.ti_le = VUNG[2] as f32 / VUNG[3] as f32;
    (m.huong, m.nghieng) = (huong, nghieng);
    m.vua_khung(hop_doan(doan));
    m
}

pub fn sk(m: &MayQuay, px: Vec2, loai: LoaiChuot) -> SuKienChuot {
    SuKienChuot { loai, nut: NutChuot::Trai, px, vung: VUNG, may: m.clone() }
}

pub fn bam(u: &mut UngDungXuong, m: &MayQuay, px: Vec2, loai: LoaiChuot) -> bool {
    u.chuot(tia(m, px, VUNG), sk(m, px, loai))
}

/// LCG tất định (hạt cố định).
pub struct Ngau(pub u64);
impl Ngau {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
    pub fn trong(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

pub fn kc_doan(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let s = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    (a + ab * s - p).length()
}

/// Kéo cung `cung` rad trên vòng `truc` (nhấn ở góc a0, kéo `n` bước, thả). Trả (sai góc °, lệch trục °, số bước lịch sử thêm).
pub fn keo(u: &mut UngDungXuong, m: &MayQuay, truc: Truc, cung: f32, n: usize) -> Option<(f32, f32, usize)> {
    let g = u.keo_gizmo.gizmo.clone()?;
    let lui = m.truc().2;
    let r = ban_kinh_the_gioi(m, g.tam, g.ban_kinh_px, VUNG[3])?;
    let diem = |a: f32| chieu_px(m, g.diem_vong(truc, a, r), VUNG);
    let truoc = |a: f32| (g.diem_vong(truc, a, r) - g.tam).dot(lui) >= 0.0;
    let a0 = (0..48).map(|i| i as f32 * std::f32::consts::TAU / 48.0).find(|&a| truoc(a) && diem(a).is_some_and(|p| g.chon_vong(p, m, VUNG) == Some(truc)) && (0..=n).all(|i| diem(a + cung * i as f32 / n as f32).is_some()))?;
    let q0 = u.du_an.xoay_tay.get(&u.chon_xuong.clone()?).copied().unwrap_or(xuong_app::kieu::Quat::IDENTITY);
    let ten = u.chon_xuong.clone()?;
    let buoc = u.lich_su.so_buoc_lui();
    if !bam(u, m, diem(a0)?, LoaiChuot::Nhan) {
        return None;
    }
    for i in 1..=n {
        bam(u, m, diem(a0 + cung * i as f32 / n as f32)?, LoaiChuot::Keo);
    }
    bam(u, m, diem(a0 + cung)?, LoaiChuot::Tha);
    let mut d = u.du_an.xoay_tay.get(&ten).copied().unwrap_or(xuong_app::kieu::Quat::IDENTITY) * q0.inverse();
    if d.w < 0.0 {
        d = -d;
    }
    let (tq, goc) = d.to_axis_angle();
    let nvong = co_so_vong(g.he, truc).0;
    let huong = if cung < 0.0 { -nvong } else { nvong };
    let sai_goc = (goc.to_degrees() - cung.abs().to_degrees()).abs();
    Some((sai_goc, tq.dot(huong).clamp(-1.0, 1.0).acos().to_degrees(), u.lich_su.so_buoc_lui() - buoc))
}

/// Bán kính (px) của gizmo trong cảnh dưới máy `m`: khoảng cách tâm → điểm xa nhất của các đoạn gizmo, đổi sang px.
pub fn r_px(u: &UngDungXuong, m: &MayQuay) -> Option<f32> {
    let g = u.keo_gizmo.gizmo.as_ref()?;
    let rw = u.canh.doan_gizmo.iter().flat_map(|d| [d.0, d.1]).map(|p| (p - g.tam).length()).fold(0.0f32, f32::max);
    Some(rw / ban_kinh_the_gioi(m, g.tam, 1.0, VUNG[3])?)
}