//! Thử chạy bảng egui (`ve_bang`, `ve_bang_trong`) không cần cửa sổ, và phông chữ có dấu tiếng Việt.

mod nv_lon;

use nv_lon::nhan_vat_lon;
use xuong_xem::bang::{cai_phong_chu, ve_bang, ve_bang_trong, ThongTin, TrangThai};
use xuong_xem::gia::nhan_vat_gia;
use xuong_xem::kieu::*;

fn dau_vao() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))),
        ..Default::default()
    }
}

/// Chạy `so` khung hình liên tiếp, trả thời gian trung bình một lượt (ms) không tính khung đầu (dựng phông chữ).
fn chay_bang(nv: &NhanVat, tt: &mut TrangThai, tin: &ThongTin, so: usize) -> f64 {
    let ctx = egui::Context::default();
    cai_phong_chu(&ctx);
    ctx.run_pass(dau_vao(), |ctx| ve_bang(ctx, nv, tt, tin)).drop_without_applying_deltas();
    let t0 = std::time::Instant::now();
    for _ in 0..so {
        let ra = ctx.run_pass(dau_vao(), |ctx| ve_bang(ctx, nv, tt, tin));
        assert!(!ra.shapes.is_empty(), "bảng phải vẽ ra thứ gì đó");
        ra.drop_without_applying_deltas(); // thử không có GPU nên bỏ phần cập nhật ảnh phông chữ
    }
    t0.elapsed().as_secs_f64() * 1e3 / so as f64
}

#[test]
fn ve_bang_khong_can_cua_so() {
    let nv = nhan_vat_gia(8, 5);
    let mut tt = TrangThai::moi(&nv);
    tt.xuong_chon = Some(1);
    tt.xoay_tay[1] = [10.0, 0.0, 0.0];
    tt.hinh_tay[0] = Some(0.3);
    let tin = ThongTin { tep: "gia.glb".into(), trang_thai: "đã nạp".into(), ms_gan_da: 0.12, xuong_moi_dinh: 2, hinh_hien: vec![0.5] };
    let ms = chay_bang(&nv, &mut tt, &tin, 20);
    println!("ve_bang nhân vật giả (3 xương, 1 nút gạt): {ms:.3} ms/lượt");

    let lon = nhan_vat_lon(250, 60);
    let mut tt = TrangThai::moi(&lon);
    tt.xuong_chon = Some(200);
    tt.xoay_tay[7] = [0.0, 20.0, 0.0];
    tt.hinh_tay[59] = Some(1.0);
    let ms = chay_bang(&lon, &mut tt, &ThongTin::default(), 20);
    println!("ve_bang 250 xương + 60 nút gạt: {ms:.3} ms/lượt");
    // có lọc, gập hết, và trạng thái lệch cỡ / chỉ số sai (ve_bang tự ép cho khớp)
    tt.loc_ten = "XUONG_1".into();
    tt.loc_hinh = "khong_co".into();
    chay_bang(&lon, &mut tt, &ThongTin::default(), 2);
    tt.loc_ten.clear();
    tt.xuong_gap.iter_mut().for_each(|g| *g = true);
    tt.xoay_tay.truncate(3);
    tt.hinh_tay.clear();
    tt.xuong_chon = Some(100_000);
    tt.hoat_anh = Some(99);
    chay_bang(&lon, &mut tt, &ThongTin::default(), 2);
    assert_eq!((tt.xoay_tay.len(), tt.hinh_tay.len(), tt.xuong_chon, tt.hoat_anh), (250, 60, None, None));

    // nhân vật rỗng (lưới không xương, không nút gạt, không hoạt ảnh)
    let rong = NhanVat::default();
    chay_bang(&rong, &mut TrangThai::moi(&rong), &ThongTin::default(), 2);

    // đường thứ hai: gắn vào Ui gốc có sẵn (dùng khi bộ vẽ gọi `Context::run_ui`)
    let ctx = egui::Context::default();
    let mut tt = TrangThai::moi(&nv);
    ctx.run_ui(dau_vao(), |ui| ve_bang_trong(ui, &nv, &mut tt, &tin)).drop_without_applying_deltas();
}

/// egui 0.38 không kèm phông: `cai_phong_chu` phải nạp được phông của máy có đủ chữ Việt dùng trên bảng.
#[test]
fn phong_chu_co_dau_tieng_viet() {
    let ctx = egui::Context::default();
    if !cai_phong_chu(&ctx) {
        println!("BỎ QUA: máy này không có phông nào trong danh sách của bang/phong.rs");
        return;
    }
    ctx.run_pass(dau_vao(), |_| {}).drop_without_applying_deltas();
    let chu = "Thông tin Góc nhìn Chuyển động Nút gạt Xương Trước Bên Sau Vừa khung dây Hiện Phát Dừng Về đầu \
               thời gian tốc độ lọc theo tên xoá mở hết gập Trả hoạt ảnh tự tay Đỉnh Tam giác Nhiều nhất mỗi đỉnh Gắn da (nghỉ) đã xoay • ° × + -";
    for (ho, ten) in [(egui::FontId::proportional(13.0), "thường"), (egui::FontId::monospace(13.0), "đều nét")] {
        let thieu: String = ctx.fonts_mut(|f| chu.chars().filter(|&c| !f.has_glyph(&ho, c)).collect());
        assert!(thieu.is_empty(), "phông {ten} thiếu các chữ: {thieu:?}");
    }
}
