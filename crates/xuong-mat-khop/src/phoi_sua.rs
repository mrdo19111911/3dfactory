//! Sinh delta hình sửa phối hợp trên một dáng combo (MAT-6.3), luật hình học chung:
//! - vùng dời = đỉnh `dong` quanh chỗ hỏng (cạnh giãn > đích, cặp cắt "thêm"), nới `so_vong_lan` vòng theo cạnh,
//!   chỉ lớn dần qua các vòng ngoài;
//! - mỗi vòng ngoài: đích cạnh = hướng cạnh hiện tại × độ dài kẹp ≤ `gian_toi_da × he_so_dich × dài nghỉ` (kiểu
//!   ARAP cục bộ–toàn cục, chỉ trên cạnh), cặp cắt thêm → đích điểm đẩy đỉnh phía lấn ít sang bên kia mặt phẳng
//!   tam giác kia thêm khe `tach_ty_le × cạnh trung vị`; giải bình phương tối thiểu bằng Gauss–Seidel thứ tự cố định
//!   (tất định), biên vùng đứng yên.

use crate::kieu::Vec3;
use crate::phoi_do::BoDoPhoi;
use crate::phoi_kieu::ThamSoPhoiHop;
use std::collections::BTreeMap;

/// Kề đỉnh → (đỉnh kia, chỉ số cạnh).
fn ke_dinh(bo: &BoDoPhoi, n: usize) -> Vec<Vec<(u32, u32)>> {
    let mut ke = vec![Vec::new(); n];
    for (e, &(a, b)) in bo.canh.iter().enumerate() {
        ke[a as usize].push((b, e as u32));
        ke[b as usize].push((a, e as u32));
    }
    ke
}

/// Cặp cắt đã gặp (nhớ qua các vòng ngoài, chống dao động): tam giác bị đẩy `t`, tam giác mặt phẳng `u`, phía đúng
/// (dấu) của `t` so mặt `u` — lấy ở LƯỚI NGHỈ (ở nghỉ cặp "thêm" chưa cắt nên phía là rõ).
type NhoCap = BTreeMap<(u32, u32), f32>;

/// Ghi các cặp cắt thêm mới thấy vào `nho`. Tam giác bị đẩy = phía lấn ít hơn (như `do_sau`).
/// `san` = cặp cắt của `x` đã biết (vd trạng thái điểm lưới) — khỏi dò lại toàn bộ.
fn nho_cap(bo: &BoDoPhoi, x: &[Vec3], loc: Option<&[bool]>, san: Option<&[(u32, u32, f32)]>, nho: &mut NhoCap) {
    let ds = match san {
        Some(c) => c.to_vec(),
        None => bo.cap_cat_loc(x, loc),
    };
    for (a, b, _) in ds.into_iter().filter(|c| bo.la_them(c.0, c.1)) {
        if nho.contains_key(&(a, b)) || nho.contains_key(&(b, a)) {
            continue;
        }
        let (ta, tb) = (bo.tam[a as usize], bo.tam[b as usize]);
        let lan = |t: [u32; 3], u: [u32; 3]| {
            let q = u.map(|i| x[i as usize]);
            let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
            let s = t.map(|i| (x[i as usize] - q[0]).dot(n));
            let (d, m) = s.iter().fold((0.0f32, 0.0f32), |(d, m), &v| (d.max(v), m.max(-v)));
            (d.min(m), d < m)
        };
        let (la, lb) = (lan(ta, tb), lan(tb, ta));
        let (t, u, duong) = if la.0 <= lb.0 { (a, b, la.1) } else { (b, a, lb.1) };
        // Phía ở nghỉ; suy biến (trọng tâm nằm trên mặt) thì lấy phía của đa số đỉnh hiện tại.
        let (tt, tu) = (bo.tam[t as usize], bo.tam[u as usize]);
        let q = tu.map(|i| bo.nen[i as usize]);
        let n0 = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
        let c = tt.iter().map(|&i| bo.nen[i as usize]).sum::<Vec3>() / 3.0;
        let s0 = (c - q[0]).dot(n0);
        let phia = if s0.abs() > 1e-9 { s0.signum() } else if duong { -1.0 } else { 1.0 };
        nho.insert((t, u), phia);
    }
}

/// Đích đẩy từ các cặp đã nhớ: đỉnh của `t` nằm (chiếu) trong `u` nới 25 % mà cách mặt `u` về phía đúng < `khe` →
/// đẩy tới đúng `khe`. Mỗi đỉnh giữ đích đẩy dài nhất (tất định: hoà giữ cái trước theo thứ tự cặp).
fn day_tach(bo: &BoDoPhoi, x: &[Vec3], khe: f32, nho: &NhoCap) -> BTreeMap<u32, Vec3> {
    let mut ra: BTreeMap<u32, Vec3> = BTreeMap::new();
    for (&(t, u), &phia) in nho {
        let q = bo.tam[u as usize].map(|i| x[i as usize]);
        let (e1, e2) = (q[1] - q[0], q[2] - q[0]);
        let n = e1.cross(e2);
        let n2 = n.length_squared();
        if n2 < 1e-30 {
            continue;
        }
        let nn = n / n2.sqrt();
        for &i in &bo.tam[t as usize] {
            let v = x[i as usize] - q[0];
            let s = v.dot(nn) * phia;
            // Toạ độ trọng tâm của hình chiếu trên mặt `u`.
            let (b1, b2) = (v.cross(e2).dot(n) / n2, e1.cross(v).dot(n) / n2);
            if s < khe && b1 > -0.25 && b2 > -0.25 && b1 + b2 < 1.25 {
                let d = nn * phia * (khe - s);
                let o = ra.entry(i).or_insert(Vec3::ZERO);
                if d.length_squared() > o.length_squared() {
                    *o = d;
                }
            }
        }
    }
    ra
}

/// Delta hình sửa (đỉnh, dời m) đưa dáng combo `p` về: cạnh ≤ đích giãn, cặp cắt thêm tách ra. Rỗng nếu không hỏng.
pub fn sua_dang_combo(bo: &BoDoPhoi, dong: &[bool], p: &[Vec3], ts: &ThamSoPhoiHop) -> Vec<(u32, Vec3)> {
    sua_dang_combo_giu(bo, dong, p, &[], ts)
}

/// Như `sua_dang_combo`, thêm ràng buộc mềm giữ cặp (a, b, lệch): x_a − x_b ≈ lệch (vd cặp môi đã khép).
pub fn sua_dang_combo_giu(bo: &BoDoPhoi, dong: &[bool], p: &[Vec3], giu: &[(u32, u32, Vec3)], ts: &ThamSoPhoiHop) -> Vec<(u32, Vec3)> {
    sua_dang_combo_tran(bo, dong, p, giu, &[], ts)
}

/// Như `sua_dang_combo_giu`, với trần giãn RIÊNG từng cạnh `tran[e]` (rỗng = không): đích cạnh e = max(đích chung,
/// `tran[e]`) — vd giãn mà núm đơn đã có sẵn (lỗi vùng), hình phối hợp không đuổi theo, chỉ chữa phần do phối hợp.
pub fn sua_dang_combo_tran(bo: &BoDoPhoi, dong: &[bool], p: &[Vec3], giu: &[(u32, u32, Vec3)], tran: &[f32], ts: &ThamSoPhoiHop) -> Vec<(u32, Vec3)> {
    sua_dang_combo_cap(bo, dong, p, None, giu, tran, ts)
}

/// Như `sua_dang_combo_tran`, `cap_p` = cặp cắt của `p` đã biết (k < m, xếp như `BoDoPhoi::cap_cat`) — kết quả
/// trùng từng bit, chỉ bỏ lần dò toàn bộ ở vòng đầu.
pub fn sua_dang_combo_cap(bo: &BoDoPhoi, dong: &[bool], p: &[Vec3], cap_p: Option<&[(u32, u32, f32)]>, giu: &[(u32, u32, Vec3)], tran: &[f32], ts: &ThamSoPhoiHop) -> Vec<(u32, Vec3)> {
    let n = p.len();
    let ke = ke_dinh(bo, n);
    let mut ke_giu: Vec<Vec<(u32, Vec3)>> = vec![Vec::new(); n];
    for &(a, b, l) in giu.iter().filter(|g| (g.0 as usize) < n && (g.1 as usize) < n) {
        ke_giu[a as usize].push((b, l));
        ke_giu[b as usize].push((a, -l));
    }
    let chung = ts.gian_toi_da * ts.he_so_dich;
    let dich_e: Vec<f32> = (0..bo.canh.len()).map(|e| tran.get(e).map_or(chung, |&t| chung.max(t))).collect();
    let mut x = p.to_vec();
    let mut vung = vec![false; n];
    let mut nho = NhoCap::new();
    for vong in 0..ts.so_vong_ngoai {
        let g = bo.gian(&x);
        // Vòng đầu dò mọi cặp; sau đó chỉ đỉnh trong vùng đã dời mới đổi được cặp. Cặp đã gặp được nhớ mãi.
        nho_cap(bo, &x, (vong > 0).then_some(&vung[..]), cap_p.filter(|_| vong == 0), &mut nho);
        let day = day_tach(bo, &x, ts.tach_ty_le * bo.canh_tv, &nho);
        let mut hong: Vec<u32> = bo.canh.iter().zip(&g).zip(&dich_e).filter(|((_, &r), &d)| r > d).flat_map(|((&(a, b), _), _)| [a, b]).collect();
        hong.extend(day.keys().copied());
        if hong.is_empty() {
            break;
        }
        // Nới vùng theo cạnh (BFS tất định), chỉ đỉnh được dời.
        let mut bien: Vec<u32> = hong.into_iter().filter(|&i| dong[i as usize]).collect();
        bien.iter().for_each(|&i| vung[i as usize] = true);
        for _ in 0..ts.so_vong_lan {
            let mut moi = Vec::new();
            for &i in &bien {
                for &(j, _) in &ke[i as usize] {
                    if dong[j as usize] && !vung[j as usize] {
                        vung[j as usize] = true;
                        moi.push(j);
                    }
                }
            }
            bien = moi;
        }
        // Đích cạnh (theo hướng hiện tại, độ dài kẹp) và đích điểm.
        let dai: Vec<f32> = bo.dai0.iter().zip(&g).zip(&dich_e).map(|((&l0, &r), &d)| l0 * r.min(d)).collect();
        let huong: Vec<Vec3> = bo.canh.iter().map(|&(a, b)| (x[a as usize] - x[b as usize]).normalize_or_zero()).collect();
        let mut y = vec![None::<Vec3>; n];
        for (i, d) in day {
            y[i as usize] = Some(x[i as usize] + d);
        }
        let thu: Vec<usize> = (0..n).filter(|&i| vung[i]).collect();
        for _ in 0..ts.so_vong_trong {
            for &i in &thu {
                let (mut s, mut w) = (Vec3::ZERO, 0.0f32);
                for &(j, e) in &ke[i] {
                    let (a, _) = bo.canh[e as usize];
                    let t = huong[e as usize] * dai[e as usize] * if a as usize == i { 1.0 } else { -1.0 };
                    s += x[j as usize] + t;
                    w += 1.0;
                }
                for &(j, l) in &ke_giu[i] {
                    s += (x[j as usize] + l) * ts.nang_giu;
                    w += ts.nang_giu;
                }
                if let Some(c) = y[i] {
                    s += c * ts.nang_day;
                    w += ts.nang_day;
                }
                if w > 0.0 {
                    x[i] = s / w;
                }
            }
        }
    }
    let bo_nho = ts.bo_ty_le * bo.canh_tv;
    (0..n).filter(|&i| vung[i]).map(|i| (i as u32, x[i] - p[i])).filter(|(_, d)| d.length() > bo_nho).collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::phoi_kieu::VaoPhoiHop;

    /// Dải lưới phẳng 8 × 3 ô; kéo một đỉnh giữa ra xa → cạnh giãn > 2×; sau sửa mọi cạnh ≤ 2×, biên đứng yên.
    #[test]
    fn keo_dinh_giua_ve_duoi_2x() {
        let (nx, ny) = (9u32, 4u32);
        let nen: Vec<Vec3> = (0..ny).flat_map(|j| (0..nx).map(move |i| Vec3::new(i as f32 * 1e-3, j as f32 * 1e-3, 0.0))).collect();
        let id = |i: u32, j: u32| j * nx + i;
        let tam: Vec<[u32; 3]> = (0..ny - 1).flat_map(|j| (0..nx - 1).flat_map(move |i| [[id(i, j), id(i + 1, j), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i, j + 1)]])).collect();
        let dong: Vec<bool> = (0..nen.len() as u32).map(|k| { let (i, j) = (k % nx, k / nx); i > 0 && i < nx - 1 && j > 0 && j < ny - 1 }).collect();
        let bo_tam = vec![false; tam.len()];
        let bo = BoDoPhoi::moi(&VaoPhoiHop { nen: &nen, tam: &tam, bo_tam: &bo_tam, dong: &dong });
        let mut p = nen.clone();
        p[id(4, 1) as usize].z += 3e-3;
        assert!(bo.do_dang(&p, 1e-4, 2.0).gian_max > 2.0);
        let d = sua_dang_combo(&bo, &dong, &p, &ThamSoPhoiHop::default());
        let mut q = p.clone();
        d.iter().for_each(|(i, v)| q[*i as usize] += *v);
        let r = bo.do_dang(&q, 1e-4, 2.0);
        assert!(r.gian_max <= 2.0 + 1e-4, "giãn sau {}", r.gian_max);
        assert!(d.iter().all(|(i, _)| dong[*i as usize]), "chỉ dời đỉnh được dời");
        // Tất định: chạy lại trùng từng bit.
        assert_eq!(d, sua_dang_combo(&bo, &dong, &p, &ThamSoPhoiHop::default()));
    }
}
