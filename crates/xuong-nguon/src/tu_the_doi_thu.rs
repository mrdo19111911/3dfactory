//! Test NGUON-4.6 trên nhân vật giả: tên lạ → lỗi; tư thế rỗng = nghỉ; LBS lõi khớp `tu_the_ncm::dat_tu_the`
//! (đã đổi trục) cả khi xương gốc lệch tâm.

use super::*;
use crate::dung::tu_newcharmorph;
use crate::gia::{ncm_gia_rigify, tham_so_gia};
use xuong_kieu::kieu::{lbs, tu_the_khung, TuThe, TuyChonDung};

fn dung_gia() -> KetQuaDung {
    tu_newcharmorph(&ncm_gia_rigify(), &tham_so_gia(), &TuyChonDung::default()).unwrap()
}

#[test]
fn ten_la_la_loi() {
    let tt = BTreeMap::from([("khong_co".to_string(), [0.1, 0.0, 0.0])]);
    assert!(matches!(sang_chuyen_dong(&dung_gia(), &tt), Err(LoiNguon::TenLa { loai: "xương", .. })));
}

#[test]
fn rong_la_nghi() {
    let kq = dung_gia();
    let cd = sang_chuyen_dong(&kq, &BTreeMap::new()).unwrap();
    assert_eq!((cd.so_khung, cd.so_xuong, cd.ten.as_str(), cd.fps), (1, 6, "tu_the", 30.0));
    assert_eq!(cd.meta["nguon"], "\"tu_the newcharmorph\"");
    assert!(cd.xoay.iter().all(|q| *q == glam::Quat::IDENTITY));
    cd.kiem(&kq.nv.khung).unwrap();
}

#[test]
fn lbs_khop_dat_tu_the_nguon() {
    // Gốc không có khớp đầu → tâm xoay nguồn = gốc toạ độ ≠ đầu xương (như `goc` của Antonia).
    let mut nv = ncm_gia_rigify();
    if let Some(x) = nv.xuong.as_mut() {
        x.khop_dau[0] = -1;
    }
    let kq = tu_newcharmorph(&nv, &tham_so_gia(), &TuyChonDung::default()).unwrap();
    let x = nv.xuong.as_ref().unwrap();
    // Mọi xương xoay ≤ 40°, gốc 35° quanh trục lệch → có tịnh tiến gốc (tâm nguồn ≠ đầu xương).
    let goc: Vec<[f64; 3]> = (0..x.so_xuong()).map(|b| [0.3 - 0.1 * b as f64, 0.2, 0.15 * (b % 3) as f64]).collect();
    let tt: BTreeMap<String, [f64; 3]> = x.ten.iter().cloned().zip(goc.iter().copied()).collect();
    let cd = sang_chuyen_dong(&kq, &tt).unwrap();
    cd.kiem(&kq.nv.khung).unwrap();
    // Đáp án: LBS nguồn trên lưới nghỉ hệ Python (lưới của dung đổi ngược trục), rồi đổi sang glTF.
    let dinh_py: Vec<DVec3> = kq.nv.dinh.iter().map(|p| doi_truc::diem_nguoc(*p).as_dvec3()).collect();
    let goc_d: Vec<DVec3> = goc.iter().map(|g| DVec3::from_array(*g)).collect();
    let dap_an = crate::tu_the_ncm::dat_tu_the(x, &dinh_py, &goc_d).unwrap();
    let (mut t, mut ra) = (TuThe::default(), Vec::new());
    tu_the_khung(&kq.nv, &cd, 0, &mut t);
    lbs(&kq.nv, &t, &mut ra);
    let lech = ra.iter().zip(&dap_an).map(|(a, b)| (a.as_dvec3() - doi_truc::diem_d(*b)).length()).fold(0.0, f64::max);
    println!("giả: lệch LBS lõi vs dat_tu_the nguồn = {lech:.3e} m");
    assert!(lech <= 2e-5, "lệch {lech}");
    // Tra theo tên (thứ tự xương lõi có thể khác nguồn sau khi sắp cha trước con).
    let b_goc = kq.nv.khung.vi_tri("goc").expect("khung thiếu xương 'goc'");
    assert!(kq.tam_xoay[b_goc].is_some(), "gốc giả phải lệch tâm để thử tịnh tiến");
}
