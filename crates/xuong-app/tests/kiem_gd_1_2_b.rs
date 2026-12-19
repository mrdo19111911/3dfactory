//! Kiểm độc lập GD-1.2, phần 2: giới hạn 500 bước (kể cả một lần kéo 2000 lệnh) và tốc độ trên DuAn thực tế.
use std::time::Instant;
use xuong_app::kieu::*;
use xuong_app::lich_su::{LichSu, GIOI_HAN};

fn dat(ls: &mut LichSu, da: &mut DuAn, ten: &str, v: f32) {
    ls.thuc_hien(da, &Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) });
}

#[test]
fn gioi_han_500_buoc() {
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    let mut moc = vec![da.clone()];
    for i in 0..700 {
        if i == 650 {
            // một lần kéo 2000 lệnh vẫn chỉ tốn 1 bước trong hạn mức
            ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
            for j in 0..2000 {
                dat(&mut ls, &mut da, "keo", j as f32 + 1.0);
            }
            ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
        } else {
            dat(&mut ls, &mut da, &format!("k{}", i % 5), i as f32 + 1.0);
        }
        moc.push(da.clone());
        assert!(ls.so_buoc_lui() <= GIOI_HAN);
    }
    assert_eq!(GIOI_HAN, 500);
    assert_eq!(ls.so_buoc_lui(), 500, "phải giữ đúng 500 bước mới nhất");
    for k in 0..500 {
        assert!(ls.hoan_tac(&mut da), "hoàn tác lần {k}");
    }
    assert!(!ls.hoan_tac(&mut da), "bước 501 phải false (đã bỏ)");
    assert_eq!(da, moc[200], "500 bước cũ nhất phải là trạng thái sau bước 200");
    for _ in 0..500 {
        assert!(ls.lam_lai(&mut da));
    }
    assert_eq!(da, moc[700]);
    // đầy 500 rồi làm lại/hoàn tác xen kẽ không phình
    for _ in 0..300 {
        ls.hoan_tac(&mut da);
        ls.lam_lai(&mut da);
        assert_eq!(ls.so_buoc_lui(), 500);
    }
}

#[test]
fn toc_do_tren_du_an_thuc_te() {
    // 60 thanh thân + 52 núm + 110 xương xoay tay: mỗi lệnh phải rẻ (LichSu nhân bản DuAn mỗi lệnh)
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    for i in 0..60 {
        dat(&mut ls, &mut da, &format!("thanh{i}"), 0.5);
    }
    for i in 0..110 {
        ls.thuc_hien(&mut da, &Lenh::XoayXuong { xuong: format!("xuong{i}"), cu: None, moi: Some(Quat::from_rotation_x(0.3)) });
    }
    let t = Instant::now();
    ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
    for i in 0..10_000 {
        dat(&mut ls, &mut da, "thanh3", i as f32 + 1.0);
    }
    ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
    let us = t.elapsed().as_secs_f64() * 1e6 / 10_000.0;
    println!("[GD-1.2] {us:.1} µs / lệnh kéo trên DuAn 170 khoá (debug)");
    assert!(us < 2000.0, "quá chậm: {us} µs/lệnh");
}
