//! Ghi luật xương phụ (`ghi_chu["xuong_phu"]`) cho golden `nguoi_phu`. Golden npz của Python không mang
//! `khung.meta["phu"]`, nên dựng lại bằng chính miền DA: `xuong_phu::chuoi::them_chuoi(nguoi_k8, ba_loai())` (cấu
//! hình V1, 174 xương — đúng bộ đã sinh nguoi_phu). Trước khi dùng, KIỂM khung (tên, cha, nghỉ) và da trùng golden
//! nguoi_phu (ghi chỉ đúng khi rig trùng). Tính một lần mỗi tiến trình test.

use std::collections::HashMap;
use std::sync::OnceLock;
use xuong_kieu::kieu::{Da, NhanVat};

/// Trọng số (đỉnh, tên xương) → w.
fn bang_da(nv: &NhanVat) -> HashMap<(usize, String), f32> {
    let da: &Da = nv.da.as_ref().unwrap();
    let mut m = HashMap::new();
    for i in 0..nv.dinh.len() {
        for o in da.con_tro[i] as usize..da.con_tro[i + 1] as usize {
            *m.entry((i, nv.khung.xuong[da.xuong[o] as usize].ten.clone())).or_insert(0.0) += da.trong_so[o];
        }
    }
    m
}

/// Chuỗi ghi của nguoi_phu (panic nếu rig dựng lại không trùng golden).
pub fn ghi_nguoi_phu() -> &'static str {
    static GHI: OnceLock<String> = OnceLock::new();
    GHI.get_or_init(|| {
        let k8 = super::nguoi_tho(&super::vang("nguoi_k8"), "nguoi_k8");
        let np = xuong_phu::chuoi::them_chuoi(&k8, &xuong_phu::chuoi::ba_loai()).expect("them_chuoi nguoi_k8");
        let g = super::nguoi_tho(&super::vang("nguoi_phu"), "nguoi_phu");
        assert_eq!(np.khung.so_xuong(), g.khung.so_xuong(), "số xương rig dựng lại");
        let mut lk = 0f32;
        for (a, b) in np.khung.xuong.iter().zip(&g.khung.xuong) {
            assert_eq!((&a.ten, a.cha), (&b.ten, b.cha), "tên/cha xương");
            lk = lk.max((a.nghi - b.nghi).abs().to_cols_array().iter().fold(0.0, |m, x| m.max(*x)));
        }
        let (da_a, da_b) = (bang_da(&np), bang_da(&g));
        let mut lw = 0f32;
        for (khoa, w) in da_a.iter().filter(|(_, w)| **w > 1e-6) {
            lw = lw.max((w - da_b.get(khoa).copied().unwrap_or(0.0)).abs());
        }
        for (khoa, w) in da_b.iter().filter(|(_, w)| **w > 1e-6) {
            lw = lw.max((w - da_a.get(khoa).copied().unwrap_or(0.0)).abs());
        }
        println!("DO ghi_phu_dung_lai: khung lech {lk:e}, da lech {lw:e}");
        // Ngưỡng như DA-2.7 (golden Python vs Rust: khung 1e-6, da 5e-6), nới 1e-5 vì khung/da ở đây đi qua golden XUAT.
        assert!(lk <= 1e-5 && lw <= 1e-5, "rig dựng lại khác golden nguoi_phu: khung {lk}, da {lw}");
        np.ghi_chu[xuong_phu::kieu::KHOA_GHI_CHU].clone()
    })
}
