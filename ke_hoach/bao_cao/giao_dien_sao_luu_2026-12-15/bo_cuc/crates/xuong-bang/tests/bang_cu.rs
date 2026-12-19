//! GD-3.1: test bảng cũ (`xuong-xem/tests/bang.rs`, `bang_rong.rs`) viết lại theo `Lenh`: 4 bảng Thông tin,
//! Góc nhìn, Nút gạt, Xương + phông có dấu. Bảng chỉ phát lệnh, không tự đổi dữ liệu xem.
mod chung;
use chung::*;
use xuong_bang::kieu::*;
use xuong_bang::{cay_xuong::BangCayXuong, gia, goc_nhin::BangGocNhin, nut_gat::BangNutGat, thong_tin::BangThongTin};

#[test]
fn goc_nhin_phat_lenh_xem() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangGocNhin::default();
    let xem = gia::goc_nhin(); // khung_day false, hien_xuong true
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    for (chu, goc) in [("Trước", GocNhin::Truoc), ("Bên", GocNhin::Ben), ("Sau", GocNhin::Sau), ("Vừa khung", GocNhin::VuaKhung)] {
        let o = b.vi_tri.lay(chu).expect(chu);
        assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::Xem(LenhXem::Goc(goc))], "nút {chu}");
    }
    let o = b.vi_tri.lay("Khung dây").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.left_center() + egui::vec2(6.0, 0.0)), vec![Lenh::Xem(LenhXem::KhungDay(true))]);
    let o = b.vi_tri.lay("Hiện xương").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.left_center() + egui::vec2(6.0, 0.0)), vec![Lenh::Xem(LenhXem::HienXuong(false))]);
}

#[test]
fn nut_gat_tu_tay_keo_va_tra_het() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangNutGat::default();
    let xem = gia::nut_gat(); // nút chẵn chỉnh tay 0.5, giá trị hiện k/10
    p.khung(&mut b, &xem, vec![]);
    assert_eq!(b.da_ve.len(), 10);
    // bỏ dấu ô của nut_gat_00 (đang tay) → về hoạt ảnh; đánh dấu nut_gat_01 → tay = giá trị đang hiện
    let (_, o0, _) = b.da_ve[0];
    assert_eq!(p.bam(&mut b, &xem, o0.center()), vec![Lenh::DatNutGat { ten: "nut_gat_00".into(), cu: Some(0.5), moi: None }]);
    let (_, o1, h1) = b.da_ve[1];
    assert_eq!(p.bam(&mut b, &xem, o1.center()), vec![Lenh::DatNutGat { ten: "nut_gat_01".into(), cu: None, moi: Some(0.1) }]);
    // kéo thanh nut_gat_03 (theo hoạt ảnh) → một lần kéo đủ dạng
    let (_, _, h3) = b.da_ve[3];
    let (tu, toi) = diem_keo(h3);
    let l = p.keo(&mut b, &xem, tu, toi);
    let dung = |l: &Lenh| matches!(l, Lenh::DatNutGat { ten, cu: None, moi: Some(v) } if ten == "nut_gat_03" && (0.0..=1.0).contains(v));
    assert!(dung_mot_lan_keo(&l, dung), "{l:?}");
    assert!(h1.width() > 0.0);
    // trả hết về hoạt ảnh: 5 nút tay → 1 bước gộp
    let o = b.vi_tri.lay("Trả hết về hoạt ảnh").unwrap();
    let l = p.bam(&mut b, &xem, o.center());
    assert!(dung_mot_lan_keo(&l, |l| matches!(l, Lenh::DatNutGat { moi: None, cu: Some(_), .. })), "{l:?}");
    assert_eq!(l.len(), 2 + 5);
}

#[test]
fn nut_gat_loc_bang_go_phim() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangNutGat::default();
    let xem = nut_gat_lon(60);
    // 60 nút > 12 → mục gập sẵn; mở bằng cách bấm tiêu đề
    p.khung(&mut b, &xem, vec![]);
    assert!(b.da_ve.is_empty(), "60 nút > 12: mục gập sẵn");
    let mut mo = BangNutGat::default();
    let mut p2 = Phien::moi(1280.0, 800.0);
    p2.khung(&mut mo, &gia::nut_gat(), vec![]);
    let o = mo.loc.o;
    assert!(p2.go(&mut mo, &gia::nut_gat(), o, "_0").is_empty(), "gõ lọc không phát lệnh");
    assert_eq!(mo.loc.chu(), "_0");
    let ten: Vec<u32> = mo.da_ve.iter().map(|d| d.0).collect();
    assert_eq!(ten, (0..10).collect::<Vec<_>>(), "mọi nut_gat_0k đều chứa '_0'");
    mo.loc.dat("NUT_GAT_07");
    p2.khung(&mut mo, &gia::nut_gat(), vec![]);
    assert_eq!(mo.da_ve.iter().map(|d| d.0).collect::<Vec<_>>(), vec![7], "lọc không phân biệt hoa thường");
}

#[test]
fn cay_xuong_chon_va_ve_0() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangCayXuong::default();
    let mut xem = gia::cay_xuong(); // chon = head (5)
    xem.xuong[5].xoay_tay = Quat::from_rotation_x(0.4);
    xem.xuong[9].xoay_tay = Quat::from_rotation_z(-0.2);
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    // "Về 0" phát ĐÚNG 1 XoayXuong (moi None = bỏ xoay tay)
    let o = b.vi_tri.lay("Về 0").unwrap();
    let l = p.bam(&mut b, &xem, o.center());
    assert_eq!(l, vec![Lenh::XoayXuong { xuong: "head".into(), cu: Some(xem.xuong[5].xoay_tay), moi: None }]);
    // "Về 0 tất cả" → 2 xương đã xoay, gộp 1 bước
    let o = b.vi_tri.lay("Về 0 tất cả").unwrap();
    let l = p.bam(&mut b, &xem, o.center());
    assert!(dung_mot_lan_keo(&l, |l| matches!(l, Lenh::XoayXuong { moi: None, .. })) && l.len() == 4, "{l:?}");
    // bấm tên xương khác → chọn; bấm lại xương đang chọn → bỏ chọn
    let (_, o_hips) = *b.o_ten.iter().find(|(i, _)| *i == 0).unwrap();
    assert_eq!(p.bam(&mut b, &xem, o_hips.center()), vec![Lenh::Xem(LenhXem::ChonXuong(Some("hips".into())))]);
    let (_, o_head) = *b.o_ten.iter().find(|(i, _)| *i == 5).unwrap();
    assert_eq!(p.bam(&mut b, &xem, o_head.center()), vec![Lenh::Xem(LenhXem::ChonXuong(None))]);
}

#[test]
fn cay_xuong_keo_thanh_xoay() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangCayXuong::default();
    let xem = gia::cay_xuong();
    p.khung(&mut b, &xem, vec![]);
    // Hàng thanh "x" nằm ngay dưới tên xương đang chọn: lấy từ ô nút "Về 0" (hàng ngay dưới 3 thanh).
    let ve0 = b.vi_tri.lay("Về 0").unwrap();
    let s = p.ctx.style_of(egui::Theme::Dark);
    let cao = s.spacing.interact_size.y + s.spacing.item_spacing.y;
    let hang_z = egui::Rect::from_min_max(egui::pos2(ve0.left(), ve0.top() - cao - 2.0), egui::pos2(1280.0 - 20.0, ve0.top() - 2.0));
    let (tu, toi) = diem_keo(hang_z);
    let l = p.keo(&mut b, &xem, tu, toi);
    let dung = |l: &Lenh| matches!(l, Lenh::XoayXuong { xuong, cu: Some(_), moi: Some(q) } if xuong == "head" && q.is_finite() && q.is_normalized());
    assert!(dung_mot_lan_keo(&l, dung), "{l:?}");
}

#[test]
fn ve_khong_cua_so_du_lieu_lon_va_hong() {
    let mut p = Phien::moi(1280.0, 800.0);
    let (mut c, mut n, mut t) = (BangCayXuong::default(), BangNutGat::default(), BangThongTin::default());
    let lon = cay_lon(250, &[7, 200], Some(200));
    let ng = nut_gat_lon(60);
    let t0 = std::time::Instant::now();
    for _ in 0..20 {
        assert!(p.khung(&mut c, &lon, vec![]).lenh.is_empty());
        assert!(p.khung(&mut n, &ng, vec![]).lenh.is_empty());
    }
    println!("cây 250 xương + 60 nút gạt: {:.3} ms/lượt (debug)", t0.elapsed().as_secs_f64() * 1e3 / 20.0);
    // lọc, gập hết, chỉ số chọn sai, quaternion hỏng, dữ liệu rỗng: không panic, không lệnh
    c.loc.dat("XUONG_1");
    p.khung(&mut c, &lon, vec![]);
    assert!(c.cay.hang.iter().all(|h| h.sau == 0) && c.cay.hang.len() == 100, "lọc phẳng: {}", c.cay.hang.len());
    c.loc.dat("");
    c.gap.iter_mut().for_each(|g| *g = true);
    let mut hong = lon.clone();
    hong.chon = Some(100_000);
    hong.xuong[3].xoay_tay = Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    hong.xuong[4].cha = Some(4); // cha không hợp lệ → coi là gốc
    assert!(p.khung(&mut c, &hong, vec![]).lenh.is_empty());
    assert_eq!(c.cay.hang.len(), 2, "gập hết: chỉ còn 2 gốc");
    assert!(p.khung(&mut c, &XemCayXuong::default(), vec![]).lenh.is_empty());
    assert!(p.khung(&mut n, &XemNutGat::default(), vec![]).lenh.is_empty());
    assert!(p.khung(&mut t, &gia::thong_tin(), vec![]).so_hinh > 0);
}

/// egui 0.38 không kèm phông: `cai_phong_chu` phải nạp được phông của máy có đủ chữ Việt dùng trên bảng.
#[test]
fn phong_chu_co_dau_tieng_viet() {
    let ctx = egui::Context::default();
    if !xuong_bang::phong::cai_phong_chu(&ctx) {
        println!("BỎ QUA: máy này không có phông nào trong danh sách của phong.rs");
        return;
    }
    ctx.run_ui(xuong_bang::chay_thu::dau_vao(100.0, 100.0, vec![], 0.0), |_| {}).drop_without_applying_deltas();
    let chu = "Thông tin Góc nhìn Nút gạt Xương Trước Bên Sau Vừa khung dây Hiện Tạo thân mặt Về mặc định \
               lọc theo tên xoá mở hết gập Trả hoạt ảnh tự tay Đỉnh Tam giác Nhiều nhất mỗi đỉnh Gắn da đã xoay \
               Núm Hình vùng Chiều cao Cân nặng Mũi Miệng Cằm • ° × + -";
    for (ho, ten) in [(egui::FontId::proportional(13.0), "thường"), (egui::FontId::monospace(13.0), "đều nét")] {
        let thieu: String = ctx.fonts_mut(|f| chu.chars().filter(|&c| !f.has_glyph(&ho, c)).collect());
        assert!(thieu.is_empty(), "phông {ten} thiếu các chữ: {thieu:?}");
    }
}
