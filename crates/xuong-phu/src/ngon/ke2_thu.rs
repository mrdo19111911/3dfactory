//! Các luật kẽ ĐÃ THỬ, TỆ HƠN (giữ để tái hiện bảng `SO_SANH_PHU.md` "Đợt 13"; `GOC_KE2` không dùng): làm mượt tỉ lệ
//! chuỗi (`muot`), làm gắt (`mu`), phần chung về bàn (`kappa`). Mọi tham số 0 → trả y nguyên.

use super::ke2::{CauHinhKe2, Phan, SO_CHUOI};
use super::ke2_doc::lan_can;

/// Làm mượt TỈ LỆ chuỗi (a_c / Σa) `lap` vòng Jacobi trên lân cận lưới (chỉ đỉnh dính ngón cùng bàn); giữ Σa mỗi đỉnh.
pub(super) fn lam_muot(p: &mut [Option<Phan>], tam: &[[u32; 3]], lap: usize) {
    if lap == 0 {
        return;
    }
    let ke = lan_can(tam, p.len());
    let ti = |q: &Phan| { let s: f64 = q.a.iter().sum(); q.a.map(|x| x / s.max(1e-300)) };
    for _ in 0..lap {
        let cu = p.to_vec();
        for (v, o) in p.iter_mut().enumerate() {
            let Some(q) = o else { continue };
            let mut r = ti(q);
            let mut n = 1.0;
            for nb in ke[v].iter().filter_map(|&j| cu[j as usize].filter(|x| x.ban == q.ban)) {
                ti(&nb).iter().zip(r.iter_mut()).for_each(|(x, y)| *y += x);
                n += 1.0;
            }
            let s: f64 = q.a.iter().sum();
            q.a = r.map(|x| x / n * s);
        }
    }
}

/// Đích phần chuỗi sau làm gắt (`mu`) rồi nhường bàn (`kappa`): (đích mỗi chuỗi, phần về bàn).
pub(super) fn dich(q: &Phan, ch: &CauHinhKe2) -> ([f64; SO_CHUOI], f64) {
    let mut t = q.a;
    if ch.mu > 1.0 {
        let (s, sm): (f64, f64) = (t.iter().sum(), t.iter().map(|x| x.powf(ch.mu)).sum());
        t = t.map(|x| s * x.powf(ch.mu) / sm.max(1e-300));
    }
    let mut b = t;
    b.sort_by(|x, y| y.total_cmp(x));
    let mut ve = 0.0;
    for x in t.iter_mut() {
        let bot = ch.kappa.max(0.0) * x.min(b[1]);
        *x -= bot;
        ve += bot;
    }
    (t, ve)
}

