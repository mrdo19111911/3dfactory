//! Tác giả: gizmo luôn theo máy quay HIỆN TẠI của cảnh (không theo máy của sự kiện chuột cũ) + nhấn-thả không
//! kéo trên vòng không tạo bước hoàn tác. Tầng giả, không cửa sổ.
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

/// Tên xương có gốc nằm giữa vùng nhìn của máy `m` (đủ chỗ cho vòng 80 px).
fn xuong_giua(u: &UngDungXuong, m: &MayQuay) -> String {
    let ok = |p: Vec2| p.x > VUNG[0] as f32 + 120.0 && p.x < (VUNG[0] + VUNG[2]) as f32 - 120.0 && p.y > 120.0 && p.y < VUNG[3] as f32 - 120.0;
    let i = u.canh.doan.iter().position(|d| chieu_px(m, d.0, VUNG).is_some_and(ok)).expect("không có xương nào ở giữa");
    u.canh.ten_doan[i].clone()
}

/// Bán kính (px) của gizmo đang vẽ dưới máy `m`.
fn r_px(u: &UngDungXuong, m: &MayQuay) -> f32 {
    let tam = u.keo_gizmo.gizmo.as_ref().unwrap().tam;
    let rw = u.canh.doan_gizmo.iter().flat_map(|d| [d.0, d.1]).map(|p| (p - tam).length()).fold(0.0f32, f32::max);
    rw / ban_kinh_the_gioi(m, tam, 1.0, VUNG[3]).unwrap()
}

#[test]
fn gizmo_sau_vua_khung_con_80_px_va_bam_vao_vong_nam_duoc() {
    let (mut u, mut bv) = app();
    let hop = u.canh.hop;
    let mut b = may_vua(hop);
    b.lenh(LenhCam::VuaKhung, hop);
    u.xu_ly(&[Lenh::Xem(LenhXem::ChonXuong(Some(xuong_giua(&u, &b))))]);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    // sự kiện chuột cuối cùng ở máy A (xa gấp đôi); sau đó nút "Vừa khung" → máy thật là máy B
    let mut a = may_vua(hop);
    a.khoang_cach *= 2.0;
    bam(&mut u, &a, Vec2::new(400.0, 400.0), LoaiChuot::Nhan, NutChuot::Phai);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    assert!((r_px(&u, &a) - 80.0).abs() <= 2.0);
    u.xu_ly(&[Lenh::Xem(LenhXem::Goc(GocNhin::VuaKhung))]);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    assert_eq!(u.canh.canh().lenh_cam, Some(LenhCam::VuaKhung));
    let r = r_px(&u, &b);
    assert!((r - 80.0).abs() <= 2.0, "bán kính gizmo sau 'Vừa khung' = {r:.1} px, cần 80 ± 2");
    // bấm lên 7 điểm của vòng đang hiện (nửa quay về máy, trong vùng nhìn) → đều nắm được
    let (tam, lui) = (u.keo_gizmo.gizmo.as_ref().unwrap().tam, b.truc().2);
    let hien: Vec<Vec3> = u.canh.doan_gizmo.iter().map(|d| (d.0 + d.1) * 0.5).filter(|p| (*p - tam).dot(lui) > 0.0 && chieu_px(&b, *p, VUNG).is_some_and(|q| q.x > 320.0 && q.x < 1260.0 && q.y > 20.0 && q.y < 780.0)).collect();
    assert!(hien.len() >= 7, "ít điểm thử: {}", hien.len());
    let buoc = (hien.len() / 7).max(1);
    let (mut thu, mut nam) = (0, 0);
    for p in hien.iter().step_by(buoc).take(7) {
        let px = chieu_px(&b, *p, VUNG).unwrap();
        bam(&mut u, &b, px, LoaiChuot::Nhan, NutChuot::Trai);
        nam += u.keo_gizmo.gizmo.as_ref().is_some_and(|g| g.keo_hien().is_some()) as u32;
        bam(&mut u, &b, px, LoaiChuot::Tha, NutChuot::Trai);
        thu += 1;
    }
    assert_eq!((thu, nam), (7, 7), "nắm được {nam}/{thu} điểm trên vòng");
}

#[test]
fn nhan_tha_khong_keo_tren_vong_khong_tao_buoc_hoan_tac() {
    let (mut u, mut bv) = app();
    let hop = u.canh.hop;
    let m = may_vua(hop);
    u.xu_ly(&[Lenh::Xem(LenhXem::ChonXuong(Some(xuong_giua(&u, &m))))]);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    bam(&mut u, &m, Vec2::new(400.0, 400.0), LoaiChuot::Nhan, NutChuot::Phai);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    let (tam, lui) = (u.keo_gizmo.gizmo.as_ref().unwrap().tam, m.truc().2);
    let p = u.canh.doan_gizmo.iter().map(|d| (d.0 + d.1) * 0.5).find(|p| (*p - tam).dot(lui) > 0.0 && chieu_px(&m, *p, VUNG).is_some()).unwrap();
    let px = chieu_px(&m, p, VUNG).unwrap();
    let (b, d) = (u.lich_su.so_buoc_lui(), u.du_an.clone());
    for kieu in 0..2 {
        assert!(bam(&mut u, &m, px, LoaiChuot::Nhan, NutChuot::Trai), "phải nắm được vòng");
        if kieu == 1 {
            bam(&mut u, &m, px, LoaiChuot::Keo, NutChuot::Trai); // kéo 0 px
        }
        bam(&mut u, &m, px, LoaiChuot::Tha, NutChuot::Trai);
        assert_eq!(u.du_an, d);
        assert_eq!(u.lich_su.so_buoc_lui(), b, "kiểu {kieu}: không được tạo bước hoàn tác rỗng");
        assert!(!u.lich_su.dang_keo());
    }
}
