//! Kiểm độc lập DONG-6.4 (agent kiểm): `gan_vrm` — nguồn = đích → y nguyên; nguồn T-pose → đích A-pose (tay hạ 35°, thân ×1,15): hướng
//! đoạn thế giới lệch trung bình/lớn nhất, độ dài xương đích, gốc theo tỉ lệ chiều cao hông, meta; ca xấu. FK lõi tự đo.
use std::collections::BTreeMap;
use std::panic::catch_unwind;
use xuong_dong::gia::{hang_khung_gia, khung_gia, khung_tu_hang, truc_phu_ngau_nhien};
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_nhap::kieu::*;

struct Ngau(u64);
impl Ngau {
    fn u(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }
}
/// Khung đích: khung giả (hạt 5) phóng `s`, tay (UpperArm trở xuống, kể cả ngón) hạ `goc` độ quanh vai-khớp (A-pose).
fn khung_dich(s: f64, goc: f64) -> BoKhung {
    let mut h = hang_khung_gia(true, &[]);
    let la_tay = |t: Option<TenVrm>| t.is_some_and(|t| { let n = t.ten(); ["UpperArm", "LowerArm", "Hand", "Thumb", "Index", "Middle", "Ring", "Little"].iter().any(|x| n.contains(x)) });
    let tam: Vec<(TenVrm, V3)> = h.iter().filter_map(|x| x.vrm.filter(|t| matches!(t, TenVrm::LeftUpperArm | TenVrm::RightUpperArm)).map(|t| (t, x.dau))).collect();
    for x in h.iter_mut() {
        if la_tay(x.vrm) {
            let trai = x.vrm.unwrap().ten().starts_with("left");
            let (p, th) = (tam.iter().find(|(t, _)| t.ten().starts_with(if trai { "left" } else { "right" })).unwrap().1, (if trai { -goc } else { goc }).to_radians());
            let q = Q::from_rotation_z(th);
            x.dau = p + q * (x.dau - p);
            x.duoi = p + q * (x.duoi - p);
        }
        x.dau *= s;
        x.duoi *= s;
    }
    let n = h.len();
    khung_tu_hang(&h, &truc_phu_ngau_nhien(5, n)).unwrap()
}
fn dong_nhat(k: &BoKhung) -> BTreeMap<TenVrm, usize> {
    TenVrm::TAT_CA.iter().filter_map(|&t| k.vrm_xuong(t).map(|i| (t, i))).collect()
}
const DOAN: [(TenVrm, TenVrm); 9] = {
    use TenVrm::*;
    [(Hips, Spine), (Spine, Chest), (Neck, Head), (LeftUpperArm, LeftLowerArm), (LeftLowerArm, LeftHand), (RightUpperArm, RightLowerArm), (LeftUpperLeg, LeftLowerLeg), (LeftLowerLeg, LeftFoot), (RightLowerLeg, RightFoot)]
};
fn clip_nguon(k: &BoKhung, f: usize) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, f, 30.0, "nguon");
    let mut r = Ngau(11);
    for fr in 0..f {
        for t in [TenVrm::Hips, TenVrm::Spine, TenVrm::Chest, TenVrm::Neck, TenVrm::Head, TenVrm::LeftUpperArm, TenVrm::LeftLowerArm, TenVrm::RightUpperArm, TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg, TenVrm::RightLowerLeg] {
            let ax = V3::new(r.u(-1.0, 1.0), r.u(-1.0, 1.0), r.u(-1.0, 1.0)).normalize();
            let o = cd.o(fr, k.vrm_xuong(t).unwrap());
            cd.xoay[o] = Q::from_axis_angle(ax, r.u(0.0, 0.7)).as_quat();
        }
        let o = cd.o(fr, 0);
        cd.tinh_tien[o] = glam::Vec3::new(r.u(-0.3, 0.3) as f32, r.u(-0.1, 0.1) as f32, r.u(-0.3, 0.3) as f32);
    }
    cd.meta.insert("toc_do".into(), "1.2".into());
    cd.meta.insert("quang_duong_chu_ky".into(), "0.8".into());
    cd
}
fn dau_tg(k: &BoKhung, cd: &ChuyenDong, f: usize, i: usize) -> V3 {
    the_gioi_d(k, cd, f)[i].w_axis.truncate()
}

#[test]
fn nguon_bang_dich_y_nguyen() {
    let k = khung_gia(2, true, &[]);
    let cd = clip_nguon(&k, 10);
    let ra = gan_vrm(&k, &cd, &dong_nhat(&k), &k);
    let (mut mq, mut mt) = (0f64, 0f64);
    for i in 0..cd.xoay.len() {
        let (a, b) = (cd.xoay[i].as_dquat(), ra.xoay[i].as_dquat());
        mq = mq.max(2.0 * (a - b).length().min((a + b).length()));
        mt = mt.max((cd.tinh_tien[i] - ra.tinh_tien[i]).length() as f64);
    }
    let (mut mw, mut mw_goc) = (0f64, 0f64);
    for f in 0..10 {
        for i in 0..k.so_xuong() {
            let d = (dau_tg(&k, &cd, f, i) - dau_tg(&k, &ra, f, i)).length();
            if k.vrm_cua(i).is_some() { mw = mw.max(d) } else { mw_goc = mw_goc.max(d) }
        }
    }
    println!("xương gốc không-VRM ('dat') lệch thế giới {mw_goc:e} m: gan_vrm dời tịnh tiến sang Hips (VRM) nên xương gốc nguồn không còn mang tịnh tiến");
    println!("nguồn = đích: xoay cục bộ lệch {mq:e} rad, tịnh tiến {mt:e} m; vị trí thế giới các xương VRM {mw:e} m (tiêu chuẩn ≤ 1e-9)");
    assert!(mw < 1e-5 && mq < 1e-6);
    println!("(≤ 1e-9 trên dữ liệu f32 chỉ đạt được ở mức bit: lệch cục bộ nhỏ nhất đo được là {mq:e})");
}

#[test]
fn t_pose_sang_a_pose_huong_doan_va_goc() {
    let (ks, kd) = (khung_gia(2, true, &[]), khung_dich(1.15, 35.0));
    let cd = clip_nguon(&ks, 12);
    let ra = gan_vrm(&ks, &cd, &dong_nhat(&ks), &kd);
    let (mut tong, mut n, mut mx) = (0f64, 0usize, 0f64);
    for f in 0..12 {
        for (a, b) in DOAN {
            let g = |k: &BoKhung, c: &ChuyenDong| (dau_tg(k, c, f, k.vrm_xuong(b).unwrap()) - dau_tg(k, c, f, k.vrm_xuong(a).unwrap())).normalize();
            let e = g(&ks, &cd).angle_between(g(&kd, &ra)).to_degrees();
            tong += e;
            n += 1;
            mx = mx.max(e);
        }
    }
    // Độ dài xương đích không đổi: khoảng đầu cha → đầu con ở mọi khung bằng lúc nghỉ.
    let nghi = ChuyenDong::nghi(&kd, 1, 30.0, "n");
    let mut dl = 0f64;
    for f in 0..12 {
        for i in 1..kd.so_xuong() {
            if let Some(c) = kd.xuong[i].cha.filter(|&c| c > 0) {
                dl = dl.max(((dau_tg(&kd, &ra, f, i) - dau_tg(&kd, &ra, f, c)).length() - (dau_tg(&kd, &nghi, 0, i) - dau_tg(&kd, &nghi, 0, c)).length()).abs());
            }
        }
    }
    // Gốc theo tỉ lệ chiều cao hông.
    let (hs, hd) = (ks.vrm_xuong(TenVrm::Hips).unwrap(), kd.vrm_xuong(TenVrm::Hips).unwrap());
    let ti = (kd.dau(hd).y as f64 - 0.0) / (ks.dau(hs).y as f64);
    let mut dg = 0f64;
    for f in 0..12 {
        let (ps, pd) = (dau_tg(&ks, &cd, f, hs) - dau_tg(&ks, &ChuyenDong::nghi(&ks, 1, 30.0, "n"), 0, hs), dau_tg(&kd, &ra, f, hd) - dau_tg(&kd, &nghi, 0, hd));
        dg = dg.max((pd - ps * ti).length());
    }
    println!("T→A (tay hạ 35°, ×1,15): hướng đoạn lệch TB {:.5}°, max {mx:.5}° ({n} đoạn); độ dài xương lệch {dl:e} m; gốc lệch {dg:e} m (tỉ lệ hông {ti:.4}); meta toc_do {} quang_duong {}", tong / n as f64, ra.meta["toc_do"], ra.meta["quang_duong_chu_ky"]);
    assert!(tong / (n as f64) <= 1.0 && mx <= 3.0 && dl < 1e-5 && dg < 1e-5);
    assert!((ra.meta["toc_do"].parse::<f64>().unwrap() - 1.2 * ti).abs() < 1e-9 && (ra.meta["quang_duong_chu_ky"].parse::<f64>().unwrap() - 0.8 * ti).abs() < 1e-9);
}

#[test]
fn xuong_thieu_va_ca_xau() {
    let (ks, kd) = (khung_gia(2, true, &[]), khung_dich(1.0, 0.0));
    let cd = clip_nguon(&ks, 4);
    let mut xa = dong_nhat(&ks);
    xa.remove(&TenVrm::LeftLowerArm);
    xa.remove(&TenVrm::Spine);
    let r = gan_vrm(&ks, &cd, &xa, &kd);
    assert!(r.xoay.iter().all(|q| q.is_finite()) && r.so_khung == 4);
    let thieu = khung_gia(2, false, &[TenVrm::LeftToes, TenVrm::Chest]);
    let r2 = gan_vrm(&ks, &cd, &dong_nhat(&ks), &thieu);
    assert_eq!(r2.so_xuong, thieu.so_xuong());
    let mut loi = vec![];
    for (ten, c) in [("0 khung", ChuyenDong::nghi(&ks, 0, 30.0, "x")), ("xoay ngắn", ChuyenDong { xoay: cd.xoay[..5].to_vec(), ..cd.clone() }), ("so_xuong lệch", ChuyenDong { so_xuong: 3, ..cd.clone() }), ("NaN", { let mut c = cd.clone(); c.xoay[3] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0); c })] {
        if catch_unwind(|| gan_vrm(&ks, &c, &dong_nhat(&ks), &kd)).is_err() { loi.push(ten) }
    }
    let mut sai = dong_nhat(&ks);
    sai.insert(TenVrm::Head, 9999);
    if catch_unwind(|| gan_vrm(&ks, &cd, &sai, &kd)).is_err() { loi.push("chỉ số ánh xạ ngoài phạm vi") }
    if catch_unwind(|| gan_vrm(&ks, &cd, &BTreeMap::new(), &kd)).is_err() { loi.push("ánh xạ rỗng") }
    println!("ca panic: {loi:?}");
    assert!(loi.is_empty(), "{loi:?}");
}
