//! Viên nang (đoạn a–b, bán kính r) ở hệ THẾ GIỚI — mục TOC-1.2. Viên nang suy biến a = b = cầu.
//!
//! Chống sai số f32: điểm gần nhất ở đầu mút trả ĐÚNG BIT a/b; hướng đẩy không tin vào thành phần dọc trục
//! của `p − q` (nhiễu làm tròn): giữa đoạn → chiếu vuông góc trục; ở đầu mút → không cho chỉ vào trong đoạn.

use crate::cau::GAN_KHONG;
use crate::kieu::{TruongKc, Vec3, VienNang};

/// Vùng của điểm gần nhất trên đoạn.
#[derive(Clone, Copy, PartialEq)]
enum Vung {
    /// a = b (hoặc |b − a| ≤ GAN_KHONG): như cầu.
    SuyBien,
    /// Giữa đoạn; kèm vectơ đơn vị trục u = (b − a)/|b − a|.
    Giua(Vec3),
    /// Ở một đầu mút; kèm hướng trục RA NGOÀI (b − a ở đầu b, a − b ở đầu a), đơn vị.
    DauMut(Vec3),
}

/// Điểm gần nhất và vùng của nó. Đầu mút trả đúng bit `a`/`b`.
fn gan_nhat(p: Vec3, a: Vec3, b: Vec3) -> (Vec3, Vung) {
    let ab = b - a;
    let l2 = ab.dot(ab);
    let l = l2.sqrt();
    if !(l > GAN_KHONG) {
        return (a, Vung::SuyBien);
    }
    let u = ab / l;
    let t = (p - a).dot(ab) / l2;
    if t <= 0.0 {
        (a, Vung::DauMut(-u))
    } else if t >= 1.0 {
        (b, Vung::DauMut(u))
    } else {
        (a + ab * t, Vung::Giua(u))
    }
}

/// Điểm gần `p` nhất trên đoạn [a, b] (tham số kẹp vào [0, 1]; kẹp → trả đúng bit a hoặc b; a = b → a).
pub fn diem_gan_doan(p: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    gan_nhat(p, a, b).0
}

/// Bỏ thành phần theo `u` (đơn vị) của `n` rồi chuẩn hoá, làm hai lượt (Gram–Schmidt lặp) để sai số dọc
/// trục còn cỡ ulp TƯƠNG ĐỐI với 1 dù `n` ban đầu gần song song `u`. `None` nếu `n` ∥ `u`.
fn vuong_goc(n: Vec3, u: Vec3) -> Option<Vec3> {
    let mut m = n;
    for _ in 0..2 {
        m -= u * m.dot(u);
        let l = m.length();
        if !(l > GAN_KHONG) {
            return None;
        }
        m /= l;
    }
    Some(m)
}

/// Hướng vuông góc trục `u` gần +Y nhất (+Y ∥ u → +X, rồi +Z).
fn huong_vuong_truc(u: Vec3) -> Vec3 {
    [Vec3::Y, Vec3::X, Vec3::Z].into_iter().find_map(|t| vuong_goc(t, u)).unwrap_or(Vec3::Y)
}

/// Hướng đẩy đơn vị từ q ra p, luôn hợp lệ: đẩy `q + n·muc` cách ĐOẠN ≥ muc (trừ ulp).
/// - Suy biến: (p − q)/|p − q|, trùng tâm → +Y (đúng như cầu).
/// - Giữa đoạn: thành phần vuông góc trục của p − q; p trên trục → vuông góc trục gần +Y.
/// - Đầu mút: (p − q)/|p − q| nhưng bỏ phần chỉ VÀO đoạn; p trùng đầu mút → trục ra ngoài.
fn huong_day(p: Vec3, q: Vec3, vung: Vung) -> Vec3 {
    let d = p - q;
    let l = d.length();
    match vung {
        Vung::SuyBien => if l > GAN_KHONG { d / l } else { Vec3::Y },
        Vung::Giua(u) => vuong_goc(d, u).unwrap_or_else(|| huong_vuong_truc(u)),
        Vung::DauMut(w) => {
            if !(l > GAN_KHONG) {
                return w;
            }
            let n = d / l;
            if n.dot(w) >= 0.0 { n } else { vuong_goc(n, w).unwrap_or(w) }
        }
    }
}

/// Khoảng cách có dấu từ `p` tới mặt viên nang (`|p − q| − r`, q = `diem_gan_doan`) và pháp tuyến đơn vị
/// hướng ra (`(p − q)/|p − q|`, đã khử nhiễu dọc trục như `huong_day`; p nằm đúng trên trục → +Y).
pub fn kc_vien_nang(p: Vec3, v: &VienNang) -> (f32, Vec3) {
    let (q, vung) = gan_nhat(p, v.a, v.b);
    let l = (p - q).length();
    let n = match vung {
        // Giữa đoạn: chỉ tin phần vuông góc trục; không còn gì (p trên trục) → +Y theo quy ước.
        Vung::Giua(u) => vuong_goc(p - q, u).unwrap_or(Vec3::Y),
        _ if l > GAN_KHONG => huong_day(p, q, vung),
        _ => Vec3::Y,
    };
    (l - v.r, n)
}

/// Đẩy điểm bán kính `r_hat` ra khỏi viên nang: `|p' − q| ≥ r + r_hat − 1e-6`; điểm đã ở ngoài trả
/// NGUYÊN BIT `p`. Đúng cả ở hai đầu mút và khi a = b.
/// p nằm trên trục giữa đoạn → đẩy VUÔNG GÓC trục (gần +Y nhất); p trùng đầu mút → đẩy dọc trục ra ngoài.
pub fn day_khoi_vien_nang(p: Vec3, r_hat: f32, v: &VienNang) -> Vec3 {
    let muc = v.r + r_hat;
    let (q, vung) = gan_nhat(p, v.a, v.b);
    if (p - q).length() >= muc {
        return p;
    }
    q + huong_day(p, q, vung) * muc
}

impl TruongKc for VienNang {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        kc_vien_nang(p, self)
    }
}
