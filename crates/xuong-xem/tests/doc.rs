//! Test tích hợp cho `doc::doc_glb`: file thật (tự bỏ qua nếu thiếu) + một GLB tối thiểu tự dựng (`doc_glb_nho`).

mod doc_glb_nho;

use glam::{Mat4, Vec3};
use std::path::Path;
use xuong_xem::doc::doc_glb;
use xuong_xem::kieu::NhanVat;

const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";
const ONG: &str = "D:/single-person-v4/viewer/song/thu_b.glb";

/// Các bất biến mọi file có xương phải giữ.
fn kiem_chung(nv: &NhanVat) {
    for (i, x) in nv.xuong.iter().enumerate() {
        if let Some(c) = x.cha {
            assert!(c < i, "xương {i} ({}) có cha {c} đứng sau", x.ten);
        }
    }
    for t in &nv.tam {
        assert!(t.iter().all(|&i| (i as usize) < nv.dinh.len()));
    }
    let da = nv.da.as_ref().expect("phải có da");
    assert_eq!(da.con_tro.len(), nv.dinh.len() + 1);
    assert_eq!(da.xuong.len(), da.trong_so.len());
    for c in da.con_tro.windows(2) {
        let (a, b) = (c[0] as usize, c[1] as usize);
        if a == b {
            continue;
        }
        assert!(da.xuong[a..b].iter().all(|&x| (x as usize) < nv.xuong.len()));
        assert!(da.trong_so[a..b].iter().all(|&w| w > 0.0));
        let tong: f32 = da.trong_so[a..b].iter().sum();
        assert!((tong - 1.0).abs() < 1e-4, "tổng trọng số = {tong}");
    }
    // Tư thế nghỉ: thế giới × nghịch đảo gắn ≈ đơn vị.
    let mut the_gioi: Vec<Mat4> = Vec::new();
    for x in &nv.xuong {
        let m = x.nghi.ma_tran();
        the_gioi.push(x.cha.map_or(m, |c| the_gioi[c] * m));
    }
    for (x, tg) in nv.xuong.iter().zip(&the_gioi) {
        let lech = (*tg * x.nghich_gan).abs_diff_eq(Mat4::IDENTITY, 1e-4);
        assert!(lech, "xương {}: thế giới × nghich_gan lệch đơn vị", x.ten);
    }
    for h in &nv.hinh {
        assert_eq!(h.chi_so.len(), h.delta.len());
        assert!(h.delta.iter().all(|d| *d != Vec3::ZERO));
    }
    for a in &nv.hoat_anh {
        for k in &a.kenh {
            assert!(k.xuong < nv.xuong.len());
            assert!(k.t.as_ref().map_or(true, |v| v.len() == a.so_khung));
            assert!(k.r.as_ref().map_or(true, |v| v.len() == a.so_khung));
            assert!(k.s.as_ref().map_or(true, |v| v.len() == a.so_khung));
        }
        for (h, v) in &a.hinh {
            assert!(*h < nv.hinh.len() && v.len() == a.so_khung);
        }
    }
}

#[test]
fn nguoi_khung_that() {
    if !Path::new(NGUOI).exists() {
        eprintln!("bỏ qua: không có {NGUOI}");
        return;
    }
    let nv = doc_glb(Path::new(NGUOI)).expect("đọc được nguoi_khung.glb");
    assert_eq!(nv.dinh.len(), 36030);
    assert_eq!(nv.tam.len(), 71980);
    // 54 xương chính + xương phụ; số xương phụ đổi theo bản `bo_xuong/phu.py` (từng là 40, nay 56) nên không ghi cứng
    assert!(nv.xuong.len() >= 54, "số xương = {}", nv.xuong.len());
    let da = nv.da.as_ref().unwrap();
    println!("nhieu_nhat = {}", da.nhieu_nhat());
    assert!(da.nhieu_nhat() > 4 && da.nhieu_nhat() <= 8, "nhieu_nhat = {}", da.nhieu_nhat());
    assert_eq!(nv.hinh.len(), 24);
    assert!(nv.hinh.iter().any(|h| h.ten == "eyeBlinkLeft"));
    assert!(nv.hinh.iter().all(|h| !h.chi_so.is_empty()));
    assert_eq!(nv.hoat_anh.len(), 1);
    let a = &nv.hoat_anh[0];
    println!("hoat anh {} fps {} khung {} kenh {} hinh {}", a.ten, a.fps, a.so_khung, a.kenh.len(), a.hinh.len());
    assert_eq!(a.ten, "di_bo");
    assert_eq!(a.so_khung, 32);
    assert!((a.fps - 30.0).abs() < 1e-3);
    assert!(!a.kenh.is_empty());
    kiem_chung(&nv);
}

#[test]
fn ong_nho_that() {
    if !Path::new(ONG).exists() {
        eprintln!("bỏ qua: không có {ONG}");
        return;
    }
    let nv = doc_glb(Path::new(ONG)).expect("đọc được thu_b.glb");
    assert_eq!(nv.xuong.len(), 4);
    assert!(!nv.dinh.is_empty() && !nv.tam.is_empty());
    kiem_chung(&nv);
}

#[test]
fn tep_khong_ton_tai_tra_loi() {
    let e = doc_glb(Path::new("khong_co_tep_nay.glb")).unwrap_err();
    assert!(e.contains("Không mở được"), "{e}");
}

#[test]
fn glb_tu_dung() {
    let tep = std::env::temp_dir().join(format!("xuong_xem_thu_doc_{}.glb", std::process::id()));
    std::fs::write(&tep, doc_glb_nho::dung_glb()).unwrap();
    let kq = doc_glb(&tep);
    let _ = std::fs::remove_file(&tep);
    let nv = kq.expect("đọc được GLB tự dựng");
    kiem_chung(&nv);
    assert_eq!((nv.dinh.len(), nv.tam.len()), (3, 1));
    // Skin liệt kê con trước cha → phải xếp lại; nút gốc không-joint nhân vào `nghi` của "cha".
    assert_eq!(nv.xuong[0].ten, "cha");
    assert_eq!(nv.xuong[0].cha, None);
    assert!(nv.xuong[0].nghi.t.abs_diff_eq(Vec3::new(1.0, 2.0, 0.0), 1e-6));
    assert_eq!(nv.xuong[1].ten, "con");
    assert_eq!(nv.xuong[1].cha, Some(0));
    // Da: đỉnh 0 chia đôi (2,2 → 0,5; 0,5), đỉnh 1 gom hai bộ, đỉnh 2 một xương "con" (chỉ số mới 1).
    let da = nv.da.as_ref().unwrap();
    assert_eq!(da.con_tro, vec![0, 2, 4, 5]);
    assert_eq!(da.xuong, vec![1, 0, 0, 1, 1]);
    assert!(da.trong_so.iter().zip([0.5, 0.5, 0.5, 0.5, 1.0]).all(|(a, b)| (a - b).abs() < 1e-6));
    assert_eq!(da.nhieu_nhat(), 2);
    // Nút gạt thưa, có tên.
    assert_eq!(nv.hinh.len(), 1);
    assert_eq!(nv.hinh[0].ten, "cuoi");
    assert_eq!(nv.hinh[0].chi_so, vec![1]);
    assert_eq!(nv.hinh[0].delta, vec![Vec3::new(0.0, 0.5, 0.0)]);
    // Hoạt ảnh: mốc đều 0,5 s → 2 fps, 3 khung.
    let a = &nv.hoat_anh[0];
    assert_eq!((a.ten.as_str(), a.fps, a.so_khung), ("thu", 2.0, 3));
    assert_eq!(a.kenh.len(), 2);
    let (cha, con) = (&a.kenh[0], &a.kenh[1]);
    assert_eq!((cha.xuong, con.xuong), (0, 1));
    assert_eq!(con.t.as_ref().unwrap()[1], Vec3::new(0.0, 2.0, 0.0));
    assert!(con.r.is_none() && con.s.is_none());
    // "cha" có tổ tiên không-joint → giá trị đã nhân dời (1,0,0), đủ cả t/r/s.
    assert!(cha.t.as_ref().unwrap()[2].abs_diff_eq(Vec3::new(1.0, 4.0, 0.0), 1e-6));
    assert!(cha.r.is_some() && cha.s.is_some());
}
