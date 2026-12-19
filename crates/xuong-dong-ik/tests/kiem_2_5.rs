//! Kiểm độc lập DONG-2.5 (agent kiểm, vòng 2 sau khi tác giả sửa nhin.rs): `nhin_theo`.
//! Tiêu chuẩn: đích trong tổng giới hạn cổ+đầu → mặt lệch ≤ 1°; ngoài giới hạn → kẹp, 0 khung vượt; đích nhảy 90° →
//! gia tốc góc đầu ≤ 3000°/s². Hướng mặt/gia tốc góc tự đo bằng FK lõi (hai cách: hướng mặt và quaternion đầu thế giới).
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::kiem_chuyen_dong;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong::huong::xoay_nghi;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_ik::kieu::*;
use xuong_dong_ik::nhin::{lam_muot_dich, lam_muot_dich_quanh, nhin_theo, PHAN_NHIN_MAC_DINH};

fn mat(k: &BoKhung, cd: &ChuyenDong, f: usize) -> (V3, V3) {
    let i = k.vrm_xuong(TenVrm::Head).unwrap();
    let w = the_gioi_d(k, cd, f)[i];
    let r0 = xoay_nghi(k, i);
    (w.w_axis.truncate(), (M3::from_mat4(w) * r0.transpose() * TRUOC).normalize())
}
fn quat_dau(k: &BoKhung, cd: &ChuyenDong, f: usize) -> Q {
    let i = k.vrm_xuong(TenVrm::Head).unwrap();
    Q::from_mat3(&M3::from_mat4(the_gioi_d(k, cd, f)[i])).normalize()
}
fn goc_do(a: V3, b: V3) -> f64 {
    a.cross(b).length().atan2(a.dot(b)).to_degrees()
}
fn dich_tu(tam: V3, yaw: f64, pitch: f64, r: f64) -> V3 {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    tam + r * V3::new(p.cos() * y.sin(), p.sin(), p.cos() * y.cos())
}
fn tam_dau(k: &BoKhung) -> V3 {
    let i = k.vrm_xuong(TenVrm::Head).unwrap();
    the_gioi_d(k, &ChuyenDong::nghi(k, 1, 30.0, "n"), 0)[i].w_axis.truncate()
}
fn so_vuot(k: &BoKhung, cd: &ChuyenDong) -> usize {
    kiem_chuyen_dong(k, cd, &bang_gioi_han()).into_iter().filter(|v| v.do_vuot > 1e-4).count()
}
/// Gia tốc góc (°/s²) của hướng mặt: ω_i = (f_i × f_{i+1})·fps, α = |ω_{i+1} − ω_i|·fps.
fn gia_toc_mat(f: &[V3], fps: f64) -> f64 {
    let w: Vec<V3> = f.windows(2).map(|p| p[0].cross(p[1]) * fps).collect();
    w.windows(2).map(|p| (p[1] - p[0]).length() * fps).fold(0.0, f64::max).to_degrees()
}
/// Gia tốc góc (°/s²) của phép quay đầu thế giới (kể cả xoắn quanh hướng mặt): ω_i = rotvec(q_{i+1}·q_i⁻¹)·fps.
fn gia_toc_quat(q: &[Q], fps: f64) -> f64 {
    let w: Vec<V3> = q.windows(2).map(|p| { let d = (p[1] * p[0].inverse()).normalize(); let (a, g) = d.to_axis_angle(); let g = if g > std::f64::consts::PI { g - std::f64::consts::TAU } else { g }; a * g * fps }).collect();
    w.windows(2).map(|p| (p[1] - p[0]).length() * fps).fold(0.0, f64::max).to_degrees()
}
/// Chạy nhin_theo; trả (gia tốc mặt, gia tốc quaternion đầu, số khung vượt, mặt mỗi khung, clip).
fn chay(k: &BoKhung, d: &[V3], fps: f64) -> (f64, f64, usize, Vec<V3>, ChuyenDong) {
    let mut cd = ChuyenDong::nghi(k, d.len(), fps as f32, "n");
    nhin_theo(k, &mut cd, d, &PHAN_NHIN_MAC_DINH).unwrap();
    let m: Vec<V3> = (0..d.len()).map(|f| mat(k, &cd, f).1).collect();
    let q: Vec<Q> = (0..d.len()).map(|f| quat_dau(k, &cd, f)).collect();
    let v = so_vuot(k, &cd);
    (gia_toc_mat(&m, fps), gia_toc_quat(&q, fps), v, m, cd)
}

#[test]
fn trong_gioi_han_lech_duoi_1_do() {
    let t0 = tam_dau(&khung_gia(0, true, &[]));
    let (mut n, mut max_e, mut xau) = (0usize, 0f64, vec![]);
    for hat in [0u64, 4] {
        let k = khung_gia(hat, hat == 0, &[]);
        // yaw ±40…80° (tổng xoắn cổ ±50 + đầu ±30 = 80°) × ngẩng/cúi (tổng 65°; thử −30…45) → gồm cả ca chéo.
        for yaw in [0.0, 40.0, 50.0, 60.0, 70.0, 80.0, -40.0, -60.0, -80.0] {
            for pitch in [-30.0, -15.0, 0.0, 15.0, 30.0, 45.0] {
                for dist in [0.5, 2.0] {
                    let mut cd = ChuyenDong::nghi(&k, 1, 30.0, "n");
                    let d = dich_tu(t0, yaw, pitch, dist);
                    nhin_theo(&k, &mut cd, &[d], &PHAN_NHIN_MAC_DINH).unwrap();
                    let (tam, f) = mat(&k, &cd, 0);
                    let e = goc_do(f, (d - tam).normalize());
                    n += 1;
                    max_e = max_e.max(e);
                    if e > 1.0 || so_vuot(&k, &cd) > 0 { xau.push((hat, yaw, pitch, dist, e)); }
                }
            }
        }
    }
    println!("{n} đích trong giới hạn (yaw ±80°, pitch −30…45°, 2 khung giả, r 0,5/2 m): lệch lớn nhất {max_e:.6}°; ca xấu {xau:?}");
    assert!(xau.is_empty() && max_e <= 1.0, "mặt lệch > 1° hoặc vượt giới hạn: {xau:?}");
    // Biên sát tổng giới hạn: yaw 80 pitch 0 và pitch 65 (neck 40 + head 25) — chỉ ghi số.
    let k = khung_gia(0, true, &[]);
    for (yaw, pitch) in [(80.0, 0.0), (0.0, 65.0), (0.0, -65.0), (79.0, 60.0)] {
        let mut cd = ChuyenDong::nghi(&k, 1, 30.0, "n");
        let d = dich_tu(t0, yaw, pitch, 2.0);
        nhin_theo(&k, &mut cd, &[d], &PHAN_NHIN_MAC_DINH).unwrap();
        let (tam, f) = mat(&k, &cd, 0);
        println!("  sát biên yaw {yaw} pitch {pitch}: lệch {:.3}°, vượt {}", goc_do(f, (d - tam).normalize()), so_vuot(&k, &cd));
    }
}

#[test]
fn ngoai_gioi_han_kep_0_khung_vuot() {
    let k = khung_gia(1, true, &[]);
    let t0 = tam_dau(&k);
    for (yaw, pitch) in [(90.0, 0.0), (-120.0, 10.0), (170.0, 0.0), (0.0, 75.0), (30.0, -70.0), (100.0, 60.0), (180.0, 0.0), (-90.0, -80.0)] {
        let mut cd = ChuyenDong::nghi(&k, 1, 30.0, "n");
        let d = dich_tu(t0, yaw, pitch, 2.0);
        nhin_theo(&k, &mut cd, &[d], &PHAN_NHIN_MAC_DINH).unwrap();
        let (tam, f) = mat(&k, &cd, 0);
        let e = goc_do(f, (d - tam).normalize());
        println!("ngoài giới hạn yaw {yaw} pitch {pitch}: lệch {e:.1}°, vượt {}", so_vuot(&k, &cd));
        assert!(so_vuot(&k, &cd) == 0 && f.is_finite() && e < 180.0, "kẹp: 0 khung vượt");
    }
}

fn nhay(t0: V3, yaw1: f64, pitch1: f64) -> Vec<V3> {
    (0..60).map(|f| if f < 10 { dich_tu(t0, 0.0, 0.0, 2.0) } else { dich_tu(t0, yaw1, pitch1, 2.0) }).collect()
}
const NHAY_90: [(&str, f64, f64); 5] = [("90° ngang", 90.0, 0.0), ("50° (trong giới hạn)", 50.0, 0.0), ("90° ngẩng", 0.0, 90.0), ("chéo 60/40", 60.0, 40.0), ("90° trái", -90.0, 0.0)];

/// Đường dùng đúng (lam_muot_dich_quanh → nhin_theo), đo bằng HƯỚNG MẶT (cách đo của tác giả): đạt.
#[test]
fn nhay_90_qua_lam_muot_do_huong_mat_duoi_3000() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    for (ten, y, p) in NHAY_90 {
        let muot = lam_muot_dich_quanh(&nhay(t0, y, p), t0, 30.0, 3000.0);
        let (a, q, v, _, _) = chay(&k, &muot, 30.0);
        println!("nhảy {ten}: qua làm mượt: mặt {a:.0} quat đầu {q:.0} °/s², vượt {v}");
        assert!(a <= 3000.0 && v == 0, "{ten}: mặt {a}");
    }
}

/// Cùng đường đó nhưng đo bằng quaternion ĐẦU thế giới (gồm cả nghiêng quanh hướng mặt): "gia tốc góc đầu" theo nghĩa đen.
#[test]
fn nhay_qua_lam_muot_do_quaternion_dau_duoi_3000() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    let mut hong = vec![];
    for (ten, y, p) in NHAY_90.iter().chain(&[("180°", 180.0, 0.0)]) {
        let muot = lam_muot_dich_quanh(&nhay(t0, *y, *p), t0, 30.0, 3000.0);
        let (a, q, _, _, _) = chay(&k, &muot, 30.0);
        println!("nhảy {ten}: qua làm mượt: mặt {a:.0} quat đầu {q:.0}");
        if q > 3000.0 || a > 3000.0 { hong.push((*ten, a.round(), q.round())); }
    }
    assert!(hong.is_empty(), "vượt 3000°/s² sau làm mượt (mặt, quat): {hong:?}");
}

/// Gọi nhin_theo THẲNG với đích nhảy tức thì 90° (đề bài: "đích nhảy 90° tức thì"), cả hai cách đo.
#[test]
fn nhay_90_tho_duoi_3000() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    let mut hong = vec![];
    for (ten, y, p) in NHAY_90.iter().chain(&[("180°", 180.0, 0.0)]) {
        let (a, q, v, _, _) = chay(&k, &nhay(t0, *y, *p), 30.0);
        println!("  thô {ten}: mặt {a:.0} quat {q:.0} °/s², vượt {v}");
        assert_eq!(v, 0);
        if a > 3000.0 || q > 3000.0 { hong.push((*ten, a.round(), q.round())); }
    }
    assert!(hong.is_empty(), "nhin_theo thẳng vượt 3000°/s² (mặt, quat): {hong:?}");
}

#[test]
fn dich_chuyen_dong_nhanh_lien_tuc() {
    // Không có tiêu chuẩn số cho sóng liên tục (chính đích đã có gia tốc > 3000): chỉ bắt buộc hữu hạn + 0 vượt; ghi số.
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    let fps = 30.0;
    for hz in [0.5, 1.5, 3.0] {
        let dich: Vec<V3> = (0..120).map(|f| { let t = f as f64 / fps; dich_tu(t0, 75.0 * (std::f64::consts::TAU * hz * t).sin(), 25.0 * (std::f64::consts::TAU * hz * 1.3 * t).cos(), 2.0) }).collect();
        let a_dich = gia_toc_mat(&dich.iter().map(|p| (*p - t0).normalize()).collect::<Vec<_>>(), fps);
        let (a, q, v, m, _) = chay(&k, &dich, fps);
        let muot = lam_muot_dich_quanh(&dich, t0, fps, 3000.0);
        let (am, qm, vm, _, _) = chay(&k, &muot, fps);
        println!("sóng {hz} Hz: đích {a_dich:.0}; thô mặt {a:.0} quat {q:.0} vượt {v}; qua làm mượt mặt {am:.0} quat {qm:.0} vượt {vm}");
        assert!(m.iter().all(|h| h.is_finite()) && v == 0 && vm == 0);
    }
}

#[test]
fn dich_tren_dinh_dau_va_clip_ngan() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    // Đích đúng trên đỉnh đầu, và lệch 1 mm quanh đỉnh (hướng ngang không xác định).
    let dich: Vec<V3> = (0..30).map(|f| t0 + V3::new(1e-3 * (f as f64 * 0.7).sin(), 1.0, 1e-3 * (f as f64 * 0.7).cos())).collect();
    let (a, q, v, m, cd) = chay(&k, &dich, 30.0);
    println!("đích trên đỉnh đầu (jitter 1 mm): gia tốc mặt {a:.0} quat {q:.0} vượt {v}; hướng mặt cuối {:?}", m[29].to_array());
    assert!(cd.xoay.iter().all(|x| x.is_finite()) && v == 0);
    let thang: Vec<V3> = vec![t0 + V3::new(0.0, 1.0, 0.0); 10];
    let (_, _, v2, m2, _) = chay(&k, &thang, 30.0);
    assert!(v2 == 0 && m2.iter().all(|h| h.is_finite()));
    // Clip 1–2 khung (bộ làm mượt trong nhin_theo chỉ chạy từ 3 khung).
    for n in [1usize, 2] {
        let d: Vec<V3> = (0..n).map(|f| if f == 0 { dich_tu(t0, 0.0, 0.0, 2.0) } else { dich_tu(t0, 80.0, 30.0, 2.0) }).collect();
        let (a, _, v, m, _) = chay(&k, &d, 30.0);
        println!("clip {n} khung: mặt gia tốc {a:.0}, vượt {v}, bước góc giữa 2 khung {:.1}°", if n == 2 { goc_do(m[0], m[1]) } else { 0.0 });
        assert!(v == 0 && m.iter().all(|h| h.is_finite()));
    }
    // 2 khung chỉ có 1 bước góc: không có gia tốc để chấm → ghi "không kết luận được"; muốn ≤ 3000 cần ≥ 3 khung.
}

#[test]
fn ca_xau() {
    let k = khung_gia(0, true, &[]);
    let d = [V3::new(0.0, 1.5, 3.0)];
    let mut cd = ChuyenDong::nghi(&k, 1, 30.0, "n");
    assert!(nhin_theo(&k, &mut cd, &[V3::NAN], &PHAN_NHIN_MAC_DINH).is_err());
    assert!(nhin_theo(&k, &mut cd, &d, &[(TenVrm::Neck, -1.0)]).is_err());
    assert!(nhin_theo(&k, &mut cd, &[d[0]; 2], &PHAN_NHIN_MAC_DINH).is_err());
    let kh = khung_gia(0, false, &[TenVrm::Head]);
    assert!(nhin_theo(&kh, &mut ChuyenDong::nghi(&kh, 1, 30.0, "n"), &d, &PHAN_NHIN_MAC_DINH).is_err());
    let kn = khung_gia(0, false, &[TenVrm::Neck]);
    assert!(nhin_theo(&kn, &mut ChuyenDong::nghi(&kn, 1, 30.0, "n"), &d, &PHAN_NHIN_MAC_DINH).is_ok(), "thiếu Neck: phần dồn cho Head");
    let t0 = tam_dau(&k);
    let mut c = ChuyenDong::nghi(&k, 1, 30.0, "n");
    assert!(nhin_theo(&k, &mut c, &[t0], &PHAN_NHIN_MAC_DINH).is_ok() && c.xoay.iter().all(|q| q.is_finite()));
    let mut c0 = ChuyenDong::nghi(&k, 0, 30.0, "n");
    assert!(nhin_theo(&k, &mut c0, &[], &PHAN_NHIN_MAC_DINH).unwrap().is_empty());
    for (fps, a) in [(0.0, 3000.0), (30.0, 0.0), (f64::NAN, 3000.0), (30.0, -5.0)] {
        assert_eq!(lam_muot_dich(&d, fps, a), d.to_vec(), "tham số không hợp lệ → trả nguyên");
    }
    assert!(lam_muot_dich(&[], 30.0, 3000.0).is_empty());
    assert_eq!(lam_muot_dich(&[V3::NAN], 30.0, 3000.0).len(), 1);
}
