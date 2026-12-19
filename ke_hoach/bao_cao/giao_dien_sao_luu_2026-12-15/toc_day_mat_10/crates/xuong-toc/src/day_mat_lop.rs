//! R6 "KHÔNG VƯỢT LỚP TRÊN" (G-10): trần nâng của từng đỉnh mảnh võng theo LỚP TÓC TRÊN, đo trên hình TRƯỚC khi nâng.
//! Tia từ mỗi đỉnh (hướng nâng `n0`) và từ mỗi điểm mẫu của mảnh (hướng Σ b_i·n0_i) qua các tam giác tóc, tầm `NANG_TRAN + KHE_LOP`;
//! bỏ tam giác có đỉnh trùng vị trí với chính nhóm (đỉnh: chính nó; điểm mẫu: ba đỉnh của mảnh). Gặp ở t ⇒ trần max(0, t − KHE_LOP),
//! điểm mẫu chặn cả ba đỉnh của mảnh. Tăng tốc bằng lưới băm đều `xuong_va_cham::luoi_bam::LuoiBam` (chỉ dựng khi có mảnh võng).
use crate::day_mat::{chia, mau, KHE_LOP, NANG_TRAN};
use crate::kieu::Vec3;
use xuong_va_cham::luoi_bam::LuoiBam;

/// Tầm tia (m).
const TAM: f32 = NANG_TRAN + KHE_LOP;

/// Giao tia `o + t·h` với tam giác `v` (hai mặt, Möller–Trumbore): t ≥ 0 hoặc None.
pub fn cat(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let p = h.cross(e2);
    let det = e1.dot(p);
    if !(det.abs() > 1e-12) {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - v[0];
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let w = h.dot(q) * inv;
    if !(w >= 0.0 && u + w <= 1.0) {
        return None;
    }
    let t = e2.dot(q) * inv;
    (t >= 0.0).then_some(t)
}

/// Bộ tra tia trên các tam giác hợp lệ của lưới tóc.
struct Tra {
    tg: Vec<[Vec3; 3]>,
    luoi: LuoiBam,
    dau: Vec<u32>,
    lan: u32,
}

impl Tra {
    fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> Tra {
        let hop = |t: &&[u32; 3]| t.iter().all(|&i| dinh.get(i as usize).is_some_and(|p| p.is_finite()));
        let ds: Vec<[u32; 3]> = tam.iter().filter(hop).copied().collect();
        let tg: Vec<[Vec3; 3]> = ds.iter().map(|t| t.map(|i| dinh[i as usize])).collect();
        Tra { luoi: LuoiBam::dung(dinh, &ds, 0.0), dau: vec![0; tg.len()], tg, lan: 0 }
    }

    /// Trần nâng (m) theo tia từ `o` hướng `h` (đơn vị); bỏ tam giác có đỉnh trong `bo`. Không gặp ⇒ `NANG_TRAN`.
    fn tran(&mut self, o: Vec3, h: Vec3, bo: &[Vec3]) -> f32 {
        if !(h.length_squared() > 0.0) || !h.is_finite() || !o.is_finite() {
            return NANG_TRAN;
        }
        self.lan += 1;
        let e = o + h * TAM;
        let (a, b) = (self.luoi.o_cua(o.min(e)), self.luoi.o_cua(o.max(e)));
        let mut gan = f32::INFINITY;
        for z in a[2]..=b[2] {
            for y in a[1]..=b[1] {
                for x in a[0]..=b[0] {
                    for &ti in self.luoi.tam_trong_o([x, y, z]) {
                        if std::mem::replace(&mut self.dau[ti as usize], self.lan) == self.lan {
                            continue;
                        }
                        let v = self.tg[ti as usize];
                        if v.iter().any(|p| bo.contains(p)) {
                            continue;
                        }
                        if let Some(t) = cat(o, h, v).filter(|&t| t <= TAM) {
                            gan = gan.min(t);
                        }
                    }
                }
            }
        }
        if gan.is_finite() { (gan - KHE_LOP).max(0.0) } else { NANG_TRAN }
    }
}

/// Trần tổng nâng từng đỉnh theo lớp trên (R6) cho các mảnh võng `vong` (chỉ số tam giác); đỉnh khác: `NANG_TRAN`.
pub(crate) fn tran_lop(dinh: &[Vec3], tam: &[[u32; 3]], vong: impl Iterator<Item = usize>, n0: &[Vec3]) -> Vec<f32> {
    let mut tran = vec![NANG_TRAN; dinh.len()];
    let mut xong = vec![false; dinh.len()];
    let mut tra = Tra::moi(dinh, tam);
    for ti in vong {
        let t = tam[ti];
        let v = t.map(|i| dinh[i as usize]);
        let n = t.map(|i| n0[i as usize]);
        for k in 0..3 {
            let i = t[k] as usize;
            if !std::mem::replace(&mut xong[i], true) {
                tran[i] = tran[i].min(tra.tran(v[k], n[k], &[v[k]]));
            }
        }
        let m = mau(&v, chia(&v)).map(|(q, b)| tra.tran(q, (n[0] * b[0] + n[1] * b[1] + n[2] * b[2]).normalize_or_zero(), &v)).fold(NANG_TRAN, f32::min);
        t.iter().for_each(|&i| tran[i as usize] = tran[i as usize].min(m));
    }
    tran
}
