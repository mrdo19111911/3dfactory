//! XƯƠNG KẼ NGÓN (DA-2.10 vòng 6, tuỳ chọn `CauHinhNgon::ke`, mặc định 0 = TẮT) — INTERFACE + tính theo tư thế.
//!
//! Vấn đề: da ở KẼ giữa hai chuỗi ngón kề dính xương của CẢ HAI chuỗi; LBS trộn TUYẾN TÍNH hai phép biến đổi cứng
//! khác tâm xoay (vd xoay cộng dồn đốt 1·đốt 2 của chuỗi A và đốt 1 của chuỗi B) → da kẽ co / tam giác lật. Bản lề
//! vòng × múi chỉ chia lại trong MỘT chuỗi (trên → dưới) nên không gỡ được (vòng 3–5).
//!
//! Mở rộng interface TỐI THIỂU (không thêm trường vào `GhiPhu`, không sửa crate khác): một ghi "ngon" là ghi KẼ khi
//! `bo_sung` có khoá `KHOA_KE`. Khi đó:
//! - `tren` = bàn, `duoi` = xương đại diện chuỗi A, `bo_sung[KHOA_KE]` = xương đại diện chuỗi B, `ten` = các xương kẽ
//!   (con của bàn, lớp `Sua`, cùng tâm), `he_so[n]` = phần trộn t của xương n (0 = theo A, 1 = theo B; rỗng → ½).
//! - Mỗi khung: T_A, T_B = biến đổi cứng (so với nghỉ, trong hệ bàn) của hai xương đại diện — tích luỹ mọi đốt từ bàn
//!   xuống (`bien_doi_chuoi`); xương kẽ quay R = slerp(R_A, R_B, t) quanh đầu p của nó (tâm kẽ) và p tới
//!   lerp(T_A(p), T_B(p), t) (`tron_cung`) ⇒ phần da gán cho kẽ đi theo một phép CỨNG trung gian, không co theo dây
//!   cung như LBS. Trộn quaternion kép (`tron_kep`) đã thử: tệ hơn.
//! Ghi không có khoá → `Ngon::tinh` đi đường cũ `ban_le_tinh::tinh_sua` (trùng từng bit).
//! Nướng (`chuoi::nuong_chuoi`, không thuộc ngón) CHƯA biết ghi kẽ: đề xuất rẽ sang `tinh_ke` mỗi khung (xem
//! `SO_SANH_PHU.md` "Vòng 6"). Gán trọng số: `ke_gan.rs`. Dữ liệu giả: `ke_gia.rs`.

use glam::{DQuat, DVec3};
use xuong_kieu::kieu::{BoKhung, Trs, TuThe};

use crate::ban_le_tinh::nghi_cuc_bo64;
use crate::kieu::{GhiPhu, LoiPhu};

/// Khoá `GhiPhu::bo_sung`: tên xương đại diện chuỗi B (có khoá = ghi kẽ).
pub const KHOA_KE: &str = "ke_b";

/// Phép biến đổi cứng (xoay q, tịnh tiến t): x ↦ q·x + t.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cung {
    pub q: DQuat,
    pub t: DVec3,
}

impl Cung {
    pub const DON_VI: Cung = Cung { q: DQuat::IDENTITY, t: DVec3::ZERO };

    pub fn ap(&self, x: DVec3) -> DVec3 {
        self.q * x + self.t
    }

    /// self ∘ b.
    pub fn sau(&self, b: &Cung) -> Cung {
        Cung { q: (self.q * b.q).normalize(), t: self.q * b.t + self.t }
    }

    pub fn nghich(&self) -> Cung {
        let q = self.q.conjugate();
        Cung { q, t: -(q * self.t) }
    }
}

/// Ghi này có phải ghi kẽ không.
pub fn la_ke(ghi: &GhiPhu) -> bool {
    ghi.bo_sung.contains_key(KHOA_KE)
}

/// Đường từ con trực tiếp của `ban` xuống `x` (gốc → ngọn); `x` không nằm dưới `ban` → None.
pub fn duong_tu_ban(kh: &BoKhung, ban: usize, x: usize) -> Option<Vec<usize>> {
    let mut ra = vec![x];
    loop {
        match kh.xuong[*ra.last()?].cha {
            Some(c) if c == ban => break,
            Some(c) => ra.push(c),
            None => return None,
        }
    }
    ra.reverse();
    Some(ra)
}

/// Biến đổi cứng của xương `x` so với nghỉ, trong hệ bàn: P_tư_thế ∘ P_nghỉ⁻¹, P = tích cục bộ các đốt trên `duong`
/// (bỏ tỉ lệ). Đây là "xoay tích luỹ" của chuỗi tới `x`.
pub fn bien_doi_chuoi(kh: &BoKhung, tt: &TuThe, duong: &[usize]) -> Cung {
    let (mut p, mut p0) = (Cung::DON_VI, Cung::DON_VI);
    for &i in duong {
        let c = tt.cuc_bo[i];
        p = p.sau(&Cung { q: c.r.as_dquat().normalize(), t: c.t.as_dvec3() });
        let (t0, q0) = nghi_cuc_bo64(kh, i);
        p0 = p0.sau(&Cung { q: q0, t: t0 });
    }
    p.sau(&p0.nghich())
}

/// Phép cứng trung gian của `a`, `b` quanh tâm `p`: xoay slerp(q_a, q_b, t), p ↦ lerp(a(p), b(p), t). Dùng lúc tính.
pub fn tron_cung(a: &Cung, b: &Cung, t: f64, p: DVec3) -> Cung {
    let qb = if a.q.dot(b.q) < 0.0 { -b.q } else { b.q };
    let q = a.q.slerp(qb, t).normalize();
    Cung { q, t: a.ap(p).lerp(b.ap(p), t) - q * p }
}

/// Phương án khác (đã đo, KHÔNG dùng): trộn quaternion kép tuyến tính (DQB) theo t — không phụ thuộc tâm; #14 lật kẽ
/// cái–trỏ 23 → 32 (slerp quanh tâm: 25). Giữ để so / tái hiện.
pub fn tron_kep(a: &Cung, b: &Cung, t: f64) -> Cung {
    let kep = |c: &Cung, dau: f64| {
        let q = c.q * dau;
        (q, DQuat::from_xyzw(c.t.x, c.t.y, c.t.z, 0.0) * q * 0.5)
    };
    let (qa, da) = kep(a, 1.0);
    let (qb, db) = kep(b, if a.q.dot(b.q) < 0.0 { -1.0 } else { 1.0 });
    let (q, d) = (qa * (1.0 - t) + qb * t, da * (1.0 - t) + db * t);
    let n = q.length();
    let (q, d) = (q / n, d / n);
    let tt = d * q.conjugate() * 2.0;
    Cung { q, t: DVec3::new(tt.x, tt.y, tt.z) }
}

/// Ghi TRS cục bộ các xương kẽ trong `ghi` (nút n có phần t = `he_so[n]`, thiếu → ½) vào `tt` (1 khung).
/// Lỗi: thiếu xương, đại diện không dưới bàn, tư thế ngắn hơn khung.
pub fn tinh_ke(ghi: &GhiPhu, kh: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
    let tim = |s: &str| kh.vi_tri(s).ok_or_else(|| LoiPhu::KhongCoXuong(s.into()));
    let ban = tim(&ghi.tren)?;
    let a = tim(ghi.duoi.as_deref().ok_or_else(|| LoiPhu::GhiHong(format!("kẽ '{}' thiếu duoi", ghi.tren)))?)?;
    let b = tim(&ghi.bo_sung[KHOA_KE])?;
    if tt.cuc_bo.len() < kh.so_xuong() {
        return Err(LoiPhu::Khac(format!("tư thế có {} xương, khung có {}", tt.cuc_bo.len(), kh.so_xuong())));
    }
    let duong = |x: usize| duong_tu_ban(kh, ban, x).ok_or_else(|| LoiPhu::GhiHong(format!("kẽ: xương {x} không dưới bàn")));
    let (ta, tb) = (bien_doi_chuoi(kh, tt, &duong(a)?), bien_doi_chuoi(kh, tt, &duong(b)?));
    for (n, ten) in ghi.ten.iter().enumerate() {
        let k = tim(ten)?;
        let t = ghi.he_so.get(n).map_or(0.5, |&f| f as f64);
        let (p, q0) = nghi_cuc_bo64(kh, k);
        let m = tron_cung(&ta, &tb, t, p);
        tt.cuc_bo[k] = Trs { t: m.ap(p).as_vec3(), r: (m.q * q0).normalize().as_quat(), s: glam::Vec3::ONE };
    }
    Ok(())
}
