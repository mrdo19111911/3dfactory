//! Tam giác "nghi ngờ" của vùng đẩy (TOC-3.6): chỗ lõm có MẶT ĐỐI DIỆN GẦN phía ngoài (mặt sau vành tai nhìn
//! vào sọ, khe). Đi bộ lăng trụ (`day_mot`) có thể dừng ở lăng trụ của mặt đó khi đỉnh tóc đã lọt vào sọ
//! bên dưới → kc dương sai, không đẩy. Đánh dấu MỘT lần lúc dựng (tư thế nghỉ): dò điểm g + h·n (g trọng tâm,
//! n pháp tuyến ra, h ∈ `DO`) — mặt khác cách điểm dò < 0,8·h thì nghi ngờ. Lúc đẩy, đỉnh rơi vào tam giác
//! nghi ngờ được đưa về tư thế nghỉ theo khung cứng của tam giác đó, tìm tam giác gần nhất bằng cây nghỉ, đo
//! lại ở tư thế hiện tại; |kc| nhỏ hơn thì dùng (mặt gần nhất quyết định dấu). Chỉ tốn truy vấn cây ở chỗ lõm.

use crate::day_mot::do_tai;
use crate::kieu::{ThanVung, Vec3};
use xuong_va_cham::kc_luoi::KcLuoi;

/// Khoảng dò (m) theo pháp tuyến khi đánh dấu.
pub const DO: [f32; 2] = [0.01, 0.025];

/// Dữ liệu tư thế nghỉ cho kiểm tam giác nghi ngờ.
#[derive(Clone, Debug, Default)]
pub(crate) struct NghiNgo {
    nghi: Vec<Vec3>,
    cay: KcLuoi,
    co: Vec<bool>,
}

/// Khung (gốc, e1, e2, n) của tam giác; suy biến → None.
fn khung(a: Vec3, b: Vec3, c: Vec3) -> Option<(Vec3, Vec3, Vec3, Vec3)> {
    let e1 = (b - a).try_normalize()?;
    let n = (b - a).cross(c - a).try_normalize()?;
    Some((a, e1, n.cross(e1), n))
}

impl NghiNgo {
    /// Dựng từ đỉnh vùng ở tư thế nghỉ `tv` (đánh số như `vung.tam`) và cây `cay` của chính nó.
    pub(crate) fn dung(vung: &ThanVung, tv: &[Vec3], cay: KcLuoi) -> NghiNgo {
        let co = vung
            .tam
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| tv[i as usize]);
                let Some(n) = (b - a).cross(c - a).try_normalize() else { return false };
                let g = (a + b + c) / 3.0;
                DO.iter().any(|&h| {
                    let x = g + n * h;
                    cay.diem_gan(x).0.distance(x) < 0.8 * h
                })
            })
            .collect();
        NghiNgo { nghi: tv.to_vec(), cay, co }
    }

    /// Số tam giác nghi ngờ.
    pub(crate) fn so_co(&self) -> usize {
        self.co.iter().filter(|&&x| x).count()
    }

    /// Đỉnh `p` đang bám tam giác `t` với kc `d` ∈ [toi, TRAN) (tư thế hiện tại `than`). `t` nghi ngờ và có tam giác gần hơn
    /// → Some((tam giác mới, kc, điểm sau đẩy như `do_tai`)); ngược lại None.
    pub(crate) fn kiem(&self, p: Vec3, t: u32, d: f32, vung: &ThanVung, than: &[Vec3], toi: f32) -> Option<(u32, f32, Vec3)> {
        // Chỉ ca "ngoài" (không đẩy) trong tầm `TRAN`: kc âm thì đằng nào cũng đẩy ra.
        if !self.co.get(t as usize).copied().unwrap_or(false) || !(d >= toi && d < crate::day_nhanh::TRAN) {
            return None;
        }
        let tg = vung.tam[t as usize];
        let (o, e1, e2, n) = khung(than[tg[0] as usize], than[tg[1] as usize], than[tg[2] as usize])?;
        let (o0, f1, f2, m) = khung(self.nghi[tg[0] as usize], self.nghi[tg[1] as usize], self.nghi[tg[2] as usize])?;
        let l = p - o;
        let p0 = o0 + f1 * l.dot(e1) + f2 * l.dot(e2) + m * l.dot(n);
        let t2 = self.cay.diem_gan(p0).1;
        if t2 == t {
            return None;
        }
        let (d2, q2) = do_tai(p, t2, vung, than, toi);
        (d2.abs() + 1e-4 < d.abs()).then_some((t2, d2, q2))
    }

    /// Tìm lại tam giác cho đỉnh `p` khi tam giác nhớ `t` đã cũ (phần gần cứng, xem `day_phan`): đưa `p` về tư
    /// thế nghỉ theo khung cứng của `t` (hiện tại → nghỉ), tam giác gần nhất qua cây nghỉ. Suy biến → `t`.
    pub(crate) fn tim_lai(&self, p: Vec3, t: u32, vung: &ThanVung, than: &[Vec3]) -> u32 {
        let tg = vung.tam[t as usize];
        let (Some((o, e1, e2, n)), Some((o0, f1, f2, m))) = (
            khung(than[tg[0] as usize], than[tg[1] as usize], than[tg[2] as usize]),
            khung(self.nghi[tg[0] as usize], self.nghi[tg[1] as usize], self.nghi[tg[2] as usize]),
        ) else {
            return t;
        };
        let l = p - o;
        self.cay.diem_gan(o0 + f1 * l.dot(e1) + f2 * l.dot(e2) + m * l.dot(n)).1
    }
}
