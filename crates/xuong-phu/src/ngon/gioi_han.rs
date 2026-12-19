//! Giới hạn số xương mỗi đỉnh NGAY KHI GÁN xương ngón (DA-2.10 vòng 5, `CauHinhNgon::k_dinh`). Chỉ xét hàng có xương
//! mới (chỉ số ≥ `so_cu`) và dài hơn k: lặp bỏ xương YẾU NHẤT của hàng; nếu đó là xương sửa ngón thì dồn trọng số của
//! nó sang (khi có chỗ nhận; nếu không thì phần đó mất, xem dưới):
//! 1. xương cùng vòng của cùng khớp (cùng phần gập f, chỉ khác hướng đẩy) đang có trong hàng — chọn cái nặng nhất;
//! 2. nếu không có: xương trên / dưới của khớp đang có trong hàng, theo (1 − f) / f (cả hai) hoặc trọn cho cái có;
//! 3. nếu không có gì: bỏ (chuẩn hoá lại khi về `Da`).
//! Lưu ý: KHÔNG phải "không mất trọng số". Người kiểm đo (`tests/kiem_gioi_han.rs`, GOC_GON, k_dinh = 0 → 6): 148/1400 đỉnh
//! mất tổng trọng số thô (tối đa ~0,10) trước khi chuẩn hoá lại; chỉ phần dồn được sang múi cùng vòng/xương trên-dưới thì giữ.
//! Xương cũ yếu nhất → bỏ (chuẩn hoá lại), như cắt thường. Hàng không có xương mới giữ nguyên (không đổi da ngoài tay).

use std::collections::HashMap;

use xuong_kieu::kieu::BoKhung;

use crate::kieu::{BoBa, GhiPhu};

/// Thông tin một xương sửa ngón: (trên, dưới, phần f, chỉ số các xương cùng vòng).
struct Mui {
    tren: u32,
    duoi: u32,
    f: f32,
    cung: Vec<u32>,
}

fn bang_mui(kh: &BoKhung, ghi: &[GhiPhu]) -> HashMap<u32, Mui> {
    let mut ra = HashMap::new();
    for g in ghi.iter().filter(|g| g.loai == "ngon") {
        let (Some(t), Some(d)) = (kh.vi_tri(&g.tren), g.duoi.as_deref().and_then(|d| kh.vi_tri(d))) else { continue };
        let id: Vec<Option<usize>> = g.ten.iter().map(|x| kh.vi_tri(x)).collect();
        for (i, j) in id.iter().enumerate() {
            let (Some(j), Some(&f)) = (j, g.he_so.get(i)) else { continue };
            let cung = id.iter().zip(&g.he_so).filter(|(x, &h)| x.is_some() && **x != Some(*j) && h == f)
                .map(|(x, _)| x.unwrap() as u32).collect();
            ra.insert(*j as u32, Mui { tren: t as u32, duoi: d as u32, f, cung });
        }
    }
    ra
}

/// Trả bộ ba mới: các hàng có xương ≥ `so_cu` và > `k` xương được rút còn ≤ k (xem đầu file). k = 0 → y nguyên.
pub(super) fn gioi_han_k(bb: &BoBa, so_dinh: usize, k: usize, so_cu: usize, kh: &BoKhung, ghi: &[GhiPhu]) -> BoBa {
    if k == 0 {
        return bb.clone();
    }
    let mut hang: Vec<Vec<(u32, f64)>> = vec![Vec::new(); so_dinh];
    for ((&h, &c), &g) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        if g > 1e-9 {
            let r = &mut hang[h as usize];
            match r.iter_mut().find(|x| x.0 == c) {
                Some(x) => x.1 += g,
                None => r.push((c, g)),
            }
        }
    }
    let mui = bang_mui(kh, ghi);
    for r in hang.iter_mut().filter(|r| r.len() > k && r.iter().any(|x| x.0 as usize >= so_cu)) {
        while r.len() > k {
            let i = (0..r.len()).min_by(|&a, &b| r[a].1.total_cmp(&r[b].1)).unwrap();
            let (c, g) = r.swap_remove(i);
            if let Some(m) = mui.get(&c) {
                don(r, m, g);
            }
        }
    }
    let mut ra = BoBa::default();
    for (v, r) in hang.iter().enumerate() {
        for &(c, g) in r {
            ra.hang.push(v as u32);
            ra.cot.push(c);
            ra.gt.push(g);
        }
    }
    ra
}

/// Dồn trọng số `g` của múi `m` vừa bỏ sang xương đang có trong hàng `r` (luật ở đầu file).
fn don(r: &mut [(u32, f64)], m: &Mui, g: f64) {
    let vi = |c: u32, r: &[(u32, f64)]| r.iter().position(|x| x.0 == c);
    let cung = m.cung.iter().filter_map(|&c| vi(c, r)).max_by(|&a, &b| r[a].1.total_cmp(&r[b].1));
    if let Some(i) = cung {
        r[i].1 += g;
        return;
    }
    let f = m.f as f64;
    match (vi(m.tren, r), vi(m.duoi, r)) {
        (Some(a), Some(b)) => {
            r[a].1 += (1.0 - f) * g;
            r[b].1 += f * g;
        }
        (Some(a), None) | (None, Some(a)) => r[a].1 += g,
        (None, None) => {}
    }
}
