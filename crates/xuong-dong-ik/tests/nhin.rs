//! DONG-2.5: nhìn theo — hướng mặt lệch đích ≤ 1° khi trong giới hạn; ngoài giới hạn: kẹp, 0 khung vượt;
//! đích nhảy 90° tức thì (qua `lam_muot_dich_quanh`): gia tốc góc đầu ≤ 3000°/s².

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia};
use xuong_dong::gioi_han::thu_kiem_xuong;
use xuong_dong::xoay_tg::{dat_tinh_tien_tg, delta, the_gioi_d, xoay_the_gioi};
use xuong_dong_ik::kieu::*;
use xuong_dong_ik::nhin::gia_toc_goc_xoay;

/// Đích cách đầu (lúc nghỉ) 1 m theo góc ngang `y`, ngẩng `p` (độ).
fn dich_goc(tam: V3, y: f64, p: f64) -> V3 {
    let (y, p) = (y.to_radians(), p.to_radians());
    tam + V3::new(p.cos() * y.sin(), p.sin(), p.cos() * y.cos())
}

/// Clip `n` khung, hông lắc nhẹ (≤ 3°, ≤ 1 cm) — cha của cổ không ở nghỉ.
fn clip(k: &BoKhung, n: usize) -> ChuyenDong {
    let mut cd = chuyen_dong_nghi_gia(k, n, 30.0);
    let ih = bat(k, TenVrm::Hips).unwrap();
    for f in 0..n {
        let s = f as f64 * 0.3;
        xoay_the_gioi(k, &mut cd, f, ih, q_truc(V3::new(s.sin(), 1.0, s.cos()), 0.05 * s.cos()));
        dat_tinh_tien_tg(k, &mut cd, f, ih, V3::new(0.01 * s.sin(), 0.0, 0.0));
    }
    cd
}

/// (lệch hướng max độ, vượt giới hạn max độ) của clip sau `nhin_theo`.
fn do_lech(k: &BoKhung, cd: &ChuyenDong, dich: &[V3], huong: &[V3]) -> (f64, f64) {
    let i_dau = bat(k, TenVrm::Head).unwrap();
    let (mut lech, mut vuot) = (0f64, 0f64);
    for f in 0..cd.so_khung {
        let tam = the_gioi_d(k, cd, f)[i_dau].w_axis.truncate();
        let mat = delta(k, cd, f, i_dau) * TRUOC;
        assert!((mat - huong[f]).length() < 1e-9, "hướng trả về = hướng mặt");
        lech = lech.max(mat.angle_between(dich[f] - tam).to_degrees());
        for t in [TenVrm::Neck, TenVrm::Head] {
            let Some(i) = k.vrm_xuong(t) else { continue };
            let q = q_sang_d(cd.xoay[cd.o(f, i)]);
            vuot = vuot.max(thu_kiem_xuong(k, &tra_gioi_han(t).unwrap(), i, q).unwrap());
        }
    }
    (lech, vuot)
}

#[test]
fn trong_gioi_han_lech_duoi_1_do() {
    for hat in [0u64, 4] {
        let k = khung_gia(hat, true, &[]);
        let tam = dau_nghi(&k, bat(&k, TenVrm::Head).unwrap());
        let n = 200;
        let mut cd = clip(&k, n);
        let dich: Vec<V3> = (0..n).map(|f| dich_goc(tam, 40.0 * (f as f64 * 0.13).sin(), 30.0 * (f as f64 * 0.29).cos())).collect();
        let huong = nhin_theo(&k, &mut cd, &dich, &PHAN_NHIN_MAC_DINH).unwrap();
        let (lech, vuot) = do_lech(&k, &cd, &dich, &huong);
        println!("hạt {hat}: trong giới hạn (ngang ±40°, ngẩng ±30°) lệch max {lech:.2e}°, vượt {vuot:.2e}°");
        assert!(lech <= 1.0 && vuot <= 1e-6);
    }
}

#[test]
fn ngoai_gioi_han_kep_khong_vuot() {
    let k = khung_gia(2, false, &[]);
    let tam = dau_nghi(&k, bat(&k, TenVrm::Head).unwrap());
    let n = 120;
    let mut cd = clip(&k, n);
    let dich: Vec<V3> = (0..n).map(|f| dich_goc(tam, 150.0 * (f as f64 * 0.11).sin(), 75.0 * (f as f64 * 0.23).cos())).collect();
    let huong = nhin_theo(&k, &mut cd, &dich, &PHAN_NHIN_MAC_DINH).unwrap();
    let (lech, vuot) = do_lech(&k, &cd, &dich, &huong);
    println!("ngoài giới hạn (ngang ±150°, ngẩng ±75°): lệch max {lech:.1}° (bị kẹp), vượt max {vuot:.2e}°");
    assert!(vuot <= 0.5 && lech > 30.0);
}

#[test]
fn dich_nhay_90_do_gia_toc_dau() {
    let k = khung_gia(1, true, &[]);
    let i_dau = bat(&k, TenVrm::Head).unwrap();
    let tam = dau_nghi(&k, i_dau);
    let (n, fps) = (90usize, 30.0);
    let tho: Vec<V3> = (0..n).map(|f| dich_goc(tam, if f < 30 { -45.0 } else { 45.0 }, 0.0)).collect();
    let dich = lam_muot_dich_quanh(&tho, tam, fps, 3000.0);
    let mut cd = chuyen_dong_nghi_gia(&k, n, fps);
    nhin_theo(&k, &mut cd, &dich, &PHAN_NHIN_MAC_DINH).unwrap();
    let q: Vec<Q> = (0..n).map(|f| Q::from_mat3(&delta(&k, &cd, f, i_dau)).normalize()).collect();
    let w: Vec<V3> = q.windows(2).map(|p| (p[1] * p[0].inverse()).to_scaled_axis() * fps).collect();
    let gia_toc = w.windows(2).map(|p| (p[1] - p[0]).length() * fps).fold(0.0, f64::max).to_degrees();
    let cuoi = (delta(&k, &cd, n - 1, i_dau) * TRUOC).angle_between(tho[n - 1] - tam).to_degrees();
    let khong_muot = {
        let mut c2 = chuyen_dong_nghi_gia(&k, n, fps);
        nhin_theo(&k, &mut c2, &tho, &PHAN_NHIN_MAC_DINH).unwrap();
        let q: Vec<Q> = (0..n).map(|f| Q::from_mat3(&delta(&k, &c2, f, i_dau)).normalize()).collect();
        let w: Vec<V3> = q.windows(2).map(|p| (p[1] * p[0].inverse()).to_scaled_axis() * fps).collect();
        w.windows(2).map(|p| (p[1] - p[0]).length() * fps).fold(0.0, f64::max).to_degrees()
    };
    println!("đích nhảy 90°: gia tốc góc đầu max {gia_toc:.0}°/s² (không làm mượt: {khong_muot:.0}); khung cuối lệch {cuoi:.3}°");
    assert!(gia_toc <= 3000.0 && cuoi <= 1.0);
}

#[test]
fn loi_va_bien() {
    let k = khung_gia(0, false, &[TenVrm::Neck]);
    let tam = dau_nghi(&k, bat(&k, TenVrm::Head).unwrap());
    let mut cd = chuyen_dong_nghi_gia(&k, 3, 30.0);
    let dich = vec![dich_goc(tam, 20.0, 10.0); 3];
    let h = nhin_theo(&k, &mut cd, &dich, &PHAN_NHIN_MAC_DINH).unwrap();
    assert!(h[0].angle_between(dich[0] - tam).to_degrees() < 1.0, "thiếu cổ: đầu nhận hết");
    assert!(matches!(nhin_theo(&k, &mut cd, &dich[..2], &PHAN_NHIN_MAC_DINH), Err(LoiDong::ThamSoSai(_))));
    let mut nan = dich.clone();
    nan[0].y = f64::NAN;
    assert!(matches!(nhin_theo(&k, &mut cd, &nan, &PHAN_NHIN_MAC_DINH), Err(LoiDong::ThamSoSai(_))));
    let k2 = khung_gia(0, false, &[TenVrm::Head]);
    let mut cd2 = chuyen_dong_nghi_gia(&k2, 1, 30.0);
    assert_eq!(nhin_theo(&k2, &mut cd2, &[V3::ZERO], &PHAN_NHIN_MAC_DINH), Err(LoiDong::ThieuXuong(vec![TenVrm::Head])));
    assert!(lam_muot_dich(&[], 30.0, 3000.0).is_empty());
    assert_eq!(lam_muot_dich(&dich, 0.0, 3000.0), dich);
}

/// Gia tốc góc (°/s²) quaternion thế giới xương `i` (cách đo của người kiểm).
fn gia_toc_q(k: &BoKhung, cd: &ChuyenDong, i: usize) -> f64 {
    let q: Vec<Q> = (0..cd.so_khung).map(|f| Q::from_mat3(&delta(k, cd, f, i)).normalize()).collect();
    gia_toc_goc_xoay(&q, cd.fps as f64)
}

#[test]
fn nhay_tho_khong_lam_muot_truoc() {
    // Gọi thẳng với đích nhảy tức thì (không qua lam_muot_dich_quanh): quaternion thế giới cổ và đầu ≤ 3000°/s².
    let k = khung_gia(0, true, &[]);
    let (i_dau, i_co) = (bat(&k, TenVrm::Head).unwrap(), bat(&k, TenVrm::Neck).unwrap());
    let tam = dau_nghi(&k, i_dau);
    for (y, p) in [(90.0, 0.0), (0.0, 90.0), (60.0, 40.0), (180.0, 0.0), (-90.0, -60.0)] {
        let dich: Vec<V3> = (0..60).map(|f| if f < 10 { dich_goc(tam, 0.0, 0.0) } else { dich_goc(tam, y, p) }).collect();
        let mut cd = chuyen_dong_nghi_gia(&k, 60, 30.0);
        nhin_theo(&k, &mut cd, &dich, &PHAN_NHIN_MAC_DINH).unwrap();
        let (a_dau, a_co) = (gia_toc_q(&k, &cd, i_dau), gia_toc_q(&k, &cd, i_co));
        println!("nhảy thô ({y}, {p}): đầu {a_dau:.0}, cổ {a_co:.0} °/s²");
        assert!(a_dau <= 3000.0 && a_co <= 3000.0);
    }
}

#[test]
fn cui_65_lech_do_thi_sai() {
    // Cúi −65° = tổng giới hạn cổ+đầu đo từ tâm đầu LÚC NGHỈ; cúi cổ đẩy tâm đầu ra trước-xuống nên từ tâm mới đích
    // dốc hơn 65° → ngoài tầm: lệch còn lại phải ≈ phần dốc thêm do thị sai (không phải lỗi giải).
    let k = khung_gia(0, true, &[]);
    let i_dau = bat(&k, TenVrm::Head).unwrap();
    let tam0 = dau_nghi(&k, i_dau);
    let d = tam0 + 2.0 * V3::new(0.0, (-65f64).to_radians().sin(), (-65f64).to_radians().cos());
    let mut cd = chuyen_dong_nghi_gia(&k, 1, 30.0);
    nhin_theo(&k, &mut cd, &[d], &PHAN_NHIN_MAC_DINH).unwrap();
    let tam = the_gioi_d(&k, &cd, 0)[i_dau].w_axis.truncate();
    let mat = delta(&k, &cd, 0, i_dau) * TRUOC;
    let lech = mat.angle_between(d - tam).to_degrees();
    let doc_them = (d - tam).angle_between(d - tam0).to_degrees();
    println!("cúi −65°: lệch {lech:.3}°, thị sai do tâm đầu dời {doc_them:.3}°, mặt cúi {:.3}°", mat.y.asin().to_degrees());
    assert!(lech <= doc_them + 0.05, "lệch vượt phần thị sai");
}
