//! GHIM THEO KHUNG CỨNG (VAI-3.6 vòng 5, hướng A bước 2). Vòng ghim (`ghim_vong`) bám da: da eo/hông giãn khi ngồi
//! xổm nên hai ghim kề nhau vẫn bị kéo xa. Luật: mỗi khung, với mỗi VỎ (thành phần liên thông qua tam giác proxy;
//! bản sao tam giác thân neo vỏ đi theo của `vo_theo` là một vỏ 3 ghim riêng), các ghim của vỏ được thay đích bằng phép
//! biến đổi CỨNG tối ưu (bình phương nhỏ nhất, Horn 1987: véc-tơ riêng lớn nhất của ma trận 4×4 đối xứng, Jacobi
//! quay vòng f64) đưa vị trí nghỉ của chúng tới đích bám da → vòng ghim giữ nguyên hình, cạnh ghim–ghim giãn 0 %.
//! Vỏ có < 3 ghim hoặc đích không hữu hạn → giữ đích bám da. Tất định (thứ tự chỉ số, số vòng Jacobi cố định).
//! VÒNG 2 (cờ `GHIM_HAI`, `tests/chan_doan_proxy_rong.rs`): vỏ đúng 2 ghim → khớp cứng 2 điểm (giữ trung điểm và
//! hướng đích da, đặt khoảng cách = khoảng cách nghỉ). Lý do đo được: cạnh nối hai ghim CỨNG (w = 0) bị
//! `gioi_han_gian` bỏ qua, nên đích da giãn bao nhiêu cạnh giãn bấy nhiêu (bo_cong_so LowerBody xổm 15,5 %).

use crate::kieu::{TruongKc, Vec3};
use xuong_kieu::kieu::DVec3;
use xuong_pbd::kieu::Ghim;

/// Số lượt quét Jacobi (4×4 hội tụ bậc hai, 12 lượt thừa cho f64).
const LUOT_JACOBI: usize = 12;

/// Véc-tơ riêng ứng trị riêng lớn nhất của ma trận đối xứng 4×4 (Jacobi quay vòng).
fn rieng_lon_nhat(mut a: [[f64; 4]; 4]) -> [f64; 4] {
    let mut v = [[0f64; 4]; 4];
    (0..4).for_each(|i| v[i][i] = 1.0);
    for _ in 0..LUOT_JACOBI {
        for p in 0..3 {
            for q in p + 1..4 {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = th.signum() / (th.abs() + (th * th + 1.0).sqrt());
                let t = if th == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..4 {
                    let (akp, akq) = (a[k][p], a[k][q]);
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..4 {
                    let (apk, aqk) = (a[p][k], a[q][k]);
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
                for k in 0..4 {
                    let (vkp, vkq) = (v[k][p], v[k][q]);
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let m = (0..4).max_by(|&i, &j| a[i][i].total_cmp(&a[j][j]).then(j.cmp(&i))).unwrap_or(0);
    [v[0][m], v[1][m], v[2][m], v[3][m]]
}

/// Khớp cứng tối ưu `p` (nghỉ) → `q` (đích): trả hàm biến đổi dưới dạng (quaternion [w, x, y, z], tâm p, tâm q).
pub fn khop_cung(p: &[Vec3], q: &[Vec3]) -> ([f64; 4], DVec3, DVec3) {
    let n = p.len().max(1) as f64;
    let cp = p.iter().fold(DVec3::ZERO, |s, x| s + x.as_dvec3()) / n;
    let cq = q.iter().fold(DVec3::ZERO, |s, x| s + x.as_dvec3()) / n;
    let mut s = [[0f64; 3]; 3];
    for (a, b) in p.iter().zip(q) {
        let (a, b) = ((a.as_dvec3() - cp).to_array(), (b.as_dvec3() - cq).to_array());
        (0..9).for_each(|k| s[k / 3][k % 3] += a[k / 3] * b[k % 3]);
    }
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = s;
    let nm = [
        [xx + yy + zz, yz - zy, zx - xz, xy - yx],
        [yz - zy, xx - yy - zz, xy + yx, zx + xz],
        [zx - xz, xy + yx, -xx + yy - zz, yz + zy],
        [xy - yx, zx + xz, yz + zy, -xx - yy + zz],
    ];
    (rieng_lon_nhat(nm), cp, cq)
}

/// Áp (quaternion đơn vị hoá, tâm p, tâm q) lên điểm x.
pub fn ap_khop(k: &([f64; 4], DVec3, DVec3), x: Vec3) -> Vec3 {
    let [w, a, b, c] = k.0;
    let l = (w * w + a * a + b * b + c * c).sqrt();
    let (w, u) = (w / l, DVec3::new(a, b, c) / l);
    let v = x.as_dvec3() - k.1;
    // Quay v theo quaternion (w, u): v + 2w(u×v) + 2u×(u×v).
    let t = 2.0 * u.cross(v);
    (v + w * t + u.cross(t) + k.2).as_vec3()
}

/// Ghim theo vỏ: (mã vỏ, chỉ số ghim) đã sắp (ghim ở đỉnh không thuộc tam giác nào bị bỏ) + cờ theo mã vỏ "MỌI
/// đỉnh của vỏ đều là ghim" (bản sao tam giác thân của `vo_theo`, vỏ nhỏ ghim kín).
#[derive(Clone, Debug)]
pub struct NhomVo(Vec<(u32, usize)>, Vec<bool>);

/// Chỉ phụ thuộc tam giác proxy và ĐỈNH của các ghim (không phụ thuộc đích) → dùng lại tới khi tập ghim đổi.
pub fn nhom_vo(nghi: &[Vec3], tam: &[[u32; 3]], ghim: &[Ghim]) -> NhomVo {
    let n = nghi.len();
    let mut cha: Vec<u32> = (0..n as u32).collect();
    let mut co_tam = vec![false; n];
    fn goc(c: &mut [u32], mut x: u32) -> u32 {
        while c[x as usize] != x {
            c[x as usize] = c[c[x as usize] as usize];
            x = c[x as usize];
        }
        x
    }
    for t in tam.iter().filter(|t| t.iter().all(|&v| (v as usize) < n)) {
        t.iter().for_each(|&v| co_tam[v as usize] = true);
        for k in 1..3 {
            let (a, b) = (goc(&mut cha, t[0]), goc(&mut cha, t[k]));
            cha[a.max(b) as usize] = a.min(b);
        }
    }
    let mut ds: Vec<(u32, usize)> = ghim
        .iter()
        .enumerate()
        .filter(|(_, g)| (g.dinh as usize) < n && co_tam[g.dinh as usize])
        .map(|(j, g)| (goc(&mut cha, g.dinh), j))
        .collect();
    ds.sort_unstable();
    // Đếm đỉnh mỗi vỏ và đỉnh ghim (khác nhau) mỗi vỏ.
    let (mut so_dinh, mut so_ghim, mut la_ghim) = (vec![0u32; n], vec![0u32; n], vec![false; n]);
    for i in (0..n).filter(|&i| co_tam[i]) {
        so_dinh[goc(&mut cha, i as u32) as usize] += 1;
    }
    for &(r, j) in &ds {
        if !std::mem::replace(&mut la_ghim[ghim[j].dinh as usize], true) {
            so_ghim[r as usize] += 1;
        }
    }
    let kin = so_dinh.iter().zip(&so_ghim).map(|(&d, &g)| d > 0 && g >= d).collect();
    NhomVo(ds, kin)
}

/// Độ lệch (m) cho phép giữa đích bám da của một ghim và đích theo khớp cứng của vỏ trước khi ghim bị THẢ.
/// (ĐO 2026-12-12, xem `tha_ghim_lech`.)
pub const LECH_THA: f32 = 0.005;

/// GHIM MỀM THEO DA (VAI-3.6 vòng 6, hướng (a)): khớp cứng cả vỏ chỉ đúng ở vùng da gần như cứng. Khi đùi gập (ngồi
/// xổm), da háng/đùi trên/mông dưới lệch khỏi khớp cứng của vỏ hàng cm: ghim ở đó bị giữ ở chỗ đùi đi qua → va
/// chạm đẩy láng giềng ra, cạnh nối ghim giãn 200–360 %. Luật: với mỗi vỏ có ≥ 4 ghim và không ghim kín, khớp cứng
/// lặp 2 lần (lần sau chỉ trên ghim lệch ≤ `tol`) rồi đánh dấu THẢ ghim có |đích da − đích khớp| > `tol`; luôn giữ
/// ít nhất max(3, 1/10 số ghim) ghim lệch nhỏ nhất (vỏ không rơi). Trả cờ thả theo chỉ số `ghim`. Tất định.
/// THÊM (cùng vòng): đích khớp cứng đã chìm vào phần thân KHÁC (đùi gập lên phủ ghim bụng dưới): kc(đích) theo `vc`
/// < min(`cao[j]`, `day`) − `day`/2 (`cao` = độ cao nghỉ của ghim trên da) → coi như lệch vô hạn, thả.
/// `vo` = `nhom_vo` của đúng tập `ghim` này.
pub fn tha_ghim_lech(nghi: &[Vec3], NhomVo(ds, kin): &NhomVo, ghim: &[Ghim], tol: f32, vc: &dyn TruongKc, cao: &[f32], day: f32) -> Vec<bool> {
    let mut tha = vec![false; ghim.len()];
    let (mut p, mut q, mut lech) = (Vec::new(), Vec::new(), Vec::new());
    for nhom in ds.chunk_by(|a, b| a.0 == b.0) {
        if nhom.len() < 4 || kin[nhom[0].0 as usize] || nhom.iter().any(|&(_, j)| !ghim[j].dich.is_finite()) {
            continue;
        }
        let mut giu = vec![true; nhom.len()];
        for _ in 0..2 {
            (p.clear(), q.clear());
            for (&(_, j), _) in nhom.iter().zip(&giu).filter(|x| *x.1) {
                (p.push(nghi[ghim[j].dinh as usize]), q.push(ghim[j].dich));
            }
            let k = khop_cung(&p, &q);
            lech.clear();
            lech.extend(nhom.iter().map(|&(_, j)| {
                let dk = ap_khop(&k, nghi[ghim[j].dinh as usize]);
                let chim = vc.kc(dk).0 < cao.get(j).copied().unwrap_or(0.0).min(day) - 0.5 * day;
                if chim { f32::INFINITY } else { dk.distance(ghim[j].dich) }
            }));
            let toi_thieu = 3.max(nhom.len() / 10);
            if lech.iter().filter(|&&l| l <= tol).count() >= toi_thieu {
                giu.iter_mut().zip(&lech).for_each(|(g, &l)| *g = l <= tol);
            } else {
                let mut tt: Vec<usize> = (0..nhom.len()).collect();
                tt.sort_by(|&a, &b| lech[a].total_cmp(&lech[b]).then(a.cmp(&b)));
                giu.fill(false);
                tt[..toi_thieu].iter().for_each(|&t| giu[t] = true);
            }
        }
        nhom.iter().zip(&giu).filter(|x| !*x.1).for_each(|(&(_, j), _)| tha[j] = true);
    }
    tha
}

/// Mặc định khớp cứng vỏ 2 ghim (xem đầu tệp); không đọc biến môi trường.
/// ĐO 2026-12-14: giãn proxy LowerBody xổm/ngồi 15,5/9,5 → 12,7/4,0 %, 22 ô rộng còn lại không đổi, không tốn
/// thời gian → BẬT. Phần còn lại 12,7 % là cạnh tự do mà `gioi_han_gian` chưa hội tụ trong 64 lượt (H2).
pub const GHIM_HAI: bool = true;

fn ghim_hai_bat() -> bool {
    GHIM_HAI
}

/// Khớp cứng 2 điểm: giữ trung điểm và hướng của đích, khoảng cách = khoảng cách nghỉ `p0`–`p1`.
fn khop_hai(p0: Vec3, p1: Vec3, q0: Vec3, q1: Vec3) -> (Vec3, Vec3) {
    let (c, l) = ((q0 + q1) * 0.5, p0.distance(p1));
    let u = (q1 - q0).try_normalize().or((p1 - p0).try_normalize()).unwrap_or(Vec3::X);
    (c - u * (0.5 * l), c + u * (0.5 * l))
}

/// Thay đích ghim mỗi vỏ bằng khớp cứng (xem đầu tệp). `nghi` = proxy nghỉ, `vo` = `nhom_vo` của đúng tập `ghim` này.
pub fn ghim_theo_khung(nghi: &[Vec3], NhomVo(ds, _): &NhomVo, ghim: &mut [Ghim]) {
    let (mut p, mut q) = (Vec::new(), Vec::new());
    let hai = ghim_hai_bat();
    for nhom in ds.chunk_by(|a, b| a.0 == b.0) {
        if nhom.iter().any(|&(_, j)| !ghim[j].dich.is_finite()) {
            continue;
        }
        if nhom.len() == 2 && hai {
            let (a, b) = (nhom[0].1, nhom[1].1);
            let (pa, pb) = (nghi[ghim[a].dinh as usize], nghi[ghim[b].dinh as usize]);
            (ghim[a].dich, ghim[b].dich) = khop_hai(pa, pb, ghim[a].dich, ghim[b].dich);
        }
        if nhom.len() < 3 {
            continue;
        }
        (p.clear(), q.clear());
        for &(_, j) in nhom {
            p.push(nghi[ghim[j].dinh as usize]);
            q.push(ghim[j].dich);
        }
        let k = khop_cung(&p, &q);
        for &(_, j) in nhom {
            ghim[j].dich = ap_khop(&k, nghi[ghim[j].dinh as usize]);
        }
    }
}
