//! Dữ liệu giả: MỘT dải nhiều cột dạng hình học biết trước (TOC-3.2 độ sâu; TOC-3.4/3.5 xương + da).
//! Seed cố định → lặp lại bit. Đỉnh (hàng k, cột c) = `k * so_cot + c`; hàng 0 là chân.

use crate::kieu::{LuoiToc, Quat, Vec3};
use std::f32::consts::TAU;
use xuong_va_cham::gia::{XorShift, SEED};

/// Dạng dải giả: thẳng; uốn NGOÀI mặt phẳng quanh trục ngang bán kính ρ; uốn TRONG mặt phẳng quanh tâm
/// cách đường tâm R (sợi lệch ngang u có bán kính R + u); `OngKin(r)` ống tròn KÍN bán kính r (cột quấn
/// quanh, cột cuối nối cột đầu, không có mép bên); `ThuonNhon(ty)` dải phẳng thuôn: bề rộng giảm tuyến tính
/// từ `rong` ở chân tới `rong·ty` ở ngọn (ty ∈ (0, 1]); `QuatTron(r0)` hình khuyên phẳng KÍN: chân là vòng
/// tròn bán kính r0, sợi toả ra theo bán kính. Dạng KÍN bỏ qua `rong`; nên để `lech_chan = 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DangDai { Thang, UonNgoai(f32), UonTrong(f32), OngKin(f32), ThuonNhon(f32), QuatTron(f32) }

impl DangDai {
    /// Dải kín (cột quấn vòng)?
    pub fn kin(&self) -> bool {
        matches!(self, DangDai::OngKin(_) | DangDai::QuatTron(_))
    }
}

/// Đường chéo mỗi ô: xuôi (b–c), ngược (a–d), xen kẽ theo (cột + hàng) chẵn/lẻ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HuongCheo { Xuoi, Nguoc, XenKe }

/// Thông số dải: `lech_chan` = hàng chân xiên thêm bao nhiêu mét dọc sợi mỗi cột; `nhac_len` > 0 → cả dải
/// cách da ≥ `nhac_len` (không đỉnh nào dưới ngưỡng chân), hàng chân có nhiễu ±0,2 mm (seed cố định).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThongSoDai {
    pub dang: DangDai,
    pub so_cot: usize,
    pub rong: f32,
    pub so_hang: usize,
    /// Bước hàng (mét, dọc sợi giữa).
    pub buoc: f32,
    pub lech_chan: f32,
    pub cheo: HuongCheo,
    pub nhac_len: f32,
}

/// Dải giả + đáp án. `do_sau_that` = độ dài cung GIẢI TÍCH dọc sợi (cột) từ đỉnh chân của cột đó:
/// thẳng/uốn ngoài/ống/quạt = k·bước, uốn trong = (R + u)/R · k·bước, thuôn = k·√(bước² + Δu²) (Δu = độ
/// lệch ngang mỗi hàng của cột). `kc_da` = nhac_len + k·bước (+ nhiễu hàng 0).
#[derive(Clone, Debug, PartialEq)]
pub struct DaiGia {
    pub luoi: LuoiToc, pub kc_da: Vec<f32>, pub do_sau_that: Vec<f32>,
}

/// Vị trí (trước khi xoay) và độ dài cung mỗi hàng của đỉnh (hàng k, cột c).
fn vi_tri(ts: &ThongSoDai, k: usize, c: usize) -> (Vec3, f32) {
    let (nc, nh) = (ts.so_cot, ts.so_hang);
    let t = c as f32 / (nc - 1) as f32 - 0.5;
    let u = ts.rong * t;
    let s = c as f32 * ts.lech_chan + k as f32 * ts.buoc;
    let phi = TAU * c as f32 / nc as f32;
    match ts.dang {
        DangDai::Thang => (Vec3::new(u, s, 0.0), ts.buoc),
        DangDai::UonNgoai(r) => (Vec3::new(u, r * (s / r).sin(), r * (1.0 - (s / r).cos())), ts.buoc),
        DangDai::UonTrong(r) => {
            let (rr, a) = (r + u, s / r);
            (Vec3::new(r - rr * a.cos(), rr * a.sin(), 0.0), ts.buoc * rr / r)
        }
        DangDai::OngKin(r) => (Vec3::new(r * phi.cos(), s, r * phi.sin()), ts.buoc),
        DangDai::ThuonNhon(ty) => {
            let co = 1.0 - (1.0 - ty) * k as f32 / (nh - 1) as f32;
            let du = ts.rong * (1.0 - ty) / (nh - 1) as f32 * t;
            (Vec3::new(u * co, s, 0.0), (ts.buoc * ts.buoc + du * du).sqrt())
        }
        DangDai::QuatTron(r0) => {
            let rho = r0 + s;
            (Vec3::new(rho * phi.cos(), 0.0, rho * phi.sin()), ts.buoc)
        }
    }
}

pub fn dai_gia(ts: &ThongSoDai) -> DaiGia {
    let mut ng = XorShift::moi(SEED);
    let xoay = Quat::from_axis_angle(Vec3::new(0.3, 0.8, 0.5).normalize(), 0.9);
    let (nc, nh) = (ts.so_cot, ts.so_hang);
    let mut g = DaiGia { luoi: LuoiToc::default(), kc_da: Vec::new(), do_sau_that: Vec::new() };
    for k in 0..nh {
        for c in 0..nc {
            let (p, buoc_cung) = vi_tri(ts, k, c);
            g.luoi.dinh.push(xoay * p + Vec3::new(0.1, 1.5, -0.2));
            g.do_sau_that.push(buoc_cung * k as f32);
            let nhieu = if ts.nhac_len > 0.0 && k == 0 { ng.khoang(-2e-4, 2e-4) } else { 0.0 };
            g.kc_da.push(ts.nhac_len + k as f32 * ts.buoc + nhieu);
        }
    }
    let so_o = if ts.dang.kin() { nc } else { nc - 1 };
    for k in 0..nh - 1 {
        for c in 0..so_o {
            let c1 = (c + 1) % nc;
            let (a, b) = ((k * nc + c) as u32, (k * nc + c1) as u32);
            let (cc, d) = (a + nc as u32, b + nc as u32);
            let nguoc = match ts.cheo {
                HuongCheo::Xuoi => false,
                HuongCheo::Nguoc => true,
                HuongCheo::XenKe => (c + k) % 2 == 1,
            };
            g.luoi.tam.extend(if nguoc { [[a, d, b], [a, cc, d]] } else { [[a, cc, b], [b, cc, d]] });
            g.luoi.vat_lieu.extend([0, 0]);
        }
    }
    g
}
