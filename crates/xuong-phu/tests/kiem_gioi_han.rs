//! Người kiểm DA-2.10 vòng 5: đo xem `gioi_han_k` có giữ tổng trọng số THÔ mỗi đỉnh = trước khi cắt không (chưa chuẩn hoá).
//! Nạp thẳng `src/ngon/gioi_han.rs` (hàm `pub(super)`), dựng bộ trọng số từ GOC_GON với k_dinh = 0 (không cắt).
//! Chạy: `cargo test -p xuong-phu --test kiem_gioi_han -- --nocapture`.

mod kieu {
    pub use xuong_phu::kieu::*;
}
#[path = "../src/ngon/gioi_han.rs"]
mod gioi_han;

use xuong_phu::chuoi::{ba_loai, them_chuoi};
use xuong_phu::gia::ban_tay_gia;
use xuong_phu::kieu::GhiPhu;
use xuong_phu::ngon::{them_vao, CauHinhNgon};
use xuong_phu::trong_so::da_bo_ba;

fn tong(bb: &xuong_phu::kieu::BoBa, n: usize) -> Vec<f64> {
    let mut t = vec![0.0; n];
    for (&h, &g) in bb.hang.iter().zip(&bb.gt) {
        t[h as usize] += g;
    }
    t
}

#[test]
fn kiem_gioi_han_giu_tong_trong_so() {
    let nv0 = them_chuoi(&ban_tay_gia(true), &ba_loai()).unwrap();
    let nv = them_vao(&nv0, &CauHinhNgon { k_dinh: 0, ..CauHinhNgon::GOC_GON }).unwrap();
    let ghi = GhiPhu::doc_tu(&nv).unwrap();
    let (bb, n) = (da_bo_ba(nv.da.as_ref().unwrap()), nv.dinh.len());
    let ra = gioi_han::gioi_han_k(&bb, n, 6, nv0.khung.so_xuong(), &nv.khung, &ghi);
    let (a, b) = (tong(&bb, n), tong(&ra, n));
    let mut dem_hang = vec![0usize; n];
    ra.hang.iter().for_each(|&h| dem_hang[h as usize] += 1);
    let (mut mat, mut max_mat, mut doi) = (0, 0.0f64, 0);
    for v in 0..n {
        let d = a[v] - b[v];
        if d.abs() > 1e-9 {
            mat += 1;
            max_mat = max_mat.max(d.abs());
        }
        doi += usize::from(dem_hang[v] != bb.hang.iter().filter(|&&h| h as usize == v).count());
    }
    println!("DO dinh_bi_cat={doi} dinh_mat_tong={mat}/{n} mat_max={max_mat:.3e}");
    assert!(doi > 0, "không có đỉnh nào bị cắt: test vô nghĩa");
    // Đo thực (vòng 5): 148/1400 đỉnh mất tổng thô (max ~0,10) vì múi bỏ không có chỗ dồn / xương cũ yếu bị bỏ, rồi
    // chuẩn hoá lại ở `Da`. Test chỉ chặn mức mất không tệ hơn số đo, KHÔNG khẳng định "không mất" (doc nói quá).
    assert!(max_mat < 0.15, "mất tổng trọng số thô tới {max_mat:e} ở {mat} đỉnh");
}
