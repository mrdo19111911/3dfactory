//! Test XEM-6.2: gizmo xoay. Chạy: cargo test -p xuong-ve --offline --test gizmo -- --nocapture
//! Ảnh ứng viên ảnh chuẩn ghi vào `xuong/kiem/anh_moi/xem_6_2/gizmo.png` (không ghi vào `kiem/anh_chuan`).
use std::f32::consts::{FRAC_PI_2, PI};

use xuong_ve::chon::chieu_px;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, keo_vong, Gizmo, Truc, SO_DOAN_TOI_DA, SO_DOAN_VONG};
use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::{BoVe, Canh, Doan, MayQuay, Quat, Tia, UngDung, Vec2, Vec3};

const VUNG: [u32; 4] = [0, 0, 960, 640];
const TAM: Vec3 = Vec3::new(0.2, 1.0, -0.1);

fn may(huong: f32, nghieng: f32, kc: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.huong, m.nghieng, m.tam, m.khoang_cach, m.ti_le) = (huong, nghieng, TAM + Vec3::new(0.03, -0.02, 0.01), kc, 1.5);
    m
}

fn px(m: &MayQuay, p: Vec3) -> Vec2 {
    chieu_px(m, p, VUNG).expect("điểm vòng phải chiếu được")
}

fn r_tg(gz: &Gizmo, m: &MayQuay) -> f32 {
    ban_kinh_the_gioi(m, gz.tam, gz.ban_kinh_px, VUNG[3]).unwrap()
}

/// Góc trên vòng của điểm gần mắt nhất.
fn goc_mat(gz: &Gizmo, truc: Truc, m: &MayQuay) -> f32 {
    let (_, e1, e2) = co_so_vong(gz.he, truc);
    let d = m.mat() - gz.tam;
    d.dot(e2).atan2(d.dot(e1))
}

/// |cos| giữa trục vòng và hướng tâm → mắt.
fn cos_nhin(gz: &Gizmo, truc: Truc, m: &MayQuay) -> f32 {
    co_so_vong(gz.he, truc).0.dot((m.mat() - gz.tam).normalize()).abs()
}

/// Kéo con trỏ dọc cung từ góc `th0` thêm `cung` rad, `n` bước. Trả (góc tích luỹ, bước nhảy lớn nhất, lệch quat).
fn keo_cung(gz: &mut Gizmo, truc: Truc, m: &MayQuay, th0: f32, cung: f32, n: usize) -> (f32, f32, f32) {
    let r = r_tg(gz, m);
    gz.bat_dau_truc(truc, px(m, gz.diem_vong(truc, th0, r)), m, VUNG);
    let (mut truoc, mut nhay) = (0f32, 0f32);
    for i in 1..=n {
        gz.keo(px(m, gz.diem_vong(truc, th0 + cung * i as f32 / n as f32, r)), m, VUNG).unwrap();
        let g = gz.goc_keo().unwrap().1;
        nhay = nhay.max((g - truoc).abs());
        truoc = g;
    }
    let (t, g, q) = gz.ket_thuc().unwrap();
    assert_eq!(t, truc);
    let (p0, p1) = (gz.diem_vong(truc, th0, r) - gz.tam, gz.diem_vong(truc, th0 + g, r) - gz.tam);
    (g, nhay, (q * p0 - p1).length() / r)
}

fn cac_he() -> [Quat; 3] {
    [Quat::IDENTITY, Quat::from_euler(glam::EulerRot::YXZ, 0.7, -0.4, 0.3), Quat::from_euler(glam::EulerRot::XYZ, 2.2, 0.9, -1.4)]
}

#[test]
fn keo_cung_90_do_nhieu_huong_may_ca_3_truc() {
    let (mut lech_max, mut so, mut lech_nghieng, mut so_nghieng) = (0f32, 0, 0f32, 0);
    for he in cac_he() {
        for i in 0..12 {
            for nghieng in [-1.2, -0.5, 0.0, 0.4, 1.1] {
                let m = may(i as f32 * 0.53, nghieng, 1.5 + i as f32 * 0.4);
                for truc in Truc::CA {
                    let mut gz = Gizmo::moi(TAM, he);
                    let c = cos_nhin(&gz, truc, &m);
                    for huong in [1.0f32, -1.0] {
                        let th0 = goc_mat(&gz, truc, &m) - huong * PI / 4.0;
                        let (g, nhay, lech_q) = keo_cung(&mut gz, truc, &m, th0, huong * FRAC_PI_2, 30);
                        let lech = (g - huong * FRAC_PI_2).abs().to_degrees();
                        assert!(nhay.to_degrees() < 6.0, "bước nhảy {} °", nhay.to_degrees());
                        if c >= 0.3 {
                            assert!(lech_q < 1e-3, "quaternion phải xoay điểm đầu tới điểm cuối: {lech_q}");
                            (lech_max, so) = (lech_max.max(lech), so + 1);
                        } else {
                            (lech_nghieng, so_nghieng) = (lech_nghieng.max(lech), so_nghieng + 1);
                        }
                    }
                }
            }
        }
    }
    println!("kéo 90°: {so} lần (|cos| ≥ 0,3) lệch lớn nhất {lech_max:.4}°; {so_nghieng} lần vòng nghiêng sát cạnh lệch lớn nhất {lech_nghieng:.3}°");
    assert!(so > 500 && lech_max <= 0.5);
    assert!(lech_nghieng <= 0.5, "vòng nghiêng sát cạnh cũng phải ±0,5°");
}

#[test]
fn keo_qua_180_do_tich_luy_khong_nhay() {
    let m = may(0.0, 0.0, 3.0); // nhìn thẳng −z: vòng Z đối diện máy
    for tong in [400f32, -400.0, 181.0, -725.0] {
        let mut gz = Gizmo::moi(TAM, Quat::IDENTITY);
        let (g, nhay, _) = keo_cung(&mut gz, Truc::Z, &m, 0.3, tong.to_radians(), 200);
        println!("kéo {tong}° → {:.4}°, bước nhảy lớn nhất {:.3}°", g.to_degrees(), nhay.to_degrees());
        assert!((g.to_degrees() - tong).abs() <= 0.5);
        assert!(nhay.to_degrees() < tong.abs() / 200.0 + 0.5);
    }
}

#[test]
fn mat_vong_gan_song_song_tia_nhin_khong_nhay_goc() {
    let m = may(0.0, 0.0, 3.0);
    // vòng Z nghiêng quanh x sao cho |cos| quanh ngưỡng chuyển cách đo, rồi tới sát cạnh (cos = 0)
    for cos in [0.22f32, 0.15, 0.1, 0.03, 0.0] {
        let mut gz = Gizmo::moi(TAM, Quat::from_rotation_x(cos.acos()));
        let th0 = goc_mat(&gz, Truc::Z, &m) - PI / 4.0;
        let (g, nhay, _) = keo_cung(&mut gz, Truc::Z, &m, th0, FRAC_PI_2, 60);
        println!("|cos| {cos}: kéo 90° → {:.3}°, bước nhảy lớn nhất {:.3}° (bước đều 1,5°)", g.to_degrees(), nhay.to_degrees());
        assert!(nhay.to_degrees() < 4.5, "không được nhảy góc khi đổi cách đo");
        assert!((g.to_degrees() - 90.0).abs() <= 0.5);
    }
}

#[test]
fn chon_vong_theo_px_va_nua_truoc() {
    let m = may(0.0, 0.0, 3.0);
    let gz = Gizmo::moi(TAM, Quat::IDENTITY);
    let r = r_tg(&gz, &m);
    let giua = px(&m, gz.tam);
    // vòng Z là đường tròn; vòng X là vạch dọc; vòng Y là vạch ngang (đi qua tâm)
    assert_eq!(gz.chon_vong(px(&m, gz.diem_vong(Truc::Z, 0.8, r)) + Vec2::new(3.0, -2.0), &m, VUNG), Some(Truc::Z));
    assert_eq!(gz.chon_vong(giua + Vec2::new(4.0, -0.5 * gz.ban_kinh_px), &m, VUNG), Some(Truc::X));
    assert_eq!(gz.chon_vong(giua + Vec2::new(0.6 * gz.ban_kinh_px, -5.0), &m, VUNG), Some(Truc::Y));
    assert_eq!(gz.chon_vong(giua + Vec2::new(2.0 * gz.ban_kinh_px, 0.0), &m, VUNG), None);
    assert_eq!(gz.chon_vong(giua + Vec2::new(0.6 * gz.ban_kinh_px, -9.0), &m, VUNG), None, "ngoài ngưỡng 8 px");
    // nhìn chéo từ trên: điểm sau cùng của vòng Y (nằm ngang) không chọn được, điểm trước cùng thì được
    let m2 = may(0.5, 0.6, 3.0);
    let r2 = r_tg(&gz, &m2);
    let g = goc_mat(&gz, Truc::Y, &m2);
    assert_eq!(gz.chon_vong(px(&m2, gz.diem_vong(Truc::Y, g, r2)), &m2, VUNG), Some(Truc::Y));
    assert_ne!(gz.chon_vong(px(&m2, gz.diem_vong(Truc::Y, g + PI, r2)), &m2, VUNG), Some(Truc::Y));
    // bắt đầu kéo bằng chuột trúng vòng → đúng trục, góc 0; không trúng → không kéo
    let mut gz2 = gz.clone();
    assert_eq!(gz2.bat_dau(giua + Vec2::new(5.0 * gz.ban_kinh_px, 0.0), &m, VUNG), None);
    assert!(gz2.keo(giua, &m, VUNG).is_none());
    assert_eq!(gz2.bat_dau(px(&m, gz.diem_vong(Truc::Z, 0.8, r)), &m, VUNG), Some(Truc::Z));
    assert_eq!(gz2.goc_keo(), Some((Truc::Z, 0.0)));
}

#[test]
fn ban_kinh_co_dinh_theo_px_khi_phong() {
    let gz = Gizmo::moi(TAM, Quat::IDENTITY);
    for kc in [0.8f32, 3.0, 20.0] {
        let m = may(0.0, 0.0, kc);
        let r_px = (px(&m, gz.diem_vong(Truc::Z, 0.0, r_tg(&gz, &m))) - px(&m, gz.tam)).length();
        println!("khoảng cách {kc} m → bán kính {r_px:.3} px");
        assert!((r_px - gz.ban_kinh_px).abs() < 0.5);
    }
}

#[test]
fn keo_vong_ham_don() {
    let mat = TAM + Vec3::new(0.3, 0.2, 2.0);
    let qua = |p: Vec3| Tia { goc: mat, huong: (p - mat).normalize() };
    let g = keo_vong(&qua(TAM + Vec3::X * 0.1), &qua(TAM + Vec3::Y * 0.1), TAM, Vec3::Z);
    assert!((g - FRAC_PI_2).abs() < 1e-4, "{g}");
    let g = keo_vong(&qua(TAM + Vec3::new(-0.1, 0.01, 0.0)), &qua(TAM + Vec3::new(-0.1, -0.01, 0.0)), TAM, Vec3::Z);
    assert!(g > 0.0 && g < 0.3, "qua ±180° không nhảy: {g}");
    let song_song = Tia { goc: TAM + Vec3::Z, huong: Vec3::X };
    assert_eq!(keo_vong(&song_song, &song_song, TAM, Vec3::Z), 0.0);
    assert_eq!(keo_vong(&qua(TAM), &qua(TAM), TAM, Vec3::ZERO), 0.0);
}

#[test]
fn ve_vao_tai_dung_bo_dem() {
    let m = may(0.4, 0.3, 3.0);
    let mut gz = Gizmo::moi(TAM, Quat::IDENTITY);
    let mut ra = Vec::with_capacity(SO_DOAN_TOI_DA);
    let dia_chi = ra.as_ptr();
    gz.ve_vao(&m, VUNG[3], &mut ra);
    assert_eq!(ra.len(), 3 * SO_DOAN_VONG);
    let mau_x = ra[0].2;
    let th0 = goc_mat(&gz, Truc::X, &m);
    keo_cung(&mut gz, Truc::X, &m, th0, 1.0, 10);
    let r = r_tg(&gz, &m);
    gz.bat_dau_truc(Truc::X, px(&m, gz.diem_vong(Truc::X, th0, r)), &m, VUNG);
    gz.keo(px(&m, gz.diem_vong(Truc::X, th0 + 60f32.to_radians(), r)), &m, VUNG);
    ra.clear();
    gz.ve_vao(&m, VUNG[3], &mut ra);
    assert_eq!(ra.len(), 3 * SO_DOAN_VONG + 11 + 2, "3 vòng + cung 60° (11 đoạn) + 2 bán kính");
    assert_eq!(ra.as_ptr(), dia_chi, "không cấp phát lại");
    assert!(ra[0].2.iter().zip(mau_x).all(|(s, g)| *s >= g) && ra[0].2 != mau_x, "vòng đang kéo sáng hơn");
}

/// Cảnh giả + gizmo (đoạn của gizmo thay cho 3 trục của cảnh giả); máy quay do test đặt (`lenh_cam` bỏ).
struct CanhGizmo {
    trong: UngDungGia,
    gz: Gizmo,
    may: MayQuay,
    doan: Vec<Doan>,
    co_gizmo: bool,
}

impl UngDung for CanhGizmo {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        self.trong.giao_dien(ctx);
    }
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        self.doan.clear();
        if self.co_gizmo {
            self.gz.ve_vao(&self.may, ANH.1, &mut self.doan);
        }
        let c = self.trong.khung(dt, bv);
        Canh { doan: &self.doan, lenh_cam: None, ..c }
    }
    fn tieu_de(&self) -> String {
        "cảnh giả + gizmo".into()
    }
}

const ANH: (u32, u32) = (640, 400);

/// Máy quay nhìn chéo cảnh giả + gizmo đang kéo vòng Y được 70° (vòng Y sáng, có cung).
fn canh_gizmo(co_gizmo: bool) -> CanhGizmo {
    let mut m = MayQuay::default();
    (m.huong, m.nghieng, m.ti_le) = (0.6, 0.35, ANH.0 as f32 / ANH.1 as f32);
    m.vua_khung((Vec3::new(-0.7, 0.0, -0.5), Vec3::new(0.7, 1.0, 0.3)));
    let mut gz = Gizmo::moi(Vec3::new(0.05, 0.7, 0.05), Quat::IDENTITY);
    gz.ban_kinh_px = 70.0;
    let vung = [0, 0, ANH.0, ANH.1];
    let r = ban_kinh_the_gioi(&m, gz.tam, gz.ban_kinh_px, ANH.1).unwrap();
    let th0 = goc_mat(&gz, Truc::Y, &m) - 0.6;
    gz.bat_dau_truc(Truc::Y, chieu_px(&m, gz.diem_vong(Truc::Y, th0, r), vung).unwrap(), &m, vung);
    for i in 1..=7 {
        let p = gz.diem_vong(Truc::Y, th0 + (10.0 * i as f32).to_radians(), r);
        gz.keo(chieu_px(&m, p, vung).unwrap(), &m, vung);
    }
    CanhGizmo { trong: UngDungGia::moi(), gz, may: m, doan: Vec::with_capacity(SO_DOAN_TOI_DA), co_gizmo }
}

#[test]
fn anh_canh_gia_va_gizmo_chup_2_lan_trung() {
    if let Err(e) = xuong_ve::ngoai_man::gpu_chung() {
        println!("BỎ QUA: không có GPU ({e})");
        return;
    }
    let ve = |co: bool| {
        let mut u = canh_gizmo(co);
        let m = u.may.clone();
        xuong_ve::ve_ngoai(&mut u, ANH.0, ANH.1, &m, 1.0 / 60.0).unwrap()
    };
    let (a, b, khong) = (ve(true), ve(true), ve(false));
    let so = xuong_anh::so::so_anh(&a, &b, 0).unwrap();
    let khac = xuong_anh::so::so_anh(&a, &khong, 0).unwrap();
    println!("2 lần chụp lệch {:.4} % điểm; có/không gizmo lệch {} điểm", so.ti_le_lech * 100.0, khac.so_diem_lech);
    assert_eq!(so.so_diem_lech, 0, "hai lần chụp phải trùng từng byte");
    assert!(khac.so_diem_lech > 1000, "gizmo phải hiện trên ảnh");
    let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_6_2");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("gizmo.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0, "không được có lỗi wgpu");
}
