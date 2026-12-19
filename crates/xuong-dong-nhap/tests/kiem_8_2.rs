//! DONG-8.2 (kiểm độc lập): bảo vệ test `fbx_qua_blender.rs` khỏi "đỏ giả/xanh giả".
//! Clip đứng yên (không chạm đất đổi nhịp) đi qua cùng đường BVH → 6.1 → gan_vrm → sau_nhap phải cho < 4 khoảng
//! chạm, tức `assert!(cham.len() >= 4)` của test 8.2 sẽ báo đỏ (không để T-truot = 0 qua ngầm).
//! Không cần Blender.

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia};
use xuong_dong_do::kieu::do_truot;
use xuong_dong_nhap::kieu::*;

#[test]
fn clip_dung_yen_khong_du_khoang_cham_de_qua_cong() {
    let k = khung_gia(0, true, &[]);
    let cd0 = chuyen_dong_nghi_gia(&k, 30, 30.0);
    let b = doc_bvh(&ghi_bvh(&k, &cd0, 1.0)).unwrap();
    let (kn, cdn) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
    let ten: Vec<String> = kn.xuong.iter().map(|x| x.ten.clone()).collect();
    let (xa, _) = anh_xa_ten(&ten);
    let mut cd = gan_vrm(&kn, &cdn, &xa, &k);
    cd.lap = true;
    cd.meta.insert("tai_cho".into(), "true".into());
    cd.meta.insert("quang_duong_chu_ky".into(), "1.495".into());
    let cham = sau_nhap(&k, &mut cd, &bang_gioi_han());
    let truot = do_truot(&k, &DongTacRa { cd: cd.clone(), cham: cham.clone(), moc: vec![] });
    println!("clip đứng yên: {} khoảng chạm, T-truot {truot:.3} mm", cham.len());
    assert!(cham.len() < 4, "clip đứng yên không được tính là có ≥ 4 khoảng chạm");
}
