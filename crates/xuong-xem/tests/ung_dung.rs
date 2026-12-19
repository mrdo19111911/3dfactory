//! Test phần ghép `ung_dung::XemNhanVat` (không mở cửa sổ): nhân vật giả, bỏ qua gắn da khi đứng yên, nạp lại nóng, file hỏng.
use std::path::PathBuf;
use xuong_xem::kieu::UngDung;
use xuong_xem::ung_dung::XemNhanVat;

/// GLB tối thiểu không xương: 4 đỉnh, `so_tam` (1 hoặc 2) tam giác.
fn dung_glb(so_tam: usize) -> Vec<u8> {
    let dinh: [f32; 12] = [0., 0., 0., 1., 0., 0., 0., 1., 0., 1., 1., 0.];
    let chi_so: [u16; 6] = [0, 1, 2, 1, 3, 2];
    let mut bin: Vec<u8> = dinh.iter().flat_map(|x| x.to_le_bytes()).collect();
    bin.extend(chi_so[..so_tam * 3].iter().flat_map(|x| x.to_le_bytes()));
    let dai_cs = so_tam * 6;
    while bin.len() % 4 != 0 {
        bin.push(0);
    }
    let mut json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
"meshes":[{{"primitives":[{{"indices":1,"attributes":{{"POSITION":0}}}}]}}],
"buffers":[{{"byteLength":{}}}],
"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":48}},{{"buffer":0,"byteOffset":48,"byteLength":{dai_cs}}}],
"accessors":[{{"bufferView":0,"componentType":5126,"count":4,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
{{"bufferView":1,"componentType":5123,"count":{},"type":"SCALAR"}}]}}"#,
        bin.len(),
        so_tam * 3
    )
    .into_bytes();
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    let tong = 12 + 8 + json.len() + 8 + bin.len();
    let mut ra = Vec::with_capacity(tong);
    ra.extend_from_slice(b"glTF");
    ra.extend_from_slice(&2u32.to_le_bytes());
    ra.extend_from_slice(&(tong as u32).to_le_bytes());
    ra.extend_from_slice(&(json.len() as u32).to_le_bytes());
    ra.extend_from_slice(b"JSON");
    ra.extend_from_slice(&json);
    ra.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    ra.extend_from_slice(b"BIN\0");
    ra.extend_from_slice(&bin);
    ra
}

fn tep_tam(ten: &str) -> PathBuf {
    std::env::temp_dir().join(format!("xuong_xem_thu_ghep_{ten}_{}.glb", std::process::id()))
}

#[test]
fn khong_doi_so_thi_hien_nhan_vat_gia() {
    let mut x = XemNhanVat::moi(None);
    let so_dinh = x.nhan_vat().dinh.len();
    let so_tam = x.nhan_vat().tam.len();
    assert!(so_dinh > 0 && x.nhan_vat().ten == "gia");
    let k = x.khung(0.1);
    assert_eq!((k.dinh.len(), k.phap.len(), k.tam.len()), (so_dinh, so_dinh, so_tam));
    assert_eq!(k.the_he, 1);
    assert!(k.doan.is_empty() && k.hop.0.cmple(k.hop.1).all());
    assert!(k.dinh.iter().all(|p| p.is_finite()));
    assert_eq!(x.thong_tin().tep, "(giả)");
    assert!(x.thong_tin().xuong_moi_dinh >= 2);
    assert_eq!(x.thong_tin().hinh_hien.len(), x.nhan_vat().hinh.len());
    assert!(x.tieu_de().contains("giả"));
}

#[test]
fn hoat_anh_lam_luoi_chuyen_dong_va_hien_xuong() {
    let mut x = XemNhanVat::moi(None);
    let a: Vec<_> = x.khung(0.0).dinh.to_vec();
    let b: Vec<_> = x.khung(0.4).dinh.to_vec();
    assert!(a.iter().zip(&b).any(|(p, q)| p.distance(*q) > 1e-3), "hoạt ảnh phải làm lưới đổi");
    x.trang_thai().hien_xuong = true;
    x.trang_thai().xuong_chon = Some(1);
    let so_xuong = x.nhan_vat().xuong.len();
    // mỗi xương có cha một đoạn + 3 trục của xương đang chọn
    assert_eq!(x.khung(0.01).doan.len(), so_xuong - 1 + 3);
}

#[test]
fn dung_yen_thi_khong_gan_da_lai() {
    let mut x = XemNhanVat::moi(None);
    x.khung(0.1);
    x.trang_thai().phat = false;
    x.khung(0.1);
    let n = x.so_lan_gan();
    for _ in 0..5 {
        x.khung(0.1);
    }
    assert_eq!(x.so_lan_gan(), n, "tạm dừng: tư thế không đổi nên không gắn da lại");
    // xoay tay một xương → tư thế đổi → gắn lại đúng một lần
    x.trang_thai().xoay_tay[1] = [0.0, 0.0, 30.0];
    x.khung(0.1);
    x.khung(0.1);
    assert_eq!(x.so_lan_gan(), n + 1);
    // lệnh máy quay chỉ phát một khung
    x.trang_thai().lenh_cam = Some(xuong_xem::kieu::LenhCam::Ben);
    assert!(x.khung(0.1).lenh_cam.is_some());
    assert!(x.khung(0.1).lenh_cam.is_none());
}

#[test]
fn tep_chua_co_thi_cho() {
    let tep = tep_tam("chua_co");
    let _ = std::fs::remove_file(&tep);
    let mut x = XemNhanVat::moi(Some(tep.clone()));
    assert_eq!(x.so_lan_nap(), 0);
    assert!(x.thong_tin().trang_thai.contains("chờ"), "{}", x.thong_tin().trang_thai);
    assert!(!x.khung(0.1).dinh.is_empty(), "tạm hiện nhân vật giả");
    // file xuất hiện → lượt dò sau nạp
    std::fs::write(&tep, dung_glb(1)).unwrap();
    let the_he = x.khung(0.6).the_he;
    let _ = std::fs::remove_file(&tep);
    assert_eq!((x.so_lan_nap(), the_he), (1, 2));
    assert_eq!(x.nhan_vat().dinh.len(), 4);
}

#[test]
fn nap_lai_nong_va_tep_hong_giu_ban_cu() {
    let tep = tep_tam("nap_lai");
    std::fs::write(&tep, dung_glb(1)).unwrap();
    let mut x = XemNhanVat::moi(Some(tep.clone()));
    assert_eq!(x.so_lan_nap(), 1, "{}", x.thong_tin().trang_thai);
    let k = x.khung(0.1);
    assert_eq!((k.dinh.len(), k.tam.len(), k.the_he), (4, 1, 2));
    assert_eq!(x.thong_tin().xuong_moi_dinh, 0);
    x.trang_thai().khung_day = true;

    // chưa tới chu kỳ dò thì chưa đọc lại
    std::fs::write(&tep, b"glTF dang ghi do").unwrap();
    assert_eq!(x.khung(0.1).tam.len(), 1);
    assert!(!x.thong_tin().trang_thai.contains("LỖI"));
    // tới chu kỳ: file hỏng → giữ bản cũ, báo lỗi, không panic
    let k = x.khung(0.6);
    assert_eq!((k.dinh.len(), k.tam.len(), k.the_he), (4, 1, 2));
    assert!(x.thong_tin().trang_thai.contains("LỖI"), "{}", x.thong_tin().trang_thai);
    for _ in 0..12 {
        x.khung(0.6);
    }
    assert_eq!(x.so_lan_nap(), 1);

    // bản mới lành (2 tam giác) → nạp lại, thế hệ tăng, lựa chọn của người dùng còn
    std::fs::write(&tep, dung_glb(2)).unwrap();
    let k = x.khung(0.6);
    let (so_tam, the_he, khung_day) = (k.tam.len(), k.the_he, k.khung_day);
    let _ = std::fs::remove_file(&tep);
    assert_eq!((so_tam, the_he, khung_day), (2, 3, true));
    assert_eq!(x.so_lan_nap(), 2);
    assert!(x.thong_tin().trang_thai.contains("đã nạp"), "{}", x.thong_tin().trang_thai);
    // file biến mất sau đó: vẫn giữ nhân vật đang hiện
    assert_eq!(x.khung(0.6).tam.len(), 2);
}

/// Chạy cả vòng như bộ vẽ (bảng egui rồi `khung`) mà không có chuột: bảng không được tự đổi lựa chọn nào.
#[test]
fn bang_khong_tu_cuop_nut_gat_cua_hoat_anh() {
    let ctx = egui::Context::default();
    let vao = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))),
        ..Default::default()
    };
    let mut x = XemNhanVat::moi(None);
    let mut lon_nhat = 0.0f32;
    for _ in 0..40 {
        ctx.run_pass(vao(), |ctx| x.giao_dien(ctx)).drop_without_applying_deltas();
        x.khung(1.0 / 60.0);
        lon_nhat = lon_nhat.max(x.thong_tin().hinh_hien[0]);
    }
    assert!(lon_nhat > 0.5, "nút gạt phải chạy theo hoạt ảnh, lớn nhất = {lon_nhat}");
    assert!(x.trang_thai().hinh_tay.iter().all(|v| v.is_none()), "không ai bấm mà nút gạt thành tự tay");
    assert!(x.trang_thai().xoay_tay.iter().all(|g| *g == [0.0; 3]) && x.trang_thai().phat);
}

/// Hộp bao (nhỏ nhất, lớn nhất) của một dãy đỉnh.
fn hop_cua(d: &[glam::Vec3]) -> (glam::Vec3, glam::Vec3) {
    d.iter().fold((d[0], d[0]), |(a, b), p| (a.min(*p), b.max(*p)))
}

#[test]
fn hop_theo_luoi_da_bien_dang() {
    let mut x = XemNhanVat::moi(None);
    // khung đầu: hộp ôm đúng lưới đang vẽ (ống gập khuỷu), không phải tư thế nghỉ
    let k = x.khung(0.0);
    assert_eq!(k.hop, hop_cua(k.dinh));
    // chạy hoạt ảnh: hộp đứng yên (sàn không rung) cho tới khi bấm nút góc nhìn
    let hop_dau = k.hop;
    let k = x.khung(0.4);
    assert_eq!(k.hop, hop_dau);
    x.trang_thai().lenh_cam = Some(xuong_xem::kieu::LenhCam::VuaKhung);
    let k = x.khung(0.0);
    assert_eq!(k.lenh_cam, Some(xuong_xem::kieu::LenhCam::VuaKhung));
    assert_eq!(k.hop, hop_cua(k.dinh));
}
