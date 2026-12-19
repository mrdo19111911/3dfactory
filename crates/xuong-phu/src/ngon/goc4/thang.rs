//! Chia da lên thang gốc (`goc4`): mỗi đỉnh, cặp (bàn, đốt 1) → hàm mũ tam giác trên các nút [bàn, thang…, đốt 1].
//! Hàng không dính cặp nào (hoặc không có trọng số bàn/múi) giữ nguyên TỪNG BIT.

use xuong_kieu::kieu::Da;

use crate::trong_so::mu;

/// Một khớp gốc: cột bàn, cột đốt 1, cột các xương thang (phần gập tăng dần), múi gốc của nền gộp vào (cột, f).
pub struct Cap {
    pub ban: u32,
    pub dot: u32,
    pub thang: Vec<u32>,
    pub mui: Vec<(u32, f64)>,
}

/// Da mới: hàng đổi theo `hang_moi`, hàng khác chép nguyên.
pub fn chia(da: &Da, cap: &[Cap], tron: f64, k_dinh: usize) -> Da {
    let mut ra = Da { con_tro: Vec::with_capacity(da.so_dinh() + 1), xuong: Vec::new(), trong_so: Vec::new() };
    ra.con_tro.push(0);
    for v in 0..da.so_dinh() {
        let (x, w) = da.hang(v);
        match hang_moi(x, w, cap, tron, k_dinh) {
            Some(h) => h.into_iter().for_each(|(c, g)| {
                ra.xuong.push(c);
                ra.trong_so.push(g);
            }),
            None => {
                ra.xuong.extend_from_slice(x);
                ra.trong_so.extend_from_slice(w);
            }
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    ra
}

fn lay(h: &[(u32, f64)], c: u32) -> f64 {
    h.iter().filter(|e| e.0 == c).map(|e| e.1).sum()
}

/// Hàng mới của một đỉnh; None = không đổi.
fn hang_moi(x: &[u32], w: &[f32], cap: &[Cap], tron: f64, k_dinh: usize) -> Option<Vec<(u32, f32)>> {
    let mut h: Vec<(u32, f64)> = x.iter().zip(w).map(|(&c, &g)| (c, g as f64)).collect();
    let mut ban: Vec<u32> = cap.iter().map(|c| c.ban).collect();
    ban.dedup();
    let mut doi = false;
    let mut them: Vec<(u32, f64)> = Vec::new();
    for b in ban {
        let ds: Vec<&Cap> = cap.iter().filter(|c| c.ban == b).collect();
        let w_b = lay(&h, b);
        // (tổng cặp m, mô-men Σw·f) mỗi khớp, chưa tính phần bàn
        let mf: Vec<(f64, f64)> = ds.iter().map(|c| {
            let wd = lay(&h, c.dot);
            c.mui.iter().fold((wd, wd), |(m, f), &(j, fj)| {
                let g = lay(&h, j);
                (m + g, f + g * fj)
            })
        }).collect();
        let s: f64 = mf.iter().map(|p| p.0).sum();
        let co_mui = ds.iter().any(|c| c.mui.iter().any(|&(j, _)| lay(&h, j) > 0.0));
        if s <= 0.0 || (w_b <= 0.0 && !co_mui) {
            continue;
        }
        doi = true;
        for (c, &(m, f)) in ds.iter().zip(&mf) {
            if m <= 0.0 {
                continue;
            }
            let p = m + w_b * m / s;
            let nut: Vec<u32> = std::iter::once(b).chain(c.thang.iter().copied()).chain(std::iter::once(c.dot)).collect();
            let he = mu(&[f / p], nut.len());
            them.extend(nut.iter().zip(&he).filter(|(_, &e)| e > 0.0).map(|(&j, &e)| (j, e * p * tron)));
        }
        let giu = 1.0 - tron;
        for e in h.iter_mut() {
            let cua_cap = e.0 == b || ds.iter().any(|c| c.dot == e.0 || c.mui.iter().any(|m| m.0 == e.0));
            if cua_cap {
                e.1 *= giu;
            }
        }
    }
    if !doi {
        return None;
    }
    for (c, g) in them {
        match h.iter_mut().find(|e| e.0 == c) {
            Some(e) => e.1 += g,
            None => h.push((c, g)),
        }
    }
    h.retain(|e| e.1 > 1e-9);
    h.sort_by(|a, b| b.1.total_cmp(&a.1));
    if k_dinh > 0 {
        h.truncate(k_dinh);
    }
    let tong: f64 = h.iter().map(|e| e.1).sum();
    Some(h.into_iter().map(|(c, g)| (c, (g / tong) as f32)).collect())
}
