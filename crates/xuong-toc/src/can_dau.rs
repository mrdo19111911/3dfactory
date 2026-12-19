//! Căn TINH tóc vào đầu THẬT của thân (TOC-3.1), sau căn thô theo hộp đầu (`nguon_toc::can_theo_hop_dau`).
//!
//! Chỉ phép ĐỒNG DẠNG (tỉ lệ đều + xoay + dời): kiểu tóc không méo. Tối thiểu hoá bằng Levenberg–Marquardt
//! (Gauss–Newton, tuyến tính hoá điểm-tới-mặt-phẳng như ICP) trên trường kc có dấu `f` của thân:
//!   E = Σ_mốc ρ(f(Sp) − khe) + λ · Σ_mọi đỉnh ½·max(0, bien − f(Sp))²
//! - mốc = điểm mặt trong của mũ tóc (`hop_dau::chi_so_mat_trong`, lưới ô mịn) → ICP MỘT PHÍA kéo lớp chân
//!   tóc về da đầu (hở `khe`); ρ Cauchy thang `tau` → mốc lơ lửng (mái trước trán, ô hở) gần như không kéo.
//! - tiên nghiệm xoay ½·w_xoay·(r·|Ω|)² (r = bán kính đầu): đầu gần tròn xoay gần như tự do quanh trục
//!   đứng → không có nó thì xoay trôi tới chặn; có nó thì chỉ xoay khi cần.
//! - số hạng phạt thâm nhập đẩy phần tóc nằm trong da ra ngoài (≥ `bien`). Không có số hạng mốc thì phóng to
//!   tóc là thoát — mốc giữ tóc ôm đầu.
//! Chi phí: mỗi lần đánh giá chỉ đo lại đỉnh CÓ THỂ góp: cận Lipschitz |f(q') − f(q)| ≤ |q' − q| → đỉnh
//! không là mốc có (kc đã đo − độ dời từ lần đo) ≥ bien chắc chắn góp 0 → giữ số cũ. Truy vấn f qua
//! `TruongKc` (KcHop/KcLuoi: cây tăng tốc), không vét cạn. Tất định: tổng f64 theo thứ tự chỉ số, một luồng.
//! kc NaN: không vào tổng, ĐẾM ở `khong_huu_han` (không che).

use crate::hop_dau::{cau_trong_toc, chi_so_mat_trong};
use crate::kieu::{LuoiToc, Mat4, Quat, TruongKc, Vec3};
use crate::tuong_tu::giai_lm as giai;
pub use crate::kieu_can::{KetQuaCan, ThamSoCan};
use xuong_kieu::kieu::{DQuat, DVec3};

/// Phép đồng dạng x ↦ s·q·x + t (f64).
#[derive(Clone, Copy, Debug)]
struct DongDang {
    s: f64,
    q: DQuat,
    t: DVec3,
}

impl DongDang {
    fn ap(&self, p: DVec3) -> DVec3 {
        self.q * p * self.s + self.t
    }
    /// Thêm bước x = (ω, d, σ) quanh tâm c: y ↦ e^σ·R(ω)·(y − c) + c + d.
    fn buoc(&self, x: &[f64; 7], c: DVec3) -> DongDang {
        let r = DQuat::from_scaled_axis(DVec3::new(x[0], x[1], x[2]));
        let e = x[6].exp();
        DongDang { s: e * self.s, q: (r * self.q).normalize(), t: r * (self.t - c) * e + c + DVec3::new(x[3], x[4], x[5]) }
    }
}

/// Bộ nhớ đo: vị trí lúc đo, kc, pháp tuyến (mỗi đỉnh).
#[derive(Clone)]
struct Do {
    q: Vec<DVec3>,
    f: Vec<f64>,
    n: Vec<DVec3>,
}

struct Bai<'a> {
    p: Vec<DVec3>,
    moc: Vec<bool>,
    da: &'a dyn TruongKc,
    ts: ThamSoCan,
    /// Hệ số tiên nghiệm xoay = w_xoay · r²(đầu): ½·k·|Ω|² ≈ w_xoay mốc bị dời một cung r·|Ω|.
    k_xoay: f64,
}

/// Véc-tơ xoay (trục × góc, góc ≤ π) của phép đồng dạng.
fn xoay(bd: &DongDang) -> DVec3 {
    let q = if bd.q.w < 0.0 { -bd.q } else { bd.q };
    q.to_scaled_axis()
}

impl Bai<'_> {
    /// Đo lại (theo cận Lipschitz) tại `bd`; trả (bộ đo mới, E, số truy vấn, số NaN).
    fn danh_gia(&self, bd: &DongDang, cu: &Do) -> (Do, f64, u64, usize) {
        let (mut moi, mut e, mut so, mut nan) = (cu.clone(), 0.0f64, 0u64, 0usize);
        let (khe, bien, tau) = (self.ts.khe as f64, self.ts.bien as f64, self.ts.tau as f64);
        for (i, &p) in self.p.iter().enumerate() {
            let x = bd.ap(p);
            if !x.is_finite() {
                nan += 1;
                continue;
            }
            if !self.moc[i] && cu.f[i] - (x - cu.q[i]).length() >= bien {
                continue;
            }
            let (d, n) = self.da.kc(x.as_vec3());
            so += 1;
            (moi.q[i], moi.f[i], moi.n[i]) = (x, d as f64, n.as_dvec3());
            if d.is_nan() || !n.is_finite() {
                nan += 1;
                continue;
            }
            if self.moc[i] {
                let r = d as f64 - khe;
                e += 0.5 * tau * tau * (1.0 + (r / tau).powi(2)).ln();
            }
            if (d as f64) < bien {
                e += 0.5 * self.ts.lambda * (bien - d as f64).powi(2);
            }
        }
        let w = xoay(bd);
        (moi, e + 0.5 * self.k_xoay * w.length_squared(), so, nan)
    }

    /// Hệ chuẩn H (7×7) | −g của bước Gauss–Newton tại bộ đo `d` quanh tâm c.
    fn he(&self, d: &Do, c: DVec3, bd: &DongDang) -> [[f64; 8]; 7] {
        let mut a = [[0.0f64; 8]; 7];
        let (khe, bien, tau) = (self.ts.khe as f64, self.ts.bien as f64, self.ts.tau as f64);
        let mut cong = |x: DVec3, n: DVec3, r: f64, w: f64| {
            let u = x - c;
            let m = u.cross(n);
            let j = [m.x, m.y, m.z, n.x, n.y, n.z, n.dot(u)];
            for i in 0..7 {
                for k in 0..7 {
                    a[i][k] += w * j[i] * j[k];
                }
                a[i][7] -= w * j[i] * r;
            }
        };
        for i in 0..self.p.len() {
            let (f, n) = (d.f[i], d.n[i]);
            if f.is_nan() || !n.is_finite() {
                continue;
            }
            if self.moc[i] {
                let r = f - khe;
                cong(d.q[i], n, r, 1.0 / (1.0 + (r / tau).powi(2)));
            }
            if f < bien {
                cong(d.q[i], n, f - bien, self.ts.lambda);
            }
        }
        // Tiên nghiệm xoay: Jacobian theo ω ≈ I (xoay nhỏ).
        let w = xoay(bd).to_array();
        for i in 0..3 {
            a[i][i] += self.k_xoay;
            a[i][7] -= self.k_xoay * w[i];
        }
        a
    }
}

/// Căn tinh `dinh` (đã căn thô) vào trường kc `da` của thân. Không mốc nào → đơn vị.
pub fn can_tinh(t: &LuoiToc, da: &dyn TruongKc, ts: &ThamSoCan) -> KetQuaCan {
    let p: Vec<DVec3> = t.dinh.iter().map(|v| v.as_dvec3()).collect();
    let (c0, r0) = cau_trong_toc(t);
    let huu: Vec<DVec3> = p.iter().map(|v| if v.is_finite() { *v } else { DVec3::splat(f64::INFINITY) }).collect();
    let ds_moc = chi_so_mat_trong(&huu, c0.as_dvec3(), r0 as f64, ts.vanh, ts.kinh);
    let mut moc = vec![false; p.len()];
    ds_moc.iter().for_each(|&i| moc[i] = true);
    let mut kq = KetQuaCan { ma_tran: Mat4::IDENTITY, ti_le: 1.0, so_moc: ds_moc.len(), ..Default::default() };
    if ds_moc.is_empty() {
        return kq;
    }
    let bai = Bai { p, moc, da, ts: *ts, k_xoay: ts.w_xoay * (r0 as f64).powi(2) };
    let rong = Do { q: bai.p.clone(), f: vec![f64::NEG_INFINITY; bai.p.len()], n: vec![DVec3::ZERO; bai.p.len()] };
    let mut bd = DongDang { s: 1.0, q: DQuat::IDENTITY, t: DVec3::ZERO };
    let (mut d, mut e, so, nan) = bai.danh_gia(&bd, &rong);
    (kq.so_do, kq.e_dau, kq.khong_huu_han) = (so, e, nan);
    let tam_moc = |b: &DongDang| ds_moc.iter().map(|&i| b.ap(bai.p[i])).sum::<DVec3>() / ds_moc.len() as f64;
    let mut mu = 1e-4f64;
    for vong in 0..ts.so_vong {
        let c = tam_moc(&bd);
        let he = bai.he(&d, c, &bd);
        let (mut nhan, mut nho) = (false, false);
        for _ in 0..12 {
            let Some(x) = giai(he, mu) else { mu *= 10.0; continue };
            let bd2 = bd.buoc(&x, c);
            let goc = 2.0 * bd2.q.w.abs().min(1.0).acos();
            if goc > ts.xoay_max as f64 || bd2.s.ln().abs() > (ts.ti_le_max as f64).ln() {
                mu *= 10.0;
                continue;
            }
            let (d2, e2, so, nan) = bai.danh_gia(&bd2, &d);
            kq.so_do += so;
            if e2 < e {
                (bd, d, e, kq.khong_huu_han, nhan) = (bd2, d2, e2, nan, true);
                mu = (mu * 0.3).max(1e-9);
                nho = x.iter().map(|v| v * v).sum::<f64>() < 1e-14;
                break;
            }
            mu *= 10.0;
        }
        kq.so_vong = vong + 1;
        if !nhan || nho {
            break;
        }
    }
    kq.e_cuoi = e;
    kq.ti_le = bd.s as f32;
    kq.goc_xoay = (2.0 * bd.q.w.abs().min(1.0).acos()) as f32;
    let dong = DongDang { s: 1.0, q: DQuat::IDENTITY, t: DVec3::ZERO };
    kq.doi = (tam_moc(&bd) - tam_moc(&dong)).length() as f32;
    let q = Quat::from_xyzw(bd.q.x as f32, bd.q.y as f32, bd.q.z as f32, bd.q.w as f32);
    kq.ma_tran = Mat4::from_scale_rotation_translation(Vec3::splat(bd.s as f32), q, bd.t.as_vec3());
    kq
}
