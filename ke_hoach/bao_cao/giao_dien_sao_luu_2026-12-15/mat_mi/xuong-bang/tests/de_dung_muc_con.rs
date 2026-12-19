//! Thẻ Dáng người chia mục con (thiết kế 2026-12-16): 709 thanh Antonia mỗi thanh đúng một vùng + một phần;
//! số thanh đếm từ dữ liệu; chọn mục không phát lệnh; ô tìm phẳng xuyên mục; nhóm đóng không dựng hàng.
mod chung;
use chung::*;
use std::collections::HashSet;
use xuong_bang::kieu::*;
use xuong_bang::tao_than::{dem_muc, BangTaoThan};
use xuong_bang::ten_viet;

const TEN_709: &str = include_str!("du_lieu/thanh_709.txt");

fn xem_709() -> XemTaoThan {
    let mut t: Vec<ThanhXem> =
        TEN_709.lines().map(|s| ThanhXem { ten: s.to_string(), nhom: "cu".into(), min: -1.0, max: 1.0, mac_dinh: 0.0, gia_tri: 0.0 }).collect();
    ten_viet::xep_thanh(&mut t);
    XemTaoThan { thanh: t, ..Default::default() }
}

#[test]
fn moi_thanh_dung_mot_vung_va_mot_phan() {
    let xem = xem_709();
    assert_eq!(xem.thanh.len(), 709);
    assert_eq!(xem.thanh.iter().map(|t| &t.ten).collect::<HashSet<_>>().len(), 709);
    let mut dem = vec![0usize; 6];
    let mut theo_phan: Vec<Vec<usize>> = (0..6).map(|k| vec![0; ten_viet::phan(ten_viet::vung(k).unwrap()).len()]).collect();
    for t in &xem.thanh {
        let k = (0..6).find(|&k| ten_viet::vung(k) == Some(t.nhom.as_str())).unwrap_or_else(|| panic!("{:?} không thuộc vùng nào: {:?}", t.ten, t.nhom));
        dem[k] += 1;
        theo_phan[k][ten_viet::phan_cua(&t.nhom, &t.ten)] += 1;
    }
    println!("vùng: {dem:?}; phần: {theo_phan:?}");
    assert_eq!(dem.iter().sum::<usize>(), 709);
    for k in 0..6 {
        assert_eq!(theo_phan[k].iter().sum::<usize>(), dem[k], "vùng {k}");
        assert!(theo_phan[k].iter().all(|&n| n > 0), "phần rỗng ở vùng {k}: {:?}", theo_phan[k]);
    }
    // 10 thanh chính đều là thanh thật; số mục đếm từ dữ liệu
    let d = dem_muc(&xem.thanh);
    assert_eq!(d[0].0, 10);
    assert_eq!((1..7).map(|k| d[k].0 as usize).collect::<Vec<_>>(), dem);
}

#[test]
fn chon_muc_khong_phat_lenh_va_xoa_loc() {
    let xem = xem_709();
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangTaoThan::default());
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    let o = b.loc.o;
    assert!(p.go(&mut b, &xem, o, "eo").is_empty());
    assert!(!b.ds.da_ve.is_empty());
    b.chon_muc(2);
    assert!(b.loc.chu().is_empty() && !b.ds.chi_da_chinh && b.ds.muc == 2 && b.ds.phan_mo == 0);
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
}

#[test]
fn tim_phang_xuyen_muc_va_phan_dong_khong_dung_hang() {
    let xem = xem_709();
    let (mut p, mut b) = (Phien::moi(1280.0, 3000.0), BangTaoThan::default());
    b.chon_muc(1);
    p.khung(&mut b, &xem, vec![]);
    let (so_hang, mo) = (b.ds.da_ve.len(), ten_viet::phan("Đầu và mặt")[0]);
    let n0 = xem.thanh.iter().filter(|t| t.nhom == "Đầu và mặt" && ten_viet::phan_cua(&t.nhom, &t.ten) == 0).count();
    // 122 hàng không vừa màn 3000 điểm: hàng ngoài vùng nhìn thấy không dựng → dựng ≤ n0, và chỉ của phần đầu
    assert!(so_hang > 0 && so_hang <= n0, "phần \"{mo}\": dựng {so_hang}/{n0}");
    assert!(b.ds.da_ve.iter().all(|(i, _)| ten_viet::phan_cua("Đầu và mặt", &xem.thanh[*i as usize].ten) == 0));
    b.chon_muc(0);
    let o = b.loc.o;
    p.khung(&mut b, &xem, vec![]);
    p.go(&mut b, &xem, o, "dài");
    let ra: Vec<_> = b.ds.da_ve.iter().map(|(i, _)| xem.thanh[*i as usize].nhom.as_str()).collect();
    assert!(ra.contains(&"Tay") && ra.contains(&"Chân"), "{ra:?}");
}
