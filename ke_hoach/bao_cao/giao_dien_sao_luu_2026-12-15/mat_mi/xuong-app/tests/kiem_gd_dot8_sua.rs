//! Kiểm lại các lỗi đã sửa ở đợt 8 (người kiểm, không phải tác giả): GD-7.1 khoá nhiễm độc + lỗi hiện cho người dùng;
//! GD-7.5 món lạ (bỏ qua + ghi chú, cởi được, toàn món lạ); GD-7.6 xuất khi đang tính → Err rồi thử lại ra bản mới;
//! và núm mặt kẹp [0,1] (GD-7.4). Tệp ghi vào `kiem/anh_moi/kiem_dot8/`.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::path::PathBuf;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;

fn thu_muc() -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot8/gd_dot8");
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn x_lon_nhat(p: &std::path::Path) -> f32 {
    xuong_glb::kieu::doc_tep(p).unwrap().nhan_vat.dinh.iter().map(|q| q.x).fold(f32::MIN, f32::max)
}

/// GD-7.1: panic trong máy làm nhiễm độc khoá, lặp 12 vòng hỏng/khoẻ: mỗi vòng hỏng có lỗi hiện ở bảng lỗi (có tên tầng), mỗi vòng khoẻ tính lại được.
#[test]
fn khoa_nhiem_doc_khong_ket_va_loi_hien_cho_nguoi_dung() {
    for h in [Hong::PanicDung, Hong::PanicLuoi] {
        let mut u = app_thu(h);
        let mut k = Khung::moi();
        k.on_dinh(&mut u);
        for vong in 0..12 {
            let truoc = u.nhat_ky.so_loi();
            u.xu_ly(&[dat("x", 1.0)]);
            cho(&mut u, &mut k);
            let hien = u.nhat_ky.xem();
            println!("[dot8_7_1] {h:?} vòng {vong}: lỗi {} → {}; dòng cuối: {:?}", truoc, u.nhat_ky.so_loi(), hien.loi.last().map(|d| (d.tang, d.noi_dung.chars().take(70).collect::<String>())));
            assert!(u.nhat_ky.so_loi() > truoc, "{h:?} vòng {vong}: máy panic mà không ghi lỗi cho người dùng");
            u.xu_ly(&[dat("x", 0.0), dat("y", 0.5)]);
            assert!(cho(&mut u, &mut k), "{h:?} vòng {vong}: kẹt sau khi khoá nhiễm độc");
            assert!(!u.dang_tinh());
            assert!(tap(&u).is_empty(), "{h:?} vòng {vong}: còn tầng bẩn/lỗi sau khi kéo về giá trị tốt: {:?}", tap(&u));
            let nv = u.nhan_vat_hien_tai().expect("có nhân vật sau phục hồi");
            assert!(nv.dinh.iter().all(|p| p.is_finite()));
        }
    }
}

fn do_la(u: &mut UngDungXuong, ids: &[&str], k: &mut Khung) -> usize {
    let d = thu_muc().join(format!("do_la_{}_{}.xuong.json", std::process::id(), ids.len()));
    let mut du = DuAn::default();
    du.do_mac = ids.iter().map(|s| s.to_string()).collect();
    xuong_app::tep::luu(&du, &d).unwrap();
    u.mo(&d).unwrap();
    cho(u, k);
    u.kho.get(&TangId::Vai).map_or(0, |v| v.luoi.len())
}

/// GD-7.5: (a) toàn món lạ — app không sập, tầng Vai báo lỗi nhưng cảnh vẫn có thân; (b) cởi từng món lạ từ danh sách UI → hết lỗi;
/// (c) món tốt + lạ → món tốt hiện, lỗi là CẢNH BÁO (ghi chú), không đánh dấu tầng Vai hỏng.
#[test]
fn mon_la_bo_qua_co_ghi_chu_coi_duoc_va_toan_mon_la() {
    let (mut u, mut k) = (UngDungXuong::moi(None), Khung::moi());
    k.on_dinh(&mut u);
    // (c) 1 tốt + 2 lạ
    let n = do_la(&mut u, &["tay_ao_gia", "la_1", "la_2"], &mut k);
    println!("[dot8_7_5] 1 tốt + 2 lạ: lưới vải {n}; lỗi {}; tầng bẩn {:?}; cảnh {} vật", u.nhat_ky.so_loi(), tap(&u), u.canh.vat.len());
    assert_eq!(n, 1);
    assert!(u.nhat_ky.so_loi() >= 1, "món lạ không ghi chú");
    assert!(!tap(&u).contains(&TangId::Vai), "món lạ làm tầng Vai bị coi là hỏng/còn bẩn");
    let ghi: String = u.nhat_ky.xem().loi.iter().map(|d| d.noi_dung.clone()).collect::<Vec<_>>().join(" | ");
    assert!(ghi.contains("la_1") && ghi.contains("la_2"), "ghi chú không nêu đủ tên món lạ: {ghi}");
    // UI liệt kê món lạ để cởi
    let hien: Vec<_> = u.xem.chon_do.mon.iter().filter(|m| m.id.starts_with("la_")).map(|m| (m.id.clone(), m.dang_mac)).collect();
    println!("[dot8_7_5] UI thấy món lạ: {hien:?}");
    assert_eq!(hien.len(), 2, "UI không liệt kê món lạ → không cởi được");
    u.xu_ly(&[Lenh::MacDo { id: "la_1".into(), mac: false }, Lenh::MacDo { id: "la_2".into(), mac: false }]);
    k.on_dinh(&mut u);
    u.nhat_ky.xoa();
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: false }, Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    assert_eq!(u.nhat_ky.so_loi(), 0, "đã cởi hết món lạ mà vẫn báo: {:?}", u.nhat_ky.xem());
    assert_eq!(u.du_an.do_mac.len(), 1);
    // (a) toàn món lạ
    let n = do_la(&mut u, &["la_a", "la_b"], &mut k);
    println!("[dot8_7_5] toàn món lạ: lưới vải {n}; lỗi {}; tầng bẩn {:?}; canh.vat {}", u.nhat_ky.so_loi(), tap(&u), u.canh.vat.len());
    // Đợt 9 (đã sửa): toàn món lạ → lưới vải CŨ bị gỡ khỏi kho và cảnh (không còn giữ áo của dự án trước).
    println!("[dot9_7_5] toàn món lạ: lưới vải còn {n} (phải 0)");
    assert_eq!(n, 0, "toàn món lạ mà lưới vải của dự án trước còn {n}");
    assert!(u.canh.vat.iter().count() >= 1, "thân phải còn");
    assert!(u.nhat_ky.so_loi() >= 1);
    assert!(!u.canh.vat.is_empty(), "toàn món lạ làm mất cả thân khỏi cảnh");
    u.xu_ly(&[Lenh::MacDo { id: "la_a".into(), mac: false }, Lenh::MacDo { id: "la_b".into(), mac: false }]);
    assert!(cho(&mut u, &mut k));
    u.nhat_ky.xoa();
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    assert!(cho(&mut u, &mut k));
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
    assert!(!tap(&u).contains(&TangId::Vai), "tầng Vai còn kẹt trạng thái lỗi sau khi cởi hết món lạ");
    assert_eq!(u.kho[&TangId::Vai].luoi.len(), 1, "mặc lại món tốt phải hiện");
}

/// GD-7.6: đổi `dai_tay` (đổi hình thật) rồi xuất ngay: Err (nêu "đang tính"), KHÔNG tạo tệp, có dòng lỗi; xong rồi xuất lại → bản MỚI.
#[test]
fn xuat_khi_dang_tinh_err_roi_thu_lai_ra_ban_moi() {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let glb = thu_muc().join(format!("xuat_{}.glb", std::process::id()));
    let _ = std::fs::remove_file(&glb);
    u.xuat_tep(&glb).unwrap();
    let x0 = x_lon_nhat(&glb);
    std::fs::remove_file(&glb).unwrap(); // tệp do chính phép thử tạo
    let loi0 = u.nhat_ky.so_loi();
    u.xu_ly(&[dat("dai_tay", 1.2)]);
    assert!(u.dang_tinh());
    for lan in 0..3 {
        let r = u.xuat_tep(&glb);
        println!("[dot8_7_6] lần {lan} khi đang tính: {:?}", r.as_ref().map(|_| ()).map_err(|e| e.to_string().chars().rev().take(45).collect::<String>().chars().rev().collect::<String>()));
        let e = r.expect_err("đang tính phải Err");
        assert!(e.to_string().contains("đang tính"), "{e}");
        assert!(!glb.exists(), "xuất lỗi mà vẫn để lại tệp");
    }
    assert!(u.nhat_ky.so_loi() >= loi0 + 1, "lỗi xuất không hiện ở bảng lỗi");
    assert!(cho(&mut u, &mut k));
    u.xuat_tep(&glb).unwrap();
    let x1 = x_lon_nhat(&glb);
    println!("[dot8_7_6] x lớn nhất: trước {x0:.4}, sau đổi dai_tay=1,2 và chờ xong {x1:.4}");
    assert!((x1 - x0).abs() > 1e-3, "thử lại sau khi tính xong mà vẫn ra bản cũ");
    // đổi tiếp một lần nữa, KHÔNG chờ: lại Err (không nhớ trạng thái 'xong' cũ)
    u.xu_ly(&[dat("dai_tay", 0.9)]);
    assert!(u.xuat_tep(&glb).is_err());
}

/// GD-7.6 (ghi nhận): tầng Xuong LỖI (máy Err khi x > 0,9) → `dang_tinh` bỏ qua tầng lỗi → xuất ra nhân vật CŨ không báo gì?
#[test]
fn xuat_khi_tang_xuong_dang_loi_ghi_nhan() {
    let mut u = app_thu(Hong::ErrDung);
    let mut k = Khung::moi();
    assert!(cho(&mut u, &mut k));
    u.xu_ly(&[dat("x", 1.0)]);
    cho(&mut u, &mut k);
    let glb = thu_muc().join(format!("xuat_loi_{}.glb", std::process::id()));
    let r = u.xuat_tep(&glb);
    println!("[dot8_7_6] tầng Xuong lỗi (tầng bẩn {:?}): xuất → {:?}", tap(&u), r.as_ref().map(|_| "Ok (bản cũ?)").map_err(|e| e.to_string()));
    // chỉ ghi nhận, không phán: người dùng thấy lỗi tầng ở bảng lỗi (đã có từ lúc tính).
    assert!(u.nhat_ky.so_loi() >= 1);
}

/// GD-7.4 (nhẹ): núm mặt kẹp [0,1]: 5,0 / 1e30 / +∞ = 1,0; −3 / −1e30 = 0,0 (đỉnh GanDa giống từng đỉnh).
#[test]
fn num_mat_duoc_kep_0_1() {
    use xuong_kieu::kieu::gia::nhan_vat_gia;
    use xuong_kieu::kieu::{Hinh, Vec3};
    let mut nv = nhan_vat_gia(12, 25);
    nv.hinh.push(Hinh { ten: "jawOpen".into(), chi_so: (0..24).collect(), delta: vec![Vec3::new(0.0, -0.01, 0.003); 24] });
    let mut u = app_nv(nv);
    let mut k = Khung::moi();
    let dat_num = |u: &mut UngDungXuong, k: &mut Khung, v: f32| {
        u.xu_ly(&[Lenh::DatThanh { tang: TangId::Mat, ten: "jawOpen".into(), cu: None, moi: Some(v) }]);
        k.on_dinh(u);
        vi_tri(u, TangId::GanDa)
    };
    let (p0, p1) = (dat_num(&mut u, &mut k, 0.0), dat_num(&mut u, &mut k, 1.0));
    assert!(lech(&p0, &p1) > 1e-4, "núm không có tác dụng — phép thử vô nghĩa");
    for (v, mong) in [(5.0, &p1), (1e30, &p1), (f32::INFINITY, &p1), (-3.0, &p0), (-1e30, &p0), (f32::NEG_INFINITY, &p0)] {
        let p = dat_num(&mut u, &mut k, v);
        let l = lech(&p, mong);
        println!("[dot8_7_4] jawOpen = {v:e}: lệch so với giá trị kẹp {l:e}");
        assert!(l < 1e-6, "jawOpen = {v:e} không bị kẹp [0,1]: lệch {l:e}");
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
