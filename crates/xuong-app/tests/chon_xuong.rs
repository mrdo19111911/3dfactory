//! GD-7.2 không cửa sổ: bấm vào đoạn xương k (toạ độ chiếu ra màn hình) → chọn đúng k (20 xương × 3 góc máy);
//! bấm ra ngoài → bỏ chọn; chuột trên bảng egui → không chọn; kéo cung 90° trên vòng gizmo → quaternion trong
//! `DuAn` xoay 90° ± 0,5° quanh đúng trục, đúng MỘT bước hoàn tác; Ctrl+Z một lần → dự án `==` trước khi kéo.
use egui::{Event, Key, Modifiers};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::time::Duration;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::chon::{chieu_px, tia};
use xuong_ve::gia::BoVeGia;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, Truc};
use xuong_ve::kieu::{LoaiChuot, MayQuay, NutChuot, SuKienChuot, UngDung, Vec2, Vec3};

/// Vùng 3D giả: bảng trái rộng 300 px.
const VUNG: [u32; 4] = [300, 0, 980, 800];
/// 3 góc máy (hướng, nghiêng): trước, chéo trên-phải, chéo sau-dưới.
const GOC: [(f32, f32); 3] = [(0.0, 0.0), (0.8, 0.3), (-2.4, -0.2)];

/// App tầng giả đã tính xong + một khung để đoạn xương lên cảnh.
fn app() -> (UngDungXuong, BoVeGia) {
    let mut u = UngDungXuong::gia(0);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)), "tầng giả không tính xong");
    let mut bv = BoVeGia::default();
    let _ = u.khung(1.0 / 60.0, &mut bv);
    assert!(u.canh.doan.len() >= 20, "cần ≥ 20 đoạn xương, có {}", u.canh.doan.len());
    assert_eq!(u.canh.ten_doan.len(), u.canh.doan.len());
    (u, bv)
}

fn may(goc: (f32, f32), doan: &[Doan]) -> MayQuay {
    let (mut nho, mut lon) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for d in doan {
        (nho, lon) = (nho.min(d.0).min(d.1), lon.max(d.0).max(d.1));
    }
    let mut m = MayQuay::default();
    m.ti_le = VUNG[2] as f32 / VUNG[3] as f32;
    (m.huong, m.nghieng) = goc;
    m.vua_khung((nho, lon));
    m
}

fn bam(u: &mut UngDungXuong, m: &MayQuay, px: Vec2, loai: LoaiChuot) -> bool {
    u.chuot(tia(m, px, VUNG), SuKienChuot { loai, nut: NutChuot::Trai, px, vung: VUNG, may: m.clone() })
}

fn kc_doan(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let s = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    (a + ab * s - p).length()
}

/// Đoạn chiếu ra màn hình (None nếu một đầu không chiếu được).
fn chieu_doan(m: &MayQuay, doan: &[Doan]) -> Vec<Option<(Vec2, Vec2)>> {
    doan.iter().map(|d| Some((chieu_px(m, d.0, VUNG)?, chieu_px(m, d.1, VUNG)?))).collect()
}

/// Điểm trên đoạn k cách mọi đoạn khác > 4 px (không mơ hồ), trong vùng 3D.
fn diem_ro(c: &[Option<(Vec2, Vec2)>], k: usize) -> Option<Vec2> {
    let (a, b) = c[k]?;
    [0.5, 0.35, 0.65, 0.25, 0.75].into_iter().map(|s| a + (b - a) * s).find(|&p| {
        let trong = p.x > VUNG[0] as f32 + 2.0 && p.y > 2.0 && p.x < (VUNG[0] + VUNG[2]) as f32 - 2.0 && p.y < VUNG[3] as f32 - 2.0;
        trong && c.iter().enumerate().all(|(i, o)| i == k || o.is_none_or(|(x, y)| kc_doan(p, x, y) > 4.0))
    })
}

/// Một điểm trống (xa mọi đoạn > 60 px) để bấm bỏ chọn.
fn diem_trong(c: &[Option<(Vec2, Vec2)>]) -> Vec2 {
    let ung = [(310.0, 10.0), (1270.0, 10.0), (310.0, 790.0), (1270.0, 790.0)].map(|(x, y)| Vec2::new(x, y));
    *ung.iter().find(|&&p| c.iter().flatten().all(|&(a, b)| kc_doan(p, a, b) > 60.0)).expect("không có góc trống")
}

#[test]
fn bam_doan_chon_dung_xuong_3_goc_may() {
    let (mut u, _bv) = app();
    let (doan, ten) = (u.canh.doan.clone(), u.canh.ten_doan.clone());
    for goc in GOC {
        let m = may(goc, &doan);
        let c = chieu_doan(&m, &doan);
        let trong = diem_trong(&c);
        let mut dung = 0;
        for k in 0..doan.len() {
            assert!(!bam(&mut u, &m, trong, LoaiChuot::Nhan), "bấm chỗ trống phải để máy quay dùng");
            assert_eq!(u.chon_xuong, None, "bấm ra ngoài → bỏ chọn");
            let p = diem_ro(&c, k).unwrap_or_else(|| panic!("góc {goc:?}: xương {} không có điểm rõ", ten[k]));
            assert!(bam(&mut u, &m, p, LoaiChuot::Nhan), "góc {goc:?}: bấm trúng xương {} phải được dùng", ten[k]);
            assert!(!bam(&mut u, &m, p, LoaiChuot::Tha));
            assert_eq!(u.chon_xuong.as_deref(), Some(ten[k].as_str()), "góc {goc:?}, px {p}");
            dung += 1;
        }
        assert!(dung >= 20, "góc {goc:?}: chỉ thử {dung} xương");
    }
    // nút phải không chọn
    let m = may(GOC[0], &doan);
    let p = diem_ro(&chieu_doan(&m, &doan), 3).unwrap();
    let sk = SuKienChuot { loai: LoaiChuot::Nhan, nut: NutChuot::Phai, px: p, vung: VUNG, may: m.clone() };
    assert!(!u.chuot(tia(&m, p, VUNG), sk));
    assert_eq!(u.lich_su.so_buoc_lui(), 0, "chọn xương không vào lịch sử");
}

#[test]
fn gizmo_hien_trong_canh_va_chuot_tren_bang_khong_chon() {
    let (mut u, mut bv) = app();
    let doan = u.canh.doan.clone();
    let m = may(GOC[0], &doan);
    let p = diem_ro(&chieu_doan(&m, &doan), 5).unwrap();
    let ctx = ctx_moi();
    // con trỏ trên bảng trái → nhấn không chọn
    let tren_bang = egui::pos2(40.0, 400.0);
    ctx.run_pass(dau_vao(1280.0, 800.0, vec![Event::PointerMoved(tren_bang)], 0.1), |c| u.giao_dien(c)).drop_without_applying_deltas();
    assert!(u.vung_3d.is_positive() && !u.vung_3d.contains(tren_bang), "vùng 3D {:?}", u.vung_3d);
    assert!(!bam(&mut u, &m, p, LoaiChuot::Nhan));
    assert_eq!(u.chon_xuong, None);
    // con trỏ vào vùng 3D → chọn được, khung sau có đoạn gizmo trong cảnh
    let giua = u.vung_3d.center();
    ctx.run_pass(dau_vao(1280.0, 800.0, vec![Event::PointerMoved(giua)], 0.2), |c| u.giao_dien(c)).drop_without_applying_deltas();
    assert!(bam(&mut u, &m, p, LoaiChuot::Nhan));
    assert_eq!(u.chon_xuong.as_deref(), Some("head"));
    let _ = u.khung(1.0 / 60.0, &mut bv);
    let n = u.canh.canh().doan.len();
    assert!(n >= doan.len() + 3 * xuong_ve::gizmo::SO_DOAN_VONG, "cảnh phải gồm xương + 3 vòng gizmo, có {n}");
}

fn ctrl_z() -> Event {
    let m = Modifiers { ctrl: true, command: true, ..Default::default() };
    Event::Key { key: Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: m }
}

/// Kéo cung 90° trên vòng gizmo nhìn thẳng nhất vào máy; trả (sai số góc °, sai số trục °).
fn keo_90(u: &mut UngDungXuong, m: &MayQuay, ten: &str) -> (f32, f32) {
    let g = u.keo_gizmo.gizmo.clone().expect("chưa có gizmo");
    let lui = m.truc().2;
    let truc = *Truc::CA.iter().max_by(|a, b| {
        let f = |t: &Truc| co_so_vong(g.he, *t).0.dot(lui).abs();
        f(a).total_cmp(&f(b))
    }).unwrap();
    let r = ban_kinh_the_gioi(m, g.tam, g.ban_kinh_px, VUNG[3]).unwrap();
    let diem = |a: f32| chieu_px(m, g.diem_vong(truc, a, r), VUNG).unwrap();
    // điểm nắm: nửa vòng quay về máy, chọn_vong ra đúng vòng (không lẫn vòng khác)
    let truoc_mat = |a: f32| (g.diem_vong(truc, a, r) - g.tam).dot(lui) >= 0.0;
    let a0 = (0..24)
        .map(|i| FRAC_PI_4 + i as f32 * std::f32::consts::TAU / 24.0)
        .find(|&a| truoc_mat(a) && truoc_mat(a + FRAC_PI_2) && g.chon_vong(diem(a), m, VUNG) == Some(truc))
        .expect("không có điểm nắm rõ trên vòng");
    let q0 = u.du_an.xoay_tay.get(ten).copied().unwrap_or(Quat::IDENTITY);
    let buoc = u.lich_su.so_buoc_lui();
    assert!(bam(u, m, diem(a0), LoaiChuot::Nhan), "nhấn trên vòng phải bắt đầu kéo");
    assert_eq!(u.keo_gizmo.gizmo.as_ref().unwrap().keo_hien().map(|k| k.truc), Some(truc));
    for i in 1..=12 {
        assert!(bam(u, m, diem(a0 + FRAC_PI_2 * i as f32 / 12.0), LoaiChuot::Keo));
    }
    assert!(bam(u, m, diem(a0 + FRAC_PI_2), LoaiChuot::Tha));
    assert_eq!(u.lich_su.so_buoc_lui(), buoc + 1, "một lần kéo = một bước hoàn tác");
    let mut d = u.du_an.xoay_tay[ten] * q0.inverse();
    if d.w < 0.0 {
        d = -d;
    }
    let (truc_q, goc) = d.to_axis_angle();
    let n = co_so_vong(g.he, truc).0;
    ((goc.to_degrees() - 90.0).abs(), truc_q.dot(n).clamp(-1.0, 1.0).acos().to_degrees())
}

#[test]
fn keo_cung_90_do_mot_buoc_ctrl_z_ve_nhu_cu() {
    let (mut u, _bv) = app();
    let (doan, ten) = (u.canh.doan.clone(), u.canh.ten_doan.clone());
    let ctx = ctx_moi();
    for (i, (goc, k)) in GOC.into_iter().zip([7usize, 15, 5]).enumerate() {
        if i == 1 {
            // xương đã có xoay tay sẵn: kéo phải cộng thêm 90° lên trên đó
            u.xu_ly(&[Lenh::XoayXuong { xuong: ten[k].clone(), cu: None, moi: Some(Quat::from_rotation_y(0.4)) }]);
        }
        let m = may(goc, &doan);
        let c = chieu_doan(&m, &doan);
        let p = diem_ro(&c, k).unwrap();
        assert!(!bam(&mut u, &m, diem_trong(&c), LoaiChuot::Nhan)); // bỏ chọn (gizmo cũ không chắn điểm bấm)
        assert!(bam(&mut u, &m, p, LoaiChuot::Nhan) && !bam(&mut u, &m, p, LoaiChuot::Tha));
        assert_eq!(u.chon_xuong.as_deref(), Some(ten[k].as_str()));
        let truoc = u.du_an.clone();
        let (sai_goc, sai_truc) = keo_90(&mut u, &m, &ten[k]);
        println!("[GD-7.2] góc máy {goc:?}, xương {}: sai số góc {sai_goc:.4}°, lệch trục {sai_truc:.4}°", ten[k]);
        assert!(sai_goc <= 0.5 && sai_truc <= 0.5, "góc lệch {sai_goc}°, trục lệch {sai_truc}°");
        assert_ne!(u.du_an, truoc);
        ctx.run_pass(dau_vao(1280.0, 800.0, vec![ctrl_z()], i as f64), |c| u.giao_dien(c)).drop_without_applying_deltas();
        assert_eq!(u.du_an, truoc, "Ctrl+Z một lần phải về đúng trước khi kéo");
    }
}
