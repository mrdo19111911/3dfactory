//! KIỂM ĐỘC LẬP DONG-7.4 (trọng tâm). Tự tính lại trọng tâm từ bảng công khai `TI_LE_KHOI` + đầu/đuôi
//! xương lấy THẲNG từ `BoKhung` (không qua `bang_nghi`/`khoi_doan`), rồi so với hàm của mục.

use std::collections::BTreeMap;
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::xoay_the_gioi;
use xuong_dong_do::kieu::*;
use xuong_dong_do::trong_tam::*;

type Bang = BTreeMap<TenVrm, (V3, V3)>;

/// Đầu/đuôi thế giới ở tư thế nghỉ, tự lấy: đầu = cột W của ma trận nghỉ, đuôi = đầu + cột Y · dai.
fn bang_cua_toi(k: &BoKhung) -> Bang {
    let mut b = Bang::new();
    for &(t, i) in &k.ten_vrm {
        let m = k.xuong[i].nghi;
        let d = sang_d(m.w_axis.truncate());
        b.insert(t, (d, d + sang_d(m.y_axis.truncate()) * k.xuong[i].dai as f64));
    }
    b
}

fn dau(b: &Bang, t: TenVrm) -> Option<V3> {
    b.get(&t).map(|x| x.0)
}
fn duoi(b: &Bang, t: TenVrm) -> Option<V3> {
    b.get(&t).map(|x| x.1)
}

/// Mốc (gần, xa) theo đúng mô tả trong doc của mục, viết lại độc lập.
fn moc(b: &Bang, goc: TenVrm) -> Option<(V3, V3)> {
    use TenVrm::*;
    let c7 = || dau(b, Neck).or(duoi(b, UpperChest)).or(dau(b, Head));
    let mui_uc = || dau(b, Chest).or(dau(b, UpperChest)).or(duoi(b, Spine));
    let phai = goc.ben() == Some(Ben::Phai);
    let p = |t: TenVrm| if phai { t.doi_ben() } else { t };
    Some(match goc {
        Head => (c7()?, duoi(b, Head)?),
        Chest => (mui_uc()?, c7()?),
        Spine => (dau(b, Spine)?, mui_uc()?),
        Hips => ((dau(b, LeftUpperLeg)? + dau(b, RightUpperLeg)?) * 0.5, dau(b, Spine)?),
        _ => {
            // Chi: chuẩn hoá về bên trái, `p` đổi lại sang bên thật.
            match p(goc) {
                LeftUpperArm => (dau(b, p(LeftUpperArm))?, dau(b, p(LeftLowerArm))?),
                LeftLowerArm => (dau(b, p(LeftLowerArm))?, dau(b, p(LeftHand))?),
                LeftHand => (dau(b, p(LeftHand))?, dau(b, p(LeftMiddleProximal)).or(duoi(b, p(LeftHand)))?),
                LeftUpperLeg => (dau(b, p(LeftUpperLeg))?, dau(b, p(LeftLowerLeg))?),
                LeftLowerLeg => (dau(b, p(LeftLowerLeg))?, dau(b, p(LeftFoot))?),
                LeftFoot => (dau(b, p(LeftFoot))?, duoi(b, p(LeftToes)).or(duoi(b, p(LeftFoot)))?),
                _ => return None,
            }
        }
    })
}

fn tt_cua_toi(b: &Bang) -> V3 {
    let (mut s, mut m) = (V3::ZERO, 0.0);
    for &(t, khoi, vt) in TI_LE_KHOI {
        if let Some((g, x)) = moc(b, t) {
            s += (g + (x - g) * vt) * khoi;
            m += khoi;
        }
    }
    s / m
}

fn nghi(k: &BoKhung) -> ChuyenDong {
    ChuyenDong::nghi(k, 1, 30.0, "nghi")
}

#[test]
fn k1_nghi_doi_xung_va_doc_lap() {
    for hat in [0u64, 1, 2, 7, 42, 12345] {
        for co_ngon in [false, true] {
            let k = khung_gia(hat, co_ngon, &[]);
            let c = trong_tam_nghi(&k);
            let c_fk = trong_tam(&k, &nghi(&k), 0);
            let toi = tt_cua_toi(&bang_cua_toi(&k));
            println!("hat {hat:5} ngon {co_ngon:5}: x={:+.3e} |muc-toi|={:.2e} |fk-nghi|={:.2e}",
                c.x, (c - toi).length(), (c_fk - c).length());
            assert!(c.x.abs() <= 1e-9 && c_fk.x.abs() <= 1e-9);
            assert!((c - toi).length() <= 1e-9, "lệch tự tính {}", (c - toi).length());
            assert!((c_fk - c).length() <= 1e-9);
        }
    }
    let tong: f64 = ti_le_chuan().iter().map(|x| x.1).sum();
    let tho: f64 = TI_LE_KHOI.iter().map(|x| x.1).sum();
    println!("tổng thô {tho:.6}, chuẩn hoá {tong:.15}");
    assert!((tong - 1.0).abs() < 1e-12);
    for &(_, m, v) in TI_LE_KHOI {
        assert!(m > 0.0 && m < 0.5 && (0.0..=1.0).contains(&v));
    }
}

#[test]
fn k2_phan_chieu_tay_trai_phai() {
    let k = khung_gia(5, true, &[]);
    for goc_do in [30.0f64, 50.0, 90.0, 140.0] {
        let q = Q::from_axis_angle(TRUOC, goc_do.to_radians());
        // Phản chiếu qua mặt x = 0: q(w,x,y,z) → (w,x,−y,−z).
        let qp = Q::from_xyzw(q.x, -q.y, -q.z, q.w);
        let (mut a, mut b) = (nghi(&k), nghi(&k));
        xoay_the_gioi(&k, &mut a, 0, k.vrm_xuong(TenVrm::LeftUpperArm).unwrap(), q);
        xoay_the_gioi(&k, &mut b, 0, k.vrm_xuong(TenVrm::RightUpperArm).unwrap(), qp);
        let (ca, cb) = (trong_tam(&k, &a, 0), trong_tam(&k, &b, 0));
        let sai = (ca - V3::new(-cb.x, cb.y, cb.z)).length();
        println!("giơ tay {goc_do}°: trái {ca:?} phải {cb:?} sai phản chiếu {sai:.2e}");
        // Tư thế bất đối xứng thật (|x| > 0,1 mm) và hai bên trái dấu (140°: tay vắt qua đầu ⇒ x đổi dấu).
        assert!(ca.x.abs() > 1e-4 && ca.x * cb.x < 0.0);
        assert!(sai <= 1e-6);
    }
}

#[test]
fn k3_doi_xoay_ca_nguoi() {
    let k = khung_gia(9, true, &[]);
    let goc = trong_tam(&k, &nghi(&k), 0);
    for (deg, v) in [(0.0f64, [0.5, 0.0, -0.3]), (37.0, [0.0, 0.0, 0.0]), (-120.0, [1.2, 0.05, 2.0]), (180.0, [-0.4, 0.0, 0.7])] {
        let mut cd = nghi(&k);
        let r = Q::from_axis_angle(LEN, deg.to_radians());
        xoay_the_gioi(&k, &mut cd, 0, 0, r);
        let o = cd.o(0, 0);
        cd.tinh_tien[o] = glam::Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        let dat0 = sang_d(k.dau(0));
        let mong = dat0 + r * (goc - dat0) + sang_d(cd.tinh_tien[o]);
        let sai = (trong_tam(&k, &cd, 0) - mong).length();
        println!("xoay y {deg}° + dời {v:?}: sai {sai:.2e} m");
        assert!(sai <= 1e-6);
    }
}

#[test]
fn k4_trong_bao_loi() {
    for (hat, co_ngon) in [(0, true), (3, false)] {
        let k = khung_gia(hat, co_ngon, &[]);
        let b = bang_cua_toi(&k);
        let c = trong_tam_nghi(&k);
        let dau_duoi: Vec<V3> = b.values().flat_map(|x| [x.0, x.1]).collect();
        let chi_dau: Vec<V3> = b.values().map(|x| x.0).collect();
        let mut s: u64 = 0x1234_5678_9ABC_DEF1 ^ hat;
        let mut rnd = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
        };
        let mut le_min = f64::INFINITY;
        let mut ngoai_chi_dau = 0;
        for i in 0..5000 {
            let d = if i < 3 { [V3::X, V3::Y, V3::Z][i] } else { V3::new(rnd(), rnd(), rnd()).normalize() };
            for dd in [d, -d] {
                let lon = dau_duoi.iter().map(|p| p.dot(dd)).fold(f64::MIN, f64::max);
                le_min = le_min.min(lon - c.dot(dd));
                if chi_dau.iter().map(|p| p.dot(dd)).fold(f64::MIN, f64::max) < c.dot(dd) {
                    ngoai_chi_dau += 1;
                }
            }
        }
        println!("hat {hat} ngon {co_ngon}: lề nhỏ nhất tới mặt bao lồi (đầu+đuôi) {:.1} mm; hướng bị chỉ-đầu loại: {ngoai_chi_dau}",
            le_min * 1000.0);
        assert!(le_min > 0.0);
        let cao = duoi(&b, TenVrm::Head).unwrap().y;
        println!("  trọng tâm y = {:.4} m = {:.2}% chiều cao {cao:.3} m", c.y, c.y / cao * 100.0);
        assert!((0.53..=0.58).contains(&(c.y / cao)));
    }
}

#[test]
fn k5_bo_xuong_tuy_chon() {
    use TenVrm::*;
    let goc = trong_tam_nghi(&khung_gia(0, true, &[]));
    let ca: Vec<(&str, bool, Vec<TenVrm>)> = vec![
        ("ngon", false, vec![]),
        ("LeftToes", true, vec![LeftToes]),
        ("Toes 2 ben", true, vec![LeftToes, RightToes]),
        ("LeftShoulder", true, vec![LeftShoulder]),
        ("Shoulder 2 ben", true, vec![LeftShoulder, RightShoulder]),
        ("Neck", true, vec![Neck]),
        ("UpperChest", true, vec![UpperChest]),
        ("Chest", true, vec![Chest]),
        ("Neck+UpperChest", true, vec![Neck, UpperChest]),
        ("Chest+UpperChest", true, vec![Chest, UpperChest]),
        ("Chest+UpperChest+Neck", true, vec![Chest, UpperChest, Neck]),
        ("tat ca tuy chon + ngon", false,
            vec![LeftToes, RightToes, LeftShoulder, RightShoulder, Neck, UpperChest, Chest]),
    ];
    for (ten, co_ngon, bo) in ca {
        let k = khung_gia(0, co_ngon, &bo);
        let b = bang_nghi(&k);
        let ds = khoi_doan(&b);
        let tong: f64 = ds.iter().map(|x| x.1).sum();
        let c = trong_tam_nghi(&k);
        let toi = tt_cua_toi(&bang_cua_toi(&k));
        println!("bỏ {ten:24}: {} đoạn, tổng {tong:.15}, dịch {:7.3} mm, x={:+.1e}, |muc-toi|={:.1e}",
            ds.len(), (c - goc).length() * 1000.0, c.x, (c - toi).length());
        assert_eq!(ds.len(), 16);
        assert!((tong - 1.0).abs() < 1e-12);
        assert!(c.x.abs() <= 1e-9);
        assert!((c - toi).length() <= 1e-9);
    }
}

#[test]
fn k6_thieu_xuong_bat_buoc() {
    use TenVrm::*;
    for bo in [vec![Spine], vec![Head], vec![Hips], vec![LeftHand], vec![LeftUpperLeg], vec![LeftFoot, RightFoot],
        vec![LeftUpperArm, LeftLowerArm, LeftHand]]
    {
        let r = std::panic::catch_unwind(|| {
            let k = khung_gia(0, true, &bo);
            let b = bang_nghi(&k);
            let ds = khoi_doan(&b);
            let tong: f64 = ds.iter().map(|x| x.1).sum();
            (ds.len(), tong, trong_tam_nghi(&k), trong_tam(&k, &nghi(&k), 0))
        });
        match &r {
            Ok((n, tong, c, cf)) => println!("bỏ {bo:?}: {n} đoạn, tổng {tong:.12}, tt {c:.4?} (fk {cf:.4?})"),
            Err(_) => println!("bỏ {bo:?}: PANIC"),
        }
        assert!(r.is_ok(), "panic khi bỏ {bo:?}");
        let (_, tong, c, _) = r.unwrap();
        assert!((tong - 1.0).abs() < 1e-12 && c.is_finite());
    }
}
