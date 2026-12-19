//! Lọn tóc → lưới thẻ (3 cột đỉnh, hơi cong ra ngoài), mũ chân tóc (che kín da đầu) và búi (các vòng quấn).
//! Ô ảnh theo `sinh_anh::O` (cột của bản đồ ảnh sợi). Thẻ chạy dọc theo v: 0 = chân, 1 = ngọn.

use crate::kieu::{LuoiToc, TruongKc, Vec3};
use crate::sinh_anh::{o_u, O};
use crate::sinh_dau::{huong, MocDau};
use crate::sinh_kieu::Ngau;
use crate::sinh_soi::Lon;
use crate::toc_the_kieu::TocThe;
use std::f32::consts::{PI, TAU};
use xuong_kieu::kieu::Vec2;

/// Mũ: số cột quanh đầu, số hàng từ đỉnh xuống chân tóc, cách da (m), số lần lặp ô ảnh.
const MU: (usize, usize, f32, f32) = (96, 14, 0.0015, 10.0);
/// Búi: số vòng quấn, số đoạn mỗi vòng.
const BUI: (usize, usize) = (16, 20);

#[derive(Default)]
pub struct ThoThe {
    luoi: LuoiToc,
    uv: Vec<Vec2>,
    phap: Vec<Vec3>,
}

impl ThoThe {
    fn dinh(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 {
        self.luoi.dinh.push(p);
        self.phap.push(n.normalize_or(Vec3::Y));
        self.uv.push(uv);
        self.luoi.dinh.len() as u32 - 1
    }

    /// Lưới ô `hang × cot` đỉnh liền nhau bắt đầu từ `g`; mặt trước = phía pháp tuyến đã ghi.
    fn o_luoi(&mut self, g: u32, hang: usize, cot: usize) {
        for i in 0..hang as u32 - 1 {
            for j in 0..cot as u32 - 1 {
                let a = g + i * cot as u32 + j;
                let (b, c, d) = (a + 1, a + cot as u32, a + cot as u32 + 1);
                for t in [[a, c, b], [b, c, d]] {
                    let [p, q, r] = t.map(|x| self.luoi.dinh[x as usize]);
                    let nguoc = (q - p).cross(r - p).dot(self.phap[t[0] as usize]) < 0.0;
                    self.luoi.tam.push(if nguoc { [t[0], t[2], t[1]] } else { t });
                    self.luoi.vat_lieu.push(0);
                }
            }
        }
    }

    /// Một lọn → một thẻ 3 cột. `nguoc`: ngọn của ảnh (thưa dần) đặt ở chân lọn.
    pub fn the(&mut self, l: &Lon, nguoc: bool) {
        let m = l.diem.len();
        let mut ng = Ngau(l.hat ^ 0xA5A5);
        let (u0, u1) = o_u(O::theo_loai(l.loai, &mut ng));
        let (u0, u1) = if ng.so() < 0.5 { (u0, u1) } else { (u1, u0) };
        // chân sợi trong ảnh so le theo TỈ LỆ dài: lọn dài thì bỏ bớt đoạn ấy, kẻo hở cả xăng-ti-mét da ở đường ngôi
        let v0 = if nguoc { 0.0 } else { 0.06 * (1.0 - 0.12 / (l.diem[0].distance(l.diem[1]) * (m - 1) as f32)).max(0.0) };
        let g = self.luoi.dinh.len() as u32;
        for i in 0..m {
            let t = (l.diem[(i + 1).min(m - 1)] - l.diem[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y);
            let (v, b) = (i as f32 / (m - 1) as f32, l.ngang[i]);
            let n = b.cross(t);
            // hẹp ở chân, rộng ở thân, thon lại ở ngọn
            let nua = 0.5 * l.rong * (0.75 + 0.25 * (v * 6.0).min(1.0)) * (1.0 - 0.35 * (v - 0.6).max(0.0) / 0.4) * if nguoc { 1.0 - 0.5 * v } else { 1.0 };
            for (c, u) in [(-1.0f32, u0), (0.0, 0.5 * (u0 + u1)), (1.0, u1)] {
                let p = l.diem[i] + b * (c * nua) - n * (c.abs() * 0.18 * nua * (v * 8.0).min(1.0));
                self.dinh(p, n * (1.0 - l.ngoai[i].length()) + b * (c * 0.3) + l.ngoai[i], Vec2::new(u, if nguoc { 1.0 - v } else { v0 + (1.0 - v0) * v }));
            }
        }
        self.o_luoi(g, m, 3);
    }

    /// Mũ chân tóc sát da từ đỉnh đầu tới đường chân tóc, ảnh đặc, mép dưới tan dần: không hở da đầu giữa các thẻ.
    pub fn mu<D: TruongKc>(&mut self, dau: &MocDau, da: &D) {
        let (cot, hang, cach, lap) = MU;
        let (u0, u1) = o_u(O::Mu);
        // mép dưới so le vài mm, lùi vào trong hàng sợi chân tóc
        let goc: Vec<(f32, f32)> = (0..=cot).map(|j| (TAU * j as f32 / cot as f32, 0.012 * Ngau((j % cot) as u64).so())).map(|(pv, le)| (pv, dau.goc_chan(pv, da) + le)).collect();
        let g = self.luoi.dinh.len() as u32;
        for i in 0..hang {
            let v = i as f32 / (hang - 1) as f32;
            for &(pv, thap) in &goc {
                let (p, n) = dau.tia(huong(pv, 0.5 * PI + (thap - 0.5 * PI) * v), da);
                // ô ảnh lặp kiểu soi gương quanh đầu: không cần tách đỉnh ở chỗ nối
                let x = (pv / TAU * lap).fract() * 2.0;
                self.dinh(p + n * cach, n, Vec2::new(u0 + (u1 - u0) * if x > 1.0 { 2.0 - x } else { x }, v));
            }
        }
        self.o_luoi(g, hang, cot + 1);
    }

    /// Búi bán kính `r` gốc `(p, n)` trên da đầu: các vòng thẻ quấn quanh một khối cầu dẹt, mỗi vòng nghiêng một hướng.
    pub fn bui(&mut self, (p, n): (Vec3, Vec3), r: f32) {
        let (vong, doan) = BUI;
        let tam = p + n * (0.62 * r);
        let x = n.any_orthonormal_vector();
        let y = n.cross(x);
        let mut ng = Ngau(0xB01);
        for k in 0..vong {
            let cao = (k as f32 + 0.5) / vong as f32 * 1.5 - 0.6; // vĩ độ −0,6 … 0,9 (sin)
            let (pha, nghieng) = (TAU * ng.so(), 0.30 * ng.hai());
            let (u0, u1) = o_u(O::Vong);
            let g = self.luoi.dinh.len() as u32;
            for i in 0..=doan {
                let a = TAU * i as f32 / doan as f32 + pha;
                for (c, u) in [(-1.0f32, u0), (0.0, 0.5 * (u0 + u1)), (1.0, u1)] {
                    let s = (cao + nghieng * (a - pha).sin() + c * 0.17).clamp(-0.95, 0.985);
                    let ngoai = (x * a.cos() + y * a.sin()) * (1.0 - s * s).sqrt() + n * (s * 0.85);
                    let phinh = r * (1.0 + 0.05 * ((k * 7 % 5) as f32 / 4.0) - 0.07 * c.abs());
                    self.dinh(tam + ngoai * phinh, ngoai, Vec2::new(u, 0.15 + 0.7 * i as f32 / doan as f32));
                }
            }
            self.o_luoi(g, doan + 1, 3);
        }
    }

    pub fn xong(self) -> TocThe {
        TocThe { luoi: self.luoi.into(), uv: self.uv, phap: self.phap }
    }
}
