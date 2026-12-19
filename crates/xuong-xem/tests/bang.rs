//! Thử module `bang`: ap_tay, ke_thua, doan_xuong (chạy ve_bang không cần cửa sổ: `bang_ve.rs`).

mod nv_lon;

use glam::{EulerRot, Mat4, Quat, Vec3};
use nv_lon::nhan_vat_lon;
use xuong_xem::bang::{ap_tay, doan_xuong, TrangThai};
use xuong_xem::gia::nhan_vat_gia;
use xuong_xem::kieu::*;

/// Ma trận thế giới của mọi xương ở tư thế đã cho (cha trước con).
fn the_gioi(nv: &NhanVat, tu_the: &TuThe) -> Vec<Mat4> {
    let mut ra: Vec<Mat4> = Vec::with_capacity(nv.xuong.len());
    for (i, x) in nv.xuong.iter().enumerate() {
        let m = tu_the.cuc_bo[i].ma_tran();
        ra.push(match x.cha {
            Some(c) => ra[c] * m,
            None => m,
        });
    }
    ra
}

#[test]
fn ap_tay_xoay_va_nut_gat() {
    let nv = nhan_vat_gia(8, 5);
    let mut tt = TrangThai::moi(&nv);
    let mut tu_the = nv.tu_the_nghi();
    let san = Quat::from_rotation_z(0.4);
    tu_the.cuc_bo[1].r = san;
    tu_the.hinh[0] = 0.25;
    let truoc = tu_the.clone();

    // chưa chỉnh gì thì không đổi gì
    ap_tay(&nv, &tt, &mut tu_the);
    assert_eq!(tu_the.cuc_bo, truoc.cuc_bo);
    assert_eq!(tu_the.hinh, truoc.hinh);

    tt.xoay_tay[1] = [30.0, -45.0, 90.0];
    tt.hinh_tay[0] = Some(0.8);
    ap_tay(&nv, &tt, &mut tu_the);
    let mong = san * Quat::from_euler(EulerRot::XYZ, 30f32.to_radians(), (-45f32).to_radians(), 90f32.to_radians());
    assert!(tu_the.cuc_bo[1].r.angle_between(mong) < 1e-5, "xoay sai: {:?} != {mong:?}", tu_the.cuc_bo[1].r);
    assert_eq!(tu_the.cuc_bo[0], truoc.cuc_bo[0]);
    assert_eq!(tu_the.cuc_bo[2], truoc.cuc_bo[2]);
    assert_eq!(tu_the.cuc_bo[1].t, truoc.cuc_bo[1].t);
    assert_eq!(tu_the.hinh[0], 0.8);

    // xoay 90° quanh z cục bộ: trục x của xương quay thành trục y
    let mut tu_the = nv.tu_the_nghi();
    tt.xoay_tay[1] = [0.0, 0.0, 90.0];
    ap_tay(&nv, &tt, &mut tu_the);
    assert!((tu_the.cuc_bo[1].r * Vec3::X - Vec3::Y).length() < 1e-5);
}

#[test]
fn ap_tay_kich_thuoc_lech_khong_panic() {
    let nv = nhan_vat_gia(8, 5);
    let mut tt = TrangThai::moi(&nv);
    // trạng thái dài hơn tư thế
    tt.xoay_tay = vec![[10.0, 0.0, 0.0]; 9];
    tt.hinh_tay = vec![Some(0.5); 7];
    let mut tu_the = nv.tu_the_nghi();
    ap_tay(&nv, &tt, &mut tu_the);
    assert_eq!(tu_the.hinh, vec![0.5]);
    // trạng thái ngắn hơn tư thế, rồi tư thế rỗng
    tt.xoay_tay.truncate(1);
    tt.hinh_tay.clear();
    let mut tu_the = nv.tu_the_nghi();
    ap_tay(&nv, &tt, &mut tu_the);
    assert_eq!(tu_the.cuc_bo[2], nv.xuong[2].nghi);
    ap_tay(&nv, &tt, &mut TuThe::default());
}

#[test]
fn ke_thua_giu_theo_ten() {
    let nv_cu = nhan_vat_lon(6, 4);
    let mut cu = TrangThai::moi(&nv_cu);
    cu.phat = false;
    cu.toc_do = 0.5;
    cu.hien_xuong = true;
    cu.khung_day = true;
    cu.loc_ten = "tay".into();
    cu.hoat_anh = Some(1); // "chay"
    cu.giay = 1.25;
    cu.xoay_tay[2] = [1.0, 2.0, 3.0];
    cu.xoay_tay[5] = [9.0, 0.0, 0.0];
    cu.xuong_chon = Some(2);
    cu.hinh_tay[1] = Some(0.7);
    cu.hinh_tay[3] = Some(0.1);

    // bản mới: đảo thứ tự xương (vẫn cha trước con), bỏ xuong_005, thêm xương mới; đảo nút gạt, bỏ nut_gat_03; đảo hoạt ảnh
    let mut nv_moi = nhan_vat_lon(6, 4);
    nv_moi.xuong.pop();
    nv_moi.xuong.swap(1, 2); // xuong_002 lên vị trí 1 (cả hai cùng cha 0)
    nv_moi.xuong.push(Xuong { ten: "moi".into(), cha: Some(0), nghi: Trs::DON_VI, nghich_gan: Mat4::IDENTITY });
    nv_moi.hinh.pop();
    nv_moi.hinh.reverse();
    nv_moi.hoat_anh.reverse();

    let mut moi = TrangThai::moi(&nv_moi);
    moi.ke_thua(&cu, &nv_cu, &nv_moi);
    assert!(!moi.phat && moi.hien_xuong && moi.khung_day);
    assert_eq!((moi.toc_do, moi.loc_ten.as_str()), (0.5, "tay"));
    assert_eq!(moi.hoat_anh, Some(0), "hoạt ảnh 'chay' giờ ở vị trí 0");
    assert_eq!(moi.giay, 1.25);
    assert_eq!(moi.xoay_tay.len(), nv_moi.xuong.len());
    assert_eq!(moi.xoay_tay[1], [1.0, 2.0, 3.0], "xuong_002 giờ ở vị trí 1");
    assert_eq!(moi.xoay_tay.iter().filter(|g| **g != [0.0; 3]).count(), 1, "xuong_005 đã mất");
    assert_eq!(moi.xuong_chon, Some(1));
    assert_eq!(moi.hinh_tay, vec![None, Some(0.7), None], "nut_gat_01 giờ ở vị trí 1, nut_gat_03 đã mất");

    // hoạt ảnh cũ không còn tên trong bản mới → giữ mặc định; cũ đang nghỉ → vẫn nghỉ
    nv_moi.hoat_anh.retain(|h| h.ten != "chay");
    let mut moi = TrangThai::moi(&nv_moi);
    moi.ke_thua(&cu, &nv_cu, &nv_moi);
    assert_eq!(moi.hoat_anh, Some(0));
    cu.hoat_anh = None;
    moi.ke_thua(&cu, &nv_cu, &nv_moi);
    assert_eq!(moi.hoat_anh, None);
}

#[test]
fn doan_xuong_so_doan_va_mau() {
    let nv = nhan_vat_gia(8, 5);
    let tg = the_gioi(&nv, &nv.tu_the_nghi());
    let thuong = doan_xuong(&nv, &tg, None);
    assert_eq!(thuong.len(), 2, "3 xương, 1 gốc → 2 đoạn");
    assert!(thuong.iter().all(|d| d.2 == thuong[0].2));
    assert!((thuong[0].0 - Vec3::new(0.0, 1.2, 0.0)).length() < 1e-6);
    assert!((thuong[0].1 - Vec3::new(0.30, 1.2, 0.0)).length() < 1e-6);

    // chọn khuỷu (1): đoạn vai→khuỷu và khuỷu→cổ tay đều cam, thêm 3 trục dài 3 cm tại khuỷu
    let chon = doan_xuong(&nv, &tg, Some(1));
    assert_eq!(chon.len(), 5);
    let cam = chon[0].2;
    assert_ne!(cam, thuong[0].2);
    assert_eq!(chon[1].2, cam);
    for (k, truc) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
        let (a, b, mau) = chon[2 + k];
        assert!((a - Vec3::new(0.30, 1.2, 0.0)).length() < 1e-6);
        assert!((b - a - truc * 0.03).length() < 1e-6);
        assert!(mau[k] > 0.8 && mau != cam);
    }
    // chọn bàn tay (2): chỉ đoạn tới nó cam, đoạn vai→khuỷu vẫn màu thường
    let chon = doan_xuong(&nv, &tg, Some(2));
    assert_eq!((chon[0].2, chon[1].2), (thuong[0].2, cam));

    // cây lớn: n xương, 1 gốc → n-1 đoạn (+3 trục); ma trận thiếu hoặc chỉ số chọn sai thì không panic
    let lon = nhan_vat_lon(250, 0);
    let tg = the_gioi(&lon, &lon.tu_the_nghi());
    assert_eq!(doan_xuong(&lon, &tg, None).len(), 249);
    assert_eq!(doan_xuong(&lon, &tg, Some(0)).len(), 249 + 3);
    assert_eq!(doan_xuong(&lon, &tg, Some(0)).iter().filter(|d| d.2 == cam).count(), 3, "gốc có 3 con");
    assert_eq!(doan_xuong(&lon, &tg, Some(9999)).len(), 249);
    assert!(doan_xuong(&lon, &tg[..10], Some(3)).len() < 249);
}
