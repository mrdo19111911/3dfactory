//! Cắt còn ≤ k ảnh hưởng mỗi đỉnh (sắp ổn định giảm dần), chuẩn hoá lại, báo phần trọng số mất.
//! MAT-4.4 sẽ kiểm ngưỡng (mất trung bình < 1 %, tệ nhất < 15 %). Phần cắt dùng `Da::cat_k` của lõi.

use crate::kieu::{BaoCaoCat, Da};

/// Giữ k xương nặng nhất mỗi đỉnh; `k = 0` = không cắt. Báo cáo tính trên đỉnh có hàng không rỗng.
pub fn cat_k(da: &Da, k: usize) -> (Da, BaoCaoCat) {
    let (ra, lon) = da.cat_k(k);
    let (mut tong_mat, mut so_hang, mut bao) = (0.0f32, 0usize, BaoCaoCat { mat_lon_nhat: lon, ..Default::default() });
    for i in 0..da.so_dinh() {
        let (_, ws) = da.hang(i);
        let tong: f32 = ws.iter().sum();
        if ws.is_empty() || tong <= 0.0 {
            continue;
        }
        let giu: f32 = ra.hang(i).1.len().min(ws.len()) as f32;
        let mut w = ws.to_vec();
        w.sort_by(|a, b| b.total_cmp(a));
        let mat = w[giu as usize..].iter().sum::<f32>() / tong;
        so_hang += 1;
        tong_mat += mat;
        if (giu as usize) < ws.len() {
            bao.so_dinh_bi_cat += 1;
        }
    }
    bao.mat_trung_binh = if so_hang > 0 { tong_mat / so_hang as f32 } else { 0.0 };
    (ra, bao)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn cat_2() {
        let da = Da { con_tro: vec![0, 3, 4], xuong: vec![0, 1, 2, 5], trong_so: vec![0.2, 0.5, 0.3, 1.0] };
        let (r, b) = cat_k(&da, 2);
        assert_eq!(r.hang(0), (&[1u32, 2][..], &[0.625f32, 0.375][..]));
        assert_eq!(b.so_dinh_bi_cat, 1);
        assert!((b.mat_lon_nhat - 0.2).abs() < 1e-6 && (b.mat_trung_binh - 0.1).abs() < 1e-6);
        // k = 0: không cắt, chỉ xếp lại giảm dần.
        assert_eq!(cat_k(&da, 0).0.hang(0).0, &[1u32, 2, 0]);
    }
}
