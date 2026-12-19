//! Nới DẢI XOAY của một khớp bản lề: gấp các múi về lại hai họ trên/dưới (khôi phục đúng phần dưới s sẵn có của
//! từng đỉnh — e = u·doc + (1−u)·s đảo ngược được vì hàm mũ tam giác giữ tuyến tính), rồi chia lại bằng CHÍNH
//! `ban_le::them_vong` với nửa dải mới. Phần vòng × múi giữ nguyên số xương, tên, phần f.

use xuong_kieu::kieu::NhanVat;

use super::{Khop, PHIA_DUOI, PHIA_TREN};
use crate::ban_le::{doc_truc, them_vong, u_doc};
use crate::kieu::BoBa;
use crate::trong_so::{self as ts, SO_MUI};

/// Vai của một cột trong khớp đang nới.
#[derive(Clone, Copy, PartialEq)]
enum Vai {
    Khac,
    Tren,
    Duoi,
    /// Múi với phần góc gập f.
    Mui(f64),
}

/// Chia lại trọng số của khớp `k` với nửa dải `h` (> nửa dải cũ `k.h0`). Trả bộ ba mới.
pub(super) fn noi_dai(nv: &NhanVat, bb: &BoBa, k: &Khop, h: f64) -> BoBa {
    let kh = &nv.khung;
    let mut vai: Vec<Vai> = k.phia(kh.so_xuong()).into_iter().map(|p| match p {
        PHIA_TREN => Vai::Tren,
        PHIA_DUOI => Vai::Duoi,
        _ => Vai::Khac,
    }).collect();
    for (i, &f) in k.phan.iter().enumerate() {
        vai[k.dau + i] = Vai::Mui(f);
    }
    let t = doc_truc(kh, &nv.dinh, k.idu);
    let gap = gap_mui(bb, &vai, &t, k.h0, k.it, k.idu);
    let n = nv.dinh.len();
    let (w_t, w_d) = (ts::tong_theo_dinh(&gap, &k.ho_t, n), ts::tong_theo_dinh(&gap, &k.ho_d, n));
    let so_vong = k.phan.len() / SO_MUI;
    them_vong(kh, &nv.dinh, &gap, k.it, k.idu, &k.ho_t, &k.ho_d, &w_t, &w_d, h, k.dau, so_vong).bo_ba
}

/// Gấp các múi về hai họ: mỗi đỉnh có tổng họ tt, vị trí e = (Σ f·w múi + w dưới)/tt; khôi phục
/// s = (e − u·doc)/(1 − u) (dải cũ `h0`), đặt họ dưới = s·tt, họ trên = (1−s)·tt (giữ tỉ lệ trong họ; họ trống → xương
/// chính `it`/`idu`). Cột khác giữ nguyên.
fn gap_mui(bb: &BoBa, vai: &[Vai], t: &[f64], h0: f64, it: usize, idu: usize) -> BoBa {
    let n = t.len();
    let (mut wt, mut wd, mut tt, mut e) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let vai_cua = |c: u32| vai.get(c as usize).copied().unwrap_or(Vai::Khac);
    for ((&v, &c), &w) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        let v = v as usize;
        match vai_cua(c) {
            Vai::Khac => continue,
            Vai::Tren => wt[v] += w,
            Vai::Duoi => {
                wd[v] += w;
                e[v] += w;
            }
            Vai::Mui(f) => e[v] += f * w,
        }
        tt[v] += w;
    }
    let s: Vec<f64> = (0..n).map(|v| {
        if tt[v] <= 0.0 {
            return 0.0;
        }
        let ev = (e[v] / tt[v]).clamp(0.0, 1.0);
        let (u, doc) = u_doc(t[v], h0);
        if 1.0 - u > 1e-9 { ((ev - u * doc) / (1.0 - u)).clamp(0.0, 1.0) } else { ev }
    }).collect();
    let mut ra = BoBa::default();
    for ((&v, &c), &w) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        let x = v as usize;
        let g = match vai_cua(c) {
            Vai::Khac => w,
            Vai::Tren => w * (1.0 - s[x]) * tt[x] / wt[x],
            Vai::Duoi => w * s[x] * tt[x] / wd[x],
            Vai::Mui(_) => continue,
        };
        ra.hang.push(v);
        ra.cot.push(c);
        ra.gt.push(g);
    }
    for v in 0..n {
        for (w_ho, can, i) in [(wt[v], (1.0 - s[v]) * tt[v], it), (wd[v], s[v] * tt[v], idu)] {
            if w_ho <= 0.0 && can > 1e-12 {
                ra.hang.push(v as u32);
                ra.cot.push(i as u32);
                ra.gt.push(can);
            }
        }
    }
    ra
}
