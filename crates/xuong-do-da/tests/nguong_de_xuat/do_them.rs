//! Số đo THÊM cho "mức B" (chỉ trong test, KHÔNG đổi cổng). Mọi định nghĩa đo được, không tên xương:
//! - "chạm da" (đáy nếp): tam giác t có một đỉnh u của lưới mà (i) lúc tư thế |tâm t − u| < `EPS_CHAM`·s, (ii) lúc nghỉ
//!   |tâm t − u| > `XA_NGHI`·s (hai mảng da vốn xa nhau), (iii) pháp tuyến DỰ ĐOÁN (xoay trộn theo da × pháp tuyến nghỉ) của
//!   t và u ngược nhau (cos < `COS_DOI`) — hai mặt da úp vào nhau. Dùng pháp tuyến dự đoán nên mảng bị lật tại chỗ KHÔNG
//!   tự thành "chạm".
//!   (Đo thử: chỉ 10 tam giác "chạm" ở háng 90 — KHÔNG tách được lật ở nếp bẹn; chỉ in ra, không dùng chấm.)
//! - lật/bẹp/xuyên NGOÀI "dải nếp phía trong" (`dai_nep`, theo phần gập của xoay trộn) — dùng cho mức B.
//! - độ sâu xuyên (mm, xấp xỉ bằng đỉnh ngoại gần nhất — cho 26–29 mm cả ở cổ/khuỷu không xuyên ⇒ KHÔNG dùng chấm): mỗi đỉnh vùng, đỉnh u "ngoại" gần nhất trong 30 mm·s (điều kiện (ii)+(iii)); sâu = −(p − u)·n_u ≥ 0.
//! - phân vị cạnh 0,5 % / 99,5 % thay cực trị một cạnh.
//! - gồ/lõm CỤC BỘ (mm): d_v = |p_v − c1| − |p0_v − c0| (như thước lồi); g_v = d_v − trung bình d trên vành nghỉ [ρ; 2ρ]
//!   quanh v; gồ = max g, lõm = min g; ρ = min(25 mm·s, 0,5·R_mỏm).
use std::collections::HashMap;
use xuong_do_da::cong::VungDo;
use xuong_do_da::{gian, lat};
use xuong_kieu::kieu::*;

pub const EPS_CHAM: f32 = 0.010;
pub const XA_NGHI: f32 = 0.030;
pub const COS_DOI: f32 = -0.3;
pub const R_SAU: f32 = 0.030;

#[derive(Clone, Debug, Default)]
pub struct ThemB {
    pub n_tri: usize,
    pub cham: u32,
    /// số tam giác trong "dải nếp phía trong" (`dai_nep`).
    pub dai: u32,
    /// cặp xuyên (thước cổng) trừ cặp có CẢ HAI tam giác trong dải nếp.
    pub xuyen_ngoai: u32,
    /// lật / bẹp NGOÀI dải nếp.
    pub lat_ngoai: u32,
    pub bep_ngoai: u32,
    pub canh_lo: f32,
    pub canh_hi: f32,
    pub sau_mm: f32,
    pub go_mm: f32,
    pub lom_cb_mm: f32,
}

type Luoi = HashMap<(i32, i32, i32), Vec<u32>>;

fn o(p: Vec3, c: f32) -> (i32, i32, i32) {
    ((p.x / c).floor() as i32, (p.y / c).floor() as i32, (p.z / c).floor() as i32)
}

fn dung_luoi(d: &[Vec3], c: f32) -> Luoi {
    let mut m: Luoi = HashMap::new();
    for (i, p) in d.iter().enumerate() {
        m.entry(o(*p, c)).or_default().push(i as u32);
    }
    m
}

fn quanh(m: &Luoi, p: Vec3, c: f32, k: i32, mut f: impl FnMut(u32)) {
    let (x, y, z) = o(p, c);
    for a in -k..=k {
        for b in -k..=k {
            for e in -k..=k {
                if let Some(v) = m.get(&(x + a, y + b, z + e)) {
                    v.iter().for_each(|&i| f(i));
                }
            }
        }
    }
}

/// Pháp tuyến đỉnh (theo diện tích) lúc nghỉ, hướng RA NGOÀI (dấu theo thể tích có hướng).
pub fn phap_dinh(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; dinh.len()];
    let mut vol = 0f32;
    for t in tam {
        let (a, b, c) = (dinh[t[0] as usize], dinh[t[1] as usize], dinh[t[2] as usize]);
        let f = (b - a).cross(c - a);
        t.iter().for_each(|&i| n[i as usize] += f);
        vol += a.dot(b.cross(c));
    }
    let dau = if vol >= 0.0 { 1.0 } else { -1.0 };
    n.iter().map(|x| x.normalize_or_zero() * dau).collect()
}

/// Dữ liệu chung một tư thế (lưới hash đỉnh tư thế, pháp tuyến dự đoán).
pub struct TuTheDo {
    pub moi: Vec<Vec3>,
    pub n_du: Vec<Vec3>,
    /// phần xoay trộn theo da mỗi đỉnh (`lat::xoay_tron`).
    pub xoay: Vec<Mat3>,
    luoi: Luoi,
    s: f32,
}

impl TuTheDo {
    pub fn moi(nv: &NhanVat, mtd: &[Mat4], moi: Vec<Vec3>, n0: &[Vec3], s: f32) -> Self {
        let xoay = lat::xoay_tron(nv, mtd);
        let n_du = n0.iter().zip(&xoay).map(|(n, r): (&Vec3, &Mat3)| (*r * *n).normalize_or_zero()).collect();
        let luoi = dung_luoi(&moi, EPS_CHAM * s);
        TuTheDo { moi, n_du, xoay, luoi, s }
    }
}

/// Mặt nạ "chạm da" trên `tam`.
pub fn mat_na_cham(nv: &NhanVat, td: &TuTheDo, tam: &[[u32; 3]]) -> Vec<bool> {
    let (eps, xa) = (EPS_CHAM * td.s, XA_NGHI * td.s);
    tam.iter()
        .map(|t| {
            let c1 = t.iter().map(|&i| td.moi[i as usize]).sum::<Vec3>() / 3.0;
            let c0 = t.iter().map(|&i| nv.dinh[i as usize]).sum::<Vec3>() / 3.0;
            let nt = t.iter().map(|&i| td.n_du[i as usize]).sum::<Vec3>().normalize_or_zero();
            let mut co = false;
            quanh(&td.luoi, c1, eps, 1, |u| {
                let u = u as usize;
                co |= !co && td.moi[u].distance(c1) < eps && nv.dinh[u].distance(c0) > xa && nt.dot(td.n_du[u]) < COS_DOI;
            });
            co
        })
        .collect()
}

/// Độ sâu xuyên lớn nhất (mm) của các đỉnh `dinh` vào mảng da "ngoại".
pub fn sau_xuyen_mm(nv: &NhanVat, td: &TuTheDo, dinh: &[u32]) -> f32 {
    let (r, xa, c) = (R_SAU * td.s, XA_NGHI * td.s, EPS_CHAM * td.s);
    let k = (R_SAU / EPS_CHAM).ceil() as i32;
    let mut m = 0f32;
    for &v in dinh {
        let (p, p0, nv_) = (td.moi[v as usize], nv.dinh[v as usize], td.n_du[v as usize]);
        let mut best: Option<(f32, usize)> = None;
        quanh(&td.luoi, p, c, k, |u| {
            let u = u as usize;
            let d = td.moi[u].distance(p);
            if d < r && nv.dinh[u].distance(p0) > xa && nv_.dot(td.n_du[u]) < COS_DOI && best.is_none_or(|b| d < b.0) {
                best = Some((d, u));
            }
        });
        if let Some((_, u)) = best {
            m = m.max(-(p - td.moi[u]).dot(td.n_du[u]));
        }
    }
    m * 1000.0
}

/// Gồ/lõm cục bộ (mm) trên đỉnh lồi của ô.
pub fn go_cuc_bo(nv: &NhanVat, vd: &VungDo, moi: &[Vec3], c1: Vec3, s: f32) -> (f32, f32) {
    let rho = (0.025 * s).min(0.5 * vd.ban_kinh_mom);
    let ds: Vec<(u32, f32)> = vd.dinh_mom.iter().map(|&v| (v, moi[v as usize].distance(c1) - nv.dinh[v as usize].distance(vd.tam_nghi))).collect();
    let pos: Vec<Vec3> = ds.iter().map(|x| nv.dinh[x.0 as usize]).collect();
    let luoi = dung_luoi(&pos, rho);
    let (mut go, mut lom) = (0f32, 0f32);
    for (j, &(_, d)) in ds.iter().enumerate() {
        let (mut tong, mut n) = (0f32, 0u32);
        quanh(&luoi, pos[j], rho, 2, |k| {
            let r = pos[k as usize].distance(pos[j]);
            if r >= rho && r <= 2.0 * rho {
                tong += ds[k as usize].1;
                n += 1;
            }
        });
        if n >= 3 {
            let g = d - tong / n as f32;
            (go, lom) = (go.max(g), lom.min(g));
        }
    }
    (go * 1000.0, lom * 1000.0)
}

/// "Dải nếp phía trong": tam giác mà MỌI đỉnh có phần gập f ∈ [`DAI_W`, 1 − `DAI_W`] — f = hệ số chiếu (Frobenius) của
/// xoay trộn đỉnh R_v lên đoạn R_cha → R_con: f = ⟨R_v − R_p, R_c − R_p⟩ / |R_c − R_p|² (gồm cả xương phụ, không tên) —
/// VÀ tâm (lúc tư thế) nằm phía gập: (c' − c1)·b > 0, b = hướng phần "con" (f ≥ 0,95) dịch từ nghỉ sang tư thế.
pub const DAI_W: f32 = 0.05;

pub fn dai_nep(nv: &NhanVat, vd: &VungDo, td: &TuTheDo, mtd: &[Mat4], c1: Vec3) -> Vec<bool> {
    let x = vd.vung.xuong;
    let Some(p) = nv.khung.xuong[x].cha else { return vec![false; vd.tam_nhom.len()] };
    let (rp, rc) = (Mat3::from_mat4(mtd[p]), Mat3::from_mat4(mtd[x]));
    let d = rc - rp;
    let dd: f32 = (0..3).map(|i| d.col(i).length_squared()).sum();
    if dd < 1e-4 {
        return vec![false; vd.tam_nhom.len()];
    }
    let f = |v: usize| -> f32 { let e = td.xoay[v] - rp; (0..3).map(|i| e.col(i).dot(d.col(i))).sum::<f32>() / dd };
    let mut dinh: Vec<u32> = vd.tam_nhom.iter().flatten().copied().collect();
    dinh.sort_unstable();
    dinh.dedup();
    let con: Vec<usize> = dinh.iter().map(|&v| v as usize).filter(|&v| f(v) >= 0.95).collect();
    if con.is_empty() {
        return vec![false; vd.tam_nhom.len()];
    }
    let tb = |d: &[Vec3], c: Vec3| con.iter().map(|&v| d[v] - c).sum::<Vec3>().normalize_or_zero();
    let b = (tb(&td.moi, c1) - tb(&nv.dinh, vd.tam_nghi)).normalize_or_zero();
    vd.tam_nhom.iter().map(|t| {
        let trong = t.iter().all(|&v| { let x = f(v as usize); (DAI_W..=1.0 - DAI_W).contains(&x) });
        let c = t.iter().map(|&v| td.moi[v as usize]).sum::<Vec3>() / 3.0;
        trong && (c - c1).dot(b) > 0.0
    }).collect()
}

fn phan_vi(mut x: Vec<f64>) -> (f32, f32) {
    if x.is_empty() {
        return (1.0, 1.0);
    }
    x.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = x.len();
    (x[(n as f64 * 0.005) as usize] as f32, x[((n as f64 * 0.995) as usize).min(n - 1)] as f32)
}

/// Mọi số đo mức B của một ô.
pub fn do_b(nv: &NhanVat, vd: &VungDo, td: &TuTheDo, mtd: &[Mat4], c1: Vec3) -> ThemB {
    let t = &vd.tam_nhom;
    let cham = mat_na_cham(nv, td, t);
    let lat_m = lat::mat_na_lat(nv, mtd, &td.moi, t);
    let g = gian::chi_tiet_gian(&nv.dinh, &td.moi, t);
    let dai = dai_nep(nv, vd, td, mtd, c1);
    let dem = |m: &[bool]| m.iter().zip(&dai).filter(|(a, c)| **a && !**c).count() as u32;
    let (canh_lo, canh_hi) = phan_vi(g.ti_le_canh.iter().flatten().copied().collect());
    let dinh = xuong_do_da::mom::dinh_duy_nhat(t);
    let (go_mm, lom_cb_mm) = go_cuc_bo(nv, vd, &td.moi, c1, td.s);
    let bo = xuong_do_da::xuyen::tam_cham(&nv.dinh, t);
    let xuyen_ngoai = xuong_do_da::xuyen::cap_tu_xuyen(&td.moi, t).iter()
        .filter(|&&(i, j)| !bo[i as usize] && !bo[j as usize] && !(dai[i as usize] && dai[j as usize])).count() as u32;
    ThemB {
        n_tri: t.len(),
        cham: cham.iter().filter(|&&c| c).count() as u32,
        dai: dai.iter().filter(|&&c| c).count() as u32,
        xuyen_ngoai,
        lat_ngoai: dem(&lat_m),
        bep_ngoai: dem(&g.mat_na_bep),
        canh_lo,
        canh_hi,
        sau_mm: sau_xuyen_mm(nv, td, &dinh),
        go_mm,
        lom_cb_mm,
    }
}
