//! Lông vùng kín: sợi ngắn xoăn nhẹ rải trên da trước bụng dưới, giữa hai khớp háng (luật hình học, tất định).
//!
//! Hệ glTF: y lên, mặt hướng +z. m = trung điểm hai khớp đầu `thigh.L/R`, W = khoảng cách hai khớp đó. Vùng là
//! hình thang ngược trên mặt trước (pháp tuyến tam giác hướng +z, trọng tâm trước m): độ cao s = (y − m.y)/W trong
//! [DAY, DINH], nửa bề ngang |x − m.x|/W nở từ NGANG_DAY (đáy) tới NGANG_DINH (đỉnh), mép mềm (`mat_do`).
//! Rải SO_SOI gốc theo diện tích × mật độ (phân tầng, băm cố định như lông mày). Mỗi sợi gắn CỨNG vào tam giác gốc
//! (như lông mi): mọc lệch khỏi pháp tuyến về phía dưới, xoắn nhẹ quanh hướng mọc; thành phần theo pháp tuyến luôn
//! dương nên không chui vào da tại gốc.
use crate::ghep::mat_mi_soi::{khung, BoSoi, DiemBam, DIEM};
use crate::ghep::quang_nguc::vi_tri_khop;
use std::f32::consts::{PI, TAU};
use xuong_kieu::kieu::{phap_tuyen, KhopRigify, Vec3};
use xuong_ve::toc_soi_luoi::ma_tu_dinh_danh;

/// Số sợi (mật độ cỡ lông mày tính trên cả vùng thì quá dày; ~35 sợi/cm² trên ~70 cm²).
const SO_SOI: u32 = 2400;
/// Bề rộng sợi ở gốc (m).
const RONG: f32 = 0.00012;
/// Đáy / đỉnh vùng theo độ cao (× W, tính từ m).
const DAY: f32 = -0.30;
const DINH: f32 = 0.35;
/// Nửa bề ngang vùng ở đáy / đỉnh (× W).
const NGANG_DAY: f32 = 0.05;
const NGANG_DINH: f32 = 0.36;
/// Tam giác coi là mặt trước khi pháp tuyến.z ≥ hệ số này.
const TRUOC: f32 = 0.35;
/// Hạt băm riêng (không trùng dãy của lông mày).
const HAT: u32 = 0x0005_0000;

fn muot(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Mật độ (0..1) tại `p` của vùng có trung điểm hai khớp háng `m`, bề `w`.
pub fn mat_do(p: Vec3, m: Vec3, w: f32) -> f32 {
    let s = (p.y - m.y) / w;
    let nua = NGANG_DAY + (NGANG_DINH - NGANG_DAY) * ((s - DAY) / (DINH - DAY)).clamp(0.0, 1.0).powf(0.8);
    let ngang = 1.0 - muot(0.7 * nua, nua, (p.x - m.x).abs() / w);
    ngang * muot(DAY, DAY + 0.06, s) * (1.0 - muot(DINH - 0.08, DINH, s))
}

/// Sinh lông vùng kín trên lưới nền `dinh` (tam giác `tam`, tam giác da `da`); khớp háng lấy từ `khop`.
pub fn long_mu(dinh: &[Vec3], tam: &[[u32; 3]], da: &[[u32; 3]], khop: &KhopRigify) -> Result<BoSoi, String> {
    let (ht, hp) = (vi_tri_khop(khop, dinh, "thigh.L")?, vi_tri_khop(khop, dinh, "thigh.R")?);
    let (m, w) = ((ht + hp) * 0.5, ht.distance(hp));
    if w <= 1e-4 {
        return Err("hai khớp háng trùng nhau".into());
    }
    let mut phap = Vec::new();
    phap_tuyen(dinh, tam, &mut phap);
    // Tam giác da mặt trước trong vùng + tổng dồn (diện tích × mật độ ở trọng tâm).
    let (mut chon, mut don, mut tong) = (Vec::new(), Vec::new(), 0.0f32);
    for t in da {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let (g, n) = ((a + b + c) / 3.0, (b - a).cross(c - a));
        if g.z <= m.z || n.z < TRUOC * n.length() {
            continue;
        }
        let k = 0.5 * n.length() * mat_do(g, m, w);
        if k > 0.0 {
            tong += k;
            chon.push(*t);
            don.push(tong);
        }
    }
    if chon.is_empty() {
        return Err("không thấy da vùng mu".into());
    }
    let mut ra = Vec::with_capacity(SO_SOI as usize * DIEM);
    for i in 0..SO_SOI {
        let h: [f32; 9] = std::array::from_fn(|k| ma_tu_dinh_danh(HAT + i * 16 + k as u32) as f32 / 2047.0);
        let u = (i as f32 + h[0]) / SO_SOI as f32 * tong;
        let t = chon[don.partition_point(|&c| c < u).min(chon.len() - 1)];
        let (r1, r2) = (h[1].sqrt(), h[2]);
        let w3 = [1.0 - r1, r1 * (1.0 - r2), r1 * r2];
        ra.extend(soi(t, w3, khung(t, w3, dinh, &phap).1, &h[3..]));
    }
    Ok(BoSoi::moi(ra, RONG))
}

/// Một sợi gắn vào (tam giác `t`, trọng tâm `w`) có khung `k` = [cạnh, pháp tuyến, tích]; `h` = 6 số băm 0..1.
fn soi(t: [u32; 3], w: [f32; 3], k: [Vec3; 3], h: &[f32]) -> impl Iterator<Item = DiemBam> {
    let n = k[1];
    // Hướng "xuống" nằm trên mặt da, xoay lệch ngẫu nhiên ±26°.
    let xuong = (n * n.y - Vec3::Y).normalize_or(k[0]);
    let ben = n.cross(xuong);
    let lech = (h[0] - 0.5) * 0.9;
    let d = xuong * lech.cos() + ben * lech.sin();
    let s = n.cross(d);
    // Góc lệch khỏi pháp tuyến 43°–66°: hơi cụp xuống, không nằm rạp.
    let a = 0.75 + 0.40 * h[1];
    let huong = n * a.cos() + d * a.sin();
    let e2 = n * a.sin() - d * a.cos();
    let dai = 0.010 + 0.010 * h[2];
    // Bán kính xoắn ≤ 0,21·dài < cot(66°)·dài → thành phần pháp tuyến của mọi điểm luôn dương.
    let (rc, quay, goc0) = (dai * 0.16 * (0.7 + 0.6 * h[3]), PI * (0.8 + 0.6 * h[4]), TAU * h[5]);
    (0..DIEM).map(move |j| {
        let u = j as f32 / (DIEM - 1) as f32;
        let g = goc0 + quay * u;
        let q = huong * (dai * u) + (s * g.cos() + e2 * g.sin()) * (rc * u);
        DiemBam { tam: t, w, lech: Vec3::new(k[0].dot(q), k[1].dot(q) + 0.0001, k[2].dot(q)) }
    })
}
