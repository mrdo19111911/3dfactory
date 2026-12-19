//! `doi_xung` dùng chung cho `chay.rs` và `di_bo.rs`.
use xuong_dong_tac::kieu::*;

/// Đối xứng trái ↔ phản chiếu phải lệch nửa chu kỳ (mm, độ); clip tại chỗ.
pub fn doi_xung(k: &BoKhung, cd: &ChuyenDong) -> (f64, f64) {
    let n = cd.so_khung;
    let w: Vec<Vec<M4>> = (0..n).map(|f| the_gioi_d(k, cd, f)).collect();
    let g = |v: V3| V3::new(-v.x, v.y, v.z);
    let (mut mp, mut mh): (f64, f64) = (0.0, 0.0);
    for t in TenVrm::TAT_CA.into_iter().filter(|t| t.ben() == Some(Ben::Trai)) {
        let (Some(i), Some(j)) = (k.vrm_xuong(t), k.vrm_xuong(t.doi_ben())) else { continue };
        for f in 0..n {
            let (a, b) = (&w[f][i], &w[(f + n / 2) % n][j]);
            mp = mp.max((a.w_axis.truncate() - g(b.w_axis.truncate())).length());
            let (da, db) = (a.y_axis.truncate(), g(b.y_axis.truncate()));
            mh = mh.max(da.cross(db).length().atan2(da.dot(db)));
        }
    }
    (mp * 1000.0, mh.to_degrees())
}
