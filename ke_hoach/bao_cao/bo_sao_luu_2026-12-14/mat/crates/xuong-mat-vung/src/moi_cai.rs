//! NGỪNG DÙNG 2026-12-11: lưới nghỉ được gỡ cặp môi cài sẵn lúc nạp (`go_cai`), không còn cặp cắt sẵn nên tầng
//! vành cài thừa; đã bỏ khỏi `lib.rs` (không biên dịch), giữ tệp làm hồ sơ.
//!
//! Vành cài của hai môi (MAT-5.7 × MAT-5.6): lưới nghỉ có các cặp cạnh–tam giác hai môi cắt nhau sẵn (cài răng
//! lược, tồn của lưới nguồn, không sửa). Khi môi mới hé, mọi chuyển động TƯƠNG ĐỐI của hai môi ở đó làm điểm giao
//! trượt sang tam giác kề → cặp cắt MỚI sâu gần bằng độ cài. Một phép AFFINE chung cho mọi đỉnh của các cặp đó thì
//! giữ nguyên từng cặp (tham số giao trên cạnh và toạ độ trọng tâm trên tam giác bất biến), chỉ đổi độ sâu.
//!
//! Nên dựng (một lần, trên lưới nghỉ, luật chung):
//! - cụm cài: gom điểm giao của các cặp cắt sẵn (`CatMoi`), mỗi cụm một mặt phẳng (tâm + pháp tuyến hướng lên của
//!   tam giác bị cắt), lấy trung bình với cụm gương để trường đối xứng;
//! - trọng số vành β ∈ [0, 1]: đúng 1 trong lớp |s| quanh mặt phẳng phủ mọi đỉnh của cặp cắt (+ lề) và trong lề
//!   ngang quanh chân các đỉnh đó; mờ (đường nối mềm) ra 0 ngoài lớp/lề;
//! - trường ép dẹt `ep` = −β·s·n (ép lớp về mặt phẳng: ở β = 1 là phép co affine theo n, nên cặp cũ giữ nguyên, độ
//!   sâu nhân (1 − hệ số ép)); ánh xạ s ↦ s(1 − a·β) đơn điệu theo s nên không lật thứ tự hai môi;
//! - ép MỀM `ep_mem` (cho dáng đã khép, hệ số ép không đổi nên không cần đúng affine): s ↦ σ(s) bão hoà (ngoài lớp,
//!   mọi điểm cùng phía dời bằng nhau → hai môi đang khép sát ở xa mặt phẳng không bị méo tương đối), tắt dần rất
//!   chậm theo |s| xa và theo ngang; trộn các cụm theo trọng số ngang (tổng ≤ 1, không ép cộng dồn).
//!
//! Mọi độ dài tỉ lệ rộng miệng (`HinhMoi::rong`).

use crate::kieu::Vec3;
use crate::moi_ep_cat::{cat_canh, CatMoi};
use crate::moi_ep_cot::MoiCot;
use crate::moi_kieu::{em, HinhMoi};

/// Gom cụm: hai điểm giao cách < mức này (phần rộng miệng) thì cùng cụm.
const GOM: f32 = 0.05;
/// Lề (β = 1) và dải mờ theo s (phần rộng miệng) quanh dải s của đỉnh cặp cắt.
const LE_S: f32 = 0.005;
const MO_S: f32 = 0.03;
/// Lề và dải mờ ngang (phần rộng miệng) quanh chân các đỉnh cặp cắt (lề phủ vòng đỉnh kề — chỗ cặp có thể trượt sang).
const LE_NGANG: f32 = 0.03;
const MO_NGANG: f32 = 0.06;
/// Ép mềm (phần rộng miệng): bề rộng dải bão hoà sau lớp; tắt theo |s| từ–tới (tính từ mép lớp); dải mờ ngang.
const BAO_HOA: f32 = 0.12;
const XA_S: [f32; 2] = [0.1, 0.25];
const MO_NGANG_MEM: f32 = 0.2;

/// Một cụm cài: mặt phẳng (tâm, pháp tuyến), điểm chân (đỉnh của cặp cắt, cả của cụm gương), dải s của chúng.
#[derive(Clone, Debug)]
pub struct CumCai {
    pub tam: Vec3,
    pub n: Vec3,
    pub chan: Vec<Vec3>,
    pub s: [f32; 2],
}

/// Vành cài: cụm, trọng số vành β từng đỉnh, trường ép dẹt (hệ số ép 1), độ cài sâu nhất (m), đỉnh của cặp cắt.
#[derive(Clone, Debug, Default)]
pub struct VanhCai {
    pub cum: Vec<CumCai>,
    pub beta: Vec<f32>,
    pub ep: Vec<Vec3>,
    pub sau: f32,
    pub dinh_cap: Vec<u32>,
}

fn guong(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Điểm giao, pháp tuyến (hướng theo `len`) và độ sâu của cặp (cạnh a–b, tam giác t) trên `p`.
fn giao(p: &[Vec3], (a, b, t): (u32, u32, [u32; 3]), len: Vec3) -> Option<(Vec3, Vec3, f32)> {
    let q = t.map(|i| p[i as usize]);
    let n = (q[1] - q[0]).cross(q[2] - q[0]).try_normalize()?;
    let n = if n.dot(len) < 0.0 { -n } else { n };
    let (pa, pb) = (p[a as usize], p[b as usize]);
    let (da, db) = ((pa - q[0]).dot(n), (pb - q[0]).dot(n));
    let sau = cat_canh(pa, pb, q)?;
    ((da - db).abs() > 1e-12).then(|| (pa + (pb - pa) * (da / (da - db)), n, sau))
}

/// Gom cụm liên kết đơn các điểm `x` (khoảng cách < `r`); trả nhãn cụm và số cụm.
fn gom_cum(x: &[Vec3], r: f32) -> (Vec<usize>, usize) {
    let mut cum = vec![usize::MAX; x.len()];
    let mut so = 0;
    for i in 0..x.len() {
        if cum[i] != usize::MAX {
            continue;
        }
        cum[i] = so;
        let mut hang = vec![i];
        while let Some(k) = hang.pop() {
            for j in 0..x.len() {
                if cum[j] == usize::MAX && x[j].distance(x[k]) < r {
                    cum[j] = so;
                    hang.push(j);
                }
            }
        }
        so += 1;
    }
    (cum, so)
}

/// Dựng vành cài trên lưới nghỉ `dinh` (tam giác da `tam`). Không có cặp cắt sẵn → None (không cần sửa).
pub fn vanh_cai(h: &HinhMoi, dinh: &[Vec3], tam: &[[u32; 3]]) -> Option<VanhCai> {
    let mc = MoiCot::dung(h, dinh, tam);
    let cm = CatMoi::dung(dinh, mc.tam);
    let cap: Vec<((u32, u32, [u32; 3]), (Vec3, Vec3, f32))> = cm.cap_nghi().iter().filter_map(|&c| giao(dinh, c, h.truc[1]).map(|g| (c, g))).collect();
    if cap.is_empty() {
        return None;
    }
    let x: Vec<Vec3> = cap.iter().map(|c| c.1 .0).collect();
    let (nhan, so) = gom_cum(&x, GOM * h.rong);
    // Mỗi cụm: tâm, pháp tuyến trung bình, đỉnh của cặp cắt.
    let tho: Vec<(Vec3, Vec3, Vec<Vec3>)> = (0..so)
        .map(|k| {
            let ds: Vec<_> = cap.iter().zip(&nhan).filter(|(_, &c)| c == k).map(|(c, _)| c).collect();
            let tam = ds.iter().map(|c| c.1 .0).sum::<Vec3>() / ds.len() as f32;
            let n = ds.iter().map(|c| c.1 .1).sum::<Vec3>().normalize_or_zero();
            let mut v: Vec<u32> = ds.iter().flat_map(|c| [c.0 .0, c.0 .1, c.0 .2[0], c.0 .2[1], c.0 .2[2]]).collect();
            v.sort_unstable();
            v.dedup();
            (tam, n, v.iter().map(|&i| dinh[i as usize]).collect())
        })
        .collect();
    // Đối xứng: trung bình với cụm có tâm gương gần nhất; chân gồm cả chân gương của cụm đó.
    let cum: Vec<CumCai> = tho
        .iter()
        .map(|(t, n, c)| {
            let m = tho.iter().min_by(|a, b| guong(a.0).distance(*t).total_cmp(&guong(b.0).distance(*t))).unwrap_or(&tho[0]);
            let (tam, n) = (0.5 * (*t + guong(m.0)), (*n + guong(m.1)).normalize_or_zero());
            let chan: Vec<Vec3> = c.iter().copied().chain(m.2.iter().map(|&p| guong(p))).collect();
            let s = chan.iter().map(|p| (*p - tam).dot(n)).fold([f32::MAX, f32::MIN], |a, v| [a[0].min(v), a[1].max(v)]);
            CumCai { tam, n, chan, s }
        })
        .collect();
    let mut v = VanhCai { cum, ..Default::default() };
    (v.beta, v.ep) = v.ep_tai(h, dinh);
    v.sau = cap.iter().map(|c| c.1 .2).fold(0.0, f32::max);
    v.dinh_cap = cap.iter().flat_map(|c| [c.0 .0, c.0 .1, c.0 .2[0], c.0 .2[1], c.0 .2[2]]).collect();
    v.dinh_cap.sort_unstable();
    v.dinh_cap.dedup();
    Some(v)
}

impl VanhCai {
    /// (β, ép dẹt) từng đỉnh khi lưới ở dáng `p` (cùng số đỉnh; cụm dựng ở lưới nghỉ): dáng khác lưới nghỉ dùng để ép
    /// đúng dáng sẽ ép (vd hai môi đã khép khe sẵn có), không ép khe mà trường khác sẽ khép lần nữa.
    pub fn ep_tai(&self, h: &HinhMoi, p: &[Vec3]) -> (Vec<f32>, Vec<Vec3>) {
        let (mut b, mut e) = (vec![0.0; p.len()], vec![Vec3::ZERO; p.len()]);
        for (i, q) in p.iter().enumerate().filter(|(i, _)| h.da.get(*i).copied().unwrap_or(false)) {
            let (x, d) = self.cum.iter().map(|c| beta_cum(c, *q, h.rong)).fold((0.0f32, Vec3::ZERO), |a, x| if x.0 > a.0 { x } else { a });
            let g = h.vung.get(i).copied().unwrap_or(0.0);
            (b[i], e[i]) = (x * g, d * g);
        }
        (b, e)
    }
}

impl VanhCai {
    /// Ép mềm (xem đầu tệp) từng đỉnh khi lưới ở dáng `p`.
    pub fn ep_mem(&self, h: &HinhMoi, p: &[Vec3]) -> Vec<Vec3> {
        let r = h.rong;
        let mut out = vec![Vec3::ZERO; p.len()];
        for (i, q) in p.iter().enumerate().filter(|(i, _)| h.da.get(*i).copied().unwrap_or(false)) {
            // Trộn các cụm theo trọng số ngang (tổng ≤ 1): hai cụm chồng nhau ở giữa miệng không ép cộng dồn (lật).
            let (d, b) = self.cum.iter().map(|c| mem_cum(c, *q, r)).fold((Vec3::ZERO, 0.0f32), |a, x| (a.0 + x.0 * x.1, a.1 + x.1));
            out[i] = d / b.max(1.0) * h.vung.get(i).copied().unwrap_or(0.0);
        }
        out
    }

    /// Trọng số ngang của ép mềm (min(Σ β ngang các cụm, 1)) từng đỉnh khi lưới ở dáng `p`.
    pub fn trong_mem(&self, h: &HinhMoi, p: &[Vec3]) -> Vec<f32> {
        p.iter().enumerate().map(|(i, q)| {
            let b: f32 = self.cum.iter().map(|c| mem_cum(c, *q, h.rong).1).sum();
            if h.da.get(i).copied().unwrap_or(false) { b.min(1.0) * h.vung.get(i).copied().unwrap_or(0.0) } else { 0.0 }
        }).collect()
    }
}

/// Ép mềm của điểm `p` với một cụm: (−n·σ(s)·tắt(|s|), β ngang).
fn mem_cum(c: &CumCai, p: Vec3, r: f32) -> (Vec3, f32) {
    let s = (p - c.tam).dot(c.n);
    let s1 = (-c.s[0]).max(c.s[1]) + LE_S * r;
    let (w, a) = (BAO_HOA * r, s.abs());
    // σ: = s trong lớp, đạo hàm giảm thẳng 1 → 0 trên dải bão hoà, rồi hằng s1 + w/2.
    let sig = if a <= s1 { a } else if a <= s1 + w { a - (a - s1).powi(2) / (2.0 * w) } else { s1 + 0.5 * w };
    let tat = em(1.0 - (a - s1 - XA_S[0] * r).max(0.0) / ((XA_S[1] - XA_S[0]) * r));
    if tat <= 0.0 {
        return (Vec3::ZERO, 0.0);
    }
    let ngang = c.chan.iter().map(|q| { let d = p - *q; (d - c.n * d.dot(c.n)).length_squared() }).fold(f32::INFINITY, f32::min).sqrt();
    let b = em(1.0 - (ngang - LE_NGANG * r).max(0.0) / (MO_NGANG_MEM * r));
    (-c.n * (s.signum() * sig * tat), b)
}

/// (β, ép dẹt) của điểm `p` với một cụm.
fn beta_cum(c: &CumCai, p: Vec3, r: f32) -> (f32, Vec3) {
    let s = (p - c.tam).dot(c.n);
    let vuot_s = (s - c.s[1] - LE_S * r).max(c.s[0] - LE_S * r - s).max(0.0);
    if vuot_s >= MO_S * r {
        return (0.0, Vec3::ZERO);
    }
    let ngang = c.chan.iter().map(|q| { let d = p - *q; (d - c.n * d.dot(c.n)).length_squared() }).fold(f32::INFINITY, f32::min).sqrt();
    let vuot_n = (ngang - LE_NGANG * r).max(0.0);
    let b = em(1.0 - vuot_s / (MO_S * r)) * em(1.0 - vuot_n / (MO_NGANG * r));
    (b, -c.n * (s * b))
}
