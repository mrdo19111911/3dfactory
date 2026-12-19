//! Kiểm độc lập DONG-5.4 (agent kiểm): lớp nghỉ, mặt nạ 0, cộng biên độ, quy ước thứ tự nhân, khác fps/lặp,
//! lớp hỏng/NaN/clip rỗng, mặt nạ xấu, phân hoạch nhóm xương trên khung có/không ngón/thiếu xương.
use glam::{Quat, Vec3};
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_dong::gia::khung_gia;
use xuong_dong_tron::kieu::*;
use xuong_dong_tron::lop::{lam_mem_bien, mat_na_co_ban, mat_na_nhom, nhom_co_ban, NhomCoBan};

fn bits(q: Quat) -> [u32; 4] {
    q.to_array().map(f32::to_bits)
}
fn giong_bit(a: &ChuyenDong, b: &ChuyenDong) -> bool {
    a.xoay.len() == b.xoay.len()
        && a.xoay.iter().zip(&b.xoay).all(|(x, y)| bits(*x) == bits(*y))
        && a.tinh_tien.iter().zip(&b.tinh_tien).all(|(x, y)| x.to_array().map(f32::to_bits) == y.to_array().map(f32::to_bits))
        && a.hinh == b.hinh
}
/// Như `giong_bit` nhưng bỏ qua kênh hình (nút gạt không có mặt nạ xương — theo doc, lớp vẫn cộng vào).
fn giong_xuong(a: &ChuyenDong, b: &ChuyenDong) -> bool {
    giong_bit(&ChuyenDong { hinh: vec![], ..a.clone() }, &ChuyenDong { hinh: vec![], ..b.clone() })
}
/// Clip: xương `b` xoay quanh trục `ax` góc g(i) tại khung i; tịnh tiến y = 0,01·g; kênh "tho" = g.
fn clip(k: &BoKhung, b: usize, ax: Vec3, f: usize, fps: f32, lap: bool, g: impl Fn(usize) -> f32) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, f, fps, "kiem");
    cd.lap = lap;
    for i in 0..f {
        let o = cd.o(i, b);
        cd.xoay[o] = Quat::from_axis_angle(ax, g(i));
        cd.tinh_tien[o] = Vec3::new(0.0, 0.01 * g(i), 0.0);
    }
    cd.hinh.push(("tho".into(), (0..f).map(g).collect()));
    cd
}
fn goc_quanh(q: Quat, ax: Vec3) -> f64 {
    2.0 * (q.x as f64 * ax.x as f64 + q.y as f64 * ax.y as f64 + q.z as f64 * ax.z as f64).atan2(q.w as f64)
}
fn ket(g: &ChuyenDong, l: &ChuyenDong, m: &[f64], w: f64) -> Result<ChuyenDong, ()> {
    catch_unwind(AssertUnwindSafe(|| cong_lop(g, l, m, w))).map_err(|_| ())
}

#[test]
fn lop_nghi_giu_tung_bit_moi_trong_so_va_fps() {
    let k = khung_gia(0, true, &[]);
    let g = clip(&k, 3, Vec3::X, 40, 30.0, true, |i| 0.3 * (i as f32 * 0.2).sin());
    let nghi = ChuyenDong::nghi(&k, 13, 24.0, "n");
    let mot = vec![1.0; k.so_xuong()];
    for w in [1.0, 0.3, 2.5, -1.0, 1e6] {
        assert!(giong_bit(&cong_lop(&g, &nghi, &mot, w), &g), "w = {w}");
    }
}

#[test]
fn mat_na_0_giu_xuong_va_cong_xuong_con_lai() {
    let k = khung_gia(1, true, &[]);
    let (b1, b2) = (k.vrm_xuong(TenVrm::Chest).unwrap(), k.vrm_xuong(TenVrm::LeftHand).unwrap());
    let g = clip(&k, b1, Vec3::Y, 20, 30.0, true, |i| 0.1 * i as f32 * 0.05);
    let mut l = clip(&k, b2, Vec3::X, 20, 30.0, true, |i| 0.02 * i as f32);
    for i in 0..20 {
        let o = l.o(i, b1);
        l.xoay[o] = Quat::from_rotation_z(0.05 * i as f32 + 0.1);
    }
    let mut mn = vec![0.0; k.so_xuong()];
    assert!(giong_xuong(&cong_lop(&g, &l, &mn, 1.0), &g), "mặt nạ 0 toàn bộ");
    mn[b2] = 1.0;
    let r = cong_lop(&g, &l, &mn, 1.0);
    for f in 0..20 {
        for b in 0..k.so_xuong() {
            let o = g.o(f, b);
            if b != b2 {
                assert_eq!(bits(r.xoay[o]), bits(g.xoay[o]), "xương {b} mặt nạ 0 phải y nguyên");
                assert_eq!(r.tinh_tien[o], g.tinh_tien[o]);
            }
        }
    }
    assert_ne!(r.xoay[r.o(5, b2)], g.xoay[g.o(5, b2)]);
    assert_eq!((r.fps, r.so_khung, r.lap, &r.ten, &r.meta), (g.fps, g.so_khung, g.lap, &g.ten, &g.meta));
}

/// Đi + thở: biên độ ngực = tổng ± 1% (cùng trục, cùng pha); quy ước g ∘ l^w đúng với tích f64; w=0,5 / 2 / −1.
#[test]
fn cong_bien_do_va_luy_thua() {
    let k = khung_gia(0, false, &[]);
    let c = k.vrm_xuong(TenVrm::Chest).unwrap();
    let (a, b) = (0.2f32, 0.06f32);
    let sin = |s: f32| move |i: usize| s * (std::f32::consts::TAU * i as f32 / 30.0).sin();
    let (g, l) = (clip(&k, c, Vec3::X, 30, 30.0, true, sin(a)), clip(&k, c, Vec3::X, 30, 30.0, true, sin(b)));
    let r = cong_lop(&g, &l, &vec![1.0; k.so_xuong()], 1.0);
    let bd = |c2: &ChuyenDong| (0..30).map(|f| goc_quanh(c2.xoay[c2.o(f, c)], Vec3::X).abs()).fold(0.0, f64::max);
    println!("biên độ ngực: gốc {:.6} + lớp {:.6} → {:.6} (tổng {:.6})", bd(&g), bd(&l), bd(&r), bd(&g) + bd(&l));
    assert!((bd(&r) / (bd(&g) + bd(&l)) - 1.0).abs() < 1e-5);
    // Khác trục: kết quả = g · l^w (f64) tại mọi khung; w ∈ {0,5; 1; 2; −1}.
    let (g, l) = (clip(&k, c, Vec3::Y, 30, 30.0, true, sin(0.5)), clip(&k, c, Vec3::X, 30, 30.0, true, sin(0.4)));
    for w in [0.5, 1.0, 2.0, -1.0] {
        let r = cong_lop(&g, &l, &vec![1.0; k.so_xuong()], w);
        let mut m = 0f64;
        for f in 0..30 {
            let o = g.o(f, c);
            let ql = l.xoay[o].as_dquat();
            let (ax, an) = ql.to_axis_angle();
            let ex = g.xoay[o].as_dquat() * glam::DQuat::from_axis_angle(ax, an * w);
            let d = (ex - r.xoay[o].as_dquat()).length().min((ex + r.xoay[o].as_dquat()).length());
            m = m.max(d);
            assert!((r.tinh_tien[o].y as f64 - (g.tinh_tien[o].y as f64 + w * l.tinh_tien[o].y as f64)).abs() < 1e-6);
            assert!((r.hinh[0].1[f] as f64 - (g.hinh[0].1[f] as f64 + w * l.hinh[0].1[f] as f64)).abs() < 1e-6);
        }
        println!("g·l^{w}: lệch tối đa {m:e}");
        assert!(m < 2e-6 && r.xoay.iter().all(|q| (q.length() - 1.0).abs() < 1e-6));
    }
}

/// Khác fps / số khung / lặp: kết quả tại khung f = g[f] ∘ lớp(lay_mau(f/fps)).
#[test]
fn khac_fps_lap_va_khong_lap() {
    let k = khung_gia(0, false, &[]);
    let c = k.vrm_xuong(TenVrm::Spine).unwrap();
    let g = clip(&k, c, Vec3::Y, 40, 30.0, true, |_| 0.0);
    for lap in [true, false] {
        let l = clip(&k, c, Vec3::X, 17, 24.0, lap, |i| 0.01 * i as f32);
        let r = cong_lop(&g, &l, &vec![1.0; k.so_xuong()], 1.0);
        let mut m = 0f64;
        for f in 0..40 {
            let m_lay = lay_mau(&l, f as f64 / 30.0);
            m = m.max((goc_quanh(r.xoay[r.o(f, c)], Vec3::X) - goc_quanh(m_lay.cuc_bo[c].r, Vec3::X)).abs());
        }
        let (cuoi, dau) = (goc_quanh(r.xoay[r.o(39, c)], Vec3::X), goc_quanh(r.xoay[r.o(0, c)], Vec3::X));
        println!("lap={lap}: lệch lay_mau {m:e}; khung 0 = {dau:.4}, khung 39 = {cuoi:.4}");
        assert!(m < 1e-6 && dau.abs() < 1e-6);
        // Lặp: 39/30 s = 31,2 khung lớp → quấn (≈ 14,2·0,01 = 0,142); không lặp: kẹp ở khung cuối = 0,16.
        assert!((cuoi - if lap { 0.142 } else { 0.16 }).abs() < 2e-3, "khung 39: {cuoi}");
    }
}

#[test]
fn lop_hong_nan_va_clip_rong_khong_panic() {
    let k = khung_gia(0, true, &[]);
    let (b, n) = (k.vrm_xuong(TenVrm::Head).unwrap(), k.so_xuong());
    let g = clip(&k, b, Vec3::Y, 10, 30.0, true, |i| 0.1 * i as f32);
    let ok = clip(&k, b, Vec3::X, 10, 30.0, true, |i| 0.05 * i as f32);
    let mn = vec![1.0; n];
    let mut hong: Vec<(&str, ChuyenDong)> = Vec::new();
    let mut a = ok.clone();
    a.xoay.truncate(5 * n);
    hong.push(("xoay ngắn hơn F·B", a));
    let mut a = ok.clone();
    a.tinh_tien.truncate(3);
    hong.push(("tinh_tien ngắn", a));
    let mut a = ok.clone();
    a.hinh[0].1.truncate(4);
    hong.push(("kênh hình ngắn hơn F", a));
    let mut a = ok.clone();
    a.so_xuong = n + 5;
    hong.push(("so_xuong lớn hơn dữ liệu", a));
    let mut a = ok.clone();
    a.xoay = vec![];
    a.tinh_tien = vec![];
    hong.push(("xoay/tinh_tien rỗng nhưng so_khung > 0", a));
    for (ten, h) in &hong {
        println!("lớp hỏng [{ten}]: {}", if ket(&g, h, &mn, 1.0).is_ok() { "không panic" } else { "PANIC" });
    }
    let mut gh = g.clone();
    gh.xoay.truncate(2 * n);
    println!("gốc hỏng [xoay ngắn]: {}", if ket(&gh, &ok, &mn, 1.0).is_ok() { "không panic" } else { "PANIC" });
    let panic = hong.iter().filter(|(_, h)| ket(&g, h, &mn, 1.0).is_err()).count() + ket(&gh, &ok, &mn, 1.0).is_err() as usize;
    // Hợp lệ nhưng rỗng / biên: phải KHÔNG panic và (clip rỗng) giữ gốc nguyên.
    let mut r0 = ChuyenDong::nghi(&k, 0, 30.0, "rong");
    r0.hinh.clear();
    assert!(giong_bit(&ket(&g, &r0, &mn, 1.0).unwrap(), &g), "lớp 0 khung");
    assert_eq!(ket(&r0, &ok, &mn, 1.0).unwrap().so_khung, 0, "gốc 0 khung");
    let b0 = ChuyenDong { so_xuong: 0, xoay: vec![], tinh_tien: vec![], hinh: vec![], ..g.clone() };
    assert!(ket(&b0, &ok, &mn, 1.0).is_ok() && ket(&g, &b0, &mn, 1.0).is_ok(), "clip 0 xương");
    for fps in [0.0f32, -3.0, f32::NAN, f32::INFINITY] {
        let (mut g2, mut l2) = (g.clone(), ok.clone());
        g2.fps = fps;
        assert!(ket(&g2, &ok, &mn, 1.0).is_ok(), "gốc fps {fps}");
        l2.fps = fps;
        assert!(ket(&g, &l2, &mn, 1.0).is_ok(), "lớp fps {fps}");
    }
    // NaN trong lớp, w = 1 và w khác 1, mặt nạ xấu, trọng số xấu: không panic.
    let mut nan = ok.clone();
    nan.xoay.iter_mut().for_each(|q| *q = Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0));
    nan.tinh_tien.iter_mut().for_each(|t| *t = Vec3::NAN);
    for w in [1.0, 0.5, f64::NAN, f64::INFINITY, -0.0] {
        let r = ket(&g, &nan, &mn, w).expect("NaN lớp không được panic");
        let hh = r.xoay.iter().all(|q| q.is_finite());
        println!("lớp NaN, w = {w}: đầu ra hữu hạn = {hh}");
    }
    for mat in [vec![], vec![f64::NAN; n], vec![9.0; n], vec![-4.0; n], vec![f64::INFINITY; n], vec![0.5; 3], vec![1.0; n + 30]] {
        assert!(ket(&g, &ok, &mat, 1.0).is_ok());
    }
    assert!(giong_xuong(&cong_lop(&g, &ok, &[], 1.0), &g), "mặt nạ rỗng = 0");
    assert!(giong_xuong(&cong_lop(&g, &ok, &vec![f64::NAN; n], 1.0), &g), "mặt nạ NaN = 0");
    assert!(giong_xuong(&cong_lop(&g, &ok, &vec![-4.0; n], 1.0), &g), "mặt nạ âm = 0");
    assert!(giong_bit(&cong_lop(&g, &ok, &vec![9.0; n], 1.0).clone(), &cong_lop(&g, &ok, &mn, 1.0)), "mặt nạ 9 = kẹp 1");
    assert!(giong_bit(&cong_lop(&g, &ok, &mn, f64::NAN), &g), "w NaN = giữ gốc");
    // Sau sửa 2026-12-11: clip vi phạm bất biến không còn panic; lớp hỏng → trả GỐC nguyên (từng bit).
    println!("lớp/gốc hỏng gây PANIC: {panic}/6");
    assert_eq!(panic, 0, "lớp/gốc hỏng không được panic");
    for (ten, h) in &hong {
        assert!(giong_bit(&cong_lop(&g, h, &mn, 1.0), &g), "lớp hỏng [{ten}] phải trả gốc");
    }
    // NaN nhất quán: lớp NaN cho đầu ra hữu hạn ở mọi w (không còn lệch giữa w = 1 và w ≠ 1).
    for w in [1.0, 0.5, 2.0] {
        let r = cong_lop(&g, &nan, &mn, w);
        assert!(r.xoay.iter().all(|q| q.is_finite()) && r.tinh_tien.iter().all(|t| t.is_finite()), "lớp NaN, w = {w}");
    }
}

/// Tên VRM → nhóm mong đợi, viết độc lập theo TÊN (không dùng chỉ số bảng).
fn mong_doi(t: &str) -> NhomCoBan {
    use NhomCoBan::*;
    let trai = t.starts_with("left");
    if ["Thumb", "Index", "Middle", "Ring", "Little"].iter().any(|n| t.contains(n)) {
        return if trai { NgonTrai } else { NgonPhai };
    }
    if ["Shoulder", "UpperArm", "LowerArm", "Hand"].iter().any(|n| t.contains(n)) {
        return if trai { TayTrai } else { TayPhai };
    }
    match t {
        "spine" | "chest" | "upperChest" => ThanTren,
        "neck" | "head" | "leftEye" | "rightEye" | "jaw" => DauCo,
        _ => ThanDuoi,
    }
}

#[test]
fn moi_xuong_dung_mot_nhom() {
    let dem: Vec<usize> = NhomCoBan::TAT_CA.iter().map(|n| n.ten_vrm().len()).collect();
    assert_eq!(dem, vec![5, 3, 9, 4, 4, 15, 15], "kích thước nhóm");
    let tong: usize = NhomCoBan::TAT_CA.iter().map(|n| n.ten_vrm().len()).sum();
    assert_eq!(tong, 55);
    for t in TenVrm::TAT_CA {
        assert_eq!(NhomCoBan::cua(t), mong_doi(t.ten()), "{}", t.ten());
        assert_eq!(NhomCoBan::TAT_CA.iter().filter(|n| n.ten_vrm().contains(&t)).count(), 1);
    }
    use TenVrm::*;
    for (hat, ngon, bo) in [(0, true, vec![]), (1, false, vec![]), (2, true, vec![LeftShoulder, RightToes, LeftIndexDistal]), (3, false, vec![Spine, LeftHand, RightFoot, Chest])] {
        let k = khung_gia(hat, ngon, &bo);
        let nh = nhom_co_ban(&k);
        assert_eq!(nh.len(), k.so_xuong());
        for (i, x) in k.xuong.iter().enumerate() {
            let vrm = k.ten_vrm.iter().find(|(_, j)| *j == i).map(|(t, _)| *t);
            if let Some(t) = vrm {
                assert_eq!(nh[i], mong_doi(t.ten()), "{} (khung {hat})", x.ten);
            }
        }
        let mats: Vec<Vec<f64>> = NhomCoBan::TAT_CA.iter().map(|n| mat_na_co_ban(&k, &[*n])).collect();
        for b in 0..k.so_xuong() {
            assert_eq!(mats.iter().map(|m| m[b]).sum::<f64>(), 1.0, "xương {b} khung {hat}: tổng mặt nạ 7 nhóm");
        }
        assert!(mat_na_co_ban(&k, &NhomCoBan::TAT_CA).iter().all(|x| *x == 1.0));
        assert!(mat_na_co_ban(&k, &[]).iter().all(|x| *x == 0.0));
    }
}

#[test]
fn mat_na_nhom_va_lam_mem() {
    let k = khung_gia(0, true, &[]);
    let (u, l) = (k.vrm_xuong(TenVrm::LeftUpperArm).unwrap(), k.vrm_xuong(TenVrm::LeftLowerArm).unwrap());
    let m = mat_na_nhom(&k, &[TenVrm::LeftUpperArm], false);
    assert_eq!((m[u], m[l], m.len()), (1.0, 0.0, k.so_xuong()));
    let m = mat_na_nhom(&k, &[TenVrm::LeftUpperArm], true);
    assert_eq!((m[u], m[l], m[k.vrm_xuong(TenVrm::LeftIndexDistal).unwrap()]), (1.0, 1.0, 1.0));
    assert_eq!(m[k.vrm_xuong(TenVrm::RightUpperArm).unwrap()], 0.0);
    let goc = mat_na_nhom(&k, &[TenVrm::LeftUpperArm], false);
    let mem = lam_mem_bien(&k, &goc, 3);
    assert!(mem.iter().zip(&goc).all(|(a, b)| a >= b && (0.0..=1.0).contains(a)));
    assert_eq!(mem[l], 1.0 - 0.25, "con trực tiếp bậc 1: 1 − 1/(3+1)");
    assert_eq!(lam_mem_bien(&k, &goc, 0), goc, "0 bậc = không đổi");
    let _ = lam_mem_bien(&k, &[], 5);
    let _ = lam_mem_bien(&k, &goc, usize::MAX);
}
