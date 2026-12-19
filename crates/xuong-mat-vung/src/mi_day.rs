//! ĐẨY RA của vùng mí (MAT-5.2): bù giác mạc lồi và nhãn cầu không tròn. Mỗi xương dải mí có thêm, cho
//! từng núm, một hệ số CO GIÃN ĐỀU quanh tâm mắt (đầu xương) s = 1 + e: đỉnh bị đẩy theo bán kính, không đổi
//! hướng, nên khe mắt (góc) gần như giữ nguyên. Co giãn cộng tuyến tính theo trọng số núm (`lai_theo_bang`),
//! nên tổ hợp núm vẫn đơn điệu.
//! Giải e (bên trái, bên phải chép gương): lặp trên lưới trạng thái (mí × hướng nhìn). Khoảng tới nhãn cầu đo
//! ĐÚNG LƯỚI mắt (`mi_cau`, đưa đỉnh về khung nhãn cầu nghỉ theo `quay_nhin`; bảng bán kính `MatCau::r_ngoai`
//! chỉ để lọc nhanh đỉnh xa). Đỉnh cần khoảng ≥ min(khe, khoảng nghỉ + lề) — kể cả đỉnh nghỉ sát mặt (0–0,2 mm)
//! mà bảng bán kính bảo thủ coi là trong cầu. Đỉnh nghỉ đã nằm TRONG nhãn cầu (lớp lót mí của lưới nguồn) không
//! được đòi — đẩy chúng ra sẽ kéo cả da ngoài đi xa (đo: gấp da tới 11 mm). Thiếu δ thì tăng các
//! e liên quan theo nghiệm chuẩn nhỏ nhất, lấy max theo mọi đỉnh/trạng thái mỗi vòng (chỉ tăng → hội tụ).

use crate::kieu::{LoiMat, NutArkit, RaVung, TrongNut, Trs, Vec3};
use crate::mi_cau::CauDo;
use crate::mi_truong::TruongMi;
use crate::nhan_cau::quay_nhin;
use crate::nhan_cau_hinh::MatCau;
use crate::vung_chung::NenVung;
use xuong_mat::tron::lai_theo_bang;
use NutArkit::*;

/// Tham số đẩy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatDay {
    /// Khe đích tới mặt nhãn cầu (× bán kính lòng trắng) — kế hoạch ≥ 0,2 mm, cộng lề cho sai khác mô hình bảng /
    /// lưới tam giác và nội suy hai xương dải (Antonia r = 12,59 mm: 0,022 → 0,277 mm).
    pub khe: f32,
    pub bat: bool,
    pub so_vong: usize,
}

impl Default for DatDay {
    fn default() -> Self {
        DatDay { khe: 0.022, bat: true, so_vong: 40 }
    }
}

/// Lề cộng thêm vào khoảng nghỉ của đỉnh tồn (× r): đích đo đúng lưới, lề cho nội suy hai xương dải.
const LE: f32 = 0.002;
/// Đỉnh cách mặt theo bảng bán kính hơn đích + `LOC` × r thì chắc chắn đủ khe (bỏ phép đo lưới).
const LOC: f32 = 0.1;
/// Đỉnh đã cách hơn đích + `GIU` × r ở một trạng thái thì không xét lại trạng thái đó ở các vòng sau.
const GIU: f32 = 0.03;

/// Núm của vùng mí theo bên: [blink, squint, wide, lên, xuống, ra, vào].
const NUM: [[NutArkit; 7]; 2] = [
    [EyeBlinkLeft, EyeSquintLeft, EyeWideLeft, EyeLookUpLeft, EyeLookDownLeft, EyeLookOutLeft, EyeLookInLeft],
    [EyeBlinkRight, EyeSquintRight, EyeWideRight, EyeLookUpRight, EyeLookDownRight, EyeLookOutRight, EyeLookInRight],
];

/// Lưới trạng thái bên trái: (mí ∈ {không, blink, squint, wide, blink+squint} × 0,25..1) × hướng nhìn.
fn trang_thai() -> Vec<TrongNut> {
    let mut mi: Vec<Vec<(usize, f32)>> = vec![vec![]];
    for k in 0..3 {
        mi.extend([0.25, 0.5, 0.75, 1.0].map(|h| vec![(k, h)]));
    }
    mi.push(vec![(0, 1.0), (1, 1.0)]);
    mi.push(vec![(0, 0.5), (1, 1.0)]);
    let mut nhin: Vec<Vec<(usize, f32)>> = vec![vec![]];
    for h in [0.5, 1.0] {
        nhin.extend((3..7).map(|k| vec![(k, h)]));
        nhin.extend([(3, 5), (3, 6), (4, 5), (4, 6)].map(|(a, b)| vec![(a, h), (b, h)]));
    }
    let mut ds = Vec::new();
    for m in &mi {
        for n in &nhin {
            let mut w = [0.0f32; 52];
            m.iter().chain(n).for_each(|&(k, h)| w[NUM[0][k].chi_so()] = h);
            ds.push(w);
        }
    }
    ds
}

/// Một đỉnh mí trái: chỉ số, xương + trọng số, đòi hỏi khoảng cách tới mặt (m).
struct DinhMi {
    i: usize,
    xuong: Vec<(usize, f32)>,
    doi: f32,
}

/// Dòng bảng co giãn (núm, xương, Trs) cho cả hai bên, từ e[xương trái][núm].
fn dong(e: &[[f32; 7]], so_trai: usize) -> Vec<(NutArkit, u16, Trs)> {
    let mut v = Vec::new();
    for (b, h) in e.iter().enumerate() {
        for (k, &x) in h.iter().enumerate().filter(|(_, x)| **x > 0.0) {
            for ben in 0..2 {
                let trs = Trs { s: Vec3::splat(1.0 + x), ..Trs::DON_VI };
                v.push((NUM[ben][k], (1 + b + ben * so_trai) as u16, trs));
            }
        }
    }
    v
}

/// Dòng bảng đẩy ra cho các xương dải (xương 1.. là dải trái `so_trai` cái, rồi dải phải cùng thứ tự).
pub fn day_ra(nen: &NenVung, mat: &[MatCau; 2], tr: &TruongMi, ra: &RaVung, so_trai: usize, dat: &DatDay) -> Result<Vec<(NutArkit, u16, Trs)>, LoiMat> {
    if !dat.bat {
        return Ok(Vec::new());
    }
    if !(dat.khe >= 0.0 && dat.khe.is_finite()) {
        return Err(LoiMat::Khac("khe đẩy không hợp lệ".into()));
    }
    let m = &mat[0];
    let (c, khe, le) = (m.tam, dat.khe * m.r_long_trang(), LE * m.r_long_trang());
    let cd = CauDo::moi(m, &nen.dinh);
    let dinh: Vec<DinhMi> = (0..nen.dinh.len().min(ra.da.so_dinh()))
        .filter(|&i| matches!(tr.he_so.get(i).copied().flatten(), Some((_, 0, _))))
        .map(|i| {
            let (xs, ws) = ra.da.hang(i);
            let xuong = xs.iter().zip(ws).filter(|(b, _)| (1..=so_trai).contains(&(**b as usize))).map(|(b, w)| (*b as usize - 1, *w)).collect();
            let d0 = cd.kc(nen.dinh[i]);
            DinhMi { i, xuong, doi: if d0 >= 0.0 { (d0 + le).min(khe) } else { -1.0 } }
        })
        .filter(|d| d.doi >= 0.0)
        .collect();
    let mut e = vec![[0.0f32; 7]; so_trai];
    let tt = trang_thai();
    // Tập đỉnh còn sát mặt theo từng trạng thái: e chỉ tăng (đỉnh chỉ ra xa) nên đỉnh đã xa thì bỏ hẳn.
    let mut con: Vec<Vec<u32>> = vec![(0..dinh.len() as u32).collect(); tt.len()];
    let r0 = m.r_long_trang();
    for _ in 0..dat.so_vong {
        let mut tang = vec![[0.0f32; 7]; so_trai];
        let mut bang = ra.bang.clone();
        bang.dong.extend(dong(&e, so_trai));
        for (w, ds) in tt.iter().zip(con.iter_mut()) {
            let mut t = vec![Trs::DON_VI; ra.xuong.len()];
            lai_theo_bang(&bang, w, &mut t);
            let q = quay_nhin(w, 0);
            ds.retain(|&k| {
                let d = &dinh[k as usize];
                let p = nen.dinh[d.i] - c;
                let moi: Vec3 = d.xuong.iter().map(|&(b, k)| (t[b + 1].r * (t[b + 1].s * p)) * k).sum::<Vec3>()
                    + p * (1.0 - d.xuong.iter().map(|x| x.1).sum::<f32>());
                let r = moi.length();
                // Lọc nhanh bằng bảng bán kính (xa hẳn mặt thì bỏ), rồi đo đúng lưới nhãn cầu.
                if r - m.r_ngoai(moi / r.max(1e-9), q) > d.doi + LOC * r0 {
                    return false;
                }
                let kc = cd.kc_quay(moi, q);
                let thieu = d.doi - kc;
                if thieu > 0.0 {
                    let he: Vec<(usize, usize, f32)> = d.xuong.iter().flat_map(|&(b, k)| (0..7).map(move |n| (b, n, k))).map(|(b, n, k)| (b, n, k * w[NUM[0][n].chi_so()] * p.length())).filter(|x| x.2 > 0.0).collect();
                    let tong: f32 = he.iter().map(|x| x.2 * x.2).sum();
                    for (b, n, a) in he {
                        tang[b][n] = tang[b][n].max(thieu * a / tong.max(1e-12));
                    }
                }
                kc < d.doi + GIU * r0
            });
        }
        let lon = tang.iter().flatten().copied().fold(0.0f32, f32::max);
        e.iter_mut().zip(&tang).for_each(|(x, y)| x.iter_mut().zip(y).for_each(|(a, b)| *a += b));
        if lon < 1e-6 {
            break;
        }
    }
    Ok(dong(&e, so_trai))
}
