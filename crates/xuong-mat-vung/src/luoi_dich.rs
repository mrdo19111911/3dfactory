//! Thiết kế tư thế thè lưỡi (luật chung, đo trên lưới nghỉ + mô hình hàm):
//! - Răng cửa: đỉnh tam giác răng gần đường giữa (|x| < 0,08 r) ở phía trước (z ≥ z lớn nhất − 0,15 r) của
//!   nhóm trên (trọng số hàm < ½) và nhóm dưới (≥ ½); khe(jo) = đáy răng trên − đỉnh răng dưới đã há.
//! - Đích đầu lưỡi ở độ há jo: cao = giữa khe răng cửa, sâu = mặt môi (khớp giữa môi, theo hàm) + `qua_moi`·r.
//!   Đốt k dời (k/4)^mu × quãng đầu lưỡi; đốt đã qua mặt phẳng khe đặt ở độ cao giữa khe, đốt sau nội suy từ gốc.
//!   Bù hàm: dời = đích − trọng tâm đốt SAU khi hàm há (lưỡi cưỡi hàm).
//! - Đốt tới gần khe bị dẹt: bề dày ≤ `day_khe` × khe; đốt thè bị hẹp `hep`.
//! - Cổng: bắt đầu khi khe đạt `khe_mo` × khe(jo_du); khi hàm khép lưỡi chỉ được ra `g0` × quãng, g0 tính từ
//!   khoảng trống phía trước lưỡi tới răng (tia) trừ biên, trần `tran_kin`·r — "tự giới hạn".

use crate::kieu::{LoiMat, VaoVung, Vec3};
use crate::luoi_kieu::{DichLuoi, HamLuoi, ThamSoLuoi, TuTheDot, MOC_MOI, SO_DOT};
use crate::luoi_nen::NenLuoi;

/// Đỉnh răng cửa (trên, dưới).
fn rang_cua(nen: &NenLuoi, ham: &HamLuoi) -> (Vec<u32>, Vec<u32>) {
    let mut dinh: Vec<u32> = nen.tam_rang.iter().flatten().copied().collect();
    dinh.sort_unstable();
    dinh.dedup();
    let w = |i: u32| ham.trong_so.get(i as usize).copied().unwrap_or(0.0);
    let (tren, duoi): (Vec<u32>, Vec<u32>) = dinh.into_iter().partition(|&i| w(i) < 0.5);
    let loc = |v: Vec<u32>| {
        let zmax = v.iter().map(|&i| nen.dinh[i as usize].z).fold(f32::MIN, f32::max);
        // Lưới thưa (không đỉnh nào gần đường giữa): nới cửa sổ tới đỉnh gần giữa nhất.
        let xmin = v.iter().map(|&i| nen.dinh[i as usize].x.abs()).fold(f32::INFINITY, f32::min);
        let rx = (0.08 * nen.rong).max(xmin + 1e-6);
        v.into_iter().filter(|&i| {
            let p = nen.dinh[i as usize];
            p.x.abs() < rx && p.z >= zmax - 0.15 * nen.rong
        }).collect::<Vec<_>>()
    };
    (loc(tren), loc(duoi))
}

/// Bộ đo dùng khi thiết kế.
struct Do<'a> {
    nen: &'a NenLuoi,
    ham: &'a HamLuoi,
    tren: Vec<u32>,
    duoi: Vec<u32>,
    /// Khớp giữa môi: (đỉnh, trọng số, lệch).
    moi: Vec<(Vec<u32>, Vec<f32>, Vec3)>,
}

impl Do<'_> {
    fn dat(&self, i: u32, jo: f32) -> Vec3 {
        self.ham.dat(&self.nen.dinh, i as usize, jo)
    }
    /// (đáy răng trên, đỉnh răng dưới) ở độ há jo.
    fn bien_khe(&self, jo: f32) -> (f32, f32) {
        let tren = self.tren.iter().map(|&i| self.nen.dinh[i as usize].y).fold(f32::INFINITY, f32::min);
        let duoi = self.duoi.iter().map(|&i| self.dat(i, jo).y).fold(f32::NEG_INFINITY, f32::max);
        (tren, duoi)
    }
    fn khe(&self, jo: f32) -> f32 {
        let (a, b) = self.bien_khe(jo);
        a - b
    }
    /// Mặt trước môi (z lớn nhất của hai khớp giữa môi, đã theo hàm).
    fn z_moi(&self, jo: f32) -> f32 {
        self.moi.iter().map(|(cs, w, l)| {
            let tw: f32 = w.iter().sum::<f32>().max(1e-12);
            (cs.iter().zip(w).map(|(&i, &k)| self.dat(i, jo) * k).sum::<Vec3>() / tw + *l).z
        }).fold(f32::NEG_INFINITY, f32::max)
    }
}

/// Tư thế 5 đốt ở độ há `jo` (dời trọng tâm, co giãn).
fn tu_the(d: &Do, dot: &[(Vec<u32>, Vec3)], ts: &ThamSoLuoi, jo: f32, z_khe: f32) -> TuTheDot {
    let (nen, r) = (d.nen, d.nen.rong);
    let (yt, yd) = d.bien_khe(jo);
    let (yc, khe) = (0.5 * (yt + yd), (yt - yd).max(1e-4));
    let dau = d.dat(nen.dau_luoi(), jo);
    let dz = d.z_moi(jo) + ts.qua_moi * r - dau.z;
    let doan = nen.truc.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() / SO_DOT as f32;
    let tam: Vec<Vec3> = dot.iter().map(|(v, _)| v.iter().map(|&i| d.dat(i, jo)).sum::<Vec3>() / v.len() as f32).collect();
    let mut out = TuTheDot::default();
    for k in 1..SO_DOT {
        let f = (k as f32 / (SO_DOT - 1) as f32).powf(ts.mu);
        let z = tam[k].z + f * dz;
        let (lo, hi) = dot[k].0.iter().map(|&i| nen.dinh[i as usize].y).fold((f32::MAX, f32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
        let sy = if z > z_khe - 1.5 * doan { (ts.day_khe * khe / (hi - lo).max(1e-6)).min(1.0) } else { 1.0 };
        let sx = if f > 0.15 { ts.hep } else { 1.0 };
        let y = if z >= z_khe {
            yc
        } else {
            let t = ((z - tam[0].z) / (z_khe - tam[0].z)).clamp(0.0, 1.0);
            tam[k].y + t * (yc - tam[k].y)
        };
        out.t[k] = Vec3::new(0.0, y - tam[k].y, z - tam[k].z);
        out.s[k] = Vec3::new(sx, sy, 1.0);
    }
    out.s[0] = Vec3::ONE;
    out
}

/// Khoảng trống (m) phía trước lưỡi theo hướng `huong` tới tam giác răng, tối đa `toi_da`.
fn khoang_trong(nen: &NenLuoi, huong: Vec3, toi_da: f32) -> f32 {
    let h = huong.normalize_or_zero();
    let (lo, hi) = nen.luoi.iter().map(|&i| nen.dinh[i as usize]).fold((Vec3::MAX, Vec3::MIN), |a, p| (a.0.min(p), a.1.max(p)));
    let (lo, hi) = (lo.min(lo + h * toi_da) - Vec3::splat(1e-4), hi.max(hi + h * toi_da) + Vec3::splat(1e-4));
    let tam: Vec<[Vec3; 3]> = nen.tam_rang.iter().map(|t| t.map(|i| nen.dinh[i as usize]))
        .filter(|t| t.iter().fold(Vec3::MAX, |a, p| a.min(*p)).cmple(hi).all() && t.iter().fold(Vec3::MIN, |a, p| a.max(*p)).cmpge(lo).all())
        .collect();
    let mut tot = toi_da;
    for &i in &nen.luoi {
        let p = nen.dinh[i as usize];
        for t in &tam {
            if let Some(s) = tia_cat(p, h, t) {
                tot = tot.min(s);
            }
        }
    }
    tot
}

/// Tia p + s·h (s ≥ 0) cắt tam giác (Möller–Trumbore) → s.
fn tia_cat(p: Vec3, h: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let q = h.cross(e2);
    let det = e1.dot(q);
    if det.abs() < 1e-14 {
        return None;
    }
    let s0 = p - t[0];
    let u = s0.dot(q) / det;
    let r = s0.cross(e1);
    let v = h.dot(r) / det;
    let s = e2.dot(r) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && s >= 0.0).then_some(s)
}

/// Thiết kế đầy đủ.
pub fn thiet_ke(vao: &VaoVung, nen: &NenLuoi, ham: &HamLuoi, ts: &ThamSoLuoi) -> Result<DichLuoi, LoiMat> {
    let (tren, duoi) = rang_cua(nen, ham);
    if tren.is_empty() || duoi.is_empty() {
        return Err(LoiMat::ThieuDuLieu("răng cửa trên/dưới".into()));
    }
    let moi = MOC_MOI.iter().map(|t| {
        let k = vao.khop.tim(t).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp {t}")))?;
        k.kiem(nen.dinh.len())?;
        Ok((k.chi_so.clone(), k.trong_so.clone(), k.lech))
    }).collect::<Result<Vec<_>, LoiMat>>()?;
    let d = Do { nen, ham, tren, duoi, moi };
    let dot = nen.tam_dot()?;
    let z_khe = d.tren.iter().map(|&i| nen.dinh[i as usize].z).fold(f32::MIN, f32::max) - 0.07 * nen.rong;
    let jo_du = ts.jo_du.clamp(0.05, 0.95);
    let (du, mot) = (tu_the(&d, &dot, ts, jo_du, z_khe), tu_the(&d, &dot, ts, 1.0, z_khe));
    let can = ts.khe_mo * d.khe(jo_du);
    let jo_bat_dau = (0..=200).map(|k| k as f32 * 0.005).find(|&j| d.khe(j) >= can).unwrap_or(jo_du).min(jo_du - 0.02);
    let quang = du.t[SO_DOT - 1].length();
    let tran = ts.tran_kin * nen.rong;
    let trong = khoang_trong(nen, du.t[SO_DOT - 1], tran + ts.bien * nen.rong);
    let g0 = if quang > 1e-9 { ((trong - ts.bien * nen.rong).min(tran).max(0.0) / quang).min(1.0) } else { 0.0 };
    let ra = DichLuoi { du, mot, jo_bat_dau: jo_bat_dau.max(0.0), jo_du, g0 };
    let huu_han = ra.du.t.iter().chain(&ra.mot.t).chain(&ra.du.s).chain(&ra.mot.s).all(|v| v.is_finite());
    if huu_han { Ok(ra) } else { Err(LoiMat::Khac("thiết kế lưỡi không hữu hạn".into())) }
}
