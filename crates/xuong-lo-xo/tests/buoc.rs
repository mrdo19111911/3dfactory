//! TOC-2.6: ghép bước lò xo trên chuỗi giả 10 hạt — về nghỉ, rủ theo trọng lực, không xuyên collider (cầu +
//! viên nang CHỒNG nhau), 10⁴ bước gốc rung 10 Hz biên 0,2 m không NaN và vận tốc < 50 m/s, 30/60/144 fps
//! qua `DongHo` cho cùng trạng thái từng bit, chạy hai lần trùng bit (`bam_f32`).

use std::slice::from_ref;
use xuong_kieu::kieu::{bam_f32, the_gioi, Cau, DVec3, HinhVaCham, VienNang};
use xuong_lo_xo::buoc::{buoc, khoi_tao};
use xuong_lo_xo::gia::*;
use xuong_lo_xo::kieu::*;
use xuong_lo_xo::va_cham_khop::khoang_ho_d;

struct Canh {
    khung: BoKhung,
    chuoi: ChuoiLoXo,
    tt: TuThe,
    nghi: Vec<Trs>,
    mt: Vec<Mat4>,
    st: Vec<TrangThaiLoXo>,
}

/// Chuỗi 10 hạt (gốc (0, 1.5, 0), hướng +x), sửa tham số khớp, xương 1 lệch `lech` lúc khởi tạo.
fn dung(sua: impl Fn(&mut KhopLoXo), lech: Quat) -> Canh {
    let (khung, mut chuoi) = chuoi_10_hat();
    chuoi.khop.iter_mut().for_each(sua);
    let nghi = nghi_cuc_bo_gia(&khung);
    let mut tt = tu_the_nghi_gia(&khung);
    tt.cuc_bo[1].r = lech * tt.cuc_bo[1].r;
    let mt = the_gioi_gia(&khung, &tt);
    let st = khoi_tao(from_ref(&chuoi), &khung, &mt);
    Canh { khung, chuoi, tt, nghi, mt, st }
}

/// Một bước cố định: dời gốc `lech`, FK, `buoc`.
fn mot_buoc(c: &mut Canh, lech: Vec3, vc: &VaChamTheGioi) -> DemBuoc {
    dat_goc(&mut c.tt, &c.nghi, lech);
    the_gioi(&c.khung, &c.tt, &mut c.mt);
    buoc(from_ref(&c.chuoi), &mut c.st, &c.khung, &mut c.tt, &mut c.mt, vc, DT_CHUAN)
}

/// Đầu khớp j (= đầu xương j+1, f64, cùng cách `buoc` tính).
fn dau(c: &Canh, j: usize) -> DVec3 {
    c.mt[j].as_dmat4().transform_point3(c.tt.cuc_bo[j + 1].t.as_dvec3())
}

/// Góc (độ) lớn nhất giữa hướng đốt (đầu → đuôi) và `huong`.
fn goc_max(c: &Canh, huong: DVec3) -> f64 {
    (0..SO_HAT)
        .map(|j| (c.st[0].hien[j] - dau(c, j)).normalize().dot(huong).clamp(-1.0, 1.0).acos().to_degrees())
        .fold(0.0, f64::max)
}

#[test]
fn ve_nghi_sau_khi_lech() {
    let mut c = dung(|k| k.luc_trong = 0.0, Quat::from_rotation_z(std::f32::consts::FRAC_PI_4));
    assert!(goc_max(&c, DVec3::X) > 40.0, "phải bắt đầu lệch");
    for _ in 0..600 {
        assert_eq!(mot_buoc(&mut c, Vec3::ZERO, &va_cham_rong()).khong_huu_han, 0);
    }
    let g = goc_max(&c, DVec3::X);
    println!("về nghỉ: lệch max sau 600 bước = {g:.6}°");
    assert!(g < 0.5, "{g}°");
}

#[test]
fn ru_theo_trong_luc() {
    let mut c = dung(|k| (k.cung, k.luc_trong) = (0.0, 1.0), Quat::IDENTITY);
    for _ in 0..600 {
        mot_buoc(&mut c, Vec3::ZERO, &va_cham_rong());
    }
    let g = goc_max(&c, DVec3::NEG_Y);
    println!("rủ trọng lực: lệch max so với −Y sau 600 bước = {g:.6}°");
    assert!(g < 1.0, "{g}°");
}

/// Cầu + viên nang chồng nhau ngay dưới gốc (chuỗi rủ xuống quấn quanh; gốc lắc y ≥ 1,3 không chạm tới).
fn cau_va_vien_nang() -> VaChamTheGioi {
    VaChamTheGioi {
        hinh: vec![
            HinhVaCham::Cau(Cau { xuong: 0, tam: Vec3::new(0.05, 1.15, 0.0), r: 0.1 }),
            HinhVaCham::VienNang(VienNang { xuong: 0, a: Vec3::new(-0.08, 1.12, -0.15), b: Vec3::new(-0.08, 1.12, 0.15), r: 0.06 }),
        ],
        nhom: vec![vec![0, 1]],
    }
}

#[test]
fn khong_xuyen_collider_chong() {
    let vc = cau_va_vien_nang();
    let mut c = dung(|k| (k.cung, k.luc_trong) = (0.5, 1.5), Quat::IDENTITY);
    let (mut ho_min, mut cham, mut dem) = (f64::INFINITY, 0usize, DemBuoc::default());
    for b in 0..600 {
        dem.cong(&mot_buoc(&mut c, goc_rung(b as f32 * DT_CHUAN, 0.2, 1.0), &vc));
        for (j, k) in c.chuoi.khop.iter().enumerate() {
            let ho = khoang_ho_d(c.st[0].hien[j], k.r_cham, &vc, &c.chuoi.nhom_va_cham);
            ho_min = ho_min.min(ho);
            cham += (ho < 1e-4) as usize;
        }
    }
    println!("collider chồng: hở min = {ho_min:e} m, số lần sát/chạm = {cham}, đếm = {dem:?}");
    assert!(cham > 30, "quá ít chạm ({cham})");
    assert_eq!((dem.bat_kha, dem.khong_huu_han, dem.bo_qua), (0, 0, 0));
    assert!(ho_min >= -1e-5, "lấn {ho_min}");
}

#[test]
fn rung_10hz_10_mu_4_buoc() {
    let vc = cau_va_vien_nang();
    let mut c = dung(|k| k.luc_trong = 1.0, Quat::IDENTITY);
    let (mut v_max, mut dem) = (0.0f64, DemBuoc::default());
    for b in 0..10_000 {
        dem.cong(&mot_buoc(&mut c, goc_rung(b as f32 * DT_CHUAN, 0.2, 10.0), &vc));
        for j in 0..SO_HAT {
            let (h, t) = (c.st[0].hien[j], c.st[0].truoc[j]);
            assert!(h.is_finite() && t.is_finite(), "NaN ở bước {b}");
            v_max = v_max.max((h - t).length() / DT_CHUAN as f64);
        }
        assert!(c.mt.iter().all(|m| m.is_finite()));
    }
    println!("rung 10 Hz 10⁴ bước: vận tốc hạt max = {v_max:.3} m/s, đếm = {dem:?}");
    assert_eq!(dem.khong_huu_han, 0);
    assert!(v_max < 50.0, "{v_max} m/s");
}

/// Chạy `n` bước ở `fps` khung/giây thực qua `DongHo`; gốc rung theo CHỈ SỐ bước. Trả (bit f64 trạng thái,
/// băm bam_f32 của ma trận + quaternion đầu ra).
fn chay_fps(fps: f32, n: usize) -> (Vec<u64>, u64) {
    let vc = cau_va_vien_nang();
    let mut c = dung(|k| (k.cung, k.luc_trong) = (0.5, 1.5), Quat::IDENTITY);
    let (mut dh, mut k) = (DongHo::default(), 0usize);
    while k < n {
        for _ in 0..dh.so_buoc(1.0 / fps) {
            if k < n {
                mot_buoc(&mut c, goc_rung(k as f32 * dh.dt, 0.2, 1.0), &vc);
                k += 1;
            }
        }
    }
    let st = &c.st[0];
    let bit = st.hien.iter().chain(&st.truoc).flat_map(|p| p.to_array().map(f64::to_bits)).collect();
    let ra: Vec<f32> = c.mt.iter().flat_map(|m| m.to_cols_array()).chain(c.tt.cuc_bo.iter().flat_map(|t| t.r.to_array())).collect();
    (bit, bam_f32(&ra))
}

#[test]
fn fps_30_60_144_cung_ket_qua_va_lap_lai_bit() {
    let a = chay_fps(60.0, 1200);
    assert_eq!(a, chay_fps(60.0, 1200), "chạy hai lần không trùng bit");
    for fps in [30.0, 144.0] {
        assert_eq!(a, chay_fps(fps, 1200), "{fps} fps khác 60 fps");
    }
    println!("30/60/144 fps, 1200 bước: băm đầu ra {:016x}", a.1);
}

#[test]
fn dt_sai_va_xuong_ngoai_khung() {
    let mut c = dung(|_| {}, Quat::IDENTITY);
    let truoc = c.st.clone();
    for dt in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let d = buoc(from_ref(&c.chuoi), &mut c.st, &c.khung, &mut c.tt, &mut c.mt, &va_cham_rong(), dt);
        assert!(d.dt_sai);
    }
    assert_eq!(c.st, truoc);
    // Ma trận cha NaN: không lan vào trạng thái, đếm khong_huu_han.
    let mut m = c.mt.clone();
    m[0] = Mat4::NAN;
    let d = buoc(from_ref(&c.chuoi), &mut c.st, &c.khung, &mut c.tt, &mut m, &va_cham_rong(), DT_CHUAN);
    assert!(d.khong_huu_han > 0 && c.st[0].hien.iter().all(|p| p.is_finite()), "{d:?}");
    // Khớp trỏ xương ngoài khung: bỏ qua, không panic.
    let mut ch = c.chuoi.clone();
    ch.khop[2].xuong = 99;
    let mut st = khoi_tao(from_ref(&ch), &c.khung, &c.mt);
    let d = buoc(from_ref(&ch), &mut st, &c.khung, &mut c.tt, &mut c.mt, &va_cham_rong(), DT_CHUAN);
    assert_eq!(d.bo_qua, 1);
}
