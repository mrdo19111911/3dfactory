//! DONG-8.2: BVH do `cong_cu/fbx_sang_bvh.py` (Blender nền) sinh ra từ một FBX → đọc bằng 6.1 → `bvh_sang_cd` →
//! `anh_xa_ten` → `gan_vrm` về khung giả → 6.5 `sau_nhap`: T-truot ≤ 3 mm (cùng cách đo `tests/sau_nhap.rs`).
//! Đường dẫn BVH lấy từ biến môi trường `DONG_8_2_BVH`; `DONG_8_2_DI_TOI=1` nếu clip đi tới (mặc định: tại chỗ,
//! lặp kín); `DONG_8_2_QD` = quãng đường chu kỳ nguồn (mét; clip tại chỗ cần để dò khoảng chạm). Vòng kín thử: BVH đi bộ (golden) → Blender nhập → xuất FBX → script sản phẩm → BVH này.

use xuong_dong::gia::khung_gia;
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_nhap::kieu::*;

#[test]
#[ignore = "cần BVH sinh từ Blender; đặt DONG_8_2_BVH"]
fn bvh_tu_fbx_qua_blender_truot_duoi_3mm() {
    let duong = std::env::var("DONG_8_2_BVH").expect("đặt DONG_8_2_BVH tới BVH do fbx_sang_bvh.py sinh");
    let chu = std::fs::read_to_string(&duong).unwrap();
    let b = doc_bvh(&chu).expect("bộ đọc 6.1 phải đọc được BVH");
    let (kn, cdn) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
    let ten: Vec<String> = kn.xuong.iter().map(|x| x.ten.clone()).collect();
    let (xa, la) = anh_xa_ten(&ten);
    println!("{} khung, {} xương, {} fps; {} xương ánh xạ, {} tên lạ", cdn.so_khung, kn.so_xuong(), cdn.fps, xa.len(), la.len());
    assert!(xa.len() >= 20 && cdn.so_khung > 1);
    let kd = khung_gia(0, true, &[]);
    let mut cd = gan_vrm(&kn, &cdn, &xa, &kd);
    let tai_cho = std::env::var("DONG_8_2_DI_TOI").is_err();
    cd.lap = true;
    cd.meta.insert("tai_cho".into(), tai_cho.to_string());
    // Quãng đường chu kỳ của nguồn (BVH không mang): người dùng khai khi nhập, nhân tỉ lệ chiều cao hông như sau_nhap.rs.
    let qd: f64 = std::env::var("DONG_8_2_QD").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let (hn, hd) = (xa[&TenVrm::Hips], kd.vrm_xuong(TenVrm::Hips).unwrap());
    let ti_le = (kd.dau(hd).y / kn.dau(hn).y) as f64;
    cd.meta.insert("quang_duong_chu_ky".into(), format!("{}", qd * ti_le));
    let bang = bang_gioi_han();
    let cham_goc = do_khoang_cham(&kd, &cd);
    let truot_truoc = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: cham_goc, moc: vec![] });
    let chim0 = do_chim(&kd, &cd);
    let cham = sau_nhap(&kd, &mut cd, &bang);
    let truot = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: cham.clone(), moc: vec![] });
    let chim = do_chim(&kd, &cd);
    let vuot = kiem_chuyen_dong(&kd, &cd, &bang).iter().filter(|v| v.do_vuot > 0.5).count();
    println!(
        "T-truot: trước 6.5 {truot_truoc:.3} mm, sau 6.5 {truot:.3} mm ({} khoảng chạm); chìm {chim0:.3} → {chim:.3} mm; vượt >0,5°: {vuot}",
        cham.len()
    );
    assert!(cham.len() >= 4, "dò được < 4 khoảng chạm");
    assert!(truot <= 3.0, "T-truot {truot:.3} mm > 3 mm");
}
