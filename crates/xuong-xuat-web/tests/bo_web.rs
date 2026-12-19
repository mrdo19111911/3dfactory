//! XUAT-5.5 — bộ web trên dữ liệu giả: nướng → gỡ → ap_bang → rút khoá → thu ảnh → ghi GLB (rap_glb của xuong-xuat).
//! Mở GLB bằng crate `gltf` để kiểm số xương/nút gạt/hoạt ảnh; K=8 không cắt; K=4 báo số.

use std::time::Instant;
use xuong_xuat_web::bo_web::{xuat_web, BoXuatWeb};
use xuong_xuat_web::gia::{DuLieuGiaWeb, SO_XUONG_THAN, TEN_BIEU_CAM};
use xuong_xuat_web::kieu::{BoXuat, GoiXuat, LoiXuat, TuyChonWeb, TuyChonXuat};

fn web(k: u8) -> TuyChonWeb {
    TuyChonWeb { k, ..Default::default() }
}

#[test]
fn chuoi_day_du_k8() {
    let dl = DuLieuGiaWeb::moi();
    let goi = dl.goi();
    let t0 = Instant::now();
    let kq = xuat_web(&goi, &TuyChonXuat::default(), &web(8));
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let (kq, tk) = match kq {
        Err(LoiXuat::ChuaLam(id)) => {
            println!("DO xuat_web=CHO_{id}");
            return;
        }
        other => other.unwrap(),
    };
    println!("DO xuat_web_ms={ms:.2} co_tep={} so_khoa={}->{}", kq.byte.len(), tk.so_khoa_truoc, tk.so_khoa_sau);
    println!("DO xuat_web_phan_cat_k8={}", tk.phan_cat);
    assert_eq!((tk.k, tk.so_xuong_go, tk.so_hinh_nuong, tk.so_dinh_bi_cat), (8, 6, 3, 0));
    assert_eq!(tk.phan_cat, 0.0, "K=8 không được cắt");
    assert!(tk.so_khoa_sau < tk.so_khoa_truoc);
    assert_eq!(kq.thong_ke.so_xuong as usize, SO_XUONG_THAN);
    assert_eq!(kq.thong_ke.so_hinh, 3);
    let (doc, _, _) = gltf::import_slice(&kq.byte).unwrap();
    let skin = doc.skins().next().unwrap();
    assert_eq!(skin.joints().count(), SO_XUONG_THAN, "xương mặt phải bị gỡ");
    let mesh = doc.meshes().next().unwrap();
    let prim = mesh.primitives().next().unwrap();
    assert_eq!(prim.morph_targets().count(), TEN_BIEU_CAM.len());
    assert_eq!(doc.animations().count(), 1);
}

#[test]
fn k4_bao_so_va_qua_box_dyn() {
    let dl = DuLieuGiaWeb::moi();
    let goi = dl.goi();
    let bo: Box<dyn BoXuat> = Box::new(BoXuatWeb::moi(web(4)));
    let r = bo.xuat(&goi, &TuyChonXuat::default());
    if let Err(LoiXuat::ChuaLam(id)) = &r {
        println!("DO xuat_web=CHO_{id}");
        return;
    }
    let kq = r.unwrap();
    let (_, tk) = xuat_web(&goi, &TuyChonXuat::default(), &web(4)).unwrap();
    println!("DO xuat_web_k4_phan_cat={:.4} so_dinh_cat={}", tk.phan_cat, tk.so_dinh_bi_cat);
    assert_eq!(kq.thong_ke.trong_so_cat_lon_nhat, tk.phan_cat);
    // Cảnh báo ⇔ vượt 5 %.
    assert_eq!(!kq.canh_bao.is_empty(), tk.phan_cat > 0.05, "{:?}", kq.canh_bao);
}

#[test]
fn khong_bieu_cam_va_anh_thu() {
    let dl = DuLieuGiaWeb::moi();
    let goi = GoiXuat { bieu_cam: None, ..dl.goi() };
    let tc = TuyChonWeb { anh_canh_toi_da: 16, k: 8, ..Default::default() };
    match xuat_web(&goi, &TuyChonXuat::default(), &tc) {
        Err(LoiXuat::ChuaLam(id)) => println!("DO xuat_web=CHO_{id}"),
        r => {
            let (kq, tk) = r.unwrap();
            assert_eq!((tk.so_xuong_go, tk.so_hinh_nuong, tk.so_anh_thu), (0, 0, 1));
            assert_eq!(kq.thong_ke.so_xuong as usize, dl.nhan_vat.khung.so_xuong());
            println!("DO xuat_web_khong_bieu_cam_so_xuong={}", kq.thong_ke.so_xuong);
        }
    }
}

#[test]
fn tuy_chon_sai_va_dau_vao_hong() {
    let dl = DuLieuGiaWeb::moi();
    let goi = dl.goi();
    let r = xuat_web(&goi, &TuyChonXuat::default(), &web(6));
    assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))));
    // Tên biểu cảm trùng nút gạt có sẵn → lỗi từ nướng, truyền ra nguyên vẹn.
    let mut nv = dl.nhan_vat.clone();
    nv.hinh.push(xuong_kieu::kieu::Hinh { ten: TEN_BIEU_CAM[0].into(), ..Default::default() });
    let g2 = GoiXuat { nhan_vat: &nv, ..goi };
    assert!(matches!(xuat_web(&g2, &TuyChonXuat::default(), &web(4)), Err(LoiXuat::DauVaoSai(_))));
}
