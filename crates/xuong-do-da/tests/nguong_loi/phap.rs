//! Lớp (ii) — số đo MỚI mức N: "lệch pháp tuyến da PHÍA THÂN của khớp gốc chi".
//! Tập: đỉnh cùng bên khớp, cách tâm khớp (nghỉ) < R vùng, có < 0,5 trọng số trên cây con của "gốc chi" g (háng: chính xương đùi;
//! vai: xương cha = đòn, vì đòn quay ở vai 150°). Tham chiếu: da LBS THUẦN không xương phụ (cùng lưới) cùng tư thế.
//! d_v = (p_test − p_ref) · n_ref (mm, chia cỡ người s); n_ref = pháp tuyến đỉnh của lưới tham chiếu. Chỉ số: max |d|, số đỉnh |d| > 5 mm.
use xuong_do_da::cong::ban_kinh_vung::ban_kinh;
use xuong_kieu::kieu::*;

pub const NGUONG_DEM_MM: f32 = 5.0;

/// Mặt nạ cây con của xương `i` (cha đứng trước con).
pub fn cay_con(k: &BoKhung, i: usize) -> Vec<bool> {
    let mut m = vec![false; k.so_xuong()];
    m[i] = true;
    for j in i + 1..k.so_xuong() {
        m[j] = k.xuong[j].cha.is_some_and(|c| m[c]);
    }
    m
}

fn w_tren(da: &Da, v: usize, m: &[bool]) -> f32 {
    let (xs, ws) = da.hang(v);
    xs.iter().zip(ws).filter(|(x, _)| m[**x as usize]).map(|(_, w)| *w).sum()
}

/// (tập phía thân, tập phía chi) của khớp `x` (UpperLeg/UpperArm), rest, cùng bên, cách tâm < R vùng.
pub fn hai_tap(nvk: &NhanVat, x: usize, s: f32, wmax: f32) -> (Vec<u32>, Vec<u32>) {
    let da = nvk.da.as_ref().expect("da");
    let ten = nvk.khung.vrm_cua(x).map(|t| t.ten()).unwrap_or("");
    let g = if ten.contains("UpperArm") { nvk.khung.xuong[x].cha.unwrap_or(x) } else { x };
    let (cg, cx) = (cay_con(&nvk.khung, g), cay_con(&nvk.khung, x));
    let c0 = nvk.khung.dau(x);
    let r = ban_kinh(&nvk.khung, x, s).0;
    let ben = if c0.x.abs() > 1e-3 { c0.x.signum() } else { 0.0 };
    let (mut than, mut chi) = (Vec::new(), Vec::new());
    for (v, p) in nvk.dinh.iter().enumerate() {
        if p.distance(c0) >= r || (ben != 0.0 && p.x * ben <= 0.0) {
            continue;
        }
        if w_tren(da, v, &cg) < wmax {
            than.push(v as u32);
        } else if w_tren(da, v, &cx) >= 0.5 {
            chi.push(v as u32);
        }
    }
    (than, chi)
}

/// Pháp tuyến đỉnh (trọng số diện tích), chuẩn hoá.
pub fn phap_tuyen(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; dinh.len()];
    for t in tam {
        let (a, b, c) = (dinh[t[0] as usize], dinh[t[1] as usize], dinh[t[2] as usize]);
        let f = (b - a).cross(c - a);
        t.iter().for_each(|&v| n[v as usize] += f);
    }
    n.iter().map(|v| v.normalize_or_zero()).collect()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Phap {
    pub max_abs: f32,
    pub lun: f32,
    pub phong: f32,
    pub dem: u32,
}

/// Số đo trên `tap`: d tính mm / s.
pub fn do_phap(tap: &[u32], test: &[Vec3], tham: &[Vec3], n: &[Vec3], s: f32) -> Phap {
    let mut r = Phap::default();
    for &v in tap {
        let v = v as usize;
        let d = (test[v] - tham[v]).dot(n[v]) * 1000.0 / s;
        r.max_abs = r.max_abs.max(d.abs());
        r.lun = r.lun.min(d);
        r.phong = r.phong.max(d);
        r.dem += (d.abs() > NGUONG_DEM_MM) as u32;
    }
    r
}

/// Ngưỡng N từ nền (luật `nguong_n`: ×1,05 + sàn 0,1 mm cho độ lớn; số đếm max(c+1, ⌈1,05c⌉)).
pub fn nguong_n(nen: Phap) -> (f32, u32) {
    (nen.max_abs * 1.05 + 0.1, ((nen.dem as f64 * 1.05 - 1e-6).ceil() as u32).max(nen.dem + 1))
}

/// Kề đỉnh (CSR).
pub fn ke(n: usize, tam: &[[u32; 3]]) -> Vec<Vec<u32>> {
    let mut k = vec![Vec::new(); n];
    for t in tam {
        for i in 0..3 {
            k[t[i] as usize].push(t[(i + 1) % 3]);
            k[t[i] as usize].push(t[(i + 2) % 3]);
        }
    }
    k.iter_mut().for_each(|l| {
        l.sort_unstable();
        l.dedup();
    });
    k
}

/// Mảng ~`n` đỉnh quanh `seed` (BFS trong `cho`), trọng số 1 ở lõi, giảm mượt ở rìa.
pub fn mang(ke: &[Vec<u32>], cho: &[bool], seed: u32, n: usize) -> Vec<(u32, f32)> {
    let (mut ra, mut sau) = (vec![(seed, 0u32)], vec![seed]);
    let mut thay = std::collections::HashSet::from([seed]);
    let mut i = 0;
    while ra.len() < n && i < sau.len() {
        let v = sau[i];
        let dv = ra[i].1;
        i += 1;
        for &q in &ke[v as usize] {
            if ra.len() < n && cho[q as usize] && thay.insert(q) {
                ra.push((q, dv + 1));
                sau.push(q);
            }
        }
    }
    let dmax = ra.last().map_or(1, |x| x.1).max(1) as f32;
    ra.into_iter().map(|(v, d)| (v, (1.5 * (1.0 - d as f32 / (dmax + 1.0))).min(1.0))).collect()
}
