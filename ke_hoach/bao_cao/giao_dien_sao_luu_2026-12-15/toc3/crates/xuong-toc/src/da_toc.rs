//! Trọng số da tóc theo độ sâu (≤ 2 đốt + Head ở chân), làm trơn — mục TOC-3.5.
//!
//! Thuật toán O(n · bậc): u = (độ sâu / D)·N (D = độ sâu max của cụm, N = số đốt của chuỗi). Hàm "lều"
//! tuyến tính: Head có tâm u = 0, đốt k có tâm u = k + ½ → đỉnh nằm giữa hai tâm liền kề chia cho đúng hai
//! xương; u ≥ N − ½ → đốt cuối = 1. Sau đó `SO_VONG_TRON` vòng làm trơn Jacobi trên cạnh lưới (½ chính nó
//! + ½ trung bình láng giềng; gộp xương theo chỉ số, cộng f64) để mép giữa hai cụm trong cùng một dải không
//! bị xé; mỗi vòng giữ 3 xương nặng nhất (hoà → chỉ số nhỏ), chuẩn hoá lại. Tất định (không HashMap).

use crate::kieu::{CumToc, Da, LuoiToc};
use xuong_kieu::kieu::ke_dinh;

/// Số vòng làm trơn.
pub const SO_VONG_TRON: usize = 2;
/// Số xương tối đa mỗi đỉnh.
pub const TOI_DA_XUONG: usize = 3;

type Hang = Vec<(u32, f64)>;

/// Da của lưới tóc (đánh số xương GỘP). Đỉnh thuộc cụm `nhan[v]` nghe chuỗi `chuoi[c]` (c = thứ tự cụm
/// KHÔNG rỗng trong `cum`, như `dung_chuoi`) theo tỉ lệ độ sâu `do_sau[v] / do_sau_max`: nội suy giữa 2 đốt
/// kề; gần chân trộn thêm `goc` (Head). Làm trơn trên cạnh `t.tam`. Mỗi hàng ≤ 3 xương, Σw = 1 ± 1e-5,
/// giảm dần. Đỉnh không cụm/không chuỗi/độ sâu vô hạn → `goc` trọng số 1.
pub fn da_toc(t: &LuoiToc, do_sau: &[f32], nhan: &[u32], cum: &[CumToc], chuoi: &[Vec<usize>], goc: usize) -> Da {
    let n = t.dinh.len();
    // Cụm → chỉ số chuỗi (bỏ cụm rỗng, cùng thứ tự với dung_chuoi).
    let mut chuoi_cua = vec![usize::MAX; cum.len()];
    let mut j = 0;
    for (i, c) in cum.iter().enumerate() {
        if !c.dinh.is_empty() {
            chuoi_cua[i] = j;
            j += 1;
        }
    }
    let mut hang: Vec<Hang> = (0..n)
        .map(|v| {
            let ch = nhan.get(v).and_then(|&c| chuoi_cua.get(c as usize)).copied().unwrap_or(usize::MAX);
            let s = do_sau.get(v).copied().unwrap_or(f32::INFINITY);
            match chuoi.get(ch) {
                Some(xs) if !xs.is_empty() && s.is_finite() => hang_leu(s, cum[nhan[v] as usize].do_sau_max, xs, goc),
                _ => vec![(goc as u32, 1.0)],
            }
        })
        .collect();
    let (ct, ke) = ke_dinh(&t.tam, n);
    for _ in 0..SO_VONG_TRON {
        hang = (0..n).map(|v| tron(&hang, v, &ke[ct[v] as usize..ct[v + 1] as usize])).collect();
    }
    dong_goi(&hang)
}

/// Hàng trọng số "lều" của một đỉnh độ sâu `s` trong cụm độ sâu max `d`.
fn hang_leu(s: f32, d: f32, xs: &[usize], goc: usize) -> Hang {
    let nd = xs.len();
    let u = if d > 0.0 { (s as f64 / d as f64).clamp(0.0, 1.0) * nd as f64 } else { 0.0 };
    if u <= 0.5 {
        let w = 2.0 * u;
        return sap(vec![(goc as u32, 1.0 - w), (xs[0] as u32, w)]);
    }
    if u >= nd as f64 - 0.5 {
        return vec![(xs[nd - 1] as u32, 1.0)];
    }
    let k = ((u - 0.5).floor() as usize).min(nd - 2);
    let f = u - 0.5 - k as f64;
    sap(vec![(xs[k] as u32, 1.0 - f), (xs[k + 1] as u32, f)])
}

/// ½ hàng của v + ½ trung bình hàng láng giềng; gộp theo xương, giữ `TOI_DA_XUONG` nặng nhất, chuẩn hoá.
fn tron(hang: &[Hang], v: usize, ke: &[u32]) -> Hang {
    if ke.is_empty() {
        return hang[v].clone();
    }
    let mut gom: Hang = hang[v].iter().map(|&(b, w)| (b, 0.5 * w)).collect();
    let he = 0.5 / ke.len() as f64;
    for &u in ke {
        gom.extend(hang[u as usize].iter().map(|&(b, w)| (b, he * w)));
    }
    gom.sort_unstable_by_key(|x| x.0);
    let mut gop: Hang = Vec::with_capacity(gom.len());
    for (b, w) in gom {
        match gop.last_mut() {
            Some(x) if x.0 == b => x.1 += w,
            _ => gop.push((b, w)),
        }
    }
    sap(gop)
}

/// Bỏ trọng số ≤ 0, xếp giảm dần (hoà → chỉ số nhỏ), giữ ≤ `TOI_DA_XUONG`, chuẩn hoá tổng = 1.
fn sap(mut h: Hang) -> Hang {
    h.retain(|x| x.1 > 0.0);
    h.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    h.truncate(TOI_DA_XUONG);
    let tong: f64 = h.iter().map(|x| x.1).sum();
    h.iter_mut().for_each(|x| x.1 /= tong);
    h
}

/// Hàng f64 (đã chuẩn hoá) → `Da` CSR f32; làm tròn f32 lệch tổng ≤ ~3e-7, thứ tự giảm dần giữ nguyên.
fn dong_goi(hang: &[Hang]) -> Da {
    let mut da = Da { con_tro: Vec::with_capacity(hang.len() + 1), xuong: Vec::new(), trong_so: Vec::new() };
    da.con_tro.push(0);
    for h in hang {
        for &(b, w) in h {
            da.xuong.push(b);
            da.trong_so.push(w as f32);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}
