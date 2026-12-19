//! Cân bằng tĩnh của `quay_nguoi`: hình học đế lúc nghỉ, đích trọng tâm (chiếu sàn) từng khung, và vòng lặp dời
//! hông ngang cho trọng tâm (de Leva, như thước chấm) trùng đích.
//!
//! - Tâm xoay bàn chân C = trọng tâm 4 điểm gót/mũi hai chân lúc nghỉ (giữa đế), không phải điểm chiếu của hông
//!   (khung có hông lùi sau cổ chân thì xoay quanh hông đẩy đế ra trước trọng tâm ⇒ lệch gót).
//! - Đoạn tì mỗi chân = gót → đầu ngón (không có ngón thì đế dưới mũi). Mốc chân trụ = hình chiếu của điểm trung tính
//!   lên đoạn ấy, kẹp cách hai đầu ≥ `LE_MOC`.
//! - Trung tính N0 = trung điểm hai mốc của trọng tâm nghỉ (≈ trọng tâm nghỉ nếu nó đã nằm giữa đế); khi quay,
//!   N(θ) = C + R(θ)(N0 − C).
//! - Đích: pha VUNG = mốc chân trụ; pha DỒN = nội suy S5 giữa mốc trước/sau (hai đầu là N) ⇒ luôn trong bao lồi
//!   hai đoạn tì đang chạm.

#[path = "../ngoi/tam.rs"]
mod tam;

use super::lich::{khac, s5, Lich, Pha};
use crate::kieu::{diem_de, the_gioi_d, Ben, BoKhung, ChuyenDong, LoiDong, M3, V3};

/// Mốc chân trụ cách hai đầu đoạn gót–mũi ít nhất chừng này (m; kẹp ≤ ¼ chiều dài đoạn). Nhỏ ⇒ mốc gần trọng tâm
/// tự nhiên (khung hông lùi sau cổ chân không phải đẩy thân ra trước, đỡ gập mu cổ chân trụ).
pub const LE_MOC: f64 = 0.02;
/// Số vòng lặp tối đa và sai số dừng (m) của vòng dời hông.
const LAP: usize = 6;
const SAI_DUNG: f64 = 2e-4;
/// Hệ số khuếch đại bước sửa (trọng tâm chỉ dời ≈ 0,8 lượng dời hông vì bàn chân đứng yên).
const KHUECH: f64 = 1.25;

/// Bỏ thành phần đứng.
fn ngang(v: V3) -> V3 {
    V3::new(v.x, 0.0, v.z)
}

/// Hình học đế lúc nghỉ.
pub struct De {
    /// Tâm xoay bàn chân (trên mặt y = 0).
    pub c: V3,
    /// (gót, mũi, đế) ngang lúc nghỉ, [trái, phải].
    diem: [(V3, V3, V3); 2],
    /// Điểm trung tính lúc nghỉ.
    n0: V3,
}

impl De {
    /// Dựng từ điểm tì và trọng tâm lúc nghỉ.
    pub fn moi(k: &BoKhung) -> Result<De, LoiDong> {
        let tt0 = tam::trong_tam_de_leva(k, &the_gioi_d(k, &ChuyenDong::nghi(k, 1, 30.0, "nghi"), 0));
        let mut diem = [(V3::ZERO, V3::ZERO, V3::ZERO); 2];
        for (j, ben) in [Ben::Trai, Ben::Phai].into_iter().enumerate() {
            let d = diem_de(k, ben)?;
            let mui = d.dau_ngon.unwrap_or(d.de).vi_tri;
            diem[j] = (ngang(d.got.vi_tri), ngang(mui), ngang(d.de.vi_tri));
        }
        let c = (diem[0].0 + diem[0].1 + diem[1].0 + diem[1].1) * 0.25;
        let mut de = De { c, diem, n0: V3::ZERO };
        let tt0 = ngang(tt0);
        de.n0 = if de.trong_de_nghi(tt0) { tt0 } else { (de.moc(0, 0.0, tt0) + de.moc(1, 0.0, tt0)) * 0.5 };
        Ok(de)
    }

    /// `p` nằm trong tứ giác gót/mũi hai chân lúc nghỉ (lồi; kiểm bằng dấu tích chéo theo thứ tự quanh tứ giác).
    fn trong_de_nghi(&self, p: V3) -> bool {
        let [(g0, m0, _), (g1, m1, _)] = self.diem;
        let vong = [g0, m0, m1, g1];
        let cheo = |a: V3, b: V3| (b.x - a.x) * (p.z - a.z) - (b.z - a.z) * (p.x - a.x);
        let s: Vec<f64> = (0..4).map(|i| cheo(vong[i], vong[(i + 1) % 4])).collect();
        s.iter().all(|&x| x >= 0.0) || s.iter().all(|&x| x <= 0.0)
    }

    /// Xoay điểm ngang `p` quanh C một góc φ.
    pub fn quay(&self, phi: f64, p: V3) -> V3 {
        self.c + M3::from_rotation_y(phi) * (p - self.c)
    }

    /// Mốc trên đoạn tì chân `j` (đang ở hướng φ) gần `p` nhất, kẹp xa hai đầu; nếu điểm đế lệch khỏi đường gót–mũi
    /// (3 điểm tì thành tam giác mỏng) thì dời vào giữa tam giác thay vì nằm trên cạnh.
    fn moc(&self, j: usize, phi: f64, p: V3) -> V3 {
        let (g, m, d) = (self.quay(phi, self.diem[j].0), self.quay(phi, self.diem[j].1), self.quay(phi, self.diem[j].2));
        let ab = m - g;
        let le = (LE_MOC / ab.length().max(1e-9)).min(0.25);
        let t = ((p - g).dot(ab) / ab.length_squared().max(1e-12)).clamp(le, 1.0 - le);
        let tren = g + ab * t;
        // Bề rộng tam giác (gót, đế, mũi) tại t tỉ lệ min(t/td, (1 − t)/(1 − td)) — dời nửa bề rộng ấy về phía đế.
        let td = ((d - g).dot(ab) / ab.length_squared().max(1e-12)).clamp(1e-3, 1.0 - 1e-3);
        tren + (d - (g + ab * td)) * (0.5 * (t / td).min((1.0 - t) / (1.0 - td)))
    }

    /// Điểm trung tính khi hông đã quay θ.
    fn trung_tinh(&self, theta: f64) -> V3 {
        self.quay(theta, self.n0)
    }

    /// Đích trọng tâm (ngang) tại tiến độ u; θ = hướng hông, `phi` = hướng hai chân [trái, phải].
    pub fn dich(&self, lich: &Lich, u: f64, theta: f64, phi: [f64; 2]) -> V3 {
        let n = self.trung_tinh(theta);
        let tru = |i: usize| {
            let j = (khac(lich.buoc[i].0) == Ben::Phai) as usize;
            self.moc(j, phi[j], n)
        };
        match lich.pha(u) {
            Pha::Vung { i, .. } => tru(i),
            Pha::Don { i, s } => {
                let a = if i == 0 { n } else { tru(i - 1) };
                let b = if i >= lich.n() { n } else { tru(i) };
                a + (b - a) * s5(s)
            }
        }
    }
}

/// Dời hông ngang `lech[f]` (khởi đầu) cho trọng tâm trùng `dich[f]`: lặp dựng tư thế `dung(lech, có_nhìn)`, đo trọng
/// tâm, cộng `KHUECH` × sai số vào `lech`. Các vòng đầu dựng KHÔNG nhìn (rẻ; đầu xoay chỉ dời trọng tâm cỡ mm); khi
/// đã hội tụ thì dựng có nhìn và sửa tiếp tới khi đạt. Trả clip của lần dựng cuối (có nhìn, là lần đã đo), lượng hạ
/// hông lớn nhất, sai số lớn nhất (m).
pub fn lap_can_bang(
    k: &BoKhung,
    dich: &[V3],
    mut lech: Vec<V3>,
    mut dung: impl FnMut(&[V3], bool) -> Result<(ChuyenDong, f64), LoiDong>,
) -> Result<(ChuyenDong, f64, f64), LoiDong> {
    let mut nhin = false;
    for vong in 1.. {
        let (cd, ha) = dung(&lech, nhin)?;
        let sai: Vec<V3> = (0..cd.so_khung).map(|f| ngang(dich[f] - tam::trong_tam_de_leva(k, &the_gioi_d(k, &cd, f)))).collect();
        let lon = sai.iter().map(|v| v.length()).fold(0.0, f64::max);
        let xong = lon <= SAI_DUNG || vong >= LAP || !lon.is_finite();
        if xong && nhin {
            return Ok((cd, ha, lon));
        }
        if !(xong && lon <= SAI_DUNG) {
            lech.iter_mut().zip(&sai).for_each(|(l, s)| *l += *s * KHUECH);
        }
        nhin |= xong || vong + 1 >= LAP;
    }
    unreachable!()
}
