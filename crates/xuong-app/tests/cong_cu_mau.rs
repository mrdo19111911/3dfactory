//! D29: lấy lại màu từ nhân vật đã gửi khi công cụ chỉ trả hình học. Luật chi tiết có test đơn vị ở `cong_cu/muon_mau.rs`;
//! đây là phép thử chạy tay trên hai tệp mẫu thật (chỉ đọc).
use std::path::PathBuf;
use xuong_app::cong_cu::muon_mau::{muon, thieu_anh};

fn tep(con: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../xuong_ra/cong_cu").join(con)
}

#[test]
#[ignore = "cần hai tệp mẫu thật hullyeah_don trong xuong_ra/cong_cu"]
fn muon_mau_tep_that_hullyeah_don() {
    let (vao_p, ra_p) = (tep("_nhap/hullyeah_don/vao.glb"), tep("hullyeah_don_mesh.glb"));
    if !vao_p.is_file() || !ra_p.is_file() {
        eprintln!("bỏ qua: thiếu tệp mẫu");
        return;
    }
    let vao = xuong_glb::kieu::doc_tep(&vao_p).expect("đọc vao.glb");
    let mut ra = xuong_glb::kieu::doc_tep(&ra_p).expect("đọc tệp ra");
    let truoc: Vec<String> = ra.vat_lieu.iter().map(|v| v.ten.clone()).collect();
    let thieu = thieu_anh(&ra);
    let ra0 = ra.vat_lieu.clone();
    let (n, m) = muon(&mut ra, &vao);
    for t in ["mong", "vai"] {
        let (a, b) = (vao.vat_lieu.iter().find(|v| v.ten == t), ra0.iter().find(|v| v.ten == t));
        println!("KQ2 {t}: gửi {:?} | ra {:?}", a.map(|v| (v.mau_goc, v.anh_mau, v.anh_phap, v.anh_kim_nham)), b.map(|v| (v.mau_goc, v.anh_mau, v.anh_phap, v.anh_kim_nham)));
    }
    println!("KQ mượn {n}/{m}; vật liệu dùng thiếu ảnh trước: {}", thieu.len());
    for &i in &thieu {
        let theo_ten = vao.vat_lieu.iter().any(|v| v.ten == truoc[i]);
        let v = &ra.vat_lieu[i];
        println!("KQ [{i}] {:?} → {:?} | {} | ảnh {:?}", truoc[i], v.ten, if theo_ten { "theo tên" } else { "theo vị trí/không" }, v.anh_mau);
    }
    let dung: std::collections::BTreeSet<usize> = ra.nhan_vat.nhom_hieu_luc().iter().map(|g| g.vat_lieu as usize).collect();
    for &i in &dung {
        let v = &ra.vat_lieu[i];
        assert!(v.anh_mau.is_some() || v.mau_goc[..3] != [1.0; 3], "vật liệu {i} {:?} vẫn trắng", v.ten);
    }
    assert!(ra.anh.len() <= vao.anh.len(), "ảnh chép dư");
    println!("KQ {} vật liệu đang dùng, {} ảnh sau khi mượn", dung.len(), ra.anh.len());
}
