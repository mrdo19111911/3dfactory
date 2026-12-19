//! Lọc đỉnh lạc của nhóm trọng số (MAT-3.2; vd đỉnh `DEF-tongue` dính ở lợi trên). LUẬT CHUNG (`loc_nhom`):
//! 1. Thành phần của nhóm = cạnh lưới có hai đầu trong nhóm + cặp đỉnh "hàn" (cách ≤ `he_so_han × canh_tb`,
//!    vd mống mắt chạm cầu mắt là hai khối lưới riêng). Khối chính = thành phần nặng nhất (tổng trọng số).
//! 2. Lan trắc địa trên TOÀN lưới từ khối chính: thành phần nào cách khối đã nhận ≤ `he_so_ho × canh_tb`
//!    (khoảng hở qua nếp mí, khe môi…) được nhận và lan tiếp. Thành phần không tới được = đỉnh lạc → bỏ khỏi nhóm.
//!
//! `canh_tb` = cạnh trung bình của chính nhóm, nên luật không phụ thuộc cỡ lưới hay nhân vật.
//! Không chuẩn hoá lại trọng số (việc của MAT-4.4); không sửa lưới.

use crate::kieu::{BaoCaoLoc, CauHinhLoc, LoiMat, NhomTrongSo, Vec3};
use crate::loc_trac_dia::{gop_theo_ho, thanh_phan_han, KeDai};

/// Cạnh trung bình của nhóm: cạnh có hai đầu trong nhóm; không có thì cạnh có một đầu; không có nữa → 0.
fn canh_tb(ke: &KeDai, dinh_nhom: &[u32], vi_tri: &[u32]) -> f32 {
    let (mut hai, mut n2, mut mot, mut n1) = (0f64, 0usize, 0f64, 0usize);
    for &g in dinh_nhom {
        for (j, l) in ke.cua(g as usize) {
            if vi_tri[j as usize] == u32::MAX {
                (mot, n1) = (mot + l as f64, n1 + 1);
            } else if j > g {
                (hai, n2) = (hai + l as f64, n2 + 1);
            }
        }
    }
    if n2 > 0 {
        (hai / n2 as f64) as f32
    } else if n1 > 0 {
        (mot / n1 as f64) as f32
    } else {
        0.0
    }
}

/// Lọc một nhóm; trả (đỉnh giữ (gốc), trọng số giữ, báo cáo). `vi_tri` phải toàn `u32::MAX` khi vào và khi ra.
fn loc_mot(dinh: &[Vec3], ke: &KeDai, ten: &str, d: &[u32], w: &[f32], vi_tri: &mut [u32], ch: &CauHinhLoc) -> (Vec<u32>, Vec<f32>, BaoCaoLoc) {
    for (k, &g) in d.iter().enumerate() {
        vi_tri[g as usize] = k as u32;
    }
    let el = canh_tb(ke, d, vi_tri);
    let (nhan, so) = thanh_phan_han(dinh, ke, d, vi_tri, ch.he_so_han * el);
    let mut nang = vec![0f64; so];
    nhan.iter().zip(w).for_each(|(&c, &x)| nang[c as usize] += x as f64);
    let tong: f64 = nang.iter().sum();
    let chinh = (0..so).max_by(|&a, &b| nang[a].total_cmp(&nang[b]).then(b.cmp(&a))).unwrap_or(0) as u32;
    let giu_tp = if el > 0.0 && so > 1 {
        gop_theo_ho(ke, d, vi_tri, &nhan, so, chinh, ch.he_so_ho * el)
    } else {
        vec![true; so]
    };
    for &g in d {
        vi_tri[g as usize] = u32::MAX;
    }
    let ty = |x: f64| if tong > 0.0 { (x / tong) as f32 } else { 1.0 };
    let mut bc = BaoCaoLoc { ten: ten.into(), so_dinh: d.len(), so_thanh_phan: so, canh_tb: el, ..Default::default() };
    bc.ty_le_chinh_luoi = ty(nang.get(chinh as usize).copied().unwrap_or(0.0));
    bc.ty_le_chinh = ty((0..so).filter(|&c| giu_tp[c]).map(|c| nang[c]).sum());
    let (mut gd, mut gw) = (Vec::with_capacity(d.len()), Vec::with_capacity(d.len()));
    for (k, (&g, &x)) in d.iter().zip(w).enumerate() {
        if giu_tp[nhan[k] as usize] {
            gd.push(g);
            gw.push(x);
        } else {
            bc.dinh_bo.push(g);
        }
    }
    bc.dinh_bo.sort_unstable();
    bc.so_dinh_bo = bc.dinh_bo.len();
    (gd, gw, bc)
}

/// Lọc mọi nhóm của `nhom` theo luật ở đầu file. Trả nhóm đã lọc (cùng tên, cùng thứ tự, đỉnh giữ nguyên thứ tự)
/// và báo cáo từng nhóm. Lỗi: tam giác/nhóm trỏ đỉnh ngoài lưới, CSR nhóm sai.
pub fn loc_nhom(dinh: &[Vec3], tam: &[[u32; 3]], nhom: &NhomTrongSo, ch: &CauHinhLoc) -> Result<(NhomTrongSo, Vec<BaoCaoLoc>), LoiMat> {
    let n = dinh.len();
    if let Some(&i) = tam.iter().flatten().find(|&&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "tam".into(), can: n, co: i as usize + 1 });
    }
    if nhom.con_tro.len() != nhom.so_nhom() + 1 || nhom.dinh.len() != nhom.trong_so.len() {
        return Err(LoiMat::KichThuoc { vat: "nhóm trọng số: con_tro/trong_so".into(), can: nhom.so_nhom() + 1, co: nhom.con_tro.len() });
    }
    let ke = KeDai::dung(dinh, tam);
    let mut vi_tri = vec![u32::MAX; n];
    let (mut ra, mut bao) = (NhomTrongSo::rong(), Vec::with_capacity(nhom.so_nhom()));
    for (g, ten) in nhom.ten.iter().enumerate() {
        let (a, b) = (nhom.con_tro[g] as usize, nhom.con_tro[g + 1] as usize);
        if a > b || b > nhom.dinh.len() {
            return Err(LoiMat::KichThuoc { vat: format!("nhóm '{ten}': con_tro"), can: nhom.dinh.len(), co: b });
        }
        let d = &nhom.dinh[a..b];
        if let Some(&i) = d.iter().find(|&&i| i as usize >= n) {
            return Err(LoiMat::KichThuoc { vat: format!("nhóm '{ten}': đỉnh"), can: n, co: i as usize + 1 });
        }
        let (gd, gw, bc) = loc_mot(dinh, &ke, ten, d, &nhom.trong_so[a..b], &mut vi_tri, ch);
        ra.them(ten, &gd, &gw);
        bao.push(bc);
    }
    Ok((ra, bao))
}

/// Tìm gốc (nén đường).
fn goc(cha: &mut [usize], mut x: usize) -> usize {
    while cha[x] != x {
        cha[x] = cha[cha[x]];
        x = cha[x];
    }
    x
}

/// Các thành phần liên thông của tập đỉnh `dinh` (tăng dần), chỉ theo cạnh tam giác có cả hai đầu trong tập.
pub fn thanh_phan(tam: &[[u32; 3]], dinh: &[u32]) -> Vec<Vec<u32>> {
    let vi_tri = |i: u32| dinh.binary_search(&i).ok();
    let mut cha: Vec<usize> = (0..dinh.len()).collect();
    for t in tam {
        for k in 0..3 {
            if let (Some(a), Some(b)) = (vi_tri(t[k]), vi_tri(t[(k + 1) % 3])) {
                let (ga, gb) = (goc(&mut cha, a), goc(&mut cha, b));
                cha[ga] = gb;
            }
        }
    }
    let mut nhom: std::collections::BTreeMap<usize, Vec<u32>> = Default::default();
    for (k, &d) in dinh.iter().enumerate() {
        let g = goc(&mut cha, k);
        nhom.entry(g).or_default().push(d);
    }
    nhom.into_values().collect()
}

/// Giữ thành phần có tổng trọng số lớn nhất. Trả (đỉnh giữ, đỉnh bỏ), cả hai tăng dần.
pub fn loc_lac(tam: &[[u32; 3]], dinh: &[u32], trong_so: &[f32]) -> (Vec<u32>, Vec<u32>) {
    let w = |i: u32| dinh.binary_search(&i).map(|k| trong_so[k]).unwrap_or(0.0);
    let tp = thanh_phan(tam, dinh);
    let Some(lon) = (0..tp.len()).max_by(|&a, &b| {
        let s = |k: usize| tp[k].iter().map(|&i| w(i)).sum::<f32>();
        s(a).total_cmp(&s(b))
    }) else {
        return (Vec::new(), Vec::new());
    };
    let mut bo: Vec<u32> = tp.iter().enumerate().filter(|(k, _)| *k != lon).flat_map(|(_, v)| v.clone()).collect();
    bo.sort_unstable();
    (tp[lon].clone(), bo)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn bo_dao_nho() {
        let tam = [[0, 1, 2], [1, 2, 3], [4, 5, 6]];
        assert_eq!(thanh_phan(&tam, &[0, 1, 2, 3, 4, 5, 6]).len(), 2);
        let (giu, bo) = loc_lac(&tam, &[0, 1, 2, 3, 4, 5], &[1.0; 6]);
        assert_eq!(giu, vec![0, 1, 2, 3]);
        assert_eq!(bo, vec![4, 5]);
    }
}
