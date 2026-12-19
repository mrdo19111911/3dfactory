//! Lỗi 5 (XEM-0.4): thanh trượt thời gian không được đẩy bảng nở ra quá bề rộng mặc định 300 điểm.
use xuong_xem::bang::{cai_phong_chu, ve_bang_trong, ThongTin, TrangThai};
use xuong_xem::gia::nhan_vat_gia;
use xuong_xem::kieu::NhanVat;

fn dau_vao(rong: f32) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(rong, 1600.0))),
        ..Default::default()
    }
}

/// Bề rộng bảng sau `so` khung hình (không cửa sổ): mép trái của phần còn lại sau dải bên trái.
fn rong_bang(nv: &NhanVat, cua_so: f32, so: usize) -> f32 {
    rong_bang_chon(nv, cua_so, so, None)
}

/// Như `rong_bang`, có thể chọn sẵn một xương (hiện ba thanh xoay tay).
fn rong_bang_chon(nv: &NhanVat, cua_so: f32, so: usize, chon: Option<usize>) -> f32 {
    let mut tt = TrangThai::moi(nv);
    tt.xuong_chon = chon;
    let tin = ThongTin { tep: "nguoi_khung.glb".into(), trang_thai: "đã nạp".into(), ms_gan_da: 0.9, xuong_moi_dinh: 8, hinh_hien: vec![] };
    let ctx = egui::Context::default();
    cai_phong_chu(&ctx);
    let mut rong = 0.0;
    for _ in 0..so {
        ctx.run_ui(dau_vao(cua_so), |ui| {
            ve_bang_trong(ui, nv, &mut tt, &tin);
            rong = ui.available_rect_before_wrap().min.x;
        })
        .drop_without_applying_deltas();
    }
    rong
}

fn nv_co_hoat_anh() -> NhanVat {
    let mut nv = nhan_vat_gia(8, 5);
    assert!(!nv.hoat_anh.is_empty(), "nhân vật giả phải có hoạt ảnh");
    nv.hoat_anh[0].ten = "di_bo".into();
    nv
}

/// Mục Thông tin + Góc nhìn + Chuyển động (thanh thời gian) + Nút gạt, không có mục Xương.
#[test]
fn loi5_bang_giu_rong_mac_dinh_khi_co_hoat_anh() {
    let nv = NhanVat { xuong: vec![], ..nv_co_hoat_anh() };
    for cua_so in [1280.0, 2560.0] {
        let r3 = rong_bang(&nv, cua_so, 3);
        let r10 = rong_bang(&nv, cua_so, 10);
        println!("[loi5] cửa sổ {cua_so}: bảng rộng {r3:.1} điểm sau 3 khung, {r10:.1} sau 10 khung");
        assert!(r3 > 200.0, "đo sai: bảng rộng {r3}");
        assert!(r3 <= 320.0 && r10 <= 320.0, "bảng tự nở: {r3} / {r10} điểm");
    }
}

/// Cả bảng, có mục Xương (hàng lọc + cây + thanh xoay tay khi đã chọn một xương).
#[test]
fn loi5_ca_bang_co_muc_xuong() {
    let nv = nv_co_hoat_anh();
    for chon in [None, Some(1)] {
        for cua_so in [1280.0, 2560.0] {
            let (r3, r10) = (rong_bang_chon(&nv, cua_so, 3, chon), rong_bang_chon(&nv, cua_so, 10, chon));
            println!("[loi5] cả bảng, chọn {chon:?}, cửa sổ {cua_so}: {r3:.1} sau 3 khung, {r10:.1} sau 10 khung");
            assert!(r3 > 200.0, "đo sai: bảng rộng {r3}");
            assert!(r3 <= 320.0 && r10 <= 320.0, "bảng rộng {r3} / {r10} điểm");
        }
    }
}
