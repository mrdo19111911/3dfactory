//! Bộ giải Levenberg–Marquardt: tìm (dời t, xoay R) mỗi xương chọn sao cho LBS của lưới nghỉ khớp đích L3.
//!
//! Ẩn mỗi xương: t (3) và φ = cánh_tay × trục-góc (3). Nhiễu xoay bên trái R ← exp(δ) R nên cột Jacobian của đỉnh p
//! với xương a (trọng số w, q = R(p − đầu)): ∂/∂t = w I, ∂/∂δ_c = w (e_c × q) / cánh_tay. Mỗi đỉnh chỉ nghe ≤ 8 xương
//! nên JᵀJ được cộng theo khối: O(N·(6k)²) mỗi vòng (N đỉnh dư, k ảnh hưởng), rồi Cholesky dày O((6B)³/3).
//! Sau lần giải đầu, vài lần nâng nặng kiểu Lawson (minimax) hạ đỉnh lệch lớn nhất, giữ nghiệm tốt nhất theo đích.
//! Điều hoà Tikhonov μ|x|² (μ tỉ lệ vết JᵀJ) giữ xương ít ảnh hưởng không bay; hãm LM λ·diag tránh bước quá dài.

use crate::bai_khop::{Bai, TuThe};
use crate::cholesky::giai_cholesky;
use crate::kieu::{LoiMat, TuyChonKhop};
use glam::{DQuat, DVec3};

/// Hệ chuẩn tắc JᵀJ (tam giác dưới, m × m) và Jᵀe tại tư thế `tt`.
fn lap_he(bai: &Bai, tt: &TuThe, canh_tay: f64) -> (Vec<f64>, Vec<f64>) {
    let m = 6 * bai.xuong.len();
    let (mut a, mut g) = (vec![0.0; m * m], vec![0.0; m]);
    let (mut cot, mut chi) = (Vec::<DVec3>::with_capacity(48), Vec::<usize>::with_capacity(48));
    for k in 0..bai.so_dinh() {
        let (dau, cuoi) = (bai.con_tro[k], bai.con_tro[k + 1]);
        if dau == cuoi {
            continue;
        }
        cot.clear();
        chi.clear();
        for j in dau..cuoi {
            let (o, w) = (bai.o[j], bai.w[j]);
            let q = tt.r[o] * (bai.p[k] - bai.dau[o]) * (w / canh_tay);
            cot.extend([DVec3::X * w, DVec3::Y * w, DVec3::Z * w]);
            cot.extend([DVec3::new(0.0, -q.z, q.y), DVec3::new(q.z, 0.0, -q.x), DVec3::new(-q.y, q.x, 0.0)]);
            chi.extend((0..6).map(|c| 6 * o + c));
        }
        let (e, nang) = (bai.dat(k, tt) - bai.dich[k], bai.nang[k]);
        for u in 0..cot.len() {
            g[chi[u]] += nang * cot[u].dot(e);
            for v in 0..=u {
                let (r, c) = if chi[u] >= chi[v] { (chi[u], chi[v]) } else { (chi[v], chi[u]) };
                a[r * m + c] += nang * cot[u].dot(cot[v]);
            }
        }
    }
    (a, g)
}

/// Véc-tơ ẩn hiện tại x = (t, cánh_tay × trục-góc) theo ô.
fn tham_so(tt: &TuThe, canh_tay: f64) -> Vec<f64> {
    tt.t.iter().zip(&tt.r).flat_map(|(t, r)| {
        let phi = r.to_scaled_axis() * canh_tay;
        [t.x, t.y, t.z, phi.x, phi.y, phi.z]
    }).collect()
}

/// Áp bước `buoc` (6 số mỗi ô) lên `tt`.
fn cap_nhat(tt: &TuThe, buoc: &[f64], canh_tay: f64) -> TuThe {
    let mut moi = tt.clone();
    for (o, b) in buoc.chunks_exact(6).enumerate() {
        moi.t[o] += DVec3::new(b[0], b[1], b[2]);
        let dq = DQuat::from_scaled_axis(DVec3::new(b[3], b[4], b[5]) / canh_tay);
        moi.r[o] = (dq * moi.r[o]).normalize();
    }
    moi
}

/// Chi phí có điều hoà: Σ|e|² + μ|x|².
fn chi_phi(bai: &Bai, tt: &TuThe, mu: f64, canh_tay: f64) -> f64 {
    bai.chi_phi(tt) + mu * tham_so(tt, canh_tay).iter().map(|x| x * x).sum::<f64>()
}

/// Giải bài (bình phương tối thiểu có hệ số nặng) từ tư thế `tt`; trả tư thế và số vòng đã chạy.
fn giai_tu(bai: &Bai, tc: &TuyChonKhop, mut tt: TuThe, so_vong: usize) -> Result<(TuThe, usize), LoiMat> {
    let (so_o, l) = (bai.xuong.len(), tc.canh_tay);
    let m = 6 * so_o;
    if so_o == 0 {
        return Ok((tt, 0));
    }
    if !(l > 0.0 && tc.dieu_hoa >= 0.0) {
        return Err(LoiMat::Khac(format!("tuỳ chọn khớp sai: cánh tay {l}, điều hoà {}", tc.dieu_hoa)));
    }
    let (mut mu, mut lam, mut cu, mut vong) = (None::<f64>, 1e-4f64, f64::INFINITY, 0);
    while vong < so_vong {
        vong += 1;
        let (mut a, mut g) = lap_he(bai, &tt, l);
        let vet = (0..m).map(|k| a[k * m + k]).sum::<f64>() / m as f64;
        let mu = *mu.get_or_insert(tc.dieu_hoa * vet.max(1e-30));
        if !cu.is_finite() {
            cu = chi_phi(bai, &tt, mu, l);
        }
        for (k, x) in tham_so(&tt, l).iter().enumerate() {
            g[k] += mu * x;
            a[k * m + k] += mu;
        }
        let mut nhan = None;
        for _ in 0..12 {
            let mut a2 = a.clone();
            (0..m).for_each(|k| a2[k * m + k] += lam * a[k * m + k] + 1e-30);
            let mut buoc: Vec<f64> = g.iter().map(|x| -x).collect();
            giai_cholesky(&mut a2, m, &mut buoc)?;
            let moi = cap_nhat(&tt, &buoc, l);
            let c = chi_phi(bai, &moi, mu, l);
            if c < cu {
                lam = (lam / 3.0).max(1e-9);
                nhan = Some((moi, c));
                break;
            }
            lam *= 4.0;
        }
        let Some((moi, c)) = nhan else { break };
        let giam = cu - c;
        (tt, cu) = (moi, c);
        if giam <= tc.dung_tuong_doi * cu + 1e-24 {
            break;
        }
    }
    Ok((tt, vong))
}

/// Điểm của một nghiệm so với đích: max(RMS / đích RMS, max / đích max) — nhỏ hơn là tốt hơn. Chỉ tính đỉnh CHỈNH
/// ĐƯỢC (nghe ít nhất một xương chọn): đỉnh không nghe xương nào có lệch hằng (vd lưới răng có delta L3 không cứng
/// mà xương răng khoá) — nếu tính, max hằng ấy lấn mọi nghiệm và các lần minimax không bao giờ được chọn.
fn diem(bai: &Bai, tt: &TuThe, tc: &TuyChonKhop) -> f64 {
    let s = bai.sai_so_chinh_duoc(tt);
    (s.rms as f64 / tc.rms_dich_mm).max(s.max as f64 / tc.max_dich_mm)
}

/// Giải bài rồi `tc.so_lan_minimax` lần nâng nặng kiểu Lawson (nặng ← nặng × lệch / lệch trung bình, sàn 1e-3) để
/// kéo đỉnh lệch nhiều nhất xuống; giữ nghiệm có `diem` nhỏ nhất. Mỗi lần khởi động từ nghiệm trước.
pub(crate) fn giai(bai: &mut Bai, tc: &TuyChonKhop) -> Result<(TuThe, usize), LoiMat> {
    if !(tc.rms_dich_mm > 0.0 && tc.max_dich_mm > 0.0) {
        return Err(LoiMat::Khac(format!("đích khớp sai: RMS {} mm, max {} mm", tc.rms_dich_mm, tc.max_dich_mm)));
    }
    let (mut tt, mut vong) = giai_tu(bai, tc, TuThe::don_vi(bai.xuong.len()), tc.so_vong)?;
    let (mut tot, mut diem_tot) = (tt.clone(), diem(bai, &tt, tc));
    for _ in 0..tc.so_lan_minimax {
        let e = bai.lech(&tt);
        let tb = e.iter().zip(&bai.nang).map(|(e, w)| e * w).sum::<f64>() / bai.nang.iter().sum::<f64>().max(1e-30);
        if tb <= 0.0 {
            break;
        }
        bai.nang.iter_mut().zip(&e).for_each(|(w, e)| *w = (*w * e / tb).max(1e-3));
        let (moi, v) = giai_tu(bai, tc, tt, tc.so_vong_minimax)?;
        vong += v;
        tt = moi;
        let d = diem(bai, &tt, tc);
        if d < diem_tot {
            (tot, diem_tot) = (tt.clone(), d);
        }
    }
    Ok((tot, vong))
}
