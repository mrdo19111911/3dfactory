//! Làm đều tam giác proxy sau giản lược (VAI-3.2): mỗi vòng = lật cạnh trong về Delaunay (tổng hai góc đối >
//! π, không gập) + làm trơn TIẾP TUYẾN (đỉnh trong → trọng tâm láng giềng chiếu lên mặt phẳng tiếp tuyến; đỉnh
//! biên → trung điểm hai láng giềng biên chiếu lên tiếp tuyến biên; góc đứng yên), cập nhật Jacobi, tam giác
//! nào bị lật thì trả các đỉnh của nó về chỗ cũ. Topology biên/lỗ không đổi. Kèm số đo chất lượng.

use crate::gian_canh::chat_luong_q;
use crate::ke_tam::{ds_canh, ke_canh};
use crate::kieu::Vec3;

/// Số đo chất lượng tam giác của một lưới.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChatLuongTam {
    /// Max theo tam giác của (cạnh dài nhất / cạnh ngắn nhất).
    pub ti_le_canh_max: f32,
    /// Trung bình theo tam giác của (cạnh dài / cạnh ngắn).
    pub ti_le_canh_tb: f32,
    /// Góc nhỏ nhất (độ) trên mọi tam giác.
    pub goc_min_do: f32,
    /// Phân vị 1 % của góc nhỏ nhất mỗi tam giác (độ).
    pub goc_min_p1_do: f32,
    /// Cạnh dài nhất / cạnh ngắn nhất toàn lưới.
    pub canh_toan_cuc: f32,
}

/// Đo chất lượng (tam giác diện tích 0 cho tỉ lệ ∞ / góc 0 — không che).
pub fn chat_luong(p: &[Vec3], tam: &[[u32; 3]]) -> ChatLuongTam {
    let (mut tl, mut gm, mut lmin, mut lmax, mut tong) = (0.0f32, 180.0f32, f32::INFINITY, 0.0f32, 0.0f64);
    let mut ds_goc = Vec::with_capacity(tam.len());
    for t in tam {
        let x = t.map(|i| p[i as usize]);
        let l = [0, 1, 2].map(|k| (x[(k + 1) % 3] - x[k]).length());
        let (a, b) = (l.iter().fold(f32::INFINITY, |s, &v| s.min(v)), l.iter().fold(0.0f32, |s, &v| s.max(v)));
        (lmin, lmax) = (lmin.min(a), lmax.max(b));
        tl = tl.max(b / a);
        tong += (b / a) as f64;
        let g = (0..3)
            .map(|k| (x[(k + 1) % 3] - x[k]).angle_between(x[(k + 2) % 3] - x[k]).to_degrees())
            .fold(180.0f32, f32::min);
        gm = gm.min(g);
        ds_goc.push(g);
    }
    ds_goc.sort_unstable_by(|a, b| a.total_cmp(b));
    let p1 = ds_goc.get(ds_goc.len() / 100).copied().unwrap_or(0.0);
    ChatLuongTam { ti_le_canh_max: tl, ti_le_canh_tb: (tong / tam.len().max(1) as f64) as f32, goc_min_do: gm, goc_min_p1_do: p1, canh_toan_cuc: lmax / lmin }
}

/// `so_vong` vòng lật + làm trơn. `goc` = đỉnh cố định.
pub fn lam_deu(p: &mut [Vec3], tam: &mut [[u32; 3]], goc: &[bool], so_vong: usize) {
    let (bien, lang_bien) = bien_dinh(p.len(), tam);
    for _ in 0..so_vong {
        lat_canh(p, tam);
        lam_tron(p, tam, goc, &bien, &lang_bien);
    }
    lat_canh(p, tam);
}

/// Cờ đỉnh biên + hai láng giềng biên (đỉnh có đúng 2 cạnh biên; khác → coi như góc qua `u32::MAX`).
fn bien_dinh(n: usize, tam: &[[u32; 3]]) -> (Vec<bool>, Vec<[u32; 2]>) {
    let mut bien = vec![false; n];
    let mut lg = vec![[u32::MAX; 2]; n];
    let mut dem = vec![0u8; n];
    for (t, k3) in tam.iter().zip(ke_canh(tam)) {
        for k in (0..3).filter(|&k| k3[k] == u32::MAX) {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            for (x, y) in [(a, b), (b, a)] {
                bien[x as usize] = true;
                let d = dem[x as usize] as usize;
                if d < 2 {
                    lg[x as usize][d] = y;
                }
                dem[x as usize] = dem[x as usize].saturating_add(1);
            }
        }
    }
    (0..n).filter(|&i| dem[i] != 0 && dem[i] != 2).for_each(|i| lg[i] = [u32::MAX; 2]);
    (bien, lg)
}

/// Một lượt lật cạnh trong (mỗi tam giác lật tối đa một lần mỗi lượt).
fn lat_canh(p: &[Vec3], tam: &mut [[u32; 3]]) {
    let ke = ke_canh(tam);
    let mut co_canh = ds_canh(tam);
    let mut cham = vec![false; tam.len()];
    for t0 in 0..tam.len() {
        for k in 0..3 {
            let t1 = ke[t0][k] as usize;
            if t1 == u32::MAX as usize || t1 <= t0 || cham[t0] || cham[t1] {
                continue;
            }
            let (a, b) = (tam[t0][k], tam[t0][(k + 1) % 3]);
            let c = tam[t0][(k + 2) % 3];
            let Some(d) = tam[t1].iter().copied().find(|&x| x != a && x != b) else { continue };
            if !tam[t1].contains(&a) || !tam[t1].contains(&b) {
                continue;
            }
            let [pa, pb, pc, pd] = [a, b, c, d].map(|i| p[i as usize]);
            let goc_c = (pa - pc).angle_between(pb - pc);
            let goc_d = (pa - pd).angle_between(pb - pd);
            if !(goc_c + goc_d > std::f32::consts::PI + 1e-4) {
                continue;
            }
            let khoa = (c.min(d), c.max(d));
            if co_canh.binary_search(&khoa).is_ok() {
                continue;
            }
            // t0 = (a, b, c) → (c, d, b)? giữ hướng: tam giác mới (a, d, c) và (d, b, c).
            let (n0, n1) = ((pb - pa).cross(pc - pa), (pa - pb).cross(pd - pb));
            let nn = (n0.normalize_or_zero() + n1.normalize_or_zero()).normalize_or_zero();
            let (m0, m1) = ((pd - pa).cross(pc - pa), (pb - pd).cross(pc - pd));
            if m0.normalize_or_zero().dot(nn) < 0.5 || m1.normalize_or_zero().dot(nn) < 0.5 {
                continue;
            }
            let q_cu = chat_luong_q(pa, pb, pc).min(chat_luong_q(pa, pd, pb));
            if chat_luong_q(pa, pd, pc).min(chat_luong_q(pd, pb, pc)) <= q_cu {
                continue;
            }
            (tam[t0], tam[t1]) = ([a, d, c], [d, b, c]);
            (cham[t0], cham[t1]) = (true, true);
            let vt = co_canh.partition_point(|x| *x < khoa);
            co_canh.insert(vt, khoa);
        }
    }
}

/// Một lượt làm trơn tiếp tuyến (Jacobi, hệ số 0,5), hoàn tác đỉnh của tam giác bị lật.
fn lam_tron(p: &mut [Vec3], tam: &[[u32; 3]], goc: &[bool], bien: &[bool], lb: &[[u32; 2]]) {
    let n = p.len();
    let (mut tong, mut dem, mut pt) = (vec![Vec3::ZERO; n], vec![0u32; n], vec![Vec3::ZERO; n]);
    for t in tam {
        let x = t.map(|i| p[i as usize]);
        let nt = (x[1] - x[0]).cross(x[2] - x[0]);
        for k in 0..3 {
            let i = t[k] as usize;
            pt[i] += nt;
            for j in [t[(k + 1) % 3], t[(k + 2) % 3]] {
                tong[i] += p[j as usize] * 0.5;
            }
            dem[i] += 1;
        }
    }
    let cu = p.to_vec();
    for i in 0..n {
        if goc[i] || dem[i] == 0 {
            continue;
        }
        let d = if bien[i] {
            let [u, v] = lb[i];
            if u == u32::MAX {
                continue;
            }
            let tt = (cu[v as usize] - cu[u as usize]).normalize_or_zero();
            let d = (cu[u as usize] + cu[v as usize]) * 0.5 - cu[i];
            tt * d.dot(tt)
        } else {
            let nn = pt[i].normalize_or_zero();
            let d = tong[i] / dem[i] as f32 - cu[i];
            d - nn * d.dot(nn)
        };
        p[i] = cu[i] + 0.5 * d;
    }
    // Hoàn tác tới khi không tam giác nào lật (mỗi lượt hoàn tác thêm ≥ 1 đỉnh → dừng sau ≤ n lượt).
    let mut doi = true;
    while doi {
        doi = false;
        for t in tam {
            let (a, b) = (t.map(|i| cu[i as usize]), t.map(|i| p[i as usize]));
            let (na, nb) = ((a[1] - a[0]).cross(a[2] - a[0]), (b[1] - b[0]).cross(b[2] - b[0]));
            if a != b && nb.normalize_or_zero().dot(na.normalize_or_zero()) < 0.5 {
                t.iter().for_each(|&i| p[i as usize] = cu[i as usize]);
                doi = true;
            }
        }
    }
}
