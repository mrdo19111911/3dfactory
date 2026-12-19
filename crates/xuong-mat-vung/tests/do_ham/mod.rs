//! Phép đo ĐỘC LẬP cho vùng hàm (không gọi mã dựng vùng): khung cứng của khối răng (3 đỉnh trải rộng → R, t),
//! sai lệch khỏi chuyển động cứng, góc/trục quay, tâm quay trong mặt phẳng vuông góc trục, mép răng cửa theo mảnh
//! nguồn, điểm bản lề tham chiếu Beyron từ mốc tragus (13 mm về phía khoé mắt ngoài).

use glam::{DMat3, DQuat, DVec3};
use xuong_kieu::kieu::Vec3;

/// Biến đổi cứng p ↦ R p + t ước từ 3 đỉnh trải rộng của khối `ds` (trước `a`, sau `b`).
pub struct Cung {
    pub r: DMat3,
    pub t: DVec3,
}

fn khung(p: [DVec3; 3]) -> DMat3 {
    let e1 = (p[1] - p[0]).normalize();
    let e2 = ((p[2] - p[0]) - e1 * (p[2] - p[0]).dot(e1)).normalize();
    DMat3::from_cols(e1, e2, e1.cross(e2))
}

pub fn cung(a: &[Vec3], b: &[Vec3], ds: &[u32]) -> Cung {
    let lay = |v: &[Vec3], i: u32| v[i as usize].as_dvec3();
    let chon = |f: &dyn Fn(Vec3) -> f32| *ds.iter().max_by(|&&x, &&y| f(a[x as usize]).total_cmp(&f(a[y as usize]))).unwrap();
    let k = [chon(&|p| -p.x), chon(&|p| p.x), chon(&|p| p.z)];
    let (fa, fb) = (khung(k.map(|i| lay(a, i))), khung(k.map(|i| lay(b, i))));
    let r = fb * fa.transpose();
    Cung { r, t: lay(b, k[0]) - r * lay(a, k[0]) }
}

impl Cung {
    /// Lệch lớn nhất (m) của khối `ds` khỏi biến đổi cứng này.
    pub fn lech(&self, a: &[Vec3], b: &[Vec3], ds: &[u32]) -> f64 {
        ds.iter().map(|&i| (self.r * a[i as usize].as_dvec3() + self.t - b[i as usize].as_dvec3()).length()).fold(0.0, f64::max)
    }
    /// (trục đơn vị, góc độ).
    pub fn truc_goc(&self) -> (DVec3, f64) {
        let (truc, g) = DQuat::from_mat3(&self.r).to_axis_angle();
        (truc, g.to_degrees())
    }
    /// Tâm quay: điểm c gần `goc` nhất thoả (I − R)c = t trong mặt phẳng ⊥ trục (bình phương nhỏ nhất 2 ẩn).
    pub fn tam_quay(&self, goc: DVec3) -> DVec3 {
        let (n, _) = self.truc_goc();
        let u = n.any_orthonormal_vector();
        let v = n.cross(u);
        let a = DMat3::IDENTITY - self.r;
        let (au, av) = (a * u, a * v);
        let rhs = self.t - a * goc;
        let m = [[au.dot(au), au.dot(av)], [av.dot(au), av.dot(av)]];
        let y = [au.dot(rhs), av.dot(rhs)];
        let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let x0 = (y[0] * m[1][1] - m[0][1] * y[1]) / det;
        let x1 = (m[0][0] * y[1] - m[1][0] * y[0]) / det;
        goc + u * x0 + v * x1
    }
}

/// Mép răng cửa của mảnh: đỉnh |x| < 2 mm, z > z_max − 5 mm; trên = y nhỏ nhất (`thap`), dưới = y lớn nhất. Trả chỉ số.
pub fn mep(dinh: &[Vec3], ds: &[u32], thap: bool) -> u32 {
    let zmax = ds.iter().map(|&i| dinh[i as usize].z).fold(f32::MIN, f32::max);
    let dai = ds.iter().copied().filter(|&i| dinh[i as usize].x.abs() < 0.002 && dinh[i as usize].z > zmax - 0.005);
    let y = |i: &u32| dinh[*i as usize].y;
    if thap { dai.min_by(|a, b| y(a).total_cmp(&y(b))).unwrap() } else { dai.max_by(|a, b| y(a).total_cmp(&y(b))).unwrap() }
}

/// Bản lề tham chiếu (Beyron): mỗi bên tragus + 13 mm theo hướng tới khoé mắt ngoài; trả trung điểm hai bên.
pub fn ban_le_beyron(tragus: [Vec3; 2], khoe_mat: [Vec3; 2]) -> Vec3 {
    let p = |k: usize| tragus[k] + (khoe_mat[k] - tragus[k]).normalize() * 0.013;
    0.5 * (p(0) + p(1))
}

/// Khoảng cách trong mặt phẳng dọc giữa (y, z) — trục quay há là trục x nên x của tâm không xác định.
pub fn kc_yz(a: Vec3, b: Vec3) -> f32 {
    ((a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}
