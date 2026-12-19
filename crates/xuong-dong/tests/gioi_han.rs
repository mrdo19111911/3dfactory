//! DONG-1.4: giới hạn khớp — 30+ ca viết tay (trong / ngoài / đúng biên) đặt bằng góc THẾ GIỚI biết trước trên khung
//! giả; nghỉ → 0; kẹp lặp lại không đổi; trong giới hạn → kẹp không đổi; sau kẹp → 0 vượt; bất biến roll (10 hạt).

use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::{goc_khop, vuot_thanh_phan};
use xuong_dong::kieu::*;
use xuong_dong::huong::q_tu_truc_goc_d;
use xuong_dong::xoay_tg::q_the_gioi_thuan;

use TenVrm::*;

/// Hướng thế giới lúc nghỉ của xương `t`.
fn d_cua(k: &BoKhung, t: TenVrm) -> V3 {
    xoay_nghi(k, bat(k, t).unwrap()).y_axis.normalize()
}

/// Độ lệch cục bộ (f64, không qua f32) làm xương `t` xoay thêm `w` thế giới khi cha ở nghỉ.
fn q_cb(k: &BoKhung, t: TenVrm, w: Q) -> Q {
    q_the_gioi_thuan(xoay_nghi(k, bat(k, t).unwrap()), w)
}

/// (góc [xoắn, gập, dạng], vượt) của xương `t` khi xoay thế giới `w`.
fn do_(k: &BoKhung, t: TenVrm, w: Q) -> ([f64; 3], f64) {
    let gh = tra_gioi_han(t).unwrap();
    let i = bat(k, t).unwrap();
    let q = q_cb(k, t, w);
    (goc_khop(k, &gh, i, q), kiem_xuong(k, &gh, i, q))
}

fn rq(truc: V3, do_: f64) -> Q {
    q_truc(truc, do_.to_radians())
}

/// Trục gập lý tưởng: xoay dương đưa xương về phía `toi`.
fn tg(k: &BoKhung, t: TenVrm, toi: V3) -> V3 {
    truc_gap(d_cua(k, t), toi).unwrap()
}

/// Lòng bàn tay (như `nam_tay`) theo hướng xương `t`, bên `b`.
fn long_ban(k: &BoKhung, t: TenVrm, b: f64) -> V3 {
    d_cua(k, t).cross(TRUOC).normalize() * b
}

/// Trục thế giới `h` bỏ phần dọc xương `t` (trục trước–sau ⟂ xương: dạng háng).
fn vuong(k: &BoKhung, t: TenVrm, h: V3) -> V3 {
    let d = d_cua(k, t);
    (h - h.dot(d) * d).normalize()
}

#[test]
fn ba_muoi_ca_viet_tay() {
    let k = khung_gia(0, true, &[]);
    let d = |t| d_cua(&k, t);
    // (tên ca, xương, xoay thế giới, góc mong đợi [xoắn, gập, dạng], vượt mong đợi)
    let ca: Vec<(&str, TenVrm, Q, [f64; 3], f64)> = vec![
        ("khuyu gap 90", LeftLowerArm, rq(tg(&k, LeftLowerArm, TRUOC), 90.0), [0.0, 90.0, 0.0], 0.0),
        ("khuyu gap 160", LeftLowerArm, rq(tg(&k, LeftLowerArm, TRUOC), 160.0), [0.0, 160.0, 0.0], 10.0),
        ("khuyu gap 150 bien", LeftLowerArm, rq(tg(&k, LeftLowerArm, TRUOC), 150.0), [0.0, 150.0, 0.0], 0.0),
        ("khuyu duoi qua -10", LeftLowerArm, rq(tg(&k, LeftLowerArm, TRUOC), -10.0), [0.0, -10.0, 0.0], 5.0),
        ("khuyu phai gap 90", RightLowerArm, rq(tg(&k, RightLowerArm, TRUOC), 90.0), [0.0, 90.0, 0.0], 0.0),
        ("khuyu phai gap 160", RightLowerArm, rq(tg(&k, RightLowerArm, TRUOC), 160.0), [0.0, 160.0, 0.0], 10.0),
        ("xoan cang tay 100", LeftLowerArm, rq(d(LeftLowerArm), 100.0), [100.0, 0.0, 0.0], 20.0),
        ("xoan cang tay -80 bien", LeftLowerArm, rq(d(LeftLowerArm), -80.0), [-80.0, 0.0, 0.0], 0.0),
        ("xoan cang tay phai 100", RightLowerArm, rq(d(RightLowerArm), 100.0), [100.0, 0.0, 0.0], 20.0),
        ("dang vai 30", LeftUpperArm, rq(TRUOC, 30.0), [0.0, 0.0, 30.0], 0.0),
        ("dang vai phai 30", RightUpperArm, rq(-TRUOC, 30.0), [0.0, 0.0, 30.0], 0.0),
        ("dang vai 150", LeftUpperArm, rq(TRUOC, 150.0), [0.0, 0.0, 150.0], 10.0),
        ("khep vai -90 bien", LeftUpperArm, rq(TRUOC, -90.0), [0.0, 0.0, -90.0], 0.0),
        ("gap vai 90", LeftUpperArm, rq(tg(&k, LeftUpperArm, TRUOC), 90.0), [0.0, 90.0, 0.0], 0.0),
        ("xoay trong vai 80", LeftUpperArm, rq(d(LeftUpperArm), 80.0), [80.0, 0.0, 0.0], 10.0),
        ("xoay trong vai phai", RightUpperArm, rq(d(RightUpperArm), -80.0), [-80.0, 0.0, 0.0], 10.0),
        ("goi gap 90", LeftLowerLeg, rq(tg(&k, LeftLowerLeg, -TRUOC), 90.0), [0.0, 90.0, 0.0], 0.0),
        ("goi gap nguoc -10", LeftLowerLeg, rq(tg(&k, LeftLowerLeg, -TRUOC), -10.0), [0.0, -10.0, 0.0], 5.0),
        ("goi gap 140 bien", LeftLowerLeg, rq(tg(&k, LeftLowerLeg, -TRUOC), 140.0), [0.0, 140.0, 0.0], 0.0),
        ("hang gap 100", LeftUpperLeg, rq(tg(&k, LeftUpperLeg, TRUOC), 100.0), [0.0, 100.0, 0.0], 0.0),
        ("hang gap 130", LeftUpperLeg, rq(tg(&k, LeftUpperLeg, TRUOC), 130.0), [0.0, 130.0, 0.0], 10.0),
        ("hang dang 50", LeftUpperLeg, rq(vuong(&k, LeftUpperLeg, TRUOC), 50.0), [0.0, 0.0, 50.0], 5.0),
        ("hang phai dang 50", RightUpperLeg, rq(vuong(&k, RightUpperLeg, -TRUOC), 50.0), [0.0, 0.0, 50.0], 5.0),
        ("van than 40", Spine, rq(LEN, 40.0), [40.0, 0.0, 0.0], 10.0),
        ("cui dau 20", Head, rq(TRAI, 20.0), [0.0, 20.0, 0.0], 0.0),
        ("nghieng co 40", Neck, rq(tg(&k, Neck, TRAI), 40.0), [0.0, 0.0, 40.0], 5.0),
        // Trần gập mu 30° (quyết định 2026-12-11; trước là 20° với ca 30 → vượt 10).
        ("gap mu chan 40", LeftFoot, rq(tg(&k, LeftFoot, LEN), 40.0), [0.0, 40.0, 0.0], 10.0),
        ("gap co tay 60", LeftHand, rq(tg(&k, LeftHand, long_ban(&k, LeftHand, 1.0)), 60.0), [0.0, 60.0, 0.0], 0.0),
        ("gap co tay phai 90", RightHand, rq(tg(&k, RightHand, long_ban(&k, RightHand, -1.0)), 90.0), [0.0, 90.0, 0.0], 10.0),
        ("gap dot ngon 80", LeftIndexProximal, rq(tg(&k, LeftIndexProximal, long_ban(&k, LeftIndexProximal, 1.0)), 80.0), [0.0, 80.0, 0.0], 0.0),
        ("gap dot giua 110", LeftIndexIntermediate, rq(tg(&k, LeftIndexIntermediate, long_ban(&k, LeftIndexIntermediate, 1.0)), 110.0), [0.0, 110.0, 0.0], 10.0),
        ("khuyu gap 90 + xoan 30", LeftLowerArm, rq(tg(&k, LeftLowerArm, TRUOC), 90.0) * rq(d(LeftLowerArm), 30.0), [30.0, 90.0, 0.0], 0.0),
        ("khuyu gap 90 + xoan 100", LeftLowerArm, rq(tg(&k, LeftLowerArm, TRUOC), 90.0) * rq(d(LeftLowerArm), 100.0), [100.0, 90.0, 0.0], 20.0),
    ];
    assert!(ca.len() >= 30);
    // Ca ghép swing (gập 30 + dạng 40 theo véc-tơ xoay) · twist −20 trên cánh tay trái: trục dạng = TRUOC.
    let (g, a) = (tg(&k, LeftUpperArm, TRUOC), TRUOC);
    let w = q_tu_truc_goc_d(g * 30f64.to_radians() + a * 40f64.to_radians()) * rq(d(LeftUpperArm), -20.0);
    let mut ca = ca;
    ca.push(("vai ghep gap 30 dang 40 xoan -20", LeftUpperArm, w, [-20.0, 30.0, 40.0], 0.0));
    for (ten, t, w, goc_mong, vuot_mong) in ca {
        let (goc, vuot) = do_(&k, t, w);
        for c in 0..3 {
            assert!((goc[c] - goc_mong[c]).abs() <= 0.01, "{ten}: góc {goc:?} ≠ {goc_mong:?}");
        }
        assert!((vuot - vuot_mong).abs() <= 0.01, "{ten}: vượt {vuot} ≠ {vuot_mong}");
    }
}

#[test]
fn nghi_moi_goc_bang_0() {
    for hat in [0, 3] {
        let k = khung_gia(hat, true, &[]);
        for gh in bang_gioi_han() {
            let Some(i) = tuy(&k, gh.ten) else { continue };
            let g = goc_khop(&k, &gh, i, Q::IDENTITY);
            assert!(g.iter().all(|x| x.abs() <= 1e-12), "{:?}: {g:?}", gh.ten);
            assert_eq!(kiem_xuong(&k, &gh, i, Q::IDENTITY), 0.0);
        }
    }
}

/// xorshift → xoay ngẫu nhiên (trục đều, góc ≤ `max` độ).
struct Ngau(u64);
impl Ngau {
    fn so(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn q(&mut self, max: f64) -> Q {
        let v = V3::new(self.so() - 0.5, self.so() - 0.5, self.so() - 0.5) + V3::splat(1e-3);
        q_truc(v, (max * self.so()).to_radians())
    }
}

/// So hai quaternion như phép xoay (q ≡ −q): lệch thành phần lớn nhất.
fn lech_q(a: Q, b: Q) -> f64 {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    (a - b).length()
}

#[test]
fn kep_lap_lai_khong_doi_va_het_vuot() {
    let k = khung_gia(1, true, &[]);
    let mut r = Ngau(0xDEAD_BEEF);
    let (mut lan_kep, mut max_lap, mut max_sau) = (0usize, 0f64, 0f64);
    for gh in bang_gioi_han() {
        let Some(i) = tuy(&k, gh.ten) else { continue };
        for _ in 0..40 {
            let q = q_cb(&k, gh.ten, r.q(179.0));
            let q1 = kep_xuong(&k, &gh, i, q);
            let q2 = kep_xuong(&k, &gh, i, q1);
            max_lap = max_lap.max(lech_q(q1, q2));
            max_sau = max_sau.max(kiem_xuong(&k, &gh, i, q1));
            if kiem_xuong(&k, &gh, i, q) > 0.0 {
                lan_kep += 1;
                // Thành phần không vượt giữ nguyên.
                let (g0, g1) = (goc_khop(&k, &gh, i, q), goc_khop(&k, &gh, i, q1));
                let v0 = vuot_thanh_phan(&gh, g0);
                // Swing sau kẹp phải co về < 180° thì gập/dạng cùng co: chỉ so khi không phải co.
                let swing_kep = g0[1].clamp(gh.gap.0, gh.gap.1).hypot(g0[2].clamp(gh.dang.0, gh.dang.1));
                for c in 0..3 {
                    if v0[c] == 0.0 && (c == 0 || swing_kep < 179.0) {
                        assert!((g0[c] - g1[c]).abs() <= 1e-9, "{:?} thành phần {c}: {g0:?} → {g1:?}", gh.ten);
                    }
                }
            }
        }
    }
    println!("kẹp: {lan_kep} ca vượt; |kẹp(kẹp) − kẹp| max = {max_lap:e}; vượt sau kẹp max = {max_sau:e}°");
    assert!(lan_kep > 100);
    assert!(max_lap <= 1e-12, "kẹp lặp lại đổi {max_lap:e}");
    assert!(max_sau <= 1e-9, "sau kẹp còn vượt {max_sau:e}°");
}

#[test]
fn trong_gioi_han_kep_khong_doi() {
    let k = khung_gia(2, true, &[]);
    let mut r = Ngau(77);
    let mut so = 0;
    for gh in bang_gioi_han() {
        let Some(i) = tuy(&k, gh.ten) else { continue };
        for _ in 0..30 {
            let q = q_cb(&k, gh.ten, r.q(4.0));
            if kiem_xuong(&k, &gh, i, q) == 0.0 {
                so += 1;
                assert!(lech_q(kep_xuong(&k, &gh, i, q), q) <= 1e-12);
            }
        }
    }
    assert!(so > 1000, "chỉ {so} ca trong giới hạn");
}

#[test]
fn bat_bien_roll_10_hat() {
    let ds = [(LeftUpperArm, 100.0), (LeftLowerArm, 120.0), (LeftHand, 90.0), (RightUpperLeg, 80.0), (Neck, 60.0),
        (RightFoot, 60.0), (LeftThumbMetacarpal, 50.0), (RightIndexProximal, 90.0), (LeftShoulder, 40.0), (Spine, 50.0)];
    let mut r = Ngau(4242);
    let ws: Vec<Vec<Q>> = ds.iter().map(|(_, m)| (0..8).map(|_| r.q(*m)).collect()).collect();
    let mut chuan: Vec<[f64; 3]> = Vec::new();
    let mut max: f64 = 0.0;
    for hat in 0..10u64 {
        let k = khung_gia(hat, true, &[]);
        let mut n = 0;
        for ((t, _), w8) in ds.iter().zip(&ws) {
            for w in w8 {
                let (g, _) = do_(&k, *t, *w);
                if hat == 0 {
                    chuan.push(g);
                } else {
                    max = (0..3).map(|c| (g[c] - chuan[n][c]).abs()).fold(max, f64::max);
                }
                n += 1;
            }
        }
    }
    println!("bất biến roll: lệch góc max giữa 10 hạt = {max:e}°");
    assert!(max <= 1e-9);
}

#[test]
fn kiem_kep_ca_chuyen_dong() {
    let k = khung_gia(0, true, &[]);
    let mut cd = ChuyenDong::nghi(&k, 6, 30.0, "thu");
    let (i, j) = (bat(&k, LeftLowerArm).unwrap(), bat(&k, RightLowerLeg).unwrap());
    let g = tg(&k, LeftLowerArm, TRUOC);
    for f in [1, 4] {
        let o = cd.o(f, i);
        cd.xoay[o] = q_sang_f(q_cb(&k, LeftLowerArm, rq(g, 160.0)));
    }
    let o = cd.o(3, j);
    cd.xoay[o] = q_sang_f(q_cb(&k, RightLowerLeg, rq(tg(&k, RightLowerLeg, -TRUOC), -10.0)));
    let bang = bang_gioi_han();
    let v = kiem_chuyen_dong(&k, &cd, &bang);
    let tom: Vec<(usize, usize)> = v.iter().map(|x| (x.khung, x.xuong)).collect();
    assert_eq!(tom, vec![(1, i), (3, j), (4, i)]);
    assert!((v[0].do_vuot - 10.0).abs() < 1e-3 && (v[1].do_vuot - 5.0).abs() < 1e-3);
    kep_chuyen_dong(&k, &mut cd, &bang);
    // Ghi lại f32 ⇒ có thể còn nhiễu làm tròn ~1e-5°.
    let con = kiem_chuyen_dong(&k, &cd, &bang).iter().map(|x| x.do_vuot).fold(0.0, f64::max);
    println!("kẹp cả clip: vượt còn lại max = {con:e}°");
    assert!(con <= 1e-3);
}

#[test]
fn chi_so_ngoai_pham_vi_tra_loi_khong_panic() {
    let k = khung_gia(0, true, &[]);
    let gh = tra_gioi_han(LeftLowerArm).unwrap();
    let n = k.so_xuong();
    for i in [n, n + 1, 9999, usize::MAX] {
        assert!(matches!(thu_kiem_xuong(&k, &gh, i, Q::IDENTITY), Err(LoiDong::NgoaiTam(_))), "i = {i}");
        assert!(matches!(thu_kep_xuong(&k, &gh, i, Q::IDENTITY), Err(LoiDong::NgoaiTam(_))), "i = {i}");
        assert_eq!(kiem_xuong(&k, &gh, i, Q::IDENTITY), f64::INFINITY, "bản không Result báo vượt ∞");
        assert!(kep_xuong(&k, &gh, i, Q::IDENTITY).is_nan(), "bản không Result trả NaN, không số đẹp");
    }
    // Chỉ số hợp lệ: bản Result = bản thường.
    let i = bat(&k, LeftLowerArm).unwrap();
    let q = rq(TRAI, 70.0);
    assert_eq!(thu_kiem_xuong(&k, &gh, i, q), Ok(kiem_xuong(&k, &gh, i, q)));
    assert_eq!(thu_kep_xuong(&k, &gh, i, q), Ok(kep_xuong(&k, &gh, i, q)));
}

#[test]
fn xoan_ban_tay_90_do() {
    for t in [LeftHand, RightHand] {
        assert_eq!(tra_gioi_han(t).unwrap().xoan, (-90.0, 90.0), "{t:?}");
    }
}

/// `phan_ra`/`q_gap` và `PhanRa` dùng được qua cửa `kieu`.
#[test]
fn kieu_xuat_phan_ra_q_gap() {
    let k = khung_gia(0, false, &[]);
    let (a, b, c) = (bat(&k, LeftUpperArm).unwrap(), bat(&k, LeftLowerArm).unwrap(), bat(&k, LeftHand).unwrap());
    let p: PhanRa = phan_ra(&k, a, b, c, TRUOC).unwrap();
    let q1 = q_gap(&k, a, b, c, TRUOC, 1.0, 1.0).unwrap();
    assert_eq!(q1, q_gap_phan_ra(&p, 1.0, 1.0));
    let (x, y, z) = (dau_nghi(&k, a), dau_nghi(&k, b), dau_nghi(&k, c));
    assert_eq!(phan_ra_diem(x, y, z, TRUOC).unwrap(), p);
    assert_eq!(q_gap_diem(x, y, z, TRUOC, 1.0, 1.0).unwrap(), q1);
}
