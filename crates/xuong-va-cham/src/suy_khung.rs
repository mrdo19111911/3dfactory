//! Suy collider (viên nang/cầu) từ khung xương + da thân — bản CŨ của TOC-1.5, không cần lưới: một hình mỗi
//! xương, trên thân thật chỉ bao 52–75 % đỉnh và lồi tới 93 mm. Đường chính: `suy_luoi::suy_tu_luoi`.
//! Mọi phép tính làm trong HỆ XƯƠNG (`mt[i]⁻¹ · đỉnh`), nên kết quả không đổi khi xoay/dời cả khung lẫn
//! đỉnh. Không HashMap, cộng dồn tuần tự, sắp xếp `total_cmp` → chạy lại cho kết quả giống từng bit.

use crate::kieu::{BoKhung, BoVaCham, Cau, Da, HinhVaCham, Mat4, TruongKc, Vec3, VienNang};
use xuong_kieu::kieu::TenVrm;

/// Tham số suy collider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoSuy {
    /// Đỉnh thuộc xương khi trọng số xương đó ≥ `nguong` (mặc định 0.5 = xương trội của đỉnh).
    pub nguong: f32,
    /// Phân vị khoảng cách đỉnh → trục (hoặc → tâm cầu) dùng làm bán kính (mặc định 0.5 = trung vị).
    pub phan_vi_r: f32,
    /// Phạm vi dọc trục lấy từ phân vị [q, 1−q] của hình chiếu đỉnh (bỏ đỉnh lạc); mặc định 0.01.
    pub phan_vi_dau: f32,
    /// Ít hơn số đỉnh này thì bỏ qua xương (mặc định 8).
    pub it_nhat: usize,
}

impl Default for ThamSoSuy {
    fn default() -> Self {
        ThamSoSuy { nguong: 0.5, phan_vi_r: 0.5, phan_vi_dau: 0.01, it_nhat: 8 }
    }
}

/// Các đỉnh (tăng dần) mà xương `b` có trọng số ≥ `nguong` trong `da`.
pub fn dinh_cua_xuong(da: &Da, b: u32, nguong: f32) -> Vec<u32> {
    (0..da.so_dinh())
        .filter(|&i| {
            let (xs, ws) = da.hang(i);
            xs.iter().zip(ws).any(|(&x, &w)| x == b && w >= nguong)
        })
        .map(|i| i as u32)
        .collect()
}

/// Suy collider cho các xương trong `xuong_can` (khớp TÊN XƯƠNG trước, không có thì khớp tên VRM như
/// "head", "upperChest"; tên không tìm thấy bị bỏ qua, không lỗi).
///
/// - `mt[i]`: ma trận xương → thế giới của tư thế mà `dinh` đang ở (tư thế nghỉ: `khung.xuong[i].nghi`).
/// - Kết quả `hinh[k]` ứng với xương suy được thứ k (theo thứ tự `xuong_can`), toạ độ trong HỆ XƯƠNG,
///   `xuong` = chỉ số xương: xương VRM "head" → `Cau`; xương khác → `VienNang` dọc trục Y của xương.
///   Xương có ít đỉnh (< `it_nhat`) hoặc ma trận suy biến bị bỏ qua.
/// - `nhom[k]` = (tên xương, `[k]`): mỗi hình một nhóm cùng thứ tự, để nơi dùng chọn ghép.
pub fn suy_tu_khung(khung: &BoKhung, mt: &[Mat4], dinh: &[Vec3], da: &Da, xuong_can: &[&str]) -> BoVaCham {
    suy_tu_khung_ts(khung, mt, dinh, da, xuong_can, &ThamSoSuy::default())
}

/// Như `suy_tu_khung` nhưng nhận tham số.
pub fn suy_tu_khung_ts(
    khung: &BoKhung,
    mt: &[Mat4],
    dinh: &[Vec3],
    da: &Da,
    xuong_can: &[&str],
    ts: &ThamSoSuy,
) -> BoVaCham {
    let mut bo = BoVaCham::default();
    for ten in xuong_can {
        let Some(i) = khung.vi_tri(ten).or_else(|| khung.vrm(ten)) else { continue };
        let Some(h) = suy_mot(khung, mt, dinh, da, i, ts) else { continue };
        bo.nhom.push((khung.xuong[i].ten.clone(), vec![bo.hinh.len() as u32]));
        bo.hinh.push(h);
    }
    bo
}

/// Suy hình cho một xương `i`.
fn suy_mot(khung: &BoKhung, mt: &[Mat4], dinh: &[Vec3], da: &Da, i: usize, ts: &ThamSoSuy) -> Option<HinhVaCham> {
    let m = *mt.get(i)?;
    let det = m.determinant();
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    let nm = m.inverse();
    let cuc: Vec<Vec3> = dinh_cua_xuong(da, i as u32, ts.nguong)
        .into_iter()
        .filter_map(|k| dinh.get(k as usize))
        .map(|&p| nm.transform_point3(p))
        .filter(|p| p.is_finite())
        .collect();
    if cuc.len() < ts.it_nhat.max(4) {
        return None;
    }
    let x = i as u32;
    if khung.vrm_cua(i) == Some(TenVrm::Head) {
        let (tam, r) = cau_ben(&cuc, ts)?;
        return Some(HinhVaCham::Cau(Cau { xuong: x, tam, r }));
    }
    let (a, b, r) = vien_nang_tu(&cuc, &nm, dinh, ts);
    Some(HinhVaCham::VienNang(VienNang { xuong: x, a, b, r }))
}

/// Phân vị `q` của dãy ĐÃ SẮP tăng dần (chỉ số làm tròn).
fn phan_vi(v: &[f32], q: f32) -> f32 {
    let k = ((v.len() - 1) as f32 * q.clamp(0.0, 1.0)).round() as usize;
    v[k.min(v.len() - 1)]
}

fn sap(mut v: Vec<f32>) -> Vec<f32> {
    v.sort_by(f32::total_cmp);
    v
}

/// Viên nang trong hệ xương: trục song song Y qua trọng tâm ngang (x, z) của đỉnh; bán kính = phân vị khoảng
/// cách đỉnh → trục; hai đầu = phạm vi hình chiếu đỉnh trên Y. Đầu "kín" (da kết thúc ở đó: không có đỉnh nào
/// của lưới nằm tiếp sau đầu trong ống bán kính 1.25 r) thì rút vào r để chỏm cầu không lồi ra ngoài da;
/// đầu "hở" (thân nối tiếp qua khớp) giữ nguyên để viên nang bao hết đỉnh của xương.
fn vien_nang_tu(cuc: &[Vec3], nm: &Mat4, dinh: &[Vec3], ts: &ThamSoSuy) -> (Vec3, Vec3, f32) {
    let n = cuc.len() as f64;
    let (sx, sz) = cuc.iter().fold((0f64, 0f64), |(a, b), p| (a + p.x as f64, b + p.z as f64));
    let (cx, cz) = ((sx / n) as f32, (sz / n) as f32);
    let r = phan_vi(&sap(cuc.iter().map(|p| (p.x - cx).hypot(p.z - cz)).collect()), ts.phan_vi_r);
    let t = sap(cuc.iter().map(|p| p.y).collect());
    let (lo, hi) = (phan_vi(&t, ts.phan_vi_dau), phan_vi(&t, 1.0 - ts.phan_vi_dau));
    let (mut dem_duoi, mut dem_tren) = (0usize, 0usize);
    for p in dinh.iter().map(|&p| nm.transform_point3(p)) {
        if (p.x - cx).hypot(p.z - cz) > 1.25 * r {
            continue;
        }
        if p.y < lo - 0.25 * r && p.y >= lo - r {
            dem_duoi += 1;
        }
        if p.y > hi + 0.25 * r && p.y <= hi + r {
            dem_tren += 1;
        }
    }
    let du = (cuc.len() / 50).max(3);
    let a0 = if dem_duoi >= du { lo } else { lo + r };
    let b0 = if dem_tren >= du { hi } else { hi - r };
    let (a, b) = if a0 <= b0 { (a0, b0) } else { (0.5 * (lo + hi), 0.5 * (lo + hi)) };
    (Vec3::new(cx, a, cz), Vec3::new(cx, b, cz), r)
}

/// Cầu khớp bình phương tối thiểu đại số (|p|² = 2c·p + k, f64, quanh trọng tâm), lặp 3 lần bỏ đỉnh có sai
/// số > 3 × trung vị sai số; bán kính = phân vị khoảng cách tới tâm. Suy biến → tâm = trọng tâm.
fn cau_ben(cuc: &[Vec3], ts: &ThamSoSuy) -> Option<(Vec3, f32)> {
    let n = cuc.len() as f64;
    let g = cuc.iter().fold([0f64; 3], |s, p| [s[0] + p.x as f64, s[1] + p.y as f64, s[2] + p.z as f64]);
    let g = Vec3::new((g[0] / n) as f32, (g[1] / n) as f32, (g[2] / n) as f32);
    let mut giu = vec![true; cuc.len()];
    let mut tam = g;
    for _ in 0..3 {
        tam = khop_cau(cuc, &giu, g).unwrap_or(g);
        let kc: Vec<f32> = cuc.iter().map(|&p| (p - tam).length()).collect();
        let r = phan_vi(&sap(kc.clone()), 0.5);
        let ss: Vec<f32> = kc.iter().map(|d| (d - r).abs()).collect();
        let nguong = (3.0 * phan_vi(&sap(ss.clone()), 0.5)).max(1e-4);
        giu = ss.iter().map(|&s| s <= nguong).collect();
    }
    let kc: Vec<f32> = cuc.iter().zip(&giu).filter(|(_, &k)| k).map(|(&p, _)| (p - tam).length()).collect();
    if kc.is_empty() || !tam.is_finite() {
        return None;
    }
    Some((tam, phan_vi(&sap(kc), ts.phan_vi_r)))
}

/// Giải hệ chuẩn 4×4 của phép khớp cầu đại số trên các đỉnh `giu`; None khi suy biến.
fn khop_cau(cuc: &[Vec3], giu: &[bool], g: Vec3) -> Option<Vec3> {
    let mut a = [[0f64; 5]; 4];
    for (p, _) in cuc.iter().zip(giu).filter(|(_, &k)| k) {
        let q = *p - g;
        let h = [2.0 * q.x as f64, 2.0 * q.y as f64, 2.0 * q.z as f64, 1.0];
        let v = (q.length_squared()) as f64;
        for i in 0..4 {
            for j in 0..4 {
                a[i][j] += h[i] * h[j];
            }
            a[i][4] += h[i] * v;
        }
    }
    for c in 0..4 {
        let tru = (c..4).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[tru][c].abs() < 1e-18 {
            return None;
        }
        a.swap(c, tru);
        for i in 0..4 {
            if i != c {
                let f = a[i][c] / a[c][c];
                for j in c..5 {
                    a[i][j] -= f * a[c][j];
                }
            }
        }
    }
    let x = |i: usize| (a[i][4] / a[i][i]) as f32;
    let tam = g + Vec3::new(x(0), x(1), x(2));
    tam.is_finite().then_some(tam)
}

/// Tỉ lệ đỉnh `ids` (thế giới) có khoảng cách có dấu tới `hinh` (thế giới) ≤ `dung_sai`. `ids` rỗng → 0.
pub fn do_bao<T: TruongKc>(hinh: &T, dinh: &[Vec3], ids: &[u32], dung_sai: f32) -> f32 {
    let dat = ids.iter().filter_map(|&k| dinh.get(k as usize)).filter(|&&p| hinh.kc(p).0 <= dung_sai).count();
    if ids.is_empty() { 0.0 } else { dat as f32 / ids.len() as f32 }
}
