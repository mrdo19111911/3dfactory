//! R6b "KHÔNG VƯỢT LỚP TRÊN" (G-10): trần nâng của từng đỉnh mảnh võng theo LỚP TÓC TRÊN, tính ở vị trí SAU khi chính lớp trên được nâng.
//! Tia dò MỘT lần trên hình TRƯỚC khi nâng: từ mỗi đỉnh (hướng nâng `n0`) và từ mỗi điểm mẫu của mảnh (hướng Σ b_i·n0_i) qua các tam giác tóc,
//! tầm `NANG_TRAN + KHE_LOP`; bỏ tam giác có đỉnh trùng vị trí với chính nhóm (đỉnh: chính nó; điểm mẫu: ba đỉnh của mảnh). Lần gặp gần nhất
//! được ghi (t, tam giác chặn Y, toạ độ trọng tâm b). Mỗi vòng: trần = clamp(t + nang_Y − KHE_LOP, 0, NANG_TRAN), nang_Y = Σ b_k·tong_k·(n0_k·h);
//! điểm mẫu chặn cả ba đỉnh của mảnh. Lặp từ lớp ngoài vào trong tới ổn định hoặc `LUOT_LOP` vòng. Tăng tốc bằng lưới băm đều
//! `xuong_va_cham::luoi_bam::LuoiBam` (chỉ dựng khi có mảnh võng).
use crate::day_mat::{chia, mau, KHE_LOP, NANG_TRAN};
use crate::kieu::Vec3;
use xuong_va_cham::luoi_bam::LuoiBam;

/// Tầm tia (m).
const TAM: f32 = NANG_TRAN + KHE_LOP;
/// R6b: số vòng lặp trần lớp tối đa trong một lượt nâng.
pub const LUOT_LOP: usize = 8;
/// Trần đổi ít hơn mức này (m) coi như ổn định.
const ON_DINH: f32 = 1e-6;

/// Giao tia `o + t·h` với tam giác `v` (hai mặt, Möller–Trumbore): (t ≥ 0, u, w) với điểm gặp = (1−u−w)·v0 + u·v1 + w·v2.
pub fn cat(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<(f32, f32, f32)> {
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
    (t >= 0.0).then_some((t, u, w))
}

/// Một lần gặp lớp trên: khoảng `t`, ba đỉnh tam giác chặn `y`, hệ số `c_k = b_k·(n0_k·h)`; chặn các đỉnh `dich` (tia đỉnh: cùng một đỉnh ba lần).
pub(crate) struct Gap {
    t: f32,
    y: [u32; 3],
    c: [f32; 3],
    dich: [u32; 3],
}

/// Bộ tra tia trên các tam giác hợp lệ của lưới tóc.
struct Tra {
    ds: Vec<[u32; 3]>,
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
        Tra { luoi: LuoiBam::dung(dinh, &ds, 0.0), dau: vec![0; tg.len()], tg, ds, lan: 0 }
    }

    /// Lần gặp gần nhất trong tầm theo tia từ `o` hướng `h` (đơn vị), bỏ tam giác có đỉnh trong `bo`: (t, chỉ số trong `ds`, u, w).
    fn gan(&mut self, o: Vec3, h: Vec3, bo: &[Vec3]) -> Option<(f32, usize, f32, f32)> {
        if !(h.length_squared() > 0.0) || !h.is_finite() || !o.is_finite() {
            return None;
        }
        self.lan += 1;
        let e = o + h * TAM;
        let (a, b) = (self.luoi.o_cua(o.min(e)), self.luoi.o_cua(o.max(e)));
        let mut gan: Option<(f32, usize, f32, f32)> = None;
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
                        if let Some((t, u, w)) = cat(o, h, v).filter(|g| g.0 <= TAM) {
                            // gần nhất; bằng nhau thì giữ chỉ số nhỏ (thứ tự duyệt ô không đổi kết quả)
                            let tot = match gan {
                                Some(g) => t < g.0 || (t == g.0 && (ti as usize) < g.1),
                                None => true,
                            };
                            if tot {
                                gan = Some((t, ti as usize, u, w));
                            }
                        }
                    }
                }
            }
        }
        gan
    }

    /// Ghi lần gặp của tia (`o`, `h`) vào `ra` (nếu có), chặn các đỉnh `dich`.
    fn ghi(&mut self, o: Vec3, h: Vec3, bo: &[Vec3], dich: [u32; 3], n0: &[Vec3], ra: &mut Vec<Gap>) {
        if let Some((t, ti, u, w)) = self.gan(o, h, bo) {
            let y = self.ds[ti];
            let b = [1.0 - u - w, u, w];
            ra.push(Gap { t, y, c: [0, 1, 2].map(|k| b[k] * n0[y[k] as usize].dot(h)), dich });
        }
    }
}

/// Dò tia MỘT lần trên hình trước nâng cho các mảnh võng `vong` (chỉ số tam giác): danh sách lần gặp lớp trên.
pub(crate) fn do_lop(dinh: &[Vec3], tam: &[[u32; 3]], vong: impl Iterator<Item = usize>, n0: &[Vec3]) -> Vec<Gap> {
    let mut xong = vec![false; dinh.len()];
    let mut tra = Tra::moi(dinh, tam);
    let mut ra = Vec::new();
    for ti in vong {
        let t = tam[ti];
        let v = t.map(|i| dinh[i as usize]);
        let n = t.map(|i| n0[i as usize]);
        for k in 0..3 {
            if !std::mem::replace(&mut xong[t[k] as usize], true) {
                tra.ghi(v[k], n[k], &[v[k]], [t[k]; 3], n0, &mut ra);
            }
        }
        for (q, b) in mau(&v, chia(&v)) {
            tra.ghi(q, (n[0] * b[0] + n[1] * b[1] + n[2] * b[2]).normalize_or_zero(), &v, t, n0, &mut ra);
        }
    }
    ra
}

/// Trần từng đỉnh khi tổng nâng là `y` (đỉnh không bị lớp nào chặn: `NANG_TRAN`).
fn tran_tai(gap: &[Gap], y: &[f32]) -> Vec<f32> {
    let mut tr = vec![NANG_TRAN; y.len()];
    for g in gap {
        let ny = g.c[0] * y[g.y[0] as usize] + g.c[1] * y[g.y[1] as usize] + g.c[2] * y[g.y[2] as usize];
        let x = (g.t + ny - KHE_LOP).max(0.0).min(NANG_TRAN);
        g.dich.iter().for_each(|&i| tr[i as usize] = tr[i as usize].min(x));
    }
    tr
}

/// Trần lớp của một lượt nâng: đỉnh i sẽ nâng thêm min(nang_i, tran_i − tong_i) (khi > 0 và `song[i]`); lặp từ y = tong, mỗi vòng tính trần
/// ở vị trí đã nâng của lớp trên, tới khi không trần nào đổi quá `ON_DINH` hoặc đủ `LUOT_LOP` vòng. `dong` đồng bộ nhóm bản sao (min).
/// Trả (trần, số vòng). Không có lần gặp ⇒ mọi trần = `NANG_TRAN`, 0 vòng.
pub(crate) fn tran_lap(gap: &[Gap], nang: &[f32], tong: &[f32], song: &[bool], dong: &dyn Fn(&mut [f32])) -> (Vec<f32>, usize) {
    if gap.is_empty() {
        return (vec![NANG_TRAN; tong.len()], 0);
    }
    let mut tr = tran_tai(gap, tong);
    dong(&mut tr);
    let mut vong = 1;
    while vong < LUOT_LOP {
        let y: Vec<f32> = (0..tong.len()).map(|i| {
            let d = nang[i].min(tr[i] - tong[i]);
            if d > 0.0 && song[i] { tong[i] + d } else { tong[i] }
        }).collect();
        let mut moi = tran_tai(gap, &y);
        dong(&mut moi);
        vong += 1;
        let doi = moi.iter().zip(&tr).any(|(a, b)| (a - b).abs() > ON_DINH);
        tr = moi;
        if !doi {
            break;
        }
    }
    (tr, vong)
}
