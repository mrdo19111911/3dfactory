//! Bán kính chạm theo LƯỚI + điểm mẫu dọc đoạn xương — phần của TOC-3.6.
//!
//! Va chạm lò xo chỉ giữ đoạn xương (bán kính r_cham) ngoài collider; đỉnh lưới tóc gắn vào đốt nằm lệch
//! trục tới bề dày lọn tóc. `ban_kinh_khop`: r của khớp = phân vị cao khoảng cách (lúc nghỉ) từ các đỉnh gắn
//! CHỦ YẾU vào đốt đó (trọng số lớn nhất) tới đoạn đầu→đuôi của đốt. O(n đỉnh + Σ log). Tất định.

use crate::kieu::{Da, Vec3};

/// Tỉ lệ dọc đoạn của các điểm mẫu (gồm cả hai đầu).
pub const MAU: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// Điểm mẫu dọc đoạn a→b.
pub fn mau_doan(a: Vec3, b: Vec3) -> impl Iterator<Item = Vec3> {
    MAU.into_iter().map(move |t| a + (b - a) * t)
}

/// Đoạn (đầu, đuôi) lúc nghỉ của khớp k trong chuỗi có `(gốc, [đuôi])` (như `va_cham_toc::diem_nghi`).
pub fn doan_khop(diem: &(Vec3, Vec<Vec3>), k: usize) -> (Vec3, Vec3) {
    let dau = if k == 0 { diem.0 } else { diem.1[k - 1] };
    (dau, diem.1[k])
}

/// Khoảng cách điểm p tới đoạn a–b.
fn kc_doan(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let l2 = ab.length_squared();
    let t = if l2 > 0.0 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * t)
}

/// Bán kính từng khớp (cùng hình dạng `chuoi`): phân vị `phan_vi` ∈ [0, 1] khoảng cách đỉnh → đoạn đốt.
/// `chuoi[i][k]` = chỉ số xương gộp của khớp k chuỗi i; `diem[i]` cùng thứ tự. Khớp không đỉnh nào → 0.
pub fn ban_kinh_khop(dinh: &[Vec3], da: &Da, diem: &[(Vec3, Vec<Vec3>)], chuoi: &[Vec<usize>], phan_vi: f32) -> Vec<Vec<f32>> {
    let so_xuong = chuoi.iter().flatten().copied().max().map_or(0, |m| m + 1);
    let mut cua = vec![(usize::MAX, 0usize); so_xuong];
    for (i, c) in chuoi.iter().enumerate() {
        for (k, &b) in c.iter().enumerate() {
            cua[b] = (i, k);
        }
    }
    let mut ds: Vec<Vec<Vec<f32>>> = chuoi.iter().map(|c| vec![Vec::new(); c.len()]).collect();
    for (v, &p) in dinh.iter().enumerate() {
        if v + 1 >= da.con_tro.len() || !p.is_finite() {
            continue;
        }
        let (a, b) = (da.con_tro[v] as usize, da.con_tro[v + 1] as usize);
        let Some(j) = (a..b).max_by(|&x, &y| da.trong_so[x].total_cmp(&da.trong_so[y]).then(y.cmp(&x))) else { continue };
        let Some(&(i, k)) = cua.get(da.xuong[j] as usize) else { continue };
        if i == usize::MAX || i >= diem.len() || k >= diem[i].1.len() {
            continue;
        }
        let (d0, d1) = doan_khop(&diem[i], k);
        ds[i][k].push(kc_doan(p, d0, d1));
    }
    ds.into_iter()
        .map(|c| {
            c.into_iter()
                .map(|mut x| {
                    if x.is_empty() {
                        return 0.0;
                    }
                    x.sort_by(f32::total_cmp);
                    x[((x.len() - 1) as f32 * phan_vi.clamp(0.0, 1.0)).round() as usize]
                })
                .collect()
        })
        .collect()
}
