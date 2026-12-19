//! Phần chẩn đoán hình học của `nep_chan.rs`:
//! - `xuong`: capsule xương tự xuyên ở tư thế (bán kính lõi = phân vị 25 % khoảng cách đỉnh trội tới đoạn xương,
//!   lúc nghỉ). Cặp liền khớp: chỉ xét điểm mẫu cách khớp chung > rA + rB (ngoài "quả cầu khớp").
//! - `can_duoi`: cận dưới khi hai đầu CỨNG và GIỮ BÁN KÍNH quanh trục gập (như luật lồi/lõm buộc trong 16 cm):
//!   toạ độ trụ (x dọc trục gập, r, ψ) lúc nghỉ trong hệ cha; đùi cứng quay +θ. Ô (x, r) 1 cm × 1 cm: đỉnh đùi
//!   (w_đùi ≥ 0,5) phía trong khúc gập có ψ + θ vượt ψ nhỏ nhất của đỉnh thân cùng ô ⇒ "chồng bắt buộc".
//!   In: số đỉnh/tam giác của nhóm đếm nằm ở ô chồng, thể tích chồng ≈ Σ r·Δψ·dr·dx so với V0 của vùng.

use super::w_tren;
use std::collections::HashMap;
use xuong_kieu::kieu::*;

fn diem_doan(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

fn ban_kinh_loi(nv: &NhanVat, b: usize) -> Option<f32> {
    let da = nv.da.as_ref()?;
    let k = &nv.khung;
    let m: Vec<bool> = (0..k.so_xuong()).map(|j| j == b || (k.xuong[j].cha == Some(b) && k.xuong[j].lop != LopXuong::Chinh)).collect();
    let (a, c) = (k.dau(b), k.dau(b) + k.xuong[b].nghi.col(1).truncate() * k.xuong[b].dai);
    let mut d: Vec<f32> = (0..nv.dinh.len().min(da.so_dinh())).filter(|&v| w_tren(da, v, &m) >= 0.5).map(|v| diem_doan(nv.dinh[v], a, c)).collect();
    if d.len() < 8 {
        return None;
    }
    d.sort_by(f32::total_cmp);
    Some(d[d.len() / 4])
}

fn doan(nv: &NhanVat, b: usize, tg: Option<&[Mat4]>) -> (Vec3, Vec3) {
    let x = &nv.khung.xuong[b];
    let m = tg.map_or(x.nghi, |t| t[b]);
    (m.transform_point3(Vec3::ZERO), m.transform_point3(Vec3::new(0.0, x.dai, 0.0)))
}

/// Độ sâu chồng capsule lớn nhất (m) giữa xương a, b (mẫu 24 điểm/đoạn), bỏ điểm trong quả cầu khớp chung `j`.
fn sau(a: (Vec3, Vec3), b: (Vec3, Vec3), r: f32, j: Option<Vec3>) -> f32 {
    let mut m = f32::MIN;
    for i in 0..=24 {
        let p = a.0.lerp(a.1, i as f32 / 24.0);
        if j.is_some_and(|j| p.distance(j) <= r) {
            continue;
        }
        let d = diem_doan(p, b.0, b.1);
        m = m.max(r - d);
    }
    m
}

pub fn xuong(nv: &NhanVat, dui: usize, tg: &[Mat4]) {
    let k = &nv.khung;
    let cang = k.xuong.iter().position(|x| x.cha == Some(dui) && x.lop == LopXuong::Chinh).unwrap();
    let chinh: Vec<usize> = (0..k.so_xuong()).filter(|&i| k.vrm_cua(i).is_some()).collect();
    for &a in &[dui, cang] {
        let Some(ra) = ban_kinh_loi(nv, a) else { continue };
        let mut ds = Vec::new();
        for &b in chinh.iter().filter(|&&b| b != a) {
            let Some(rb) = ban_kinh_loi(nv, b) else { continue };
            let j = if k.xuong[b].cha == Some(a) { Some(b) } else if k.xuong[a].cha == Some(b) { Some(a) } else { None };
            let jp = |t: Option<&[Mat4]>| j.map(|j| doan(nv, j, t).0);
            let d0 = sau(doan(nv, a, None), doan(nv, b, None), ra + rb, jp(None));
            let d1 = sau(doan(nv, a, Some(tg)), doan(nv, b, Some(tg)), ra + rb, jp(Some(tg)));
            if d1 > 0.0 && d1 - d0.max(0.0) > 0.002 {
                ds.push((d1 - d0.max(0.0), b, rb, d0, d1));
            }
        }
        ds.sort_by(|x, y| y.0.total_cmp(&x.0));
        for (_, b, rb, d0, d1) in ds.iter().take(4) {
            println!("    capsule {} (r {:.1} cm) x {} (r {:.1} cm): chồng nghỉ {:.1} -> tư thế {:.1} mm", k.xuong[a].ten, ra * 100.0, k.xuong[*b].ten, rb * 100.0, d0.max(0.0) * 1e3, d1 * 1e3);
        }
        if ds.is_empty() {
            println!("    capsule {} (r {:.1} cm): không chồng thêm > 2 mm", k.xuong[a].ten, ra * 100.0);
        }
    }
}

/// Khớp gập: tâm nghỉ, trục (đơn vị), góc θ ∈ [0, π], hệ (e1 = hướng con lúc nghỉ ⟂ trục, e2) sao cho con quay +θ.
pub struct Khop {
    pub c0: Vec3,
    pub truc: Vec3,
    pub theta: f32,
    pub e1: Vec3,
    pub e2: Vec3,
}

pub fn khop(nv: &NhanVat, dui: usize, cang: usize, mt: &[Mat4]) -> Khop {
    let k = &nv.khung;
    let cha = k.xuong[dui].cha.unwrap();
    let rel = mt[cha].inverse() * mt[dui];
    let (mut truc, mut theta) = Quat::from_mat4(&rel).to_axis_angle();
    if theta > std::f32::consts::PI {
        (truc, theta) = (-truc, 2.0 * std::f32::consts::PI - theta);
    }
    let c0 = k.dau(dui);
    let u0 = (k.dau(cang) - c0).normalize();
    let e1 = (u0 - truc * u0.dot(truc)).normalize();
    let mut e2 = truc.cross(e1);
    if rel.transform_vector3(e1).dot(e2) < 0.0 {
        e2 = -e2;
    }
    Khop { c0, truc, theta, e1, e2 }
}

/// Phần góc gập (0…1) mà phép xoay trộn R̄ của đỉnh mang theo (đo trên e1).
pub fn ti_le_theo(r: &Mat3, kh: &Khop) -> f32 {
    let q = *r * kh.e1;
    q.dot(kh.e2).atan2(q.dot(kh.e1)) / kh.theta.max(1e-6)
}

pub fn can_duoi(nv: &NhanVat, kh: &Khop, xoay: &[Mat3], x: &[Vec3], tam: &[[u32; 3]]) {
    let tru = |p: Vec3| {
        let q = p - kh.c0;
        let xa = q.dot(kh.truc);
        let qq = q - kh.truc * xa;
        (xa, qq.length(), qq.dot(kh.e2).atan2(qq.dot(kh.e1)))
    };
    let mut dinh: Vec<u32> = tam.iter().flatten().copied().collect();
    dinh.sort_unstable();
    dinh.dedup();
    let o = |xa: f32, r: f32| ((xa * 100.0).floor() as i32, (r * 100.0).floor() as i32);
    let (mut tmax, mut bmin): (HashMap<(i32, i32), f32>, HashMap<(i32, i32), f32>) = (HashMap::new(), HashMap::new());
    let mut thong = Vec::new();
    for &v in &dinh {
        let (xa, r, psi) = tru(nv.dinh[v as usize]);
        if !(psi > 0.0 && psi < std::f32::consts::PI) {
            continue; // chỉ phía trong khúc gập
        }
        let la_dui = ti_le_theo(&xoay[v as usize], kh) >= 0.5;
        let key = o(xa, r);
        if la_dui {
            let e = tmax.entry(key).or_insert(f32::MIN);
            *e = e.max(psi + kh.theta);
        } else {
            let e = bmin.entry(key).or_insert(f32::MAX);
            *e = e.min(psi);
        }
        thong.push((v, key, psi, la_dui));
    }
    let mut chong = vec![false; nv.dinh.len()];
    let mut vol = 0.0f64;
    for (key, &t) in &tmax {
        if let Some(&b) = bmin.get(key) {
            if t > b {
                vol += ((key.1 as f64 + 0.5) * 0.01) * (t - b) as f64 * 1e-4;
            }
        }
    }
    for &(v, key, psi, la_dui) in &thong {
        chong[v as usize] = if la_dui { bmin.get(&key).is_some_and(|&b| psi + kh.theta > b) } else { tmax.get(&key).is_some_and(|&t| psi < t) };
    }
    let n_dinh = chong.iter().filter(|&&c| c).count();
    let n_tam = tam.iter().filter(|t| t.iter().any(|&v| chong[v as usize])).count();
    let n_tam3 = tam.iter().filter(|t| t.iter().all(|&v| chong[v as usize])).count();
    let dui = nv.khung.xuong.iter().position(|b| b.nghi.col(3).truncate() == kh.c0).unwrap();
    let vt: Vec<[u32; 3]> = xuong_do_da::vung::tam_doan(nv, dui, -0.4, 0.4).iter().map(|&i| nv.tam[i as usize]).collect();
    let v0 = xuong_do_da::the_tich::the_tich_kin(&nv.dinh, &vt);
    let v1 = xuong_do_da::the_tich::the_tich_kin(x, &vt);
    let n_theo = dinh.iter().filter(|&&v| ti_le_theo(&xoay[v as usize], kh) >= 0.5).count();
    println!("    can_duoi: theta {:.1} deg | dinh theo >=0.5: {n_theo}/{} | dinh chong bat buoc {n_dinh} | tam giac nhom dem co dinh chong {n_tam} (ca 3 dinh {n_tam3}) | V chong ~{:.1} cm3 = {:.2} % V0 ({:.0} cm3), V_lbs/V0 {:.4}",
        kh.theta.to_degrees(), dinh.len(), vol * 1e6, 100.0 * vol / v0, v0 * 1e6, v1 / v0);
}

/// Ước lượng cận dưới số tam giác BẸP khi giữ bán kính (luật lồi/lõm) và không gập ngược (không xuyên/lật): mặt trong
/// rộng π phải hấp thụ θ; phần nén góc ≥ 1/2 (không bẹp) hấp thụ tối đa nửa bề rộng của nó ⇒ cần một dải góc
/// ω = 2θ − π nén < 1/2. Đếm tam giác nhóm đếm (cả 3 đỉnh mặt trong, r tới tâm < R mỏm) có ψ trọng tâm trong dải ω
/// ít tam giác nhất (trượt cửa sổ). Đúng cho tam giác "dẹt theo góc"; tam giác xiên nén ít hơn ⇒ là ước lượng.
pub fn can_bep(nv: &NhanVat, kh: &Khop, tam: &[[u32; 3]], r_mom: f32) {
    let w = (2.0 * kh.theta - std::f32::consts::PI).max(0.0);
    let tru = |p: Vec3| {
        let q = p - kh.c0;
        let qq = q - kh.truc * q.dot(kh.truc);
        qq.dot(kh.e2).atan2(qq.dot(kh.e1))
    };
    let mut psi: Vec<f32> = tam
        .iter()
        .filter(|t| t.iter().all(|&v| nv.dinh[v as usize].distance(kh.c0) < r_mom && (0.0..std::f32::consts::PI).contains(&tru(nv.dinh[v as usize]))))
        .map(|t| t.iter().map(|&v| tru(nv.dinh[v as usize])).sum::<f32>() / 3.0)
        .collect();
    psi.sort_by(f32::total_cmp);
    let mut it = usize::MAX;
    if w > 0.0 {
        let mut j = 0;
        for i in 0..psi.len() {
            while j < psi.len() && psi[j] <= psi[i] + w {
                j += 1;
            }
            if psi[i] + w <= std::f32::consts::PI {
                it = it.min(j - i);
            }
        }
    }
    println!("    can_bep: dai nen < 1/2 rong {:.0} deg | tam giac mat trong (r < R_mom) {} | toi thieu trong dai {}", w.to_degrees(), psi.len(), if w > 0.0 { it } else { 0 });
}
