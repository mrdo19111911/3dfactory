//! Vật liệu SUY RA (giống `_sinh_nguon_mat_vl.py`): 8 mảnh → hoán vị tam giác + `NhomLuoi`. Con của `doc_mat`.
//!
//! 1. Thành phần liên thông theo cạnh tam giác; bỏ thành phần lớn nhất (da + răng + lưỡi); thành phần có cỡ bằng
//!    cỡ lớn nhất trong phần còn lại = cầu mắt, còn lại = mống mắt; bên L nếu trung bình x (Python) > 0.
//! 2. Trong phần còn lại (mảnh da): `ORG-teeth.T` + `.B` ≥ ngưỡng → răng trên (T ≥ B) / dưới; rồi tổng
//!    `DEF-tongue*` ≥ ngưỡng → lưỡi.
//! 3. Tam giác: mảnh có ≥ 2/3 đỉnh, ba đỉnh ba mảnh → da. 4. Sắp ỔN ĐỊNH theo mã mảnh.

use super::goi::{trong_so, GoiCm};
use super::NGUONG_RANG_LUOI;
use crate::kieu::{LoiNguon, NcmNhanVat};
use xuong_kieu::kieu::{LoaiBe, LoiKieu, NhomLuoi};

/// (loại, ô vật liệu đề nghị trong `materials` của config.yaml) theo thứ tự mảnh:
/// da, cầu mắt L/R, mống mắt L/R, răng trên, răng dưới, lưỡi.
const MANH: [(LoaiBe, u32); 8] = [
    (LoaiBe::Da, 2),
    (LoaiBe::Mat, 8),
    (LoaiBe::Mat, 8),
    (LoaiBe::Mat, 1),
    (LoaiBe::Mat, 1),
    (LoaiBe::Rang, 4),
    (LoaiBe::Rang, 4),
    (LoaiBe::Luoi, 4),
];

fn goc(cha: &mut [usize], mut x: usize) -> usize {
    while cha[x] != x {
        cha[x] = cha[cha[x]];
        x = cha[x];
    }
    x
}

/// Nhãn thành phần liên thông (đại diện = đỉnh nhỏ nhất) của từng đỉnh.
fn thanh_phan(tam: &[[u32; 3]], n: usize) -> Vec<usize> {
    let mut cha: Vec<usize> = (0..n).collect();
    for t in tam {
        for (a, b) in [(t[0], t[1]), (t[1], t[2])] {
            let (ra, rb) = (goc(&mut cha, a as usize), goc(&mut cha, b as usize));
            if ra != rb {
                cha[ra.max(rb)] = ra.min(rb);
            }
        }
    }
    (0..n).map(|i| goc(&mut cha, i)).collect()
}

/// Mảnh (0..8) của từng đỉnh.
fn manh_dinh(nv: &NcmNhanVat, w: &GoiCm) -> Result<Vec<u8>, LoiNguon> {
    let n = nv.n_dinh();
    let nen = nv.nen.get(nv.kieu_mac_dinh).ok_or_else(|| LoiNguon::SaiCo {
        vat: "nv.nen[kieu_mac_dinh]".into(),
        can: nv.kieu_mac_dinh + 1,
        co: nv.nen.len(),
    })?;
    if nen.len() != n {
        return Err(LoiNguon::SaiCo { vat: "nv.nen[kieu_mac_dinh] (số đỉnh)".into(), can: n, co: nen.len() });
    }
    let tp = thanh_phan(&nv.tam, n);
    let mut dem = vec![0usize; n];
    tp.iter().for_each(|&g| dem[g] += 1);
    let lon = *dem.iter().max().unwrap_or(&0);
    let nhi = dem.iter().copied().filter(|&d| d < lon).max().unwrap_or(0);
    let mut manh = vec![0u8; n];
    for g in (0..n).filter(|&g| dem[g] > 0 && dem[g] < lon) {
        let ds: Vec<usize> = (0..n).filter(|&i| tp[i] == g).collect();
        let x_tb = ds.iter().map(|&i| nen[i][0] as f64).sum::<f64>() / ds.len() as f64;
        let m = if dem[g] == nhi { 1 } else { 3 } + if x_tb > 0.0 { 0 } else { 1 };
        ds.iter().for_each(|&i| manh[i] = m);
    }
    let (tren, duoi) = (trong_so(w, "ORG-teeth.T", n), trong_so(w, "ORG-teeth.B", n));
    let luoi: Vec<Vec<f64>> = ["DEF-tongue", "DEF-tongue.001", "DEF-tongue.002"].iter().map(|t| trong_so(w, t, n)).collect();
    for (i, m) in manh.iter_mut().enumerate().filter(|(_, m)| **m == 0) {
        if tren[i] + duoi[i] >= NGUONG_RANG_LUOI {
            *m = if tren[i] >= duoi[i] { 5 } else { 6 };
        } else if luoi[0][i] + luoi[1][i] + luoi[2][i] >= NGUONG_RANG_LUOI {
            *m = 7;
        }
    }
    Ok(manh)
}

/// (thu_tu_tam, nhom_luoi): tam giác mới k = `nv.tam[thu_tu_tam[k]]`; 8 nhóm (rỗng vẫn có) phủ kín [0, T).
pub(super) fn suy(nv: &NcmNhanVat, w: &GoiCm) -> Result<(Vec<u32>, Vec<NhomLuoi>), LoiNguon> {
    let n = nv.n_dinh();
    if let Some(&d) = nv.tam.iter().flatten().find(|&&d| d as usize >= n) {
        return Err(LoiKieu::ChiSoNgoai { vat: "nv.tam".into(), chi_so: d as usize, gioi_han: n }.into());
    }
    let md = manh_dinh(nv, w)?;
    let manh_tam: Vec<u8> = nv
        .tam
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|d| md[d as usize]);
            if a == b || a == c {
                a
            } else if b == c {
                b
            } else {
                0
            }
        })
        .collect();
    let mut thu_tu: Vec<u32> = (0..manh_tam.len() as u32).collect();
    thu_tu.sort_by_key(|&k| manh_tam[k as usize]); // sort_by_key ổn định
    let mut nhom = Vec::with_capacity(MANH.len());
    let mut dau = 0u32;
    for (m, &(loai, vat_lieu)) in MANH.iter().enumerate() {
        let cuoi = dau + manh_tam.iter().filter(|&&x| x as usize == m).count() as u32;
        nhom.push(NhomLuoi { tam: dau..cuoi, vat_lieu, loai });
        dau = cuoi;
    }
    Ok((thu_tu, nhom))
}
