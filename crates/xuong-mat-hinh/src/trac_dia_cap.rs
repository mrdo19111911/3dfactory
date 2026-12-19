//! Thử một cặp đỉnh (a, b) trong mặt phẳng đã mở (MAT-2.1): nguồn ảo S cách a đúng d_a, cách b đúng d_b,
//! nằm phía ngoài dải; nhận nếu đoạn S → k đi xuyên ab và mọi cạnh của dải, S khớp hướng lan đã lưu ở a, b,
//! và mặt sóng qua a, b không chụm lại (lõm). Tính bằng f64 để tránh triệt tiêu khi d lớn so với cạnh.

use crate::kieu::Vec3;
use crate::trac_dia_trang::TrangThai;
use glam::{DVec2, DVec3};

/// cos góc lệch tối đa giữa hướng lan đã lưu ở một đỉnh và hướng S → đỉnh (chặt hơn bản cũ 0,5 ở
/// `trac_dia_mo`: chặn ghép hai mặt sóng khác hướng).
pub const COS_LECH_TOI_DA: f64 = 0.85;
/// Hướng lan ở a và b chụm vào nhau hơn mức này (theo độ dài ab) thì bỏ cặp: mặt sóng lõm (sát điểm đối
/// cực / tiêu điểm) làm mô hình mặt sóng phẳng qua a, b cho khoảng cách hụt (trước đây −3,3 % ở cầu 30×60).
pub const SIN_HOI_TU: f64 = 0.1;
const SAI_CAT: f64 = 1e-9;

/// Mặt phẳng mở: gốc tại i, trục x theo i → k, trục y về phía m của tam giác đầu; `k2` = k trong mặt phẳng.
pub struct Khung {
    pub o: DVec3,
    pub ex: DVec3,
    pub ey: DVec3,
    pub k2: DVec2,
}

impl Khung {
    pub fn ra3(&self, p: DVec2) -> DVec3 {
        self.o + self.ex * p.x + self.ey * p.y
    }
}

/// Đỉnh trong mặt phẳng mở: chỉ số + toạ độ 2D.
#[derive(Clone, Copy, Debug)]
pub struct Diem {
    pub c: usize,
    pub p: DVec2,
}

/// Thử cặp (a, b): `tam` = cho phép đỉnh chưa chốt nhưng đã có giá trị; `trong` = điểm phía trong dải (S
/// đặt phía bên kia ab); `qua` = các cạnh dải mà S → k phải cắt. Ghi vào `tot` nếu nhỏ hơn; trả có hợp lệ.
pub fn thu_cap(tt: &TrangThai, tam: bool, kh: &Khung, a: Diem, b: Diem, trong: DVec2, qua: &[(DVec2, DVec2)], tot: &mut (f64, Vec3)) -> bool {
    let co = |c: usize| tt.xong[c] || (tam && tt.kc[c].is_finite());
    if !co(a.c) || !co(b.c) {
        return false;
    }
    let (da, db) = (tt.kc[a.c], tt.kc[b.c]);
    let e = b.p - a.p;
    let l = e.length();
    if !(l > 1e-12) || !da.is_finite() || !db.is_finite() {
        return false;
    }
    let u = e / l;
    let mut v = u.perp();
    if v.dot(trong - a.p) > 0.0 {
        v = -v;
    }
    let sx = (da * da - db * db + l * l) / (2.0 * l);
    let s2 = da * da - sx * sx;
    if s2 < 0.0 {
        return false;
    }
    let s = a.p + u * sx + v * s2.sqrt();
    if !cat(s, kh.k2, a.p, b.p) || !qua.iter().all(|&(p, q)| cat(s, kh.k2, p, q)) {
        return false;
    }
    let s3 = kh.ra3(s);
    if !hop_huong(tt, a, kh, s3) || !hop_huong(tt, b, kh, s3) || hoi_tu(tt, kh, a, b, l) {
        return false;
    }
    let sk = kh.ra3(kh.k2) - s3;
    let d = sk.length().max(da.min(db));
    if d < tot.0 {
        *tot = (d, (sk / sk.length().max(1e-300)).as_vec3());
    }
    true
}

/// Đoạn s → k cắt đoạn p → q (kể cả mút, sai số `SAI_CAT`).
pub fn cat(s: DVec2, k: DVec2, p: DVec2, q: DVec2) -> bool {
    let (d, e) = (k - s, q - p);
    let mau = d.perp_dot(e);
    if mau.abs() < 1e-300 {
        return false;
    }
    let w = p - s;
    let (t, r) = (w.perp_dot(e) / mau, w.perp_dot(d) / mau);
    (-SAI_CAT..=1.0 + SAI_CAT).contains(&t) && (-SAI_CAT..=1.0 + SAI_CAT).contains(&r)
}

/// Hướng lan ở a và b (chiếu vào mặt phẳng mở) chụm vào nhau quá `SIN_HOI_TU`.
fn hoi_tu(tt: &TrangThai, kh: &Khung, a: Diem, b: Diem, l: f64) -> bool {
    let hai = |c: usize| {
        let g = tt.huong[c].as_dvec3();
        DVec2::new(g.dot(kh.ex), g.dot(kh.ey))
    };
    let (ga, gb) = (hai(a.c), hai(b.c));
    ga != DVec2::ZERO && gb != DVec2::ZERO && (gb - ga).dot(b.p - a.p) < -SIN_HOI_TU * l
}

/// Hướng S → đỉnh khớp hướng lan đã lưu của đỉnh (nguồn / sát S: luôn khớp).
fn hop_huong(tt: &TrangThai, x: Diem, kh: &Khung, s3: DVec3) -> bool {
    let g = tt.huong[x.c].as_dvec3();
    let r = kh.ra3(x.p) - s3;
    let lr = r.length();
    g == DVec3::ZERO || lr < 1e-12 || g.dot(r) >= COS_LECH_TOI_DA * lr
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn nguon_ao_va_hoi_tu() {
        // Nguồn điểm S = (0.3, −2): cặp a = 0, b = (1, 0) phải khôi phục đúng |c − S| với c = (0.5, 0.8).
        let s = DVec2::new(0.3, -2.0);
        let kh = Khung { o: DVec3::ZERO, ex: DVec3::X, ey: DVec3::Y, k2: DVec2::new(0.5, 0.8) };
        let mut tt = TrangThai::moi(2);
        let (a, b) = (Diem { c: 0, p: DVec2::ZERO }, Diem { c: 1, p: DVec2::X });
        tt.dat(0, s.length(), Vec3::ZERO);
        tt.dat(1, (s - DVec2::X).length(), Vec3::ZERO);
        tt.xong = vec![true, true];
        let mut tot = (f64::INFINITY, Vec3::ZERO);
        assert!(thu_cap(&tt, false, &kh, a, b, kh.k2, &[], &mut tot));
        assert!((tot.0 - (kh.k2 - s).length()).abs() < 1e-9 && tot.1.y > 0.9);
        // Hai hướng lan chụm vào nhau (mặt sóng lõm): bỏ cặp.
        // Hướng vẫn khớp S (lệch < 32°) nên chỉ phép thử hội tụ chặn được.
        let h = |x: f32| Vec3::new(x, 0.99, 0.0).normalize();
        (tt.huong[0], tt.huong[1], tt.kc[0], tt.kc[1]) = (h(0.15), h(-0.15), 3.0, 3.0);
        assert!(!thu_cap(&tt, false, &kh, a, b, kh.k2, &[], &mut (f64::INFINITY, Vec3::ZERO)));
        // Cùng độ lệch nhưng toả ra (mặt sóng lồi, gần nguồn): nhận.
        (tt.huong[0], tt.huong[1]) = (h(-0.15), h(0.15));
        assert!(thu_cap(&tt, false, &kh, a, b, kh.k2, &[], &mut (f64::INFINITY, Vec3::ZERO)));
    }
}
