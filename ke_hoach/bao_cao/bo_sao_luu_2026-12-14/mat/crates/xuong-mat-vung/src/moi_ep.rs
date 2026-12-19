//! NGỪNG DÙNG 2026-12-11: trường khép nay dựng bằng lõi gỡ cài ở chế độ khép (`go_cai_khep`) trên lưới nghỉ đã gỡ
//! cài; đã bỏ khỏi `lib.rs` (không biên dịch), giữ tệp làm hồ sơ.
//!
//! Trường khép khe sẵn có của hai môi (MAT-5.6, dùng cho MouthPress và MouthClose), là HÀM CỦA VỊ TRÍ ở lưới nghỉ,
//! không theo cặp đỉnh: mỗi đỉnh dời DỌC (trục lên của khung miệng) theo cột dọc qua chính nó (`moi_ep_cot`).
//!
//! Khe cột g = đáy môi trên − đỉnh môi dưới; nếu g > `KHE` thì điểm trên đường giữa dời xuống, dưới dời lên, mỗi
//! bên ≤ c = (g − khe)/2 — hai mặt chỉ xích lại tới khe. Luật "đã cài" (chung, theo lưới nghỉ, ĐỐI XỨNG qua gương vì
//! mọi trường môi được đối xứng hoá): c = 0 ở (a) đỉnh của cặp cạnh–tam giác cắt sẵn (hai môi cài răng lược) và
//! (b) đỉnh của cặp cạnh trên–cạnh dưới gần chạm suy biến (đoạn–đoạn < `SUY_BIEN` × rộng miệng). Bao Lipschitz độ
//! dốc `DOC` theo (x, z) giữ c nhỏ quanh đó. Cuối cùng KIỂM–BỚT: thử trường (w = 1; 0,5; nửa trái; nửa phải) trên
//! lưới nghỉ, đỉnh của cặp cạnh–tam giác cắt MỚI bị hạ trần c (một nửa, cả đỉnh gương), lặp ≤ `VONG` lần, còn sót
//! thì c = 0. Khe lớn mờ dần theo g; xa đường giữa mờ theo độ cao; nhân cổng vùng. Mọi độ dài tỉ lệ rộng miệng.

use crate::kieu::Vec3;
use crate::moi_ep_cat::CatMoi;
use crate::moi_ep_cot::{khung, MoiCot};
use crate::moi_khep::ben_khep;
use crate::moi_kieu::{em, HinhMoi};

/// Khe đích (phần rộng miệng; 0,05 mm ở miệng 56 mm — ngưỡng Press 0,1 mm).
pub const KHE: f32 = 9.0e-4;
/// Hai cạnh (môi trên, môi dưới) cách nhau dưới mức này ở lưới nghỉ = chạm suy biến (phần rộng miệng; 0,011 mm).
pub const SUY_BIEN: f32 = 2.0e-4;
/// Chỉ khép khe ≤ `G_DU`, mờ tới 0 ở `G_HET` (phần rộng miệng).
const G_DU: f32 = 0.025;
const G_HET: f32 = 0.045;
/// Mờ theo khoảng cách tới đường giữa: đủ trong `L_DU`, 0 từ `L_HET` (phần rộng miệng).
const L_DU: f32 = 0.09;
const L_HET: f32 = 0.2;
/// Độ dốc lớn nhất của nửa khe c theo (x, z): gần chỗ đã cài c ≤ `DOC` × khoảng cách.
const DOC: f32 = 0.25;
/// Bán kính (phần rộng miệng) quanh chỗ đã cài trong đó ép dọc tương đối của Press tắt dần.
const R_CAI: f32 = 0.025;
/// Số vòng kiểm–bớt tối đa.
const VONG: usize = 8;

/// Đánh dấu các đỉnh `ds` và đỉnh gương của chúng.
fn danh_dau(h: &HinhMoi, ds: impl IntoIterator<Item = u32>, n: usize) -> Vec<bool> {
    let mut ghim = vec![false; n];
    for i in ds {
        let j = h.guong.get(i as usize).copied().flatten();
        for k in std::iter::once(i).chain(j) {
            ghim.get_mut(k as usize).into_iter().for_each(|g| *g = true);
        }
    }
    ghim
}

/// Trường khép ở w = 1 và hệ số "tự do" 0..1 mỗi đỉnh (0 ở chỗ đã cài, 1 cách đó ≥ `R_CAI`; dùng để tắt phần ép
/// dọc tương đối của Press ở đó). `tam` = tam giác da; `h` cần khung, `u`, `s`, `tren`, `da`, `vung`, `guong`.
pub fn truong_khep(h: &HinhMoi, dinh: &[Vec3], tam: &[[u32; 3]]) -> (Vec<Vec3>, Vec<f32>) {
    let n = dinh.len().min(h.u.len()).min(h.vung.len());
    let r = h.rong;
    let mc = MoiCot::dung(h, dinh, tam);
    let cm = CatMoi::dung(dinh, mc.tam.clone());
    // Chạm suy biến (b): c = 0 cứng. Cắt sẵn (a): giữ bằng vòng kiểm–bớt; cả hai tắt ép dọc của Press (`tu_do`).
    let suy_bien = cm.dinh_suy_bien(dinh, SUY_BIEN * r);
    let ghim = danh_dau(h, suy_bien.iter().copied(), n);
    let cai = danh_dau(h, cm.dinh_cai().into_iter().chain(suy_bien), n);
    // Mỗi đỉnh: (x, z, độ cao, đường giữa, nửa khe c).
    let ds: Vec<usize> = (0..n).filter(|&i| h.da[i] && h.vung[i] > 0.0 && h.u[i].abs() < 1.3 && h.s[i].abs() < L_HET * r).collect();
    let goc: Vec<[f32; 5]> = ds.iter().map(|&i| {
        let [x, v, z] = khung(h, dinh[i]);
        let (tren, duoi) = mc.cot(x, z);
        let g = tren - duoi;
        let c = if g.is_finite() && g > KHE * r && !ghim[i] { 0.5 * (g - KHE * r) * em((G_HET * r - g) / ((G_HET - G_DU) * r)) } else { 0.0 };
        [x, z, v, 0.5 * (tren + duoi), c]
    }).collect();
    let d = kiem_bot(h, dinh, &cm, &ds, goc);
    let diem: Vec<[f32; 2]> = (0..n).filter(|&i| cai[i]).map(|i| { let p = khung(h, dinh[i]); [p[0], p[2]] }).collect();
    let mut tu_do = vec![1.0; dinh.len()];
    for &i in &ds {
        let [x, _, z] = khung(h, dinh[i]);
        let kc = diem.iter().map(|c| (c[0] - x).powi(2) + (c[1] - z).powi(2)).fold(f32::INFINITY, f32::min).sqrt();
        tu_do[i] = em(kc / (R_CAI * r));
    }
    (d, tu_do)
}

/// Vòng kiểm–bớt: dựng trường từ bảng cột (trần c), thử trên lưới nghỉ; đỉnh của cặp cắt mới bị hạ trần.
fn kiem_bot(h: &HinhMoi, dinh: &[Vec3], cm: &CatMoi, ds: &[usize], goc: Vec<[f32; 5]>) -> Vec<Vec3> {
    let mut chi = vec![usize::MAX; dinh.len()];
    ds.iter().enumerate().for_each(|(k, &i)| chi[i] = k);
    let mut tran = vec![f32::INFINITY; ds.len()];
    let mut d = Vec::new();
    for vong in 0..4 * VONG {
        let mut cot = goc.clone();
        cot.iter_mut().zip(&tran).for_each(|(q, t)| q[4] = q[4].min(*t));
        bao_doc(&mut cot);
        d = dung_truong(h, ds, &cot, dinh.len());
        let dong: Vec<bool> = d.iter().map(|v| *v != Vec3::ZERO).collect();
        let thu = |f: &dyn Fn(usize) -> f32| -> Vec<u32> {
            let p: Vec<Vec3> = dinh.iter().zip(&d).enumerate().map(|(i, (a, b))| *a + *b * f(i)).collect();
            cm.dinh_cat_moi(&p, &dong)
        };
        let u = |i: usize| h.u.get(i).copied().unwrap_or(0.0);
        let mut hong = thu(&|_| 1.0);
        hong.extend(thu(&|_| 0.5));
        hong.extend(thu(&|i| ben_khep(u(i))));
        hong.extend(thu(&|i| ben_khep(-u(i))));
        if hong.is_empty() {
            break;
        }
        // Vòng cuối còn sót: trần 0; còn lại: nửa c hiện thời. Cả đỉnh gương (trường được đối xứng hoá sau).
        let gom = hong.iter().flat_map(|&i| [Some(i), h.guong.get(i as usize).copied().flatten()]).flatten();
        for k in gom.map(|i| chi.get(i as usize).copied().unwrap_or(usize::MAX)).filter(|&k| k < ds.len()) {
            tran[k] = if vong + 1 >= VONG { 0.0 } else { 0.5 * cot[k][4] };
        }
    }
    d
}

/// Bao Lipschitz theo (x, z): c ≤ c(j) + `DOC` · khoảng cách — chỗ c nhỏ kéo nhỏ vùng quanh, liền mạch.
fn bao_doc(cot: &mut [[f32; 5]]) {
    let goc: Vec<[f32; 3]> = cot.iter().map(|q| [q[0], q[1], q[4]]).collect();
    for q in cot.iter_mut().filter(|q| q[4] > 0.0) {
        q[4] = goc.iter().map(|g| g[2] + DOC * ((g[0] - q[0]).powi(2) + (g[1] - q[1]).powi(2)).sqrt()).fold(q[4], f32::min);
    }
}

/// Dời dọc từ bảng cột: phía trên đường giữa xuống, phía dưới lên, mỗi bên ≤ c, mờ theo độ cao, × cổng vùng.
fn dung_truong(h: &HinhMoi, ds: &[usize], cot: &[[f32; 5]], n: usize) -> Vec<Vec3> {
    let r = h.rong;
    let mut d = vec![Vec3::ZERO; n];
    for (&i, q) in ds.iter().zip(cot) {
        let lech = q[2] - q[3];
        if q[4] <= 0.0 || !lech.is_finite() {
            continue;
        }
        let mo = em((L_HET * r - lech.abs()) / ((L_HET - L_DU) * r));
        d[i] = -h.truc[1] * (lech.signum() * lech.abs().min(q[4]) * mo * h.vung[i]);
    }
    d
}
