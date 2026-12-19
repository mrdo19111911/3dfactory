//! Hậu xử lý trọng số da của mảnh ÔM sau `chuyen_trong_so` (VAI-3.6): hai luật chung, không theo tên bộ.
//! (2) CHẶN NHIỄM XƯƠNG LẠ: đỉnh áo cách thân ≤ `kc_toi_da` chỉ được nghe xương có mặt ở ba đỉnh của tam giác thân
//!     gần nhất; xương lạ có w > `nguong_la` → 0 rồi chuẩn hoá lại (Laplacian trên cạnh áo kéo trọng số chân bên kia
//!     qua khe giữa hai chân).
//!     Đỉnh cách thân ≤ `kc_gan` thì lấy thẳng trọng số nội suy của tam giác gần nhất (khớp da thân).
//! (1) GỘP ĐỈNH TRÙNG: đỉnh áo cách nhau < `gop_kc` (đường nối giữa các mảnh) dùng MỘT hàng trọng số chung (trung
//!     bình cả nhóm). Nhóm không bắc cầu: đỉnh gia nhập đại diện gần nhất (đại diện = đỉnh đầu tiên theo chỉ số
//!     không thuộc nhóm nào), tra bằng lưới băm ô `gop_kc` → O(n). Xác định, lặp lại từng bit.
//! Kết quả: Da CSR như `chuyen_trong_so` (≤ 8 xương, xếp giảm dần, hoà → xương nhỏ trước, Σw = 1).

use crate::chuyen_trong_so::SO_XUONG_TOI_DA;
use crate::kieu::{Da, Vec3};
use std::collections::{BTreeMap, HashMap};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

#[derive(Clone, Copy, Debug)]
pub struct ThamSoSach {
    /// Gộp đỉnh áo cách nhau dưới ngưỡng này (m).
    pub gop_kc: f32,
    /// Xương lạ có trọng số trên ngưỡng này bị bỏ.
    pub nguong_la: f32,
    /// Chỉ áp luật xương lạ cho đỉnh cách thân không quá (m).
    pub kc_toi_da: f32,
    /// Đỉnh cách thân ≤ ngưỡng này (m) lấy thẳng trọng số nội suy trọng tâm của tam giác thân gần nhất (bỏ kiểm pháp tuyến).
    pub kc_gan: f32,
    /// Hết pha trộn ở khoảng cách này (m).
    pub kc_mo: f32,
}

impl Default for ThamSoSach {
    fn default() -> Self {
        ThamSoSach { gop_kc: 0.002, nguong_la: 0.05, kc_toi_da: 0.05, kc_gan: 0.01, kc_mo: 0.04 }
    }
}

type Hang = Vec<(u32, f32)>;

fn hang_cua(da: &Da, i: usize) -> Hang {
    let (x, w) = da.hang(i);
    x.iter().copied().zip(w.iter().copied()).collect()
}

/// Trọng số nội suy trọng tâm của tam giác thân `t` tại điểm gần nhất của `p` (hàng thưa, xếp theo xương).
fn hang_than(p: Vec3, t: [u32; 3], than: (&[Vec3], &[[u32; 3]], &Da)) -> Hang {
    let [a, b, c] = t.map(|k| than.0[k as usize]);
    let w = diem_gan_tam_giac(p, a, b, c).1.to_array();
    let mut m: BTreeMap<u32, f32> = BTreeMap::new();
    for k in 0..3 {
        let (xs, ws) = than.2.hang(t[k] as usize);
        xs.iter().zip(ws).for_each(|(&x, &v)| *m.entry(x).or_default() += w[k] * v);
    }
    m.into_iter().filter(|e| e.1 > 0.0).collect()
}

/// (1−s)·a + s·b trên hàng thưa (hợp xương, thứ tự xương tăng).
fn pha(a: &Hang, b: &Hang, s: f32) -> Hang {
    let mut m: BTreeMap<u32, f32> = BTreeMap::new();
    a.iter().for_each(|&(x, w)| *m.entry(x).or_default() += (1.0 - s) * w);
    b.iter().for_each(|&(x, w)| *m.entry(x).or_default() += s * w);
    m.into_iter().collect()
}

/// Luật (2) cho mọi đỉnh. Cách thân d: d ≤ `kc_gan` → trọng số thân; `kc_gan` < d < `kc_mo` → pha mượt (smoothstep)
/// giữa trọng số thân và hàng đã lọc (không có bước nhảy ở ngưỡng: hai đỉnh kề cách nhau vài mm không bị lệch
/// trọng số); d ≤ `kc_toi_da` → chỉ lọc xương lạ.
fn chan_xuong_la(hang: &mut [Hang], ao: &[Vec3], than: (&[Vec3], &[[u32; 3]], &Da), ts: &ThamSoSach) {
    if than.1.is_empty() {
        return;
    }
    let kc = KcLuoi::moi(than.0, than.1);
    for (h, &p) in hang.iter_mut().zip(ao) {
        let (q, ti) = kc.diem_gan(p);
        let d = (p - q).length();
        if !(d <= ts.kc_toi_da) {
            continue;
        }
        let t = than.1[ti as usize];
        let cho_phep: Vec<u32> = t.iter().flat_map(|&v| than.2.hang(v as usize).0.iter().copied()).collect();
        let giu: Hang = h.iter().copied().filter(|e| e.1 <= ts.nguong_la || cho_phep.contains(&e.0)).collect();
        if !giu.is_empty() && giu.len() < h.len() {
            *h = giu;
        }
        if d < ts.kc_mo {
            let th = hang_than(p, t, than);
            if !th.is_empty() {
                let x = ((d - ts.kc_gan) / (ts.kc_mo - ts.kc_gan)).clamp(0.0, 1.0);
                *h = if x <= 0.0 { th } else { pha(&th, h, x * x * (3.0 - 2.0 * x)) };
            }
        }
    }
}

/// Luật (1): nhóm đỉnh trùng → `nhom[i]` = chỉ số đại diện của đỉnh i.
fn nhom_trung(ao: &[Vec3], gop_kc: f32) -> Vec<u32> {
    let mut nhom: Vec<u32> = (0..ao.len() as u32).collect();
    if !(gop_kc > 0.0) {
        return nhom;
    }
    let o = |p: Vec3| (p / gop_kc).floor().to_array().map(|x| x as i32);
    let mut luoi: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    for (i, &p) in ao.iter().enumerate() {
        if !p.is_finite() {
            continue;
        }
        let c = o(p);
        let mut tot: Option<(f32, u32)> = None;
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for &r in luoi.get(&[c[0] + dx, c[1] + dy, c[2] + dz]).into_iter().flatten() {
                        let d = ao[r as usize].distance(p);
                        if d < gop_kc && tot.is_none_or(|t| (d, r) < t) {
                            tot = Some((d, r));
                        }
                    }
                }
            }
        }
        match tot {
            Some((_, r)) => nhom[i] = r,
            None => luoi.entry(c).or_default().push(i as u32),
        }
    }
    nhom
}

fn gop_nhom(hang: &mut [Hang], nhom: &[u32]) {
    let mut tb: HashMap<u32, (BTreeMap<u32, f64>, u32)> = HashMap::new();
    for (i, h) in hang.iter().enumerate() {
        let e = tb.entry(nhom[i]).or_default();
        let tong: f64 = h.iter().map(|x| x.1 as f64).sum();
        if tong > 0.0 {
            h.iter().for_each(|&(x, w)| *e.0.entry(x).or_default() += w as f64 / tong);
            e.1 += 1;
        }
    }
    for (i, h) in hang.iter_mut().enumerate() {
        let e = &tb[&nhom[i]];
        if e.1 > 1 {
            *h = e.0.iter().map(|(&x, &w)| (x, (w / e.1 as f64) as f32)).collect();
        }
    }
}

fn ra_da(hang: &[Hang]) -> Da {
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for h in hang {
        let mut h = h.clone();
        h.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        h.truncate(SO_XUONG_TOI_DA);
        let tong: f64 = h.iter().map(|e| e.1 as f64).sum();
        for (x, w) in h {
            da.xuong.push(x);
            da.trong_so.push(if tong > 0.0 { (w as f64 / tong) as f32 } else { w });
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

/// Làm sạch da của áo: `ao` = đỉnh áo ở dáng nghỉ, thân = (đỉnh nghỉ, tam giác, da thân). Đỉnh không hữu hạn /
/// da sai số đỉnh → trả `da` nguyên.
pub fn lam_sach(da: &Da, ao: &[Vec3], _tam_ao: &[[u32; 3]], than: (&[Vec3], &[[u32; 3]], &Da), ts: &ThamSoSach) -> Da {
    if da.so_dinh() != ao.len() || than.2.so_dinh() != than.0.len() {
        return da.clone();
    }
    let mut hang: Vec<Hang> = (0..ao.len()).map(|i| hang_cua(da, i)).collect();
    chan_xuong_la(&mut hang, ao, than, ts);
    gop_nhom(&mut hang, &nhom_trung(ao, ts.gop_kc));
    ra_da(&hang)
}
