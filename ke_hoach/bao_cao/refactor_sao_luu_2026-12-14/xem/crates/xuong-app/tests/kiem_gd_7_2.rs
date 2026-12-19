//! KIỂM ĐỘC LẬP GD-7.2 (chọn xương bằng chuột + gizmo trong app, tầng giả). Test của người kiểm.
//! Phần xem GLB (`xuong-app a.glb`, nạp lại nóng) phụ thuộc xuong-glb/XUAT-8.1 → chưa kiểm.
use std::time::Duration;
use xuong_app::chon::{chon_xuong, NGUONG_XUONG_PX};
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::chon::{chieu_px, tia};
use xuong_ve::gia::BoVeGia;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, Truc};
use xuong_ve::kieu::{LenhCam, LoaiChuot, MayQuay, NutChuot, SuKienChuot, UngDung, Vec2, Vec3};

const VUNG: [u32; 4] = [300, 0, 980, 800];

fn app() -> (UngDungXuong, BoVeGia) {
    let mut u = UngDungXuong::gia(0);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let mut bv = BoVeGia::default();
    let _ = u.khung(1.0 / 60.0, &mut bv);
    (u, bv)
}

fn hop_doan(doan: &[Doan]) -> (Vec3, Vec3) {
    doan.iter().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(a, b), d| (a.min(d.0).min(d.1), b.max(d.0).max(d.1)))
}

fn may(huong: f32, nghieng: f32, doan: &[Doan]) -> MayQuay {
    let mut m = MayQuay::default();
    m.ti_le = VUNG[2] as f32 / VUNG[3] as f32;
    (m.huong, m.nghieng) = (huong, nghieng);
    m.vua_khung(hop_doan(doan));
    m
}

fn sk(m: &MayQuay, px: Vec2, loai: LoaiChuot) -> SuKienChuot {
    SuKienChuot { loai, nut: NutChuot::Trai, px, vung: VUNG, may: m.clone() }
}

fn bam(u: &mut UngDungXuong, m: &MayQuay, px: Vec2, loai: LoaiChuot) -> bool {
    u.chuot(tia(m, px, VUNG), sk(m, px, loai))
}

/// LCG tất định (hạt cố định).
struct Ngau(u64);
impl Ngau {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
    fn trong(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

fn kc_doan(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let s = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    (a + ab * s - p).length()
}

#[test]
fn chon_ngau_nhien_30_goc_may_sai_so_theo_khoang_cach_px() {
    let (u, _bv) = app();
    let (doan, ten) = (u.canh.doan.clone(), u.canh.ten_doan.clone());
    let mut r = Ngau(7);
    let (mut thu, mut dung, mut rac_dung, mut rac_thu, mut sai) = (0, 0, 0, 0, vec![]);
    for _ in 0..30 {
        let m = may(r.trong(-3.1, 3.1), r.trong(-1.0, 1.0), &doan);
        let c: Vec<Option<(Vec2, Vec2)>> = doan.iter().map(|d| Some((chieu_px(&m, d.0, VUNG)?, chieu_px(&m, d.1, VUNG)?))).collect();
        for k in 0..doan.len() {
            let Some((a, b)) = c[k] else { continue };
            if (b - a).length() < 12.0 {
                continue;
            }
            for _ in 0..6 {
                let s = r.trong(0.2, 0.8);
                let goc = a + (b - a) * s;
                let phap = (b - a).perp().normalize();
                let d_px = [0.0f32, 4.0, 8.0, 10.5][(r.f() * 4.0) as usize % 4] * if r.f() < 0.5 { 1.0 } else { -1.0 };
                let p = goc + phap * d_px;
                let trong = p.x > VUNG[0] as f32 + 2.0 && p.y > 2.0 && p.x < (VUNG[0] + VUNG[2]) as f32 - 2.0 && p.y < VUNG[3] as f32 - 2.0;
                // rõ ràng: mọi xương khác cách điểm bấm ≥ khoảng cách của xương k + 3 px
                let rieng = kc_doan(p, a, b);
                if !trong || c.iter().enumerate().any(|(i, o)| i != k && o.is_some_and(|(x, y)| kc_doan(p, x, y) < rieng + 3.0)) {
                    continue;
                }
                thu += 1;
                let ra = chon_xuong(&tia(&m, p, VUNG), &sk(&m, p, LoaiChuot::Nhan), &doan, &ten);
                if ra.as_deref() == Some(ten[k].as_str()) {
                    dung += 1;
                } else if sai.len() < 5 {
                    sai.push(format!("xương {} lệch {d_px} px ở s={s:.2} → {ra:?}", ten[k]));
                }
                // điểm bấm cách MỌI đoạn > ngưỡng + 4 px → không chọn gì
                let xa = goc + phap * (NGUONG_XUONG_PX + 8.0 + 8.0);
                let tr = xa.x > VUNG[0] as f32 + 2.0 && xa.y > 2.0 && xa.x < (VUNG[0] + VUNG[2]) as f32 - 2.0 && xa.y < VUNG[3] as f32 - 2.0;
                if tr && c.iter().flatten().all(|&(x, y)| kc_doan(xa, x, y) > NGUONG_XUONG_PX + 4.0) {
                    rac_thu += 1;
                    rac_dung += chon_xuong(&tia(&m, xa, VUNG), &sk(&m, xa, LoaiChuot::Nhan), &doan, &ten).is_none() as u32;
                }
            }
        }
    }
    println!("[GD-7.2] chọn ngẫu nhiên: {dung}/{thu} đúng (bấm cách đoạn 0–10,5 px); bấm xa > 12 px: {rac_dung}/{rac_thu} không chọn gì; sai mẫu: {sai:?}");
    assert!(thu > 1500, "quá ít ca thử: {thu}");
    assert_eq!(dung, thu, "chọn sai {} ca: {sai:?}", thu - dung);
    assert_eq!(rac_dung, rac_thu, "bấm xa mọi xương mà vẫn chọn");
}

#[test]
fn chon_xuong_ca_xau_khong_panic() {
    let (u, _bv) = app();
    let (doan, ten) = (u.canh.doan.clone(), u.canh.ten_doan.clone());
    let m = may(0.0, 0.0, &doan);
    let p = chieu_px(&m, (doan[5].0 + doan[5].1) * 0.5, VUNG).unwrap();
    let t = tia(&m, p, VUNG);
    let ok = |s: &SuKienChuot, d: &[Doan], n: &[String]| chon_xuong(&t, s, d, n);
    assert_eq!(ok(&sk(&m, p, LoaiChuot::Nhan), &doan, &ten).as_deref(), Some("head"));
    // ngoài vùng, NaN, vùng rỗng, tên thiếu/rỗng, danh sách rỗng, đoạn 0 chiều dài / NaN
    assert_eq!(ok(&sk(&m, Vec2::new(10.0, p.y), LoaiChuot::Nhan), &doan, &ten), None, "ngoài vùng 3D (trên bảng)");
    assert_eq!(ok(&sk(&m, Vec2::new(f32::NAN, 5.0), LoaiChuot::Nhan), &doan, &ten), None);
    let mut s0 = sk(&m, p, LoaiChuot::Nhan);
    s0.vung = [300, 0, 0, 0];
    assert_eq!(ok(&s0, &doan, &ten), None);
    assert_eq!(ok(&sk(&m, p, LoaiChuot::Nhan), &doan, &ten[..3]), None, "tên thiếu → không chọn được");
    let mut ten2 = ten.clone();
    ten2[5] = String::new();
    assert_eq!(ok(&sk(&m, p, LoaiChuot::Nhan), &doan, &ten2), None, "tên rỗng → không chọn");
    assert_eq!(ok(&sk(&m, p, LoaiChuot::Nhan), &[], &[]), None);
    let mut xau = doan.clone();
    xau[5].1 = xau[5].0;
    xau[4].0 = Vec3::NAN;
    let _ = ok(&sk(&m, p, LoaiChuot::Nhan), &xau, &ten);
    // app: ẩn xương → bấm không chọn; nút giữa/phải không chọn, không vào lịch sử
    let (mut u, _bv) = app();
    u.canh.hien_xuong = false;
    assert!(!bam(&mut u, &m, p, LoaiChuot::Nhan) && u.chon_xuong.is_none(), "xương ẩn mà vẫn chọn được");
    u.canh.hien_xuong = true;
    for nut in [NutChuot::Giua, NutChuot::Phai] {
        let mut e = sk(&m, p, LoaiChuot::Nhan);
        e.nut = nut;
        assert!(!u.chuot(t, e));
    }
    assert_eq!((u.chon_xuong.clone(), u.lich_su.so_buoc_lui()), (None, 0));
    // Thả/Kéo khi chưa nhấn gì: không dùng sự kiện, không lệnh
    assert!(!bam(&mut u, &m, p, LoaiChuot::Keo) && !bam(&mut u, &m, p, LoaiChuot::Tha));
    assert_eq!(u.lich_su.so_buoc_lui(), 0);
}

/// Kéo cung `cung` rad trên vòng `truc` (nhấn ở góc a0, kéo `n` bước, thả). Trả (sai góc °, lệch trục °, số bước lịch sử thêm).
fn keo(u: &mut UngDungXuong, m: &MayQuay, truc: Truc, cung: f32, n: usize) -> Option<(f32, f32, usize)> {
    let g = u.keo_gizmo.gizmo.clone()?;
    let lui = m.truc().2;
    let r = ban_kinh_the_gioi(m, g.tam, g.ban_kinh_px, VUNG[3])?;
    let diem = |a: f32| chieu_px(m, g.diem_vong(truc, a, r), VUNG);
    let truoc = |a: f32| (g.diem_vong(truc, a, r) - g.tam).dot(lui) >= 0.0;
    let a0 = (0..48).map(|i| i as f32 * std::f32::consts::TAU / 48.0).find(|&a| truoc(a) && diem(a).is_some_and(|p| g.chon_vong(p, m, VUNG) == Some(truc)) && (0..=n).all(|i| diem(a + cung * i as f32 / n as f32).is_some()))?;
    let q0 = u.du_an.xoay_tay.get(&u.chon_xuong.clone()?).copied().unwrap_or(xuong_app::kieu::Quat::IDENTITY);
    let ten = u.chon_xuong.clone()?;
    let buoc = u.lich_su.so_buoc_lui();
    if !bam(u, m, diem(a0)?, LoaiChuot::Nhan) {
        return None;
    }
    for i in 1..=n {
        bam(u, m, diem(a0 + cung * i as f32 / n as f32)?, LoaiChuot::Keo);
    }
    bam(u, m, diem(a0 + cung)?, LoaiChuot::Tha);
    let mut d = u.du_an.xoay_tay.get(&ten).copied().unwrap_or(xuong_app::kieu::Quat::IDENTITY) * q0.inverse();
    if d.w < 0.0 {
        d = -d;
    }
    let (tq, goc) = d.to_axis_angle();
    let nvong = co_so_vong(g.he, truc).0;
    let huong = if cung < 0.0 { -nvong } else { nvong };
    let sai_goc = (goc.to_degrees() - cung.abs().to_degrees()).abs();
    Some((sai_goc, tq.dot(huong).clamp(-1.0, 1.0).acos().to_degrees(), u.lich_su.so_buoc_lui() - buoc))
}

#[test]
fn keo_gizmo_ba_truc_nhieu_cung_mot_buoc_hoan_tac_va_lam_lai() {
    let (mut u, _bv) = app();
    let (doan, ten) = (u.canh.doan.clone(), u.canh.ten_doan.clone());
    let (mut thu, mut xau, mut bo_qua) = (0, vec![], 0);
    for (goc, k) in [((0.0f32, 0.0f32), 7usize), ((0.9, 0.35), 15), ((-2.2, -0.25), 5)] {
        let m = may(goc.0, goc.1, &doan);
        let c = |i: usize| chieu_px(&m, (doan[i].0 + doan[i].1) * 0.5, VUNG).unwrap();
        bam(&mut u, &m, Vec2::new(1270.0, 790.0), LoaiChuot::Nhan); // bỏ chọn
        assert!(bam(&mut u, &m, c(k), LoaiChuot::Nhan));
        bam(&mut u, &m, c(k), LoaiChuot::Tha);
        assert_eq!(u.chon_xuong.as_deref(), Some(ten[k].as_str()));
        for truc in Truc::CA {
            // vòng nhìn gần như ngang cạnh (|n·hướng nhìn| < 0,3): kéo bị bỏ theo thiết kế (COS_SONG_SONG) — không chấm
            let g = u.keo_gizmo.gizmo.clone().unwrap();
            if co_so_vong(g.he, truc).0.dot(m.truc().2).abs() < 0.3 {
                bo_qua += 1;
                continue;
            }
            for (cung_do, n) in [(30.0f32, 3usize), (90.0, 12), (-90.0, 12), (150.0, 60), (90.0, 1)] {
                let truoc = u.du_an.clone();
                let Some((sg, st, b)) = keo(&mut u, &m, truc, cung_do.to_radians(), n) else { continue };
                thu += 1;
                if sg > 0.5 || st > 0.5 || b != 1 {
                    xau.push(format!("{goc:?} {truc:?} {cung_do}° n={n}: sai góc {sg:.3}°, trục {st:.3}°, bước {b}"));
                }
                let sau = u.du_an.clone();
                assert!(u.hoan_tac());
                assert_eq!(u.du_an, truoc, "hoàn tác 1 lần phải về trước khi kéo");
                assert!(u.lam_lai());
                assert_eq!(u.du_an, sau, "làm lại phải về sau khi kéo");
                assert!(u.hoan_tac());
            }
        }
    }
    println!("[GD-7.2] kéo gizmo: {thu} ca (3 trục × 3 máy × cung 30/90/−90/150°); vượt 0,5° hoặc ≠ 1 bước: {}: {xau:?}; bỏ {bo_qua} vòng nhìn ngang cạnh", xau.len());
    assert!(thu >= 30, "ít ca kéo được: {thu}");
    assert!(xau.is_empty(), "{xau:?}");
    // nhấn rồi thả ngay trên vòng (không kéo): không được thêm bước rỗng vào lịch sử
    let m = may(0.0, 0.0, &doan);
    let g = u.keo_gizmo.gizmo.clone().unwrap();
    let r = ban_kinh_the_gioi(&m, g.tam, g.ban_kinh_px, VUNG[3]).unwrap();
    let lui = m.truc().2;
    let a0 = (0..48).map(|i| i as f32 * 0.1309).find(|&a| (g.diem_vong(Truc::Z, a, r) - g.tam).dot(lui) > 0.0 && chieu_px(&m, g.diem_vong(Truc::Z, a, r), VUNG).is_some_and(|p| g.chon_vong(p, &m, VUNG) == Some(Truc::Z)));
    if let Some(a0) = a0 {
        let p = chieu_px(&m, g.diem_vong(Truc::Z, a0, r), VUNG).unwrap();
        let (b, d) = (u.lich_su.so_buoc_lui(), u.du_an.clone());
        bam(&mut u, &m, p, LoaiChuot::Nhan);
        bam(&mut u, &m, p, LoaiChuot::Tha);
        println!("[GD-7.2] nhấn-thả không kéo: bước lịch sử {} → {}", b, u.lich_su.so_buoc_lui());
        assert_eq!(u.du_an, d);
        assert_eq!(u.lich_su.so_buoc_lui(), b, "nhấn-thả không kéo không được tạo bước hoàn tác");
    }
}

/// Bán kính (px) của gizmo trong cảnh dưới máy `m`: khoảng cách tâm → điểm xa nhất của các đoạn gizmo, đổi sang px.
fn r_px(u: &UngDungXuong, m: &MayQuay) -> Option<f32> {
    let g = u.keo_gizmo.gizmo.as_ref()?;
    let rw = u.canh.doan_gizmo.iter().flat_map(|d| [d.0, d.1]).map(|p| (p - g.tam).length()).fold(0.0f32, f32::max);
    Some(rw / ban_kinh_the_gioi(m, g.tam, 1.0, VUNG[3])?)
}

#[test]
fn gizmo_sau_khi_doi_goc_nhin_bang_nut() {
    let (mut u, mut bv) = app();
    let doan = u.canh.doan.clone();
    // (a) chưa có sự kiện chuột nào: chọn xương từ cây xương → gizmo hiện ngay bằng máy dự phòng
    u.xu_ly(&[Lenh::Xem(LenhXem::ChonXuong(Some("head".into())))]);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    let n0 = u.canh.doan_gizmo.len();
    let (md, _) = u.nhin_du_phong();
    println!("[GD-7.2] chưa có chuột: {n0} đoạn gizmo, bán kính ≈ {:?} px dưới máy dự phòng", r_px(&u, &md));
    assert!(n0 >= 3 * xuong_ve::gizmo::SO_DOAN_VONG);
    for g in [GocNhin::Ben, GocNhin::Sau, GocNhin::Truoc, GocNhin::VuaKhung] {
        u.xu_ly(&[Lenh::Xem(LenhXem::Goc(g))]);
        let _ = u.khung(1.0 / 60.0, &mut bv);
        assert_eq!(u.canh.doan_gizmo.len(), n0, "gizmo mất/đổi số đoạn sau khi đổi góc {g:?}");
    }
    // (b) đã có sự kiện chuột ở máy A (xa gấp đôi), rồi đổi góc bằng nút → máy thật là máy B (vừa khung): gizmo có còn ≈ 80 px?
    let mut a = may(0.0, 0.0, &doan);
    a.khoang_cach *= 2.0;
    let p = chieu_px(&a, (doan[5].0 + doan[5].1) * 0.5, VUNG).unwrap();
    assert!(bam(&mut u, &a, p, LoaiChuot::Nhan));
    bam(&mut u, &a, p, LoaiChuot::Tha);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    let truoc = r_px(&u, &a).unwrap();
    u.xu_ly(&[Lenh::Xem(LenhXem::Goc(GocNhin::VuaKhung))]);
    let _ = u.khung(1.0 / 60.0, &mut bv);
    assert_eq!(u.canh.canh().lenh_cam, Some(LenhCam::VuaKhung));
    let mut b = may(0.0, 0.0, &doan);
    b.lenh(LenhCam::VuaKhung, hop_doan(&doan));
    let sau = r_px(&u, &b).unwrap();
    println!("[GD-7.2] QUAN SÁT gizmo: dưới máy A {truoc:.1} px (đúng 80); sau nút 'Vừa khung' (máy B) {sau:.1} px");
    // Hệ quả lên thao tác: bấm đúng lên vòng ĐANG HIỆN (bán kính 159 px) dưới máy B có nắm được vòng không?
    let g = u.keo_gizmo.gizmo.clone().unwrap();
    let lui = b.truc().2;
    let thu = |u: &mut UngDungXuong, p: Vec3| -> bool {
        let px = chieu_px(&b, p, VUNG).unwrap();
        bam(u, &b, px, LoaiChuot::Nhan);
        let nam = u.keo_gizmo.gizmo.as_ref().is_some_and(|g| g.keo_hien().is_some());
        bam(u, &b, px, LoaiChuot::Tha);
        nam
    };
    let hien: Vec<Vec3> = u.canh.doan_gizmo.iter().map(|d| (d.0 + d.1) * 0.5).filter(|p| (*p - g.tam).dot(lui) > 0.0 && chieu_px(&b, *p, VUNG).is_some_and(|q| q.x > 20.0 && q.x < 980.0 && q.y > 20.0 && q.y < 780.0)).collect();
    let r80 = ban_kinh_the_gioi(&b, g.tam, 80.0, VUNG[3]).unwrap();
    let dung_80 = g.diem_vong(Truc::Z, 0.0, r80);
    let n_hien = hien.iter().step_by((hien.len() / 6).max(1)).filter(|p| thu(&mut u, **p)).count();
    let tong = hien.iter().step_by((hien.len() / 6).max(1)).count();
    println!("[GD-7.2] bấm lên vòng đang hiện (159 px) dưới máy mới: nắm được {n_hien}/{tong} điểm thử; điểm trên vòng 80 px (đúng theo máy mới) nắm được: {}", thu(&mut u, dung_80));
    if (sau - 80.0).abs() > 8.0 {
        println!("[GD-7.2] LỖI XÁC NHẬN: gizmo giữ bán kính thế giới tính từ máy cũ → {sau:.1} px thay vì 80 px đến khi có sự kiện chuột kế tiếp");
    }
}
