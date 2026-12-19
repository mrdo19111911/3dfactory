//! Kiểm độc lập DONG-1.4 (agent kiểm): phủ 55 xương + gương bảng; góc swing–twist của phép quay biết trước (±0,01°);
//! bất biến roll; gương trái/phải; kẹp (lặp lại, hết vượt, thành phần không vượt giữ nguyên, trong giới hạn trả nguyên);
//! ca xấu. Hướng g/a tự suy lại từ `HuongTc` (không gọi `truc_khop_d` để định nghĩa kỳ vọng, chỉ để đối chiếu).
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::{goc_khop, thu_kep_xuong, thu_kiem_xuong, truc_khop, vuot_thanh_phan};
use xuong_dong::gioi_han_bang::{bang_gioi_han, huong_tham_chieu, tra_gioi_han, HuongTc};
use xuong_dong::huong::{xoay_nghi, LEN, TRAI, TRUOC};
use xuong_dong::kieu::*;

struct Ngau(u64);
impl Ngau {
    fn u(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }
    fn q(&mut self, max_do: f64) -> Q {
        let ax = V3::new(self.u(-1.0, 1.0), self.u(-1.0, 1.0), self.u(-1.0, 1.0)).normalize();
        Q::from_axis_angle(ax, self.u(0.0, max_do).to_radians())
    }
}
fn rq(ax: V3, do_: f64) -> Q {
    Q::from_axis_angle(ax, do_.to_radians())
}
fn goc_q(a: Q, b: Q) -> f64 {
    let d = a.conjugate() * b;
    2.0 * V3::new(d.x, d.y, d.z).length().atan2(d.w.abs())
}
fn co(k: &BoKhung) -> Vec<(TenVrm, usize)> {
    TenVrm::TAT_CA.iter().filter_map(|t| k.vrm_xuong(*t).map(|i| (*t, i))).collect()
}
fn cuc_bo(k: &BoKhung, i: usize, w: Q) -> Q {
    let v = xoay_nghi(k, i).transpose() * V3::new(w.x, w.y, w.z);
    Q::from_xyzw(v.x, v.y, v.z, w.w)
}
fn goc(k: &BoKhung, t: TenVrm, i: usize, w: Q) -> [f64; 3] {
    goc_khop(k, &tra_gioi_han(t).unwrap(), i, cuc_bo(k, i, w))
}
/// Hướng tham chiếu thế giới viết lại độc lập từ doc `HuongTc`.
fn tg(h: HuongTc, d: V3, b: f64) -> V3 {
    let lb = d.cross(TRUOC).normalize() * b;
    match h {
        HuongTc::Truoc => TRUOC,
        HuongTc::Sau => -TRUOC,
        HuongTc::Len => LEN,
        HuongTc::Xuong => -LEN,
        HuongTc::Ngoai => TRAI * b,
        HuongTc::NgoaiLen => TRAI * b + LEN,
        HuongTc::LongBan => lb,
        HuongTc::NgonCai => (lb - 0.6 * TRUOC).normalize(),
    }
}

#[test]
fn bang_du_55_xuong_va_guong() {
    let b = bang_gioi_han();
    assert_eq!(b.len(), 55);
    let mut vo_ly = vec![];
    for gh in &b {
        assert_eq!(tra_gioi_han(gh.ten), Some(*gh));
        for (ten, (lo, hi)) in [("xoan", gh.xoan), ("gap", gh.gap), ("dang", gh.dang)] {
            assert!(lo < hi && lo <= 0.0 && hi >= 0.0 && lo >= -180.0 && hi <= 180.0, "{:?} {ten} ({lo},{hi})", gh.ten);
            if hi - lo > 200.0 && gh.ten != TenVrm::Hips { vo_ly.push(format!("{:?}.{ten} rộng {}", gh.ten, hi - lo)); }
        }
        if gh.ten.ben() == Some(Ben::Trai) {
            let p = tra_gioi_han(gh.ten.doi_ben()).unwrap();
            assert_eq!((p.xoan, p.gap, p.dang), ((-gh.xoan.1, -gh.xoan.0), gh.gap, gh.dang), "{:?}", gh.ten);
        }
    }
    println!("khoảng rộng > 200° (ngoài hips): {vo_ly:?}");
    for t in [TenVrm::LeftHand, TenVrm::LeftLowerArm, TenVrm::LeftUpperArm, TenVrm::LeftUpperLeg, TenVrm::Neck, TenVrm::Spine, TenVrm::Chest, TenVrm::UpperChest, TenVrm::Head] {
        let g = tra_gioi_han(t).unwrap();
        println!("  {:<14} xoắn {:?} gập {:?} dạng {:?}", t.ten(), g.xoan, g.gap, g.dang);
    }
    // Tổng xoắn cẳng tay: LowerArm + Hand cùng ±80 → cho phép sấp/ngửa tới 160° (AAOS 80/80) — ghi nhận.
    let (la, ha) = (tra_gioi_han(TenVrm::LeftLowerArm).unwrap(), tra_gioi_han(TenVrm::LeftHand).unwrap());
    println!("tổng xoắn cho phép cẳng tay+bàn tay = {} (AAOS: sấp 80 / ngửa 80)", la.xoan.1 + ha.xoan.1);
    // Tổng gập cột sống spine+chest+upperChest.
    let s: f64 = [TenVrm::Spine, TenVrm::Chest, TenVrm::UpperChest].iter().map(|t| tra_gioi_han(*t).unwrap().gap.1).sum();
    println!("tổng gập tới cho phép spine+chest+upperChest = {s}° (AAOS thắt lưng+ngực ≈ 80°)");
}

#[test]
fn goc_cua_phep_quay_biet_truoc_0_01_do() {
    let mut m: f64 = 0.0;
    for hat in [0u64, 3] {
        let k = khung_gia(hat, true, &[]);
        for (t, i) in co(&k) {
            let b = if t.ben() == Some(Ben::Phai) { -1.0 } else { 1.0 };
            let d = xoay_nghi(&k, i).y_axis.normalize();
            let tr = truc_khop(&k, i, t);
            // Trực chuẩn + dấu: xoay dương quanh gập đưa đầu xương về phía f; quanh dạng về phía l.
            assert!((tr.xoan - d).length() < 1e-12 && tr.gap.dot(d).abs() < 1e-12 && tr.dang.dot(d).abs() < 1e-12 && tr.gap.dot(tr.dang).abs() < 1e-12);
            let (f, f2, l) = huong_tham_chieu(t);
            let fw = if d.cross(tg(f, d, b)).length() >= 0.3 { tg(f, d, b) } else { tg(f2, d, b) };
            assert!((rq(tr.gap, 5.0) * d).dot(fw) > d.dot(fw), "{t:?}: gập dương phải về phía f");
            if t != TenVrm::Hips { assert!((rq(tr.dang, 5.0) * d).dot(tg(l, d, b)) >= d.dot(tg(l, d, b)) - 1e-12, "{t:?}: dạng dương về phía l"); }
            for th in [-170.0, -60.0, -3.0, 0.5, 20.0, 90.0, 170.0] {
                let g = goc(&k, t, i, rq(tr.gap, th));
                let e = goc(&k, t, i, rq(tr.dang, th));
                let x = goc(&k, t, i, rq(tr.xoan, th));
                let h = goc(&k, t, i, rq(tr.gap, 0.4 * th) * rq(tr.xoan, 0.5 * th));
                m = m.max((g[1] - th).abs()).max(g[0].abs()).max(g[2].abs());
                m = m.max((e[2] - th).abs()).max(e[0].abs()).max(e[1].abs());
                m = m.max((x[0] - th).abs()).max(x[1].abs()).max(x[2].abs());
                m = m.max((h[1] - 0.4 * th).abs()).max((h[0] - 0.5 * th).abs()).max(h[2].abs());
            }
        }
    }
    println!("55→53 xương × 2 khung × 7 góc × (gập, dạng, xoắn, gập·xoắn): sai lớn nhất {m:e}°");
    assert!(m < 0.01 && m < 1e-6);
}

#[test]
fn bat_bien_roll_va_guong_trai_phai() {
    let mut r = Ngau(11);
    let (mut m_roll, mut m_guong): (f64, f64) = (0.0, 0.0);
    let ws: Vec<Q> = (0..12).map(|_| r.q(150.0)).collect();
    let k0 = khung_gia(0, true, &[]);
    for w in &ws {
        for (t, i) in co(&k0) {
            let g0 = goc(&k0, t, i, *w);
            for hat in 1..6u64 {
                let k = khung_gia(hat, true, &[]);
                let g = goc(&k, t, k.vrm_xuong(t).unwrap(), *w);
                m_roll = m_roll.max((0..3).map(|c| (g[c] - g0[c]).abs()).fold(0.0, f64::max));
            }
            if t.ben() == Some(Ben::Trai) {
                let (p, ip) = (t.doi_ben(), k0.vrm_xuong(t.doi_ben()).unwrap());
                let wm = Q::from_xyzw(w.x, -w.y, -w.z, w.w); // phản chiếu qua x = 0
                let gp = goc(&k0, p, ip, wm);
                m_guong = m_guong.max((gp[0] + g0[0]).abs()).max((gp[1] - g0[1]).abs()).max((gp[2] - g0[2]).abs());
            }
        }
    }
    println!("bất biến roll (6 hạt): {m_roll:e}°; gương trái/phải (xoắn đổi dấu, gập/dạng giữ): {m_guong:e}°");
    assert!(m_roll < 1e-9 && m_guong < 1e-6);
}

#[test]
fn kep_lap_lai_het_vuot_thanh_phan_va_trong_gioi_han() {
    let mut r = Ngau(5);
    let (mut lap, mut sau, mut nguyen, mut so_vuot, mut so_trong): (f64, f64, f64, usize, usize) = (0.0, 0.0, 0.0, 0, 0);
    for hat in [1u64, 4] {
        let k = khung_gia(hat, true, &[]);
        for (t, i) in co(&k) {
            let gh = tra_gioi_han(t).unwrap();
            for n in 0..150 {
                let q = cuc_bo(&k, i, r.q(if n % 3 == 0 { 40.0 } else { 175.0 }));
                let q1 = kep_xuong(&k, &gh, i, q);
                let g0 = goc_khop(&k, &gh, i, q);
                if kiem_xuong(&k, &gh, i, q) == 0.0 {
                    so_trong += 1;
                    nguyen = nguyen.max(goc_q(q, q1));
                    assert_eq!(q, q1, "{t:?}: trong giới hạn phải trả NGUYÊN q");
                    continue;
                }
                so_vuot += 1;
                lap = lap.max(goc_q(q1, kep_xuong(&k, &gh, i, q1)));
                sau = sau.max(kiem_xuong(&k, &gh, i, q1));
                // Thành phần không vượt giữ nguyên (xoắn luôn; gập/dạng khi swing sau kẹp không phải co về < 180°).
                let (g1, v) = (goc_khop(&k, &gh, i, q1), vuot_thanh_phan(&gh, g0));
                let to_hop = g0[1].clamp(gh.gap.0, gh.gap.1).hypot(g0[2].clamp(gh.dang.0, gh.dang.1));
                for c in 0..3 {
                    if v[c] == 0.0 && (c == 0 || to_hop < 175.0) {
                        assert!((g0[c] - g1[c]).abs() < 1e-8, "{t:?} c{c}: {g0:?} → {g1:?}");
                    }
                }
            }
        }
    }
    println!("kẹp: {so_vuot} ca vượt, {so_trong} ca trong; |kẹp(kẹp)−kẹp| {lap:e} rad; vượt sau kẹp {sau:e}°; trong giới hạn lệch {nguyen:e}");
    assert!(so_vuot > 300 && so_trong > 300 && lap <= 1e-12 && sau <= 1e-9);
}

#[test]
fn kep_chuyen_dong_lap_lai_va_khung_thieu() {
    let bang = bang_gioi_han();
    let k = khung_gia(2, false, &[TenVrm::LeftToes, TenVrm::RightShoulder, TenVrm::LeftEye]);
    let mut cd = ChuyenDong::nghi(&k, 20, 30.0, "kiem");
    let mut r = Ngau(21);
    for q in cd.xoay.iter_mut() {
        *q = r.q(170.0).as_quat();
    }
    let truoc = kiem_chuyen_dong(&k, &cd, &bang).len();
    kep_chuyen_dong(&k, &mut cd, &bang);
    let con = kiem_chuyen_dong(&k, &cd, &bang).iter().map(|v| v.do_vuot).fold(0.0, f64::max);
    let c1 = cd.clone();
    kep_chuyen_dong(&k, &mut cd, &bang);
    let doi = cd.xoay.iter().zip(&c1.xoay).map(|(a, b)| goc_q(a.as_dquat(), b.as_dquat())).fold(0.0, f64::max);
    println!("kẹp clip 20 khung × {} xương: vượt trước {truoc}, còn lại {con:e}°; kẹp lần 2 đổi {doi:e} rad", k.so_xuong());
    assert!(truoc > 100 && con <= 1e-3 && doi <= 1e-6, "gốc/hips không bị kẹp, xương thiếu bị bỏ qua");
    // Hips (±180) không bao giờ vượt.
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    assert!(kiem_chuyen_dong(&k, &cd, &bang).iter().all(|v| v.xuong != h));
}

#[test]
fn ca_xau_ghi_nhan_panic() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let k = khung_gia(0, true, &[]);
    let (t, i) = (TenVrm::LeftLowerArm, k.vrm_xuong(TenVrm::LeftLowerArm).unwrap());
    let gh = tra_gioi_han(t).unwrap();
    let mut loi = Vec::new();
    let mut thu = |ten: &str, f: &dyn Fn() -> String| {
        let r = catch_unwind(AssertUnwindSafe(f));
        println!("{ten}: {}", r.as_ref().map_or("PANIC".to_string(), |s| s.clone()));
        if r.is_err() { loi.push(ten.to_string()); }
    };
    for (ten, q) in [("q NaN", Q::from_xyzw(f64::NAN, 0.0, 0.0, 1.0)), ("q = 0", Q::from_xyzw(0.0, 0.0, 0.0, 0.0)), ("q không chuẩn", Q::from_xyzw(3.0, 1.0, 0.0, 2.0)), ("q −identity", Q::from_xyzw(0.0, 0.0, 0.0, -1.0)), ("q inf", Q::from_xyzw(f64::INFINITY, 0.0, 0.0, 1.0))] {
        thu(ten, &|| format!("kiem {:?}, kẹp hữu hạn {}", kiem_xuong(&k, &gh, i, q), kep_xuong(&k, &gh, i, q).is_finite()));
    }
    // clip NaN: kiem_chuyen_dong có báo vượt không?
    let mut cd = ChuyenDong::nghi(&k, 3, 30.0, "nan");
    let o = cd.o(1, i);
    cd.xoay[o] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    let nan_bao = kiem_chuyen_dong(&k, &cd, &bang_gioi_han()).len();
    let nan_vuot = kiem_chuyen_dong(&k, &cd, &bang_gioi_han());
    println!("clip có quaternion NaN: kiem_chuyen_dong báo {nan_bao} lần vượt, độ vượt {:?}", nan_vuot.iter().map(|v| v.do_vuot).collect::<Vec<_>>());
    // Sau sửa 2026-12-11: NaN phải bị báo vượt (vô cực) đúng khung/xương, không lọt im lặng.
    assert!(nan_bao == 1 && nan_vuot[0].khung == 1 && nan_vuot[0].xuong == i && nan_vuot[0].do_vuot.is_infinite());
    // Clip 0 khung; khung thiếu xương; bảng rỗng.
    thu("clip 0 khung", &|| { let mut c = ChuyenDong::nghi(&k, 0, 30.0, "x"); kep_chuyen_dong(&k, &mut c, &bang_gioi_han()); format!("{}", kiem_chuyen_dong(&k, &c, &bang_gioi_han()).len()) });
    thu("khung rỗng", &|| { let kr = BoKhung::rong(); let mut c = ChuyenDong::nghi(&kr, 4, 30.0, "x"); kep_chuyen_dong(&kr, &mut c, &bang_gioi_han()); "ok".into() });
    thu("bảng rỗng", &|| { let mut c = ChuyenDong::nghi(&k, 2, 30.0, "x"); kep_chuyen_dong(&k, &mut c, &[]); format!("{}", kiem_chuyen_dong(&k, &c, &[]).len()) });
    thu("khung thiếu xương (kiem_xuong chỉ số hợp lệ)", &|| { let k2 = khung_gia(0, false, &[TenVrm::LeftLowerArm]); format!("{}", kiem_chuyen_dong(&k2, &ChuyenDong::nghi(&k2, 2, 30.0, "x"), &bang_gioi_han()).len()) });
    thu("cd.xoay ngắn hơn F·B", &|| { let mut c = ChuyenDong::nghi(&k, 4, 30.0, "x"); c.xoay.truncate(10); format!("{}", kiem_chuyen_dong(&k, &c, &bang_gioi_han()).len()) });
    thu("chỉ số xương ngoài phạm vi", &|| format!("{}", kiem_xuong(&k, &gh, 9999, Q::IDENTITY)));
    let nguoc = GioiHanKhop { ten: t, xoan: (10.0, -10.0), gap: (5.0, 1.0), dang: (f64::NAN, 1.0) };
    thu("giới hạn đảo min > max / NaN", &|| format!("{}", kep_xuong(&k, &nguoc, i, rq(TRAI, 70.0)).is_finite()));
    println!("TỔNG ca panic: {} {loi:?}", loi.len());
    // Sau sửa: mảng ngắn / giới hạn đảo / NaN không còn panic; chỉ còn chỉ số xương ngoài phạm vi (tiền điều kiện của hàm pub).
    // Vòng 2: chỉ số xương ngoài phạm vi cũng không panic: kiem_xuong = ∞, kep_xuong = NaN, thu_* = Err.
    assert!(loi.is_empty(), "không ca nào được panic: {loi:?}");
    assert!(kiem_xuong(&k, &gh, 9999, Q::IDENTITY).is_infinite() && kiem_xuong(&k, &gh, 9999, Q::IDENTITY) > 0.0);
    let q = kep_xuong(&k, &gh, 9999, Q::IDENTITY);
    assert!(q.x.is_nan() && q.y.is_nan() && q.z.is_nan() && q.w.is_nan());
    assert!(thu_kiem_xuong(&k, &gh, 9999, Q::IDENTITY).is_err() && thu_kep_xuong(&k, &gh, 9999, Q::IDENTITY).is_err());
    assert_eq!(thu_kep_xuong(&k, &gh, i, Q::IDENTITY), Ok(Q::IDENTITY), "chỉ số hợp lệ: thu_kep = kep");
    assert_eq!(thu_kiem_xuong(&k, &gh, i, rq(TRAI, 3.0)), Ok(kiem_xuong(&k, &gh, i, rq(TRAI, 3.0))));
}


/// Bài thu_bien_do (golden thu_bien_do_*_chot_sau): MỌI khung phải trong giới hạn (ngưỡng 1e-10°, không phải 0,5°).
/// Chạy thêm với XUONG_VANG=<thư mục golden sinh theo Python mới> để thử bản mới.
#[test]
fn thu_bien_do_0_khung_vuot() {
    for ca in ["thu_bien_do_h0_ngon_chot_sau", "thu_bien_do_h0_thieu_chot_sau"] {
        let v = xuong_vang::nap::nap("dong", ca).unwrap().expect("thiếu golden");
        let ten = v.chuoi("vao.khung.ten").unwrap();
        let cha: Vec<Option<usize>> = v.i64("vao.khung.cha").unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
        let a = v.f64("vao.khung.nghi").unwrap();
        let nghi: Vec<M4> = (0..ten.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
        let dai = v.f64("vao.khung.dai").unwrap();
        let tv: Vec<(TenVrm, usize)> = v.chuoi("vao.khung.vrm_ten").unwrap().iter().zip(&v.i64("vao.khung.vrm_xuong").unwrap()).filter_map(|(t, &i)| Some((TenVrm::tu_ten(t)?, i as usize))).collect();
        let k = xuong_dong::gia::khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
        let xo = v.f64("ra.cd.xoay").unwrap();
        let f = xo.len() / 4 / ten.len();
        let mut cd = ChuyenDong::nghi(&k, f, 30.0, ca);
        for (o, q) in cd.xoay.iter_mut().enumerate() {
            *q = xuong_dong::huong::q_sang_f(Q::from_xyzw(xo[4 * o], xo[4 * o + 1], xo[4 * o + 2], xo[4 * o + 3]));
        }
        let vuot = kiem_chuyen_dong(&k, &cd, &bang_gioi_han());
        let khung: std::collections::BTreeSet<usize> = vuot.iter().map(|x| x.khung).collect();
        let max = vuot.iter().map(|x| x.do_vuot).fold(0.0, f64::max);
        println!("{ca}: {f} khung, {} khung vượt (ngưỡng 1e-10°), vượt lớn nhất {max:e}°", khung.len());
        let h = tra_gioi_han(TenVrm::LeftHand).unwrap();
        let ih = k.vrm_xuong(TenVrm::LeftHand).unwrap();
        let xmax = (0..f).map(|fr| goc_khop(&k, &h, ih, xuong_dong::huong::q_sang_d(cd.xoay[cd.o(fr, ih)]))[0].abs()).fold(0.0, f64::max);
        println!("  xoắn leftHand lớn nhất {xmax:.3}° (giới hạn {:?})", h.xoan);
        assert!(khung.is_empty() && h.xoan == (-90.0, 90.0));
    }
}
