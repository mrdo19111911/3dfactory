//! TOC-1.5: suy collider từ khung + da trên thân trụ giả r = 0.10.

use xuong_kieu::kieu::Quat;
use xuong_va_cham::gia::*;
use xuong_va_cham::kieu::*;
use xuong_va_cham::suy_khung::*;
use xuong_va_cham::the_gioi::*;

const TEN: [&str; 3] = ["hong", "nguc", "dau"];

/// Điểm mẫu trên mặt một hình (thế giới).
fn mau_mat(h: &HinhVaCham) -> Vec<Vec3> {
    let mut ra = Vec::new();
    let (a, b, r) = match h {
        HinhVaCham::Cau(c) => (c.tam, c.tam, c.r),
        HinhVaCham::VienNang(v) => (v.a, v.b, v.r),
    };
    let u = (b - a).try_normalize().unwrap_or(Vec3::Y);
    let (e1, e2) = u.any_orthonormal_pair();
    for j in 0..32 {
        let g = std::f32::consts::TAU * j as f32 / 32.0;
        let n = e1 * g.cos() + e2 * g.sin();
        for i in 0..=16 {
            ra.push(a.lerp(b, i as f32 / 16.0) + n * r);
        }
        for k in 0..=8 {
            let phi = std::f32::consts::FRAC_PI_2 * k as f32 / 8.0;
            ra.push(b + (n * phi.cos() + u * phi.sin()) * r);
            ra.push(a + (n * phi.cos() - u * phi.sin()) * r);
        }
    }
    ra
}

/// Lồi lớn nhất (m) của mặt hình ra ngoài lưới thân (kc có dấu, dương = ngoài da).
fn do_loi(h: &HinhVaCham, kc: &KcLuoi) -> f32 {
    mau_mat(h).into_iter().map(|p| kc.kc(p).0).fold(f32::MIN, f32::max)
}

fn suy_nghi(t: &ThanGia) -> BoVaCham {
    suy_tu_khung(&t.khung, &ma_tran_nghi(&t.khung), &t.dinh, &t.da, &TEN)
}

#[test]
fn ban_kinh_va_nhom() {
    let t = than_tru_gia();
    let bo = suy_nghi(&t);
    assert_eq!(bo.hinh.len(), 3);
    for (k, ten) in TEN.iter().enumerate() {
        assert_eq!(bo.nhom[k], (ten.to_string(), vec![k as u32]));
    }
    for k in 0..2 {
        let HinhVaCham::VienNang(v) = bo.hinh[k] else { panic!("xương thân phải là viên nang") };
        assert_eq!(v.xuong, k as u32);
        println!("r suy {} = {:.5}", TEN[k], v.r);
        assert!((v.r - 0.100).abs() <= 0.002, "r = {}", v.r);
    }
    let HinhVaCham::Cau(c) = bo.hinh[2] else { panic!("đầu phải là cầu") };
    assert_eq!(c.xuong, 2);
    println!("cầu đầu: tâm {:?} r {:.4}", c.tam, c.r);
}

#[test]
fn khop_ten_vrm_va_bo_ten_la() {
    let t = than_tru_gia();
    let mt = ma_tran_nghi(&t.khung);
    let a = suy_nghi(&t);
    let b = suy_tu_khung(&t.khung, &mt, &t.dinh, &t.da, &["hips", "khong_co", "chest", "head"]);
    assert_eq!(a, b);
}

#[test]
fn bao_va_loi() {
    let t = than_tru_gia();
    let bo = suy_nghi(&t);
    let tg = ra_the_gioi(&bo, &ma_tran_nghi(&t.khung));
    let kc = KcLuoi::moi(&t.dinh, &t.tam);
    for (k, h) in tg.hinh.iter().enumerate() {
        let ids = dinh_cua_xuong(&t.da, k as u32, 0.5);
        let bao = do_bao(h, &t.dinh, &ids, 0.005);
        let loi = do_loi(h, &kc);
        println!("{}: bao {:.1}% ({} đỉnh), lồi max {:.2} mm", TEN[k], bao * 100.0, ids.len(), loi * 1e3);
        if k < 2 {
            assert!(loi <= 0.010, "{} lồi {}", TEN[k], loi);
        }
        if k == 1 {
            assert!(bao >= 0.90, "nguc bao {}", bao);
        }
    }
}

#[test]
fn ra_the_gioi_dung_cho() {
    let t = than_tru_gia();
    let tg = ra_the_gioi(&suy_nghi(&t), &ma_tran_nghi(&t.khung));
    let HinhVaCham::VienNang(h) = tg.hinh[0] else { panic!() };
    let HinhVaCham::VienNang(n) = tg.hinh[1] else { panic!() };
    for p in [h.a, h.b, n.a, n.b] {
        assert!(p.x.abs() < 1e-4 && p.z.abs() < 1e-4, "{p:?}");
    }
    // Hông: đáy kín (da dừng ở y 0.9) → rút vào r; đỉnh hở → tới hết đỉnh (≈ 1.1875).
    assert!((h.a.y - 1.0).abs() < 0.015 && (h.b.y - 1.1875).abs() < 0.015, "{h:?}");
    assert!((n.a.y - 1.1875).abs() < 0.015 && (n.b.y - 1.45).abs() < 0.015, "{n:?}");
    let HinhVaCham::Cau(c) = tg.hinh[2] else { panic!() };
    assert!(c.tam.x.abs() < 1e-3 && c.tam.z.abs() < 1e-3 && c.tam.y > 1.45 && c.tam.y < 1.7, "{c:?}");
}

fn lech(a: &HinhVaCham, b: &HinhVaCham) -> f32 {
    match (a, b) {
        (HinhVaCham::Cau(x), HinhVaCham::Cau(y)) => (x.tam - y.tam).abs().max_element().max((x.r - y.r).abs()),
        (HinhVaCham::VienNang(x), HinhVaCham::VienNang(y)) => {
            (x.a - y.a).abs().max_element().max((x.b - y.b).abs().max_element()).max((x.r - y.r).abs())
        }
        _ => f32::MAX,
    }
}

#[test]
fn bat_bien_xoay_doi() {
    let t = than_tru_gia();
    let goc = suy_nghi(&t);
    let m = Mat4::from_rotation_translation(Quat::from_rotation_x(0.7) * Quat::from_rotation_y(-1.1) * Quat::from_rotation_z(0.4), Vec3::new(0.3, -0.2, 1.5));
    let mt: Vec<Mat4> = ma_tran_nghi(&t.khung).iter().map(|x| m * *x).collect();
    let dinh: Vec<Vec3> = t.dinh.iter().map(|&p| m.transform_point3(p)).collect();
    let moi = suy_tu_khung(&t.khung, &mt, &dinh, &t.da, &TEN);
    assert_eq!(goc.nhom, moi.nhom);
    let max = goc.hinh.iter().zip(&moi.hinh).map(|(a, b)| lech(a, b)).fold(0.0, f32::max);
    println!("lệch hệ xương sau xoay+dời: {max:e}");
    assert!(max < 1e-5, "lệch {max}");
}

#[test]
fn lap_lai_bit() {
    let t = than_tru_gia();
    let (a, b) = (suy_nghi(&t), suy_nghi(&t));
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert_eq!(a, b);
}

#[test]
fn bien_khong_panic() {
    let mut t = than_tru_gia();
    t.khung.xuong[1].dai = 0.0;
    let mut mt = ma_tran_nghi(&t.khung);
    let bo = suy_tu_khung(&t.khung, &mt, &t.dinh, &t.da, &TEN);
    assert_eq!(bo.hinh.len(), 3);
    for h in &bo.hinh {
        assert!(lech(h, h) == 0.0, "NaN: {h:?}");
    }
    // Ma trận suy biến → bỏ xương; da rỗng / đỉnh thiếu → bỏ hết, không panic.
    mt[0] = Mat4::ZERO;
    assert_eq!(suy_tu_khung(&t.khung, &mt, &t.dinh, &t.da, &TEN).hinh.len(), 2);
    let rong = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
    assert!(suy_tu_khung(&t.khung, &mt, &t.dinh, &rong, &TEN).hinh.is_empty());
    assert!(suy_tu_khung(&t.khung, &mt[..1], &[], &t.da, &TEN).hinh.is_empty());
    assert!(dinh_cua_xuong(&rong, 0, 0.5).is_empty());
}
