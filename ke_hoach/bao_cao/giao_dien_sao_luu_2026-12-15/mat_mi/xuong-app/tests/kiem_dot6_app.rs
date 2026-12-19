//! KIỂM ĐỘC LẬP ĐỢT 6 (xuong-app): gizmo theo máy quay hiện tại (nút góc nhìn, cuộn chuột), không bước hoàn tác rỗng,
//! app dùng `NEN_APP` + sàn. Tầng giả, không cửa sổ hiện hình (ve_ngoai dùng GPU ngoài màn hình, không GPU → "BỎ QUA").
use std::time::Duration;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::chon::{chieu_px, tia};
use xuong_ve::gia::BoVeGia;
use xuong_ve::gizmo::ban_kinh_the_gioi;
use xuong_ve::kieu::{LenhCam, LoaiChuot, MayQuay, NutChuot, SuKienChuot, UngDung, Vec2, Vec3};

const VUNG: [u32; 4] = [300, 0, 980, 800];

fn app() -> (UngDungXuong, BoVeGia) {
    let mut u = UngDungXuong::gia(0);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let mut bv = BoVeGia::default();
    let _ = u.khung(1.0 / 60.0, &mut bv);
    (u, bv)
}

fn may_vua(hop: (Vec3, Vec3)) -> MayQuay {
    let mut m = MayQuay::default();
    m.ti_le = VUNG[2] as f32 / VUNG[3] as f32;
    m.vua_khung(hop);
    m
}

fn bam(u: &mut UngDungXuong, m: &MayQuay, px: Vec2, loai: LoaiChuot, nut: NutChuot) -> bool {
    u.chuot(tia(m, px, VUNG), SuKienChuot { loai, nut, px, vung: VUNG, may: m.clone() })
}

fn xuong_giua(u: &UngDungXuong, m: &MayQuay) -> String {
    let ok = |p: Vec2| p.x > VUNG[0] as f32 + 120.0 && p.x < (VUNG[0] + VUNG[2]) as f32 - 120.0 && p.y > 120.0 && p.y < VUNG[3] as f32 - 120.0;
    let i = u.canh.doan.iter().position(|d| chieu_px(m, d.0, VUNG).is_some_and(ok)).expect("không có xương nào ở giữa");
    u.canh.ten_doan[i].clone()
}

fn r_px(u: &UngDungXuong, m: &MayQuay) -> f32 {
    r_px_opt(u, m).unwrap_or(f32::NAN)
}

fn r_px_opt(u: &UngDungXuong, m: &MayQuay) -> Option<f32> {
    let tam = u.keo_gizmo.gizmo.as_ref()?.tam;
    let rw = u.canh.doan_gizmo.iter().flat_map(|d| [d.0, d.1]).map(|p| (p - tam).length()).fold(0.0f32, f32::max);
    Some(rw / ban_kinh_the_gioi(m, tam, 1.0, VUNG[3])?)
}

/// Chọn một xương ở giữa nhìn từ máy `m`, bấm phải một lần để máy quay "đã thấy" của app = `m`, rồi dựng gizmo.
fn chon(u: &mut UngDungXuong, bv: &mut BoVeGia, m: &MayQuay) {
    u.xu_ly(&[Lenh::Xem(LenhXem::ChonXuong(Some(xuong_giua(u, m))))]);
    let _ = u.khung(1.0 / 60.0, bv);
    bam(u, m, Vec2::new(400.0, 400.0), LoaiChuot::Nhan, NutChuot::Phai);
    let _ = u.khung(1.0 / 60.0, bv);
}

/// Các điểm giữa đoạn gizmo quay về phía máy `m`, trong vùng nhìn.
fn diem_vong(u: &UngDungXuong, m: &MayQuay) -> Vec<Vec2> {
    let (tam, lui) = (u.keo_gizmo.gizmo.as_ref().unwrap().tam, m.truc().2);
    u.canh.doan_gizmo.iter().map(|d| (d.0 + d.1) * 0.5).filter(|p| (*p - tam).dot(lui) > 0.0).filter_map(|p| chieu_px(m, p, VUNG)).filter(|q| q.x > 320.0 && q.x < 1260.0 && q.y > 20.0 && q.y < 780.0).collect()
}

/// Bấm thử lên `n` điểm vòng (đủ rải); trả số điểm nắm được.
fn nam_duoc(u: &mut UngDungXuong, m: &MayQuay, pts: &[Vec2], n: usize) -> (usize, usize) {
    let buoc = (pts.len() / n).max(1);
    let (mut thu, mut nam) = (0, 0);
    for px in pts.iter().step_by(buoc).take(n) {
        bam(u, m, *px, LoaiChuot::Nhan, NutChuot::Trai);
        nam += u.keo_gizmo.gizmo.as_ref().is_some_and(|g| g.keo_hien().is_some()) as usize;
        bam(u, m, *px, LoaiChuot::Tha, NutChuot::Trai);
        thu += 1;
    }
    (thu, nam)
}

/// 9a. Mọi nút góc nhìn: gizmo vẽ theo máy SAU lệnh (80 ± 2 px) và bấm lên vòng nắm được.
#[test]
fn nut_goc_nhin_gizmo_theo_may_moi() {
    for (ten, gn, lc) in [("Trước", GocNhin::Truoc, LenhCam::Truoc), ("Bên", GocNhin::Ben, LenhCam::Ben), ("Sau", GocNhin::Sau, LenhCam::Sau), ("Vừa khung", GocNhin::VuaKhung, LenhCam::VuaKhung)] {
        for xa in [0.5f32, 2.0] {
            let (mut u, mut bv) = app();
            let hop = u.canh.hop;
            let mut cu = may_vua(hop);
            cu.khoang_cach *= xa;
            cu.huong = 0.7;
            chon(&mut u, &mut bv, &cu);
            u.xu_ly(&[Lenh::Xem(LenhXem::Goc(gn))]);
            let _ = u.khung(1.0 / 60.0, &mut bv);
            let mut moi = cu.clone();
            moi.lenh(lc, hop); // đúng việc vòng lặp cửa sổ làm với máy quay
            let r = r_px(&u, &moi);
            let pts = diem_vong(&u, &moi);
            let (thu, nam) = nam_duoc(&mut u, &moi, &pts, 7);
            println!("[9a] {ten} (máy cũ xa ×{xa}): vòng {r:.1} px, nắm được {nam}/{thu}");
            assert!((r - 80.0).abs() <= 2.0, "{ten}: bán kính {r:.1} px");
            assert!(thu >= 5 && nam == thu, "{ten}: nắm {nam}/{thu}");
        }
    }
}

/// 9b. HẠN CHẾ cuộn chuột: máy quay đổi (zoom) mà app không nhận sự kiện nào → gizmo vẽ theo máy cũ đến khi có sự kiện chuột
/// kế tiếp. Đo: sai kích thước, và có "nhấp một lần để hết lệch" không.
#[test]
fn cuon_chuot_muc_do_lech_gizmo() {
    for (ten, he_so) in [("zoom vào ×0,9", 0.9f32), ("zoom vào ×0,8", 0.8), ("zoom ra ×1,3", 1.3), ("zoom ra ×1,6", 1.6)] {
        let (mut u, mut bv) = app();
        let hop = u.canh.hop;
        let m0 = may_vua(hop);
        chon(&mut u, &mut bv, &m0);
        let mut m1 = m0.clone();
        m1.khoang_cach *= he_so; // cuộn chuột: máy thật đổi, app không biết
        let _ = u.khung(1.0 / 60.0, &mut bv);
        let r = r_px(&u, &m1);
        let pts = diem_vong(&u, &m1);
        let (thu, nam) = nam_duoc(&mut u, &m1, &pts, 7);
        // sau lần thử đầu (các sự kiện đã mang m1) vẽ lại → đúng
        let _ = u.khung(1.0 / 60.0, &mut bv);
        let con_gizmo = u.keo_gizmo.gizmo.is_some();
        let r2 = r_px(&u, &m1);
        println!("[9b] {ten}: vòng hiển thị {r:.1} px (đúng 80), lần bấm đầu nắm {nam}/{thu}; sau đó còn chọn xương: {con_gizmo}; vòng {r2:.1} px");
        // hành vi đúng tối thiểu: nếu còn gizmo thì phải đúng 80 px
        assert!(!con_gizmo || (r2 - 80.0).abs() <= 2.0, "sau sự kiện chuột kế tiếp phải đúng lại: {r2:.1}");
    }
}

/// 10. Nhấn-thả / kéo 0 px (mọi vòng, nhiều xương) không tạo bước hoàn tác rỗng; kéo thật = đúng 1 bước và hoàn tác được.
#[test]
fn khong_buoc_hoan_tac_rong() {
    let (mut u, mut bv) = app();
    let hop = u.canh.hop;
    let m = may_vua(hop);
    chon(&mut u, &mut bv, &m);
    let pts = diem_vong(&u, &m);
    assert!(pts.len() >= 6);
    let (b0, d0) = (u.lich_su.so_buoc_lui(), u.du_an.clone());
    let mut thu = 0;
    for (i, px) in pts.iter().enumerate() {
        for n_keo in 0..4 {
            if !bam(&mut u, &m, *px, LoaiChuot::Nhan, NutChuot::Trai) {
                continue;
            }
            for _ in 0..n_keo {
                bam(&mut u, &m, *px, LoaiChuot::Keo, NutChuot::Trai);
            }
            bam(&mut u, &m, *px, LoaiChuot::Tha, NutChuot::Trai);
            thu += 1;
            assert_eq!(u.du_an, d0, "điểm {i} kéo {n_keo} lần: dự án đổi");
            assert_eq!(u.lich_su.so_buoc_lui(), b0, "điểm {i} kéo {n_keo} lần: tạo bước rỗng");
            assert!(!u.lich_su.dang_keo());
        }
    }
    println!("[10] {thu} lần nhấn-thả/kéo 0 px: dự án không đổi, 0 bước hoàn tác mới");
    assert!(thu >= 6);
    // kéo thật ~40 px dọc vòng → đúng 1 bước, hoàn tác về đúng d0
    let p0 = pts[pts.len() / 3];
    assert!(bam(&mut u, &m, p0, LoaiChuot::Nhan, NutChuot::Trai));
    let tg = pts[(pts.len() / 3 + 3).min(pts.len() - 1)];
    for t in 1..=10 {
        bam(&mut u, &m, p0 + (tg - p0) * (t as f32 / 10.0), LoaiChuot::Keo, NutChuot::Trai);
    }
    bam(&mut u, &m, tg, LoaiChuot::Tha, NutChuot::Trai);
    assert_ne!(u.du_an, d0, "kéo thật phải đổi dự án");
    assert_eq!(u.lich_su.so_buoc_lui(), b0 + 1, "kéo thật = đúng 1 bước");
    assert!(u.lich_su.hoan_tac(&mut u.du_an));
    assert_eq!(u.du_an, d0, "hoàn tác phải về đúng trước kéo");
}

/// 10b. Kéo ra rồi đưa chuột về ĐÚNG điểm nhấn: ghi nhận có tạo bước "không thay đổi" không.
#[test]
fn keo_ra_roi_ve_ghi_nhan_buoc() {
    let (mut u, mut bv) = app();
    let hop = u.canh.hop;
    let m = may_vua(hop);
    chon(&mut u, &mut bv, &m);
    let pts = diem_vong(&u, &m);
    let (b0, d0) = (u.lich_su.so_buoc_lui(), u.du_an.clone());
    let p0 = pts[pts.len() / 3];
    let tg = pts[(pts.len() / 3 + 3).min(pts.len() - 1)];
    assert!(bam(&mut u, &m, p0, LoaiChuot::Nhan, NutChuot::Trai));
    bam(&mut u, &m, tg, LoaiChuot::Keo, NutChuot::Trai);
    bam(&mut u, &m, p0, LoaiChuot::Keo, NutChuot::Trai);
    bam(&mut u, &m, p0, LoaiChuot::Tha, NutChuot::Trai);
    let (b1, doi) = (u.lich_su.so_buoc_lui() - b0, u.du_an != d0);
    println!("[10b] kéo ra rồi về: bước mới {b1}, dự án đổi {doi}, xoay_tay {:?}", u.du_an.xoay_tay);
    assert!(b1 <= 1);
    if b1 == 1 && !doi {
        println!("[10b] GHI NHẬN: tạo 1 bước hoàn tác không đổi gì (lỗi nhẹ)");
    }
}

/// 12. App dùng NEN_APP + sàn bật; ảnh thật (ngoài màn hình) có sàn đặc + bóng tiếp xúc, khác đường cũ.
#[test]
fn app_dung_nen_app_va_san() {
    use xuong_ve::nen::{NEN_APP, NEN_KIEM_CU};
    use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
    let (mut u, mut bv) = app();
    let _ = u.khung(1.0 / 60.0, &mut bv);
    let c = u.canh.canh();
    assert_eq!(c.nen, NEN_APP, "app phải dùng NEN_APP tường minh");
    assert!(!c.nen.duong_cu(), "app không được đi đường nền cũ");
    assert!(c.san, "app phải bật sàn (Canh.san) để có sàn đặc + bóng tiếp xúc");
    let Ok(gpu) = gpu_chung().map_err(|e| println!("BỎ QUA phần ảnh: không có GPU ({e})")) else { return };
    let m = may_vua(u.canh.hop);
    let ve = |u: &mut UngDungXuong| {
        let mut nm = NgoaiMan::moi(gpu);
        nm.tu_don(false);
        let mut a = None;
        for _ in 0..3 {
            a = Some(nm.ve(u, 640, 400, &m, 1.0 / 60.0).unwrap());
        }
        a.unwrap()
    };
    let moi = ve(&mut u);
    let (mut u2, _) = app();
    u2.canh.san = false;
    let khong_san = ve(&mut u2);
    let (mut u3, _) = app();
    u3.canh.nen = NEN_KIEM_CU;
    let cu = ve(&mut u3);
    let lech = |a: &xuong_ve::kieu::AnhRgba8, b: &xuong_ve::kieu::AnhRgba8| xuong_anh::so::so_anh(a, b, 4).unwrap().so_diem_lech;
    let (l1, l2) = (lech(&moi, &khong_san), lech(&moi, &cu));
    println!("[12] ảnh app: khác bản san=false {l1} điểm; khác bản NEN_KIEM_CU {l2} điểm");
    let _ = std::fs::write("../../kiem/anh_moi/kiem_dot6/app_nen_moi.png", xuong_anh::png::ghi_png(&moi).unwrap());
    assert!(l1 > 3000, "bật sàn mà ảnh gần như không đổi: {l1}");
    assert!(l2 > 3000, "đường cũ vs mới gần như giống nhau: {l2}");
}
