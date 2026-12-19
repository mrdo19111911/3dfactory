//! Kiểm VAI-1.6: va chạm vải với cầu/viên nang (`xuong_va_cham` qua `TruongKc`) + ma sát, chạy qua
//! `buoc::BoGiai::buoc` (VAI-1.8). Debug chạy ít khung; bản đủ 600 khung ở test `#[ignore]` (release).

use xuong_pbd::buoc::BoGiai;
use xuong_pbd::kieu::*;
use xuong_pbd::{dung, gia, va_cham_vai};
use xuong_va_cham::kieu::{Cau, VienNang};

const DT: f32 = 1.0 / 60.0;

/// Mặt phẳng nghiêng góc `b` quanh trục z, đi qua gốc, dốc xuống về phía +x: pháp tuyến (sin b, cos b, 0).
struct MatNghieng(f32);
impl TruongKc for MatNghieng {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let n = Vec3::new(self.0.sin(), self.0.cos(), 0.0);
        (p.dot(n), n)
    }
}

struct KetQua {
    vai: Vai,
    /// min (kc − day) qua mọi đỉnh, đo sau mỗi khung.
    min_kc: f32,
    bo_qua: DemBoQua,
}

fn mo_phong(dinh: &[Vec3], vc: &dyn TruongKc, ma_sat: f32, so_khung: usize) -> KetQua {
    let (_, tam) = gia::dai_20cm();
    let (mut v, k, mut u) = dung::dung(dinh, &tam, 0.2);
    for r in &mut u {
        r.mem = 1e-2;
    }
    let ts = ThamSoVai { ma_sat, ..ThamSoVai::default() };
    let mut bg = BoGiai::default();
    let mut kq = KetQua { vai: Vai::default(), min_kc: f32::MAX, bo_qua: DemBoQua::default() };
    for _ in 0..so_khung {
        let d = bg.buoc(&mut v, &k, &u, &[], vc, &ts, DT).expect("không NaN");
        kq.bo_qua.keo += d.keo;
        kq.bo_qua.uon += d.uon;
        kq.bo_qua.ghim += d.ghim;
        kq.bo_qua.va_cham += d.va_cham;
        for p in &v.x {
            kq.min_kc = kq.min_kc.min(vc.kc(*p).0 - ts.day);
        }
    }
    kq.vai = v;
    kq
}
fn bits(v: &Vai) -> Vec<u32> {
    v.x.iter().chain(&v.v).flat_map(|p| p.to_array().map(f32::to_bits)).collect()
}

fn khong_nan(v: &Vai) -> bool {
    v.x.iter().chain(&v.v).all(|p| p.is_finite())
}

fn dai_tai(goc: Vec3) -> Vec<Vec3> {
    gia::luoi_vuong(gia::DAI_SO_O, gia::DAI_CANH, goc).0
}

fn roi_len_cau_va_vien_nang(so_khung: usize) {
    // Cầu r = 15 cm (tấm 20 cm phủ lên đỉnh rồi rủ mép), viên nang r = 4 cm dọc x.
    let cau = Cau { xuong: 0, tam: Vec3::new(0.1, -0.1, 0.1), r: 0.15 };
    let vn = VienNang { xuong: 0, a: Vec3::new(-0.05, 0.0, 0.1), b: Vec3::new(0.25, 0.0, 0.1), r: 0.04 };
    let ca: [(&str, &dyn TruongKc, f32); 2] = [("cau", &cau, 0.1), ("vien nang", &vn, 0.08)];
    for (ten, vc, y) in ca {
        let kq = mo_phong(&dai_tai(Vec3::new(0.0, y, 0.0)), vc, MA_SAT, so_khung);
        let y_min = kq.vai.x.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        println!("{ten}: min(kc - day) moi buoc = {:.3e} m, y thap nhat = {y_min:.4}, bo qua = {:?}", kq.min_kc, kq.bo_qua);
        assert!(kq.min_kc > -1e-3, "{ten}: xuyên quá 1 mm");
        assert!(khong_nan(&kq.vai));
        // Vải phải rủ xuống quanh vật nhưng vẫn nằm trên vật (không tuột mất) → phép đo kc có nghĩa.
        assert!(y_min < 0.0 && y_min > -0.2, "{ten}: y_min = {y_min}");
        assert_eq!(kq.bo_qua, DemBoQua::default());
    }
}

#[test]
fn roi_len_cau_va_vien_nang_ngan() {
    roi_len_cau_va_vien_nang(90);
}

#[test]
#[ignore = "release: cargo test --release -p xuong-pbd --test va_cham_vai -- --ignored"]
fn roi_len_cau_va_vien_nang_600_khung() {
    roi_len_cau_va_vien_nang(600);
}

#[test]
fn lap_lai_tung_bit() {
    let cau = Cau { xuong: 0, tam: Vec3::new(0.1, 0.0, 0.1), r: 0.06 };
    let a = mo_phong(&dai_tai(Vec3::new(0.0, 0.1, 0.0)), &cau, MA_SAT, 120);
    let b = mo_phong(&dai_tai(Vec3::new(0.0, 0.1, 0.0)), &cau, MA_SAT, 120);
    assert_eq!(bits(&a.vai), bits(&b.vai));
    assert_eq!(a.min_kc.to_bits(), b.min_kc.to_bits());
}

/// Quãng trượt trung bình của trọng tâm theo trục x.
fn truot(dau: &[Vec3], cuoi: &Vai) -> f32 {
    let tb = |x: &[Vec3]| x.iter().fold(Vec3::ZERO, |s, p| s + *p) / x.len() as f32;
    (tb(&cuoi.x) - tb(dau)).x
}

#[test]
fn ma_sat_lam_truot_cham_tren_mat_nghieng() {
    // Nghiêng 10° (tan = 0.176 < 0.3): ma_sat = 0.3 gần như đứng yên; ma_sat = 0 trượt ~½·g·sin β·t².
    let b = 10f32.to_radians();
    let n = Vec3::new(b.sin(), b.cos(), 0.0);
    let dau: Vec<Vec3> = dai_tai(Vec3::new(-0.1, 0.0, -0.1))
        .iter()
        .map(|p| Vec3::new(p.x * b.cos(), -p.x * b.sin(), p.z) + n * 0.0051)
        .collect();
    let mn = MatNghieng(b);
    let (k0, k3) = (mo_phong(&dau, &mn, 0.0, 120), mo_phong(&dau, &mn, MA_SAT, 120));
    let (t0, t3) = (truot(&dau, &k0.vai), truot(&dau, &k3.vai));
    println!("mat nghieng 10 do, 2 s: truot ma_sat=0: {t0:.4} m, ma_sat=0.3: {t3:.4} m; min kc-day {:.2e} / {:.2e}", k0.min_kc, k3.min_kc);
    assert!(t0 > 0.5 && t3.abs() < 0.05 * t0);
    assert!(k0.min_kc > -1e-3 && k3.min_kc > -1e-3 && khong_nan(&k0.vai) && khong_nan(&k3.vai));
}

#[test]
fn ma_sat_lam_truot_cham_tren_cau() {
    // Tấm đặt lệch đỉnh cầu 6 cm: ma_sat = 0 tuột khỏi cầu xa hơn hẳn ma_sat = 0.3.
    let cau = Cau { xuong: 0, tam: Vec3::new(0.16, 0.0, 0.1), r: 0.06 };
    let dau = dai_tai(Vec3::new(0.0, 0.066, 0.0));
    let (k0, k3) = (mo_phong(&dau, &cau, 0.0, 180), mo_phong(&dau, &cau, MA_SAT, 180));
    let (t0, t3) = (truot(&dau, &k0.vai).abs(), truot(&dau, &k3.vai).abs());
    println!("cau, 3 s: |truot x| ma_sat=0: {t0:.4} m, ma_sat=0.3: {t3:.4} m");
    assert!(t3 < 0.5 * t0);
    assert!(k0.min_kc > -1e-3 && k3.min_kc > -1e-3);
}

#[test]
fn day_dinh_don_le() {
    let c = Cau { xuong: 0, tam: Vec3::ZERO, r: 0.1 };
    // Trong cầu 1 cm, không ma sát → đúng mặt day.
    let p = Vec3::new(0.0, 0.09, 0.0);
    let q = va_cham_vai::day_dinh(p, p, &c, 0.005, 0.0);
    assert!((q.length() - 0.105).abs() < 1e-6);
    // Ngoài → nguyên bit; dính khi dời tiếp tuyến nhỏ hơn ma_sat × độ xuyên.
    let ngoai = Vec3::new(0.0, 0.2, 0.0);
    assert_eq!(va_cham_vai::day_dinh(ngoai, Vec3::ZERO, &c, 0.005, 0.3), ngoai);
    let q = va_cham_vai::day_dinh(Vec3::new(0.001, 0.09, 0.0), Vec3::new(0.0, 0.11, 0.0), &c, 0.005, 0.5);
    assert!(q.x.abs() < 1e-4 && (q.length() - 0.105).abs() < 1e-4, "{q:?}");
    // Đỉnh w = 0 không dời; kc NaN → bỏ qua, đếm.
    struct Hong;
    impl TruongKc for Hong {
        fn kc(&self, _p: Vec3) -> (f32, Vec3) {
            (f32::NAN, Vec3::Y)
        }
    }
    let mut x = vec![p, p];
    assert_eq!(va_cham_vai::va_cham(&mut x, &[p, p], &[0.0, 1.0], &Hong, 0.005, 0.3), 1);
    assert_eq!(x, vec![p, p]);
    assert_eq!(va_cham_vai::va_cham(&mut x, &[p, p], &[0.0, 1.0], &c, 0.005, 0.3), 0);
    assert_eq!(x[0], p);
    assert!(x[1] != p);
}
