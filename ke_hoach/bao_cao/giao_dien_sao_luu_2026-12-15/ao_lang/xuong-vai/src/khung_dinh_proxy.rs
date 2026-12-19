//! KHUNG XOAY THEO ĐỈNH PROXY (vòng cuối 2026-12-14, B1 — "embedded deformation", Sumner 2007).
//! `ap_proxy` dựng đỉnh hiển thị = điểm trên tam giác proxy + cao·normalize(Σ b·pt) + lệch trong khung RIÊNG của
//! tam giác bám. Ở nếp proxy gập kín, Σ b·pt ≈ 0 (hướng nhảy loạn) và hai đỉnh kề bám hai tam giác xoay khác nhau
//! thì văng xa nhau. Ở đây mỗi ĐỈNH proxy v có một phép quay R_v = phần quay của ma trận khớp vòng-1
//!   A_v = Σ_{u kề v} (x_u − x_v)(X_u − X_v)ᵀ + Σ_{t ∋ v} n_t·N_tᵀ·|C_t|   (X, N, C = nghỉ; n, c = hiện tại)
//! (số hạng pháp tuyến giữ A hạng đủ khi vòng-1 phẳng). Phần quay lấy bằng phép lặp quaternion của Müller 2016
//! ("A Robust Method to Extract the Rotational Part of Deformations"): f64, ≤ `VONG_XOAY` vòng, khởi động ấm từ
//! R khung trước (`nho`) — khớp suy biến (A ≈ 0) giữ nguyên R khung trước. Đỉnh hiển thị
//!   p = Σ b_k·x_k + Σ b_k·R_k·o,   o = p_nghỉ − Σ b_k·X_k (toàn bộ phần dư nghỉ, hệ thế giới)
//! → hai đỉnh kề luôn liền nhau (R thay đổi liên tục theo đỉnh proxy). Ở tư thế nghỉ A đối xứng → R = I đúng
//! từng bit → dựng lại y hệt `ap_proxy` nghỉ. Tất định (thứ tự chỉ số cố định, số vòng có trần).

use crate::kieu::{Proxy, Vec3};
use crate::proxy::ap_proxy;
use xuong_kieu::kieu::{DMat3, DQuat, DVec3};

/// Số vòng tối đa của phép lặp quay (Müller 2016) mỗi đỉnh proxy mỗi khung.
pub const VONG_XOAY: u32 = 24;

/// Dữ liệu dựng một lần ở tư thế nghỉ của proxy.
#[derive(Clone, Debug, Default)]
pub struct KhungDinh {
    /// CSR đỉnh proxy → đỉnh kề (theo cạnh tam giác, tăng dần, không trùng).
    ke_ct: Vec<u32>,
    ke: Vec<u32>,
    /// CSR đỉnh proxy → tam giác chứa nó.
    tam_ct: Vec<u32>,
    tam: Vec<u32>,
    /// Đỉnh proxy nghỉ.
    nghi: Vec<Vec3>,
    /// Phần dư nghỉ mỗi đỉnh hiển thị (hệ thế giới; rỗng khi proxy = chính lưới).
    o: Vec<Vec3>,
}

fn csr(n: usize, cap: impl Iterator<Item = (u32, u32)> + Clone) -> (Vec<u32>, Vec<u32>) {
    let mut ct = vec![0u32; n + 1];
    cap.clone().for_each(|(a, _)| ct[a as usize + 1] += 1);
    for i in 0..n {
        ct[i + 1] += ct[i];
    }
    let mut ghi = ct.clone();
    let mut ds = vec![0u32; ct[n] as usize];
    for (a, b) in cap {
        ds[ghi[a as usize] as usize] = b;
        ghi[a as usize] += 1;
    }
    (ct, ds)
}

/// Phần quay của `a` (Müller 2016), khởi động ấm từ `q`.
fn phan_quay(a: &DMat3, q: &mut DQuat) {
    let co = [a.x_axis, a.y_axis, a.z_axis];
    let thang = (co[0].length_squared() + co[1].length_squared() + co[2].length_squared()).sqrt();
    if !(thang > 0.0) || !thang.is_finite() {
        return;
    }
    for _ in 0..VONG_XOAY {
        let r = DMat3::from_quat(*q);
        let rc = [r.x_axis, r.y_axis, r.z_axis];
        let tu: DVec3 = (0..3).map(|k| rc[k].cross(co[k])).fold(DVec3::ZERO, |s, v| s + v);
        let mau: f64 = (0..3).map(|k| rc[k].dot(co[k])).sum::<f64>().abs() + 1e-9 * thang;
        let w = tu / mau;
        let g = w.length();
        if !(g > 1e-12) {
            break;
        }
        *q = (DQuat::from_axis_angle(w / g, g) * *q).normalize();
    }
}

fn d(v: Vec3) -> DVec3 {
    v.as_dvec3()
}

impl KhungDinh {
    /// Dựng từ proxy (tư thế nghỉ = `p.dinh`).
    pub fn moi(p: &Proxy) -> KhungDinh {
        let n = p.dinh.len();
        let mut canh: Vec<(u32, u32)> = p.tam.iter().flat_map(|t| (0..3).flat_map(move |k| [(t[k], t[(k + 1) % 3]), (t[(k + 1) % 3], t[k])])).collect();
        (canh.sort_unstable(), canh.dedup());
        let (ke_ct, ke) = csr(n, canh.iter().copied());
        let (tam_ct, tam) = csr(n, p.tam.iter().enumerate().flat_map(|(ti, t)| t.map(|v| (v, ti as u32))));
        let o = if p.bam_dep.tam_than.is_empty() {
            Vec::new()
        } else {
            let dep = ap_proxy(p, &p.dinh);
            dep.iter().enumerate().map(|(i, &q)| q - diem_tam(p, &p.dinh, i)).collect()
        };
        KhungDinh { ke_ct, ke, tam_ct, tam, nghi: p.dinh.clone(), o }
    }

    /// Đỉnh hiển thị từ đỉnh proxy hiện tại `dinh_proxy` (cùng proxy lúc dựng). `nho` = R mỗi đỉnh proxy khung
    /// trước (sai độ dài → bắt đầu từ I), được cập nhật. Kết quả ghi vào `ra`.
    pub fn ap(&self, p: &Proxy, dinh_proxy: &[Vec3], nho: &mut Vec<[[f32; 3]; 3]>, ra: &mut Vec<Vec3>) {
        assert_eq!(dinh_proxy.len(), self.nghi.len(), "KhungDinh::ap: số đỉnh proxy khác lúc dựng");
        ra.clear();
        if self.o.is_empty() {
            ra.extend_from_slice(dinh_proxy);
            return;
        }
        let n = dinh_proxy.len();
        if nho.len() != n {
            nho.clear();
            nho.resize(n, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        }
        let (x, xn) = (dinh_proxy, &self.nghi);
        let mut rot = Vec::with_capacity(n);
        for v in 0..n {
            let mut a = DMat3::ZERO;
            for &u in &self.ke[self.ke_ct[v] as usize..self.ke_ct[v + 1] as usize] {
                let (e, e0) = (d(x[u as usize] - x[v]), d(xn[u as usize] - xn[v]));
                a += DMat3::from_cols(e * e0.x, e * e0.y, e * e0.z);
            }
            for &ti in &self.tam[self.tam_ct[v] as usize..self.tam_ct[v + 1] as usize] {
                let [i, j, k] = p.tam[ti as usize].map(|q| q as usize);
                let c = d(x[j] - x[i]).cross(d(x[k] - x[i]));
                let c0 = d(xn[j] - xn[i]).cross(d(xn[k] - xn[i]));
                let (l, l0) = (c.length(), c0.length());
                if l > 0.0 && l0 > 0.0 {
                    let (nn, n0) = (c / l, c0 / l0);
                    a += DMat3::from_cols(nn * (n0.x * l0), nn * (n0.y * l0), nn * (n0.z * l0));
                }
            }
            let m = nho[v];
            let r0 = DMat3::from_cols_array_2d(&m.map(|c| c.map(|s| s as f64)));
            let mut q = DQuat::from_mat3(&r0).normalize();
            phan_quay(&a, &mut q);
            let r = DMat3::from_quat(q);
            nho[v] = r.to_cols_array_2d().map(|c| c.map(|s| s as f32));
            rot.push(r);
        }
        let ax = &p.bam_dep;
        ra.extend((0..self.o.len()).map(|i| {
            let t = p.tam[ax.tam_than[i] as usize].map(|k| k as usize);
            let b = ax.bary[i];
            let o = d(self.o[i]);
            let w = [b.x as f64, b.y as f64, b.z as f64];
            let lech: DVec3 = (0..3).map(|k| (rot[t[k]] * o) * w[k]).fold(DVec3::ZERO, |s, v| s + v);
            diem_tam(p, x, i) + lech.as_vec3()
        }));
    }
}

/// Σ b_k·x_k của đỉnh hiển thị `i` trên tam giác bám.
fn diem_tam(p: &Proxy, x: &[Vec3], i: usize) -> Vec3 {
    let t = p.tam[p.bam_dep.tam_than[i] as usize].map(|k| x[k as usize]);
    let b = p.bam_dep.bary[i];
    b.x * t[0] + b.y * t[1] + b.z * t[2]
}
