//! Tâm xoay tối ưu mỗi đỉnh — bản THÔ O(N·T), đúng trước nhanh sau (DA-1.5 tăng tốc).
//! Nguồn: Le & Hodgins 2016, "Real-time Skeletal Skinning with Optimized Centers of Rotation", ACM TOG 35(4), §4:
//!   p*_i = Σ_t s(w_i, w_t)·v̄_t·a_t / Σ_t s(w_i, w_t)·a_t,
//! tam giác t có trọng số w_t = trung bình trọng số 3 đỉnh, v̄_t = trọng tâm, a_t = diện tích;
//!   s(w_p, w_v) = Σ_{j≠k} w_pj·w_pk·w_vj·w_vk·exp(−(w_pj·w_vk − w_pk·w_vj)²/σ²).
//! Số hạng đối xứng khi đổi j↔k nên ta cộng theo j < k (thừa số 2 triệt tiêu ở tỉ số).
//! Tính f64, cộng theo thứ tự tam giác cố định ⇒ tất định từng bit. Trọng số dùng thưa (theo chỉ số xương, đã gộp
//! xương lặp), chỉ cặp xương cùng có ở đỉnh và tam giác mới đóng góp.
//! Quy ước: hàng da rỗng / ngoài da → tâm = đỉnh, `co_tam = false`; đỉnh 1 xương → tâm = đỉnh, `co_tam = true`
//! (CoR suy về đúng LBS); đỉnh ≥ 2 xương mà mẫu số ≤ 1e-300 (không tam giác nào giống) → tâm = đỉnh, `co_tam = false`.

use crate::kieu::TamXoay;
use xuong_kieu::kieu::{DVec3, Da, NhanVat, Vec3};

/// Độ rộng σ của hàm độ giống trọng số như bài báo (0,1).
pub const SIGMA_MAC_DINH: f32 = 0.1;

/// Trọng số thưa một hàng: (xương, w) xếp tăng theo xương, xương lặp đã gộp.
pub type HangThua = Vec<(u32, f64)>;

/// Hàng da của đỉnh i dạng thưa f64 (rỗng nếu ngoài da).
pub fn hang_thua(da: Option<&Da>, i: usize) -> HangThua {
    let Some(da) = da.filter(|d| i < d.so_dinh()) else { return Vec::new() };
    let (xs, ws) = da.hang(i);
    let mut h: HangThua = xs.iter().zip(ws).map(|(&b, &w)| (b, w as f64)).collect();
    gop(&mut h);
    h
}

/// Xếp theo xương và gộp xương lặp (bỏ w = 0).
fn gop(h: &mut HangThua) {
    h.sort_by_key(|&(b, _)| b);
    let mut ra: HangThua = Vec::with_capacity(h.len());
    for &(b, w) in h.iter() {
        match ra.last_mut() {
            Some(c) if c.0 == b => c.1 += w,
            _ => ra.push((b, w)),
        }
    }
    ra.retain(|&(_, w)| w != 0.0);
    *h = ra;
}

/// Độ giống s(w_p, w_v) (cộng j < k) với 1/σ² = `nghich_s2`. Hai hàng phải xếp tăng theo xương.
pub fn do_giong(p: &[(u32, f64)], v: &[(u32, f64)], nghich_s2: f64) -> f64 {
    // w_v của xương b (0 nếu không có) — tra nhị phân vì v xếp tăng theo xương.
    let wv = |b: u32| v.binary_search_by_key(&b, |&(x, _)| x).map_or(0.0, |i| v[i].1);
    let mut tong = 0.0;
    for (j, &(bj, pj)) in p.iter().enumerate() {
        let vj = wv(bj);
        if vj == 0.0 {
            continue;
        }
        for &(bk, pk) in &p[j + 1..] {
            let vk = wv(bk);
            if vk == 0.0 {
                continue;
            }
            let d = pj * vk - pk * vj;
            tong += pj * pk * vj * vk * (-d * d * nghich_s2).exp();
        }
    }
    tong
}

/// Dữ liệu mỗi tam giác: trọng số thưa trung bình, trọng tâm, diện tích (f64).
pub struct TamGiacCor {
    pub trong_so: Vec<HangThua>,
    pub trong_tam: Vec<DVec3>,
    pub dien_tich: Vec<f64>,
}

/// Dựng dữ liệu tam giác từ `hang` (hàng thưa mỗi đỉnh). Tam giác trỏ ngoài lưới bị bỏ.
pub fn dung_tam_giac(dinh: &[Vec3], tam: &[[u32; 3]], hang: &[HangThua]) -> TamGiacCor {
    let mut tg = TamGiacCor { trong_so: Vec::new(), trong_tam: Vec::new(), dien_tich: Vec::new() };
    for t in tam {
        if t.iter().any(|&v| v as usize >= dinh.len()) {
            continue;
        }
        let [a, b, c] = t.map(|v| dinh[v as usize].as_dvec3());
        let mut h: HangThua = t.iter().flat_map(|&v| hang[v as usize].iter().map(|&(x, w)| (x, w / 3.0))).collect();
        gop(&mut h);
        tg.trong_so.push(h);
        tg.trong_tam.push((a + b + c) / 3.0);
        tg.dien_tich.push(0.5 * (b - a).cross(c - a).length());
    }
    tg
}

/// Tâm xoay cho một đỉnh có hàng thưa `h`, vị trí `v`. Trả (tâm, co_tam).
pub fn tam_mot_dinh(h: &[(u32, f64)], v: Vec3, tg: &TamGiacCor, nghich_s2: f64) -> (Vec3, bool) {
    if h.len() < 2 {
        return (v, h.len() == 1);
    }
    let (mut tu, mut mau) = (DVec3::ZERO, 0.0f64);
    for t in 0..tg.trong_so.len() {
        let sa = do_giong(h, &tg.trong_so[t], nghich_s2) * tg.dien_tich[t];
        tu += tg.trong_tam[t] * sa;
        mau += sa;
    }
    if mau > 1e-300 {
        ((tu / mau).as_vec3(), true)
    } else {
        (v, false)
    }
}

/// Tâm xoay cho mọi đỉnh của `nv` (đọc `nv.dinh`, `nv.tam`, `nv.da`). Tất định. σ ≤ 0 → dùng `SIGMA_MAC_DINH`.
pub fn tinh_tam(nv: &NhanVat, sigma: f32) -> TamXoay {
    let sigma = if sigma > 0.0 { sigma as f64 } else { SIGMA_MAC_DINH as f64 };
    let nghich_s2 = 1.0 / (sigma * sigma);
    let hang: Vec<HangThua> = (0..nv.dinh.len()).map(|i| hang_thua(nv.da.as_ref(), i)).collect();
    let tg = dung_tam_giac(&nv.dinh, &nv.tam, &hang);
    let (tam, co_tam) = (0..nv.dinh.len()).map(|i| tam_mot_dinh(&hang[i], nv.dinh[i], &tg, nghich_s2)).unzip();
    TamXoay { tam, co_tam }
}
