//! Mỗi cụm → một chuỗi N đốt xương, tên `toc_<cum>_<k>`, cha = Head — mục TOC-3.4.
//!
//! Thuật toán (mỗi cụm O(M·n_cụm), M = 4N + 1 mức; cộng dồn f64 theo thứ tự chỉ số → lặp lại bit):
//! 1. Đường giữa: tại M mức độ sâu đều L_j ∈ [0, D], hồi quy TUYẾN TÍNH cục bộ vị trí theo độ sâu (nhân
//!    tam giác, bề rộng D/N, thiếu điểm thì nới ×2): P(L_j) = hệ số chặn → không lệch ở hai đầu như trọng
//!    tâm. Kẹp từng điểm vào hộp bao cụm (hộp lồi ⇒ cả đường gấp khúc nằm trong hộp).
//! 2. Chia đều dây cung: tìm (chia đôi 60 lần) độ dài dây c sao cho đi N bước dây c dọc đường gấp khúc từ
//!    đầu tới đúng cuối → N đốt dài bằng nhau (lệch chỉ do làm tròn), khớp nằm trên đường giữa.

use crate::kieu::{CumToc, Mat4, Vec3, Xuong};
use xuong_kieu::kieu::{khung_tu_dau_duoi, DVec3, LopXuong};

/// Tên xương tóc: `toc_<cum>_<k>`.
pub fn ten_xuong(cum: usize, k: usize) -> String {
    format!("toc_{cum}_{k}")
}

/// Số mẫu đường giữa trên mỗi đốt.
const MAU_MOI_DOT: usize = 4;
/// Đốt ngắn hơn mức này (m) coi là dài 0.
pub const DAI_MIN: f32 = 1e-6;
/// Cụm có độ sâu max dưới mức này (m) là suy biến (cả cụm nằm sát da đầu): không dựng chuỗi.
pub const SAU_MIN: f32 = 1e-3;

/// Loại cụm suy biến: độ sâu max < `SAU_MIN` (cả cụm sát da đầu) hoặc đường giữa (`duong_giua`, 8 khúc) dài
/// < `SAU_MIN` (vd dải khuyên kín: đường giữa co về tâm) → mọi đốt sẽ dài 0. Xoá danh sách đỉnh/chân của cụm
/// → `dung_chuoi` và `da_toc` cùng bỏ qua nó, đỉnh của nó gắn cứng vào Head (trọng số 1). Gọi SAU `tom_cum`,
/// TRƯỚC `dung_chuoi`/`da_toc`. Trả số cụm đã loại (đếm, không im lặng).
pub fn bo_cum_suy_bien(dinh: &[Vec3], do_sau: &[f32], cum: &mut [CumToc]) -> usize {
    let mut dem = 0;
    for c in cum.iter_mut().filter(|c| !c.dinh.is_empty()) {
        let dai = || duong_giua(dinh, do_sau, c, 8).windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
        if !(c.do_sau_max >= SAU_MIN) || !(dai() >= SAU_MIN as f64) {
            (c.dinh, c.chan) = (Vec::new(), Vec::new());
            dem += 1;
        }
    }
    dem
}

/// Dựng xương: với cụm i (bỏ cụm rỗng), chia độ sâu [0, do_sau_max] thành `so_dot` khoảng đều; khớp = điểm
/// trên đường giữa cụm (xem đầu tệp) sao cho các đốt dài bằng nhau. Xương: `lop = Mem`, cột Y = hướng
/// đầu→đuôi, cột Z ⟂ Y gần +Z, `dai` = độ dài đốt; cha của đốt 0 = `goc` (Head), đốt k = đốt k−1 (đánh số
/// GỘP: xương mới thứ j có chỉ số `so_xuong_than + j`). Đường quặp → bỏ các đốt cuối dài 0 (chuỗi ngắn hơn
/// `so_dot`). Cụm suy biến (không độ sâu hữu hạn / một điểm; nên loại trước bằng `bo_cum_suy_bien`) → một
/// đốt dài 0 hướng −Y tại trọng tâm. Trả (xương mới, cha trước con; chỉ số gộp các xương của từng chuỗi —
/// `chuoi[i]` ứng với cụm thứ i KHÔNG rỗng, cùng thứ tự). `so_dot = 0` được coi là 1.
pub fn dung_chuoi(
    dinh: &[Vec3],
    do_sau: &[f32],
    cum: &[CumToc],
    so_dot: u32,
    goc: usize,
    so_xuong_than: usize,
) -> (Vec<Xuong>, Vec<Vec<usize>>) {
    let n = so_dot.max(1) as usize;
    let (mut xuong, mut chuoi) = (Vec::new(), Vec::new());
    for (i, c) in cum.iter().enumerate().filter(|(_, c)| !c.dinh.is_empty()) {
        let q = duong_giua(dinh, do_sau, c, n * MAU_MOI_DOT);
        let p = chia_deu(&q, n);
        let mut ds = Vec::with_capacity(n);
        let mut huong = Vec3::NEG_Y;
        for k in 0..n {
            let (dau, duoi) = (p[k].as_vec3(), p[k + 1].as_vec3());
            let dai = dau.distance(duoi);
            if dai > DAI_MIN {
                huong = (duoi - dau) / dai;
            } else if p[0].distance(p[1]) > DAI_MIN as f64 {
                // Đường quặp (đốt đầu > 0): các đốt cuối dài 0 → bỏ (chuỗi ngắn hơn `so_dot`).
                break;
            }
            let nghi = khung_tu_dau_duoi(dau, dau + huong, Vec3::Z).unwrap_or(Mat4::from_translation(dau));
            let cha = if k == 0 { goc } else { so_xuong_than + xuong.len() - 1 };
            ds.push(so_xuong_than + xuong.len());
            xuong.push(Xuong { ten: ten_xuong(i, k), cha: Some(cha), nghi, dai, lop: LopXuong::Mem });
        }
        chuoi.push(ds);
    }
    (xuong, chuoi)
}

/// Đường giữa cụm: `m + 1` điểm tại độ sâu j·D/m (hồi quy tuyến tính cục bộ), kẹp vào hộp bao cụm.
pub fn duong_giua(dinh: &[Vec3], do_sau: &[f32], c: &CumToc, m: usize) -> Vec<DVec3> {
    let huu: Vec<(DVec3, f64)> = c.dinh.iter()
        .map(|&v| (dinh[v as usize].as_dvec3(), do_sau[v as usize] as f64))
        .filter(|(p, s)| s.is_finite() && p.is_finite())
        .collect();
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for (p, _) in &huu {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let tam = huu.iter().fold(DVec3::ZERO, |a, (p, _)| a + *p) / huu.len().max(1) as f64;
    let d_max = huu.iter().fold(0.0f64, |a, (_, s)| a.max(*s));
    if huu.is_empty() || !(d_max > 0.0) {
        // Không độ sâu hữu hạn: trọng tâm mọi đỉnh hữu hạn của cụm.
        let ds: Vec<DVec3> = c.dinh.iter().map(|&v| dinh[v as usize].as_dvec3()).filter(|p| p.is_finite()).collect();
        let p = if !huu.is_empty() { tam } else { ds.iter().sum::<DVec3>() / ds.len().max(1) as f64 };
        return vec![p; m + 1];
    }
    (0..=m)
        .map(|j| {
            let l = d_max * j as f64 / m as f64;
            let mut h = d_max * MAU_MOI_DOT as f64 / m as f64;
            loop {
                if let Some(p) = hoi_quy(&huu, l, h) {
                    return p.clamp(lo, hi);
                }
                if h > 2.0 * d_max {
                    return tam;
                }
                h *= 2.0;
            }
        })
        .collect()
}

/// Hồi quy tuyến tính có trọng số w = max(0, 1 − |s − l|/h): trả hệ số chặn tại s = l. Thiếu điểm → None;
/// chỉ một độ sâu → trung bình có trọng số.
fn hoi_quy(huu: &[(DVec3, f64)], l: f64, h: f64) -> Option<DVec3> {
    let (mut s0, mut s1, mut s2) = (0.0f64, 0.0f64, 0.0f64);
    let (mut p0, mut p1) = (DVec3::ZERO, DVec3::ZERO);
    for &(p, s) in huu {
        let x = s - l;
        let w = 1.0 - x.abs() / h;
        if w > 0.0 {
            s0 += w;
            s1 += w * x;
            s2 += w * x * x;
            p0 += p * w;
            p1 += p * (w * x);
        }
    }
    if !(s0 > 0.0) {
        return None;
    }
    let det = s0 * s2 - s1 * s1;
    // det/(s0·s2) = 1 − tương quan² ∈ [0, 1]: gần 0 = mọi điểm cùng độ sâu → trung bình.
    if det > 1e-9 * s0 * s2 {
        Some((p0 * s2 - p1 * s1) / det)
    } else {
        Some(p0 / s0)
    }
}

/// `n + 1` điểm trên đường gấp khúc `q`, điểm đầu = q[0], các dây cung liên tiếp bằng nhau, điểm cuối ≈ q cuối
/// (sai số chia đôi ~ độ dài · 2⁻⁶⁰).
pub fn chia_deu(q: &[DVec3], n: usize) -> Vec<DVec3> {
    let tong: f64 = q.windows(2).map(|w| w[0].distance(w[1])).sum();
    if !(tong > 1e-12) {
        return vec![q[0]; n + 1];
    }
    let (mut lo, mut hi) = (0.0f64, tong / n as f64);
    for _ in 0..60 {
        let c = 0.5 * (lo + hi);
        if di_day(q, c, n).1 < tong {
            lo = c;
        } else {
            hi = c;
        }
    }
    // Dùng cận DƯỚI: luôn đủ n + 1 điểm, dây bằng nhau tuyệt đối; điểm cuối sát cuối đường (khi đường
    // không quặp lại; quặp thì chuỗi dừng trước chỗ quặp, đốt vẫn đều).
    let mut p = di_day(q, lo, n).0;
    p.resize(n + 1, *q.last().expect("q khác rỗng"));
    p
}

/// Đi `n` bước dây `c` dọc `q`: trả (các điểm đạt được kể cả điểm đầu, vị trí cung của điểm cuối cùng; hết
/// đường thì cộng thêm (số bước thiếu)·c để hàm tăng đơn điệu theo c).
fn di_day(q: &[DVec3], c: f64, n: usize) -> (Vec<DVec3>, f64) {
    let mut pts = vec![q[0]];
    let (mut seg, mut t0, mut cung_dau) = (0usize, 0.0f64, 0.0f64);
    let mut p = q[0];
    while pts.len() <= n {
        let mut thay = false;
        while seg + 1 < q.len() {
            let (a, b) = (q[seg], q[seg + 1]);
            let ab = b - a;
            let l2 = ab.length_squared();
            // |a + t·ab − p|² = c², lấy nghiệm lớn ≥ t0.
            let ap = a - p;
            let (bb, cc) = (ap.dot(ab), ap.length_squared() - c * c);
            let disc = bb * bb - l2 * cc;
            if l2 > 0.0 && disc >= 0.0 {
                let t = (-bb + disc.sqrt()) / l2;
                if t >= t0 && t <= 1.0 {
                    p = a + ab * t;
                    t0 = t;
                    thay = true;
                    break;
                }
            }
            cung_dau += l2.sqrt();
            seg += 1;
            t0 = 0.0;
        }
        if !thay {
            let thieu = (n + 1 - pts.len()) as f64;
            return (pts, cung_dau + thieu * c);
        }
        pts.push(p);
    }
    let vi_tri = cung_dau + q[seg].distance(p);
    (pts, vi_tri)
}
