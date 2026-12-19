//! Cập nhật đỉnh k từ đỉnh i vừa chốt (MAT-2.1). Ba cách, lấy nhỏ nhất:
//! 1. theo cạnh i → k;
//! 2. qua tam giác (i, m, k) với m đã chốt: nguồn ảo S cách i đúng d_i, cách m đúng d_m (mở phẳng);
//! 3. khi góc tại k của tam giác (i, m, k) tù / gần vuông, mở phẳng thêm các tam giác của quạt quanh i bên kia
//!    cạnh im (kiểu Kimmel–Sethian): thử cặp (i, z) và cặp cạnh ngoài (y, z) của dải đã mở, miễn đường S → k
//!    đi xuyên mọi cạnh trong dải; đỉnh dải được dùng cả khi chưa chốt nhưng đã có giá trị. Thiếu bước này,
//!    góc tù làm k chốt trước m và chỉ còn cập nhật theo cạnh (cube-sphere chéo cùng chiều thừa tới 11,5 %).
//! Mỗi lần lan chỉ có một nguồn (đa nguồn lan riêng rồi lấy min, xem `trac_dia`), nên mọi cặp cùng nguồn.

use crate::kieu::{Ke, Vec3};
use crate::trac_dia_cap::{thu_cap, Diem, Khung};
use crate::trac_dia_trang::TrangThai;
use glam::{DVec2, DVec3};

/// Số tam giác tối đa được mở thêm quanh i.
pub const SO_MO_TOI_DA: usize = 8;
/// Mở quạt khi cos góc tại k < giá trị này (góc > ~80°: gần vuông cũng mở vì k dễ chốt trước m).
pub const COS_GOC_MO: f64 = 0.17;
/// Bỏ tam giác (i, m, k) khi m nằm khác phía ik so với nguồn quá mức này (cos; dư cho hướng lưu xấp xỉ).
pub const COS_KHAC_PHIA: f64 = 0.5;

/// Giá trị tốt nhất (khoảng cách, hướng lan) cho k từ i đã chốt. `n`: số đỉnh hợp lệ.
pub fn cap_nhat(dinh: &[Vec3], ke: &Ke, tt: &TrangThai, n: usize, i: usize, k: usize) -> (f64, Vec3) {
    let (pi, pk) = (dinh[i].as_dvec3(), dinh[k].as_dvec3());
    let canh = pk - pi;
    let lk = canh.length();
    let mut tot = (tt.kc[i] + lk, (canh / lk.max(1e-300)).as_vec3());
    if !(lk > 1e-12) {
        return tot;
    }
    let ex = canh / lk;
    // Phần vuông góc với ik của hướng từ i ngược về nguồn: tam giác nằm hẳn phía bên kia ik so với nguồn
    // không thể cho cặp hợp lệ (đoạn S → k không sang được phía đó) nên bỏ qua, đỡ nửa số lần mở phẳng.
    let g = tt.huong[i].as_dvec3();
    let ve_nguon = ex * g.dot(ex) - g;
    let hang_i = ke.hang(i);
    for &m in ke.hang(k) {
        let mu = m as usize;
        if mu == i || mu >= n || !hang_i.contains(&m) {
            continue;
        }
        let w = dinh[mu].as_dvec3() - pi;
        if !tt.xong[mu] && !goc_rong(-canh, w - canh) {
            continue; // m chưa chốt, góc tại k nhọn: m sẽ chốt trước k và cập nhật lại k.
        }
        let vy = w - ex * w.dot(ex);
        let h = vy.length();
        if !(h > 1e-12 * lk) || vy.dot(ve_nguon) < -COS_KHAC_PHIA * h * ve_nguon.length() {
            continue;
        }
        let kh = Khung { o: pi, ex, ey: vy / h, k2: DVec2::new(lk, 0.0) };
        quat(dinh, ke, tt, n, &kh, [i, k], Diem { c: mu, p: DVec2::new(w.dot(ex), h) }, &mut tot);
    }
    tot
}

/// Thử tam giác (i, m, k); nếu góc tại k lớn thì mở tiếp quạt quanh i tới khi gặp cặp hợp lệ.
/// `canh[0]` dành cho cạnh ngoài (y, z); `canh[1..]` là các tia i → đỉnh quạt đã mở.
#[allow(clippy::too_many_arguments)]
fn quat(dinh: &[Vec3], ke: &Ke, tt: &TrangThai, n: usize, kh: &Khung, [i, k]: [usize; 2], m: Diem, tot: &mut (f64, Vec3)) {
    let goc_i = Diem { c: i, p: DVec2::ZERO };
    let mut canh = [(DVec2::ZERO, DVec2::ZERO); SO_MO_TOI_DA + 2];
    canh[1] = (DVec2::ZERO, m.p);
    if thu_cap(tt, false, kh, goc_i, m, kh.k2, &canh[1..2], tot) || !goc_rong((-kh.k2).extend(0.0), (m.p - kh.k2).extend(0.0)) {
        return;
    }
    // Hướng từ i ngược về nguồn (theo hướng lan đã lưu ở i): chỉ mở quạt khi nguồn nằm trong cung (tia i→m, π)
    // phía m; đi quạt tới khi vượt hướng đó thêm một tam giác. Không có chặn này, quạt mở hết 8 tam giác mỗi
    // lần cặp (i, m) không hợp lệ vì đường tới k đi phía bên kia — tốn gấp đôi thời gian.
    let g = tt.huong[i].as_dvec3();
    let ve_nguon = -DVec2::new(g.dot(kh.ex), g.dot(kh.ey));
    if ve_nguon == DVec2::ZERO || ve_nguon.y <= 0.0 || m.p.perp_dot(ve_nguon) <= 0.0 {
        return;
    }
    let (mut truoc, mut y, mut qua_nguon) = (k, m, false);
    for so in 2..SO_MO_TOI_DA + 2 {
        if qua_nguon {
            return;
        }
        let hang_i = ke.hang(i);
        let Some(zc) = ke.hang(y.c).iter().map(|&z| z as usize).find(|&z| z != truoc && z != i && z != k && z < n && hang_i.contains(&(z as u32))) else {
            return;
        };
        let Some(z) = mo_phang(dinh, i, y, zc) else { return };
        canh[0] = (y.p, z.p);
        let thay_ngoai = thu_cap(tt, true, kh, y, z, DVec2::ZERO, &canh[..so], tot);
        canh[so] = (DVec2::ZERO, z.p);
        if thay_ngoai | thu_cap(tt, true, kh, goc_i, z, y.p, &canh[1..=so], tot) {
            return;
        }
        (truoc, y, qua_nguon) = (y.c, z, z.p.perp_dot(ve_nguon) < 0.0);
    }
}

/// Góc giữa hai véc-tơ (từ k tới i và tới m) đủ lớn để phải mở quạt.
fn goc_rong(a: DVec3, b: DVec3) -> bool {
    a.dot(b) < COS_GOC_MO * (a.length_squared() * b.length_squared()).sqrt()
}

/// Đặt z (kề i và y) vào mặt phẳng mở, phía ngược chiều kim đồng hồ của tia i → y; `None` nếu quạt đã
/// quay quá nửa vòng (đường thẳng không còn đi trong dải) hoặc suy biến.
fn mo_phang(dinh: &[Vec3], i: usize, y: Diem, zc: usize) -> Option<Diem> {
    let pz = dinh[zc].as_dvec3();
    let r1 = (pz - dinh[i].as_dvec3()).length();
    let r2 = (pz - dinh[y.c].as_dvec3()).length();
    let ly = y.p.length();
    if !(ly > 1e-12) {
        return None;
    }
    let u = y.p / ly;
    let x = (r1 * r1 - r2 * r2 + ly * ly) / (2.0 * ly);
    let h = (r1 * r1 - x * x).max(0.0).sqrt();
    let p = u * x + u.perp() * h;
    (p.y > 0.0 && h > 1e-12 * ly).then_some(Diem { c: zc, p })
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mo_phang_quat() {
        // i = gốc, y = (1, 0, 0), z = (0, 1, 0) → z' nằm phía ngược chiều kim đồng hồ, cách i 1, cách y √2.
        let dinh = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let z = mo_phang(&dinh, 0, Diem { c: 1, p: DVec2::X }, 2).map(|d| d.p).unwrap_or_default();
        assert!((z - DVec2::Y).length() < 1e-9, "{z}");
        // Quạt quay quá nửa vòng: dừng.
        assert!(mo_phang(&dinh, 0, Diem { c: 1, p: DVec2::new(-1.0, 1e-3) }, 2).is_none());
    }
}
