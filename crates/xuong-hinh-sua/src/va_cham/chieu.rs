//! Một vòng giải: loang đỉnh lọt từ hạt giống (`loang`), chiếu Jacobi về mặt giữa (`chieu`), nới vùng để giữ cạnh
//! (`no_vung`), bù thể tích chỗ lõm quanh chỗ chạm (`bu_the_tich`).

use super::gan::{diem_gan_tam, Gan, Truy};
use super::tim::mat;
use crate::kieu::Vec3;
use crate::phong::{thoi, Ke};
use std::collections::VecDeque;
use xuong_do_da::the_tich::the_tich_kin;

/// Biên độ bù thể tích tối đa (bội cỡ người, m): chặn phồng quá tay.
const TRAN_BU: f32 = 0.005;

/// Một đỉnh lọt: đỉnh, dấu phía đúng σ, điểm gần nhất trên mảng kia.
pub(super) struct Lot {
    pub v: u32,
    pub s: f32,
    pub g: Gan,
}

/// Loang từ hạt giống qua cạnh KHÔNG cắt (`cat` sắp), trong tập đỉnh `trong`; chỉ nhận đỉnh còn nằm SAI phía mặt
/// gần nhất của mảng kia (σ·n·(p − q) < 0) — chặn loang tràn khi vết cắt hở. Hạt giống mà mặt gần nhất bảo "đúng
/// phía" (chỉ còn cạnh xuyên cạnh) thì chiếu lên MẶT PHẲNG của chính tam giác nó xuyên. BFS cố định ⇒ tất định.
pub(super) fn loang(tr: &Truy, ke: &Ke, hat: &[(u32, f32, u32)], cat: &[(u32, u32)], trong: &[bool]) -> Vec<Lot> {
    let (x, tam) = (tr.x, tr.tam);
    let mut da = vec![false; x.len()];
    let (mut ra, mut hang, mut ngan) = (Vec::new(), VecDeque::new(), Vec::new());
    for &(v, s, t) in hat {
        if !std::mem::replace(&mut da[v as usize], true) {
            hang.push_back((v, s, Some(t)));
        }
    }
    while let Some((v, s, hat_t)) = hang.pop_front() {
        let p = x[v as usize];
        let sai = |g: &Gan| s * mat(x, &tam[g.t as usize]).1.dot(p - g.q) < 0.0;
        let g = match (tr.gan_nhat(v as usize, &mut ngan), hat_t) {
            (Some(g), _) if sai(&g) => g,
            (_, Some(t)) => mat_phang(x, tam, p, t),
            _ => continue,
        };
        ra.push(Lot { v, s, g });
        let (a, b) = (ke.con_tro[v as usize] as usize, ke.con_tro[v as usize + 1] as usize);
        for &u in &ke.ke[a..b] {
            if da[u as usize] || !trong[u as usize] || cat.binary_search(&(v.min(u), v.max(u))).is_ok() {
                continue;
            }
            da[u as usize] = true;
            hang.push_back((u, s, None));
        }
    }
    ra
}

/// Chiếu p lên mặt phẳng tam giác `t`; trọng tâm lấy theo điểm gần nhất trên tam giác (để chia phần dời).
fn mat_phang(x: &[Vec3], tam: &[[u32; 3]], p: Vec3, t: u32) -> Gan {
    let k = tam[t as usize];
    let (q0, n) = mat(x, &k);
    let w = diem_gan_tam(p, x[k[0] as usize], x[k[1] as usize], x[k[2] as usize]).1;
    Gan { t, q: p - n * n.dot(p - q0), w }
}

/// Chiếu Jacobi: mỗi đỉnh lọt v và điểm q (trên tam giác t) dời về hai phía để v nằm đúng phía, cách mặt `khe`;
/// v nhận phần f = chia·m_v / (chia·m_v + (1 − chia)·m_t), tam giác nhận phần còn lại chia theo trọng tâm × mặt nạ
/// (đỉnh m = 0 đứng yên). Cộng dồn mọi đóng góp rồi lấy trung bình theo số đóng góp. Trả các đỉnh đã dời (sắp).
pub(super) fn chieu(y: &mut [Vec3], tam: &[[u32; 3]], lot: &[Lot], m: &[f32], chia: f32, khe: f32) -> Vec<u32> {
    let mut cong = vec![(Vec3::ZERO, 0u32); y.len()];
    for l in lot {
        let (v, t) = (l.v as usize, tam[l.g.t as usize]);
        let n = mat(y, &t).1;
        let d = l.g.q + n * (l.s * khe) - y[v];
        let mt: f32 = t.iter().zip(l.g.w).map(|(&i, w)| w * m[i as usize]).sum();
        let (a, b) = (chia * m[v], (1.0 - chia) * mt);
        if a + b <= 1e-6 {
            continue;
        }
        let f = a / (a + b);
        if f > 0.0 {
            cong[v].0 += d * f;
            cong[v].1 += 1;
        }
        let mau: f32 = t.iter().zip(l.g.w).map(|(&i, w)| w * w * m[i as usize]).sum();
        if f < 1.0 && mau > 1e-12 {
            for (&i, w) in t.iter().zip(l.g.w) {
                let k = w * m[i as usize] / mau;
                if k > 0.0 {
                    cong[i as usize].0 -= d * ((1.0 - f) * k);
                    cong[i as usize].1 += 1;
                }
            }
        }
    }
    let mut doi = Vec::new();
    for (i, (s, c)) in cong.into_iter().enumerate() {
        if c > 0 && s != Vec3::ZERO {
            y[i] += s / c as f32;
            doi.push(i as u32);
        }
    }
    doi
}

/// Vùng điều hoà: các đỉnh `doi` nới thêm `vong` vòng kề, chỉ giữ đỉnh động (m > 0); trả (đỉnh, m) sắp theo đỉnh.
pub(super) fn no_vung(doi: &[u32], ke: &Ke, m: &[f32], vong: usize) -> Vec<(u32, f32)> {
    let mut co = vec![false; m.len()];
    let mut bien: Vec<u32> = doi.to_vec();
    bien.iter().for_each(|&v| co[v as usize] = true);
    for _ in 0..vong {
        let mut moi = Vec::new();
        for &v in &bien {
            for &u in &ke.ke[ke.con_tro[v as usize] as usize..ke.con_tro[v as usize + 1] as usize] {
                if !std::mem::replace(&mut co[u as usize], true) {
                    moi.push(u);
                }
            }
        }
        bien = moi;
    }
    (0..m.len()).filter(|&v| co[v] && m[v] > 0.0).map(|v| (v as u32, m[v])).collect()
}

/// Bù thể tích chỗ lõm: thể tích kín (`the_tich_kin`) của các tam giác chạm `vung` lúc trước giải (`x`) là đích;
/// chỉ thổi các đỉnh của vùng KHÔNG bị chiếu trực tiếp (`doi` sắp) theo pháp tuyến × m, α ∈ [0, TRAN_BU·cỡ]
/// (chỉ phồng ra, không bao giờ co). `phap` = bộ đệm.
pub(super) fn bu_the_tich(y: &mut [Vec3], x: &[Vec3], tam: &[[u32; 3]], vung: &[(u32, f32)], doi: &[u32], co: f32, phap: &mut Vec<Vec3>) {
    let mut o = vec![false; y.len()];
    vung.iter().for_each(|&(v, _)| o[v as usize] = true);
    let tv: Vec<[u32; 3]> = tam.iter().filter(|t| t.iter().any(|&v| o[v as usize])).copied().collect();
    let w: Vec<(u32, f32)> = vung.iter().filter(|(v, _)| doi.binary_search(v).is_err()).copied().collect();
    let v0 = the_tich_kin(x, &tv);
    if w.is_empty() || v0.is_nan() || v0 <= 1e-12 {
        return;
    }
    thoi(y, tam, &w, &tv, (v0, 1.0), (0.0, TRAN_BU * co), phap);
}
