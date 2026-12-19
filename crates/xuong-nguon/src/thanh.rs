//! NGUON-3.1 — bước 1–2: giá trị thanh cuối (meta, kẹp) → trọng số morph w (M,).
//!
//! Đáp án Python: `newcharmorph/may_numpy.py` (`_tinh_vc`, `_tinh_w`), `newcharmorph/_may_numpy_hinh.py`
//! (`dung_truc`). Công thức:
//! - Bước 1: u_e = clip(meta_e, −1, 1); cong[thanh[a..b]] += (u ≥ 0 ? c1·u : −c0·u) (cộng dồn như np.add.at);
//!   vc = v + cong; kep → vc = min(max(vc, nho_nhat), lon_nhat).
//! - Bước 2 (morph m, x = vc[truc0[m]]): DON w = x; DUONG w = max(x, 0); AM w = max(−x, 0);
//!   TO_HOP tong = Σ dau_j·vc[thanh_j], w = tong·2/2^d nếu tong > 0 ngược lại 0; TAT (hoặc morph không trục) w = 0;
//!   cuối cùng `!bat[kieu][m]` → w = 0.
//! - `BangTruc::moi`: morph không có trục → TAT; `phu[k]` = các morph phụ thuộc thanh k (TO_HOP: mỗi thanh khác
//!   nhau một lần, theo thứ tự morph tăng dần).
//!
//! Dữ liệu hỏng (chỉ số thanh ngoài khoảng, thiếu hàng `bat`) không làm panic: ô thiếu coi như 0 / morph tắt.
//! NaN đi qua kẹp giữ nguyên NaN (như `np.maximum`/`np.minimum`).
//!
//! Kiểm: golden `nguon/trong_so` (20 ThamSo × {gia, antonia}, kep T/F): w ≤ 1e-12.

use crate::kieu::{BangThanh, LoiNguon, NcmNhanVat, ThamSo, AM, DON, DUONG, TAT, TO_HOP};
use std::collections::HashMap;

/// Một morph TO_HOP: các thanh trục, dấu và hệ số 2/2^d.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToHop {
    pub thanh: Vec<u32>,
    pub dau: Vec<f64>,
    pub he_so: f64,
}

/// Bảng dựng sẵn từ `BangThanh` (bản Rust của `dung_truc`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangTruc {
    /// (M,): loại đã sửa (morph không trục → TAT).
    pub loai: Vec<i8>,
    /// (M,): thanh trục đầu tiên (0 nếu không có).
    pub truc0: Vec<u32>,
    /// (M,): Some với morph TO_HOP.
    pub to_hop: Vec<Option<ToHop>>,
    /// (K,): morph phụ thuộc từng thanh, tăng dần.
    pub phu: Vec<Vec<u32>>,
}

impl BangTruc {
    /// Dựng từ bảng thanh cho `so_morph` morph.
    pub fn moi(b: &BangThanh, so_morph: usize) -> Self {
        let k_so = b.so_thanh();
        let mut t = BangTruc {
            loai: vec![TAT; so_morph],
            truc0: vec![0; so_morph],
            to_hop: vec![None; so_morph],
            phu: vec![Vec::new(); k_so],
        };
        for m in 0..so_morph {
            let (Some(&a), Some(&e)) = (b.tr_con_tro.get(m), b.tr_con_tro.get(m + 1)) else { continue };
            if e <= a || e > b.tr_thanh.len() {
                continue; // không trục → TAT
            }
            let lo = b.loai.get(m).copied().unwrap_or(TAT);
            t.loai[m] = lo;
            t.truc0[m] = b.tr_thanh[a];
            if lo == TO_HOP {
                let thanh = b.tr_thanh[a..e].to_vec();
                let dau = (a..e).map(|j| b.tr_dau.get(j).copied().unwrap_or(1.0)).collect();
                let mut khac: Vec<u32> = thanh.clone();
                khac.sort_unstable();
                khac.dedup();
                for k in khac {
                    if let Some(p) = t.phu.get_mut(k as usize) {
                        p.push(m as u32);
                    }
                }
                t.to_hop[m] = Some(ToHop { thanh, dau, he_so: 2.0 / 2f64.powi((e - a) as i32) });
            } else if matches!(lo, DON | DUONG | AM) {
                if let Some(p) = t.phu.get_mut(b.tr_thanh[a] as usize) {
                    p.push(m as u32);
                }
            }
        }
        t
    }
}

/// max(x, lo) rồi min(·, hi) kiểu numpy: NaN giữ NaN.
pub fn kep_np(x: f64, lo: f64, hi: f64) -> f64 {
    let a = if x < lo { lo } else { x };
    if a > hi { hi } else { a }
}

/// max(x, 0) kiểu numpy (NaN giữ NaN).
fn duong(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { x }
}

/// Bước 1: (vc, cong_meta) — giá trị thanh cuối (K,) và phần meta cộng vào (K,). K = `v.len()`.
pub fn gia_tri_cuoi(nv: &NcmNhanVat, v: &[f64], meta: &[f64], kep: bool) -> (Vec<f64>, Vec<f64>) {
    let mt = &nv.meta;
    let mut cong = vec![0.0; v.len()];
    for (e, &m) in meta.iter().enumerate() {
        let (Some(&a), Some(&b)) = (mt.con_tro.get(e), mt.con_tro.get(e + 1)) else { continue };
        let u = kep_np(m, -1.0, 1.0);
        for j in a..b.min(mt.thanh.len()) {
            let c = if u >= 0.0 { mt.c1.get(j).copied().unwrap_or(0.0) * u } else { -mt.c0.get(j).copied().unwrap_or(0.0) * u };
            if let Some(o) = cong.get_mut(mt.thanh[j] as usize) {
                *o += c;
            }
        }
    }
    let b = &nv.thanh;
    let vc = v
        .iter()
        .zip(&cong)
        .enumerate()
        .map(|(k, (&x, &c))| {
            let s = x + c;
            if !kep {
                return s;
            }
            let lo = b.nho_nhat.get(k).copied().unwrap_or(f64::NEG_INFINITY);
            kep_np(s, lo, b.lon_nhat.get(k).copied().unwrap_or(f64::INFINITY))
        })
        .collect();
    (vc, cong)
}

/// w của một morph m (đã xét `bat[kieu][m]`).
pub fn trong_so_mot(nv: &NcmNhanVat, truc: &BangTruc, vc: &[f64], kieu: usize, m: usize) -> f64 {
    let bat = nv.bat.get(kieu).and_then(|h| h.get(m)).copied().unwrap_or(false);
    let Some(&lo) = truc.loai.get(m) else { return 0.0 };
    if !bat {
        return 0.0;
    }
    let x = vc.get(truc.truc0[m] as usize).copied().unwrap_or(0.0);
    match lo {
        DON => x,
        DUONG => duong(x),
        AM => duong(-x),
        TO_HOP => {
            let Some(th) = &truc.to_hop[m] else { return 0.0 };
            let tong: f64 =
                th.thanh.iter().zip(&th.dau).map(|(&k, &d)| d * vc.get(k as usize).copied().unwrap_or(0.0)).sum();
            if tong > 0.0 { tong * th.he_so } else { 0.0 }
        }
        _ => 0.0,
    }
}

/// Bước 2 cho các morph `ms`: ghi w của từng morph trong `ms` vào `ra` (xoá rồi ghi, cùng thứ tự `ms`).
pub fn trong_so(nv: &NcmNhanVat, truc: &BangTruc, vc: &[f64], kieu: usize, ms: &[u32], ra: &mut Vec<f64>) {
    ra.clear();
    ra.extend(ms.iter().map(|&m| trong_so_mot(nv, truc, vc, kieu, m as usize)));
}

/// Giải `gia_tri`, `meta`, `kieu` của P thành (v (K,), meta (E,), chỉ số kiểu); tên lạ → `LoiNguon::TenLa`.
pub fn giai_tham_so(nv: &NcmNhanVat, p: &ThamSo) -> Result<(Vec<f64>, Vec<f64>, usize), LoiNguon> {
    let mut v = nv.thanh.mac_dinh.clone();
    v.resize(nv.thanh.so_thanh(), 0.0);
    let tra: HashMap<&str, usize> = nv.thanh.ten.iter().enumerate().map(|(k, t)| (t.as_str(), k)).collect();
    for (ten, &x) in &p.gia_tri {
        let k = *tra.get(ten.as_str()).ok_or_else(|| LoiNguon::TenLa { loai: "thanh", ten: ten.clone() })?;
        v[k] = x;
    }
    let mut meta = vec![0.0; nv.meta.ten.len()];
    for (ten, &x) in &p.meta {
        let e = nv.meta.ten.iter().position(|t| t == ten).ok_or_else(|| LoiNguon::TenLa { loai: "meta", ten: ten.clone() })?;
        meta[e] = x;
    }
    let kieu = if p.kieu.is_empty() {
        nv.kieu_mac_dinh
    } else {
        nv.kieu_ten.iter().position(|t| *t == p.kieu).ok_or_else(|| LoiNguon::TenLa { loai: "kiểu thân", ten: p.kieu.clone() })?
    };
    Ok((v, meta, kieu))
}

/// Cả bước 1–2 từ một ThamSo (chỉ `gia_tri`, `meta`, `kieu`; tên lạ → `LoiNguon::TenLa`): w (M,) — để so golden.
pub fn trong_so_tham_so(nv: &NcmNhanVat, p: &ThamSo, kep: bool) -> Result<Vec<f64>, LoiNguon> {
    let (v, meta, kieu) = giai_tham_so(nv, p)?;
    let (vc, _) = gia_tri_cuoi(nv, &v, &meta, kep);
    let m_so = nv.kho.so_morph();
    let truc = BangTruc::moi(&nv.thanh, m_so);
    Ok((0..m_so).map(|m| trong_so_mot(nv, &truc, &vc, kieu, m)).collect())
}

#[cfg(test)]
#[path = "thanh_thu.rs"]
mod thu;

#[cfg(test)]
#[path = "thanh_vang.rs"]
pub(crate) mod vang;
