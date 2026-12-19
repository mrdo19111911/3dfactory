//! KIỂM ĐỘC LẬP DONG-0.3 (file của người kiểm): khung giả so golden `khung_gia.npz` (5 ca), đối xứng, bỏ xương
//! (tự tính tổ tiên từ khung đủ), đổi hạt; clip giả của `xuong_dong_do::gia` + con lắc đo bằng FK lõi `xuong_kieu`.

use glam::Mat4;
use xuong_dong::gia::{con_lac_gia, goc_con_lac, hang_khung_gia, khung_gia};
use xuong_dong_do::gia::*;
use xuong_dong_do::kieu::*;
use xuong_kieu::kieu::the_gioi_chuyen_dong;

const CA: [&str; 5] = ["h0_ngon", "h1_ngon", "h0_khong", "h1_khong", "h0_thieu"];

fn p3(a: &[f64], i: usize) -> V3 {
    V3::new(a[3 * i], a[3 * i + 1], a[3 * i + 2])
}

#[test]
fn golden_5_ca() {
    let v = xuong_vang::nap::nap("dong", "khung_gia").unwrap().expect("PHẢI có vang/dong/khung_gia.npz");
    assert_eq!(v.truc(), "gltf");
    for ca in CA {
        let vao = |s: &str| format!("vao.{ca}.{s}");
        let ra = |s: &str| format!("ra.{ca}.{s}");
        let hat = v.i64(&vao("hat_giong")).unwrap()[0] as u64;
        let co_ngon = v.f64(&vao("co_ngon")).unwrap()[0] != 0.0;
        let bo_s = v.chuoi(&vao("bo")).unwrap().join(",");
        let bo: Vec<TenVrm> =
            bo_s.split(',').filter(|s| !s.is_empty()).map(|s| TenVrm::tu_ten(s).expect(s)).collect();
        let ten = v.chuoi(&ra("ten")).unwrap();
        let cha = v.i64(&ra("cha")).unwrap();
        let (dau, duoi, nghi) = (v.f64(&ra("dau")).unwrap(), v.f64(&ra("duoi")).unwrap(), v.f64(&ra("nghi")).unwrap());
        let vt = v.chuoi(&ra("vrm_ten")).unwrap();
        let vx = v.i64(&ra("vrm_xuong")).unwrap();
        assert_eq!(v.i64(&ra("so_xuong")).unwrap()[0] as usize, ten.len());
        let mong = match ca { "h0_thieu" => 53 - 30 - 4, _ if co_ngon => 53, _ => 23 };
        assert_eq!(ten.len(), mong, "{ca}: số xương Python");
        // f64 (trước ép f32)
        let h = hang_khung_gia(co_ngon, &bo);
        assert_eq!(h.len(), ten.len(), "{ca}");
        let mut e64: f64 = 0.0;
        for (i, x) in h.iter().enumerate() {
            assert_eq!(x.ten, ten[i], "{ca} {i}: tên");
            assert_eq!(x.cha.map_or(-1, |c| c as i64), cha[i], "{ca} {i}: cha");
            e64 = e64.max((x.dau - p3(&dau, i)).length()).max((x.duoi - p3(&duoi, i)).length());
            // hướng Y (cột 1) của nghỉ golden phải trùng hướng đầu→đuôi (roll khác nhau là được)
            let m = &nghi[16 * i..16 * i + 16];
            let y = V3::new(m[1], m[5], m[9]);
            assert!((y - (x.duoi - x.dau).normalize()).length() < 1e-9, "{ca} {i}: trục Y");
        }
        assert!(e64 < 1e-9, "{ca}: lệch đầu/đuôi f64 {e64:e}");
        // BoKhung f32, đủ 3 hạt
        for hat_r in [hat, hat + 1, 99] {
            let k = khung_gia(hat_r, co_ngon, &bo);
            assert_eq!(k.so_xuong(), ten.len());
            let mut e32: f64 = 0.0;
            for i in 0..ten.len() {
                assert_eq!((k.xuong[i].ten.as_str(), k.xuong[i].cha.map_or(-1, |c| c as i64)), (ten[i].as_str(), cha[i]));
                e32 = e32.max((k.dau(i).as_dvec3() - p3(&dau, i)).length());
                e32 = e32.max((k.duoi(i).as_dvec3() - p3(&duoi, i)).length());
            }
            assert!(e32 <= 1e-6, "{ca} hạt {hat_r}: lệch f32 {e32:e}");
            // tên VRM: cùng tập cặp (tên, chỉ số)
            let mut a: Vec<(String, i64)> = k.ten_vrm.iter().map(|(t, i)| (t.ten().to_string(), *i as i64)).collect();
            let mut b: Vec<(String, i64)> = vt.iter().cloned().zip(vx.iter().copied()).collect();
            a.sort();
            b.sort();
            assert_eq!(a, b, "{ca}: ten_vrm");
        }
    }
}

#[test]
fn doi_xung_va_doi_hat() {
    for co_ngon in [true, false] {
        let h = hang_khung_gia(co_ngon, &[]);
        // trục giữa nằm trên x = 0 (gốc `dat`, vrm None, cố tình nghiêng — như Python — nên loại ra)
        let lech_giua: f64 = h.iter().filter(|a| a.vrm.map_or(false, |v| v.ben().is_none()))
            .map(|a| a.dau.x.abs().max(a.duoi.x.abs())).fold(0.0, f64::max);
        assert!(lech_giua <= 1e-12);
        let mut lech2: f64 = 0.0;
        for a in h.iter().filter(|a| a.vrm.map_or(false, |v| v.ben().is_some())) {
            let b = h.iter().find(|b| b.vrm == Some(a.vrm.unwrap().doi_ben())).unwrap();
            lech2 = lech2.max((V3::new(-a.dau.x, a.dau.y, a.dau.z) - b.dau).length());
            lech2 = lech2.max((V3::new(-a.duoi.x, a.duoi.y, a.duoi.z) - b.duoi).length());
        }
        assert!(lech2 <= 1e-12, "đối xứng f64 {lech2:e}");
        let goc = khung_gia(0, co_ngon, &[]);
        for hat in [1u64, 2, 77, 12345, u64::MAX] {
            let k = khung_gia(hat, co_ngon, &[]);
            let mut khac = 0;
            for i in 0..k.so_xuong() {
                assert!((k.dau(i) - goc.dau(i)).length() <= 1e-7 && (k.duoi(i) - goc.duoi(i)).length() <= 1e-7);
                let m = k.xuong[i].nghi;
                let (x, y, z) = (m.x_axis.truncate(), m.y_axis.truncate(), m.z_axis.truncate());
                assert!((x.cross(y) - z).length() < 1e-5 && (y.length() - 1.0).abs() < 1e-5, "trực chuẩn phải");
                khac += ((z - goc.xuong[i].nghi.z_axis.truncate()).length() > 1e-3) as usize;
            }
            assert!(khac * 2 > k.so_xuong(), "hạt {hat}: roll phải đổi ({khac})");
        }
    }
}

/// Bỏ xương: cha mới = tổ tiên gần nhất còn lại, tính lại độc lập từ khung đủ (theo chỉ số), như Python.
#[test]
fn bo_xuong_noi_to_tien() {
    use TenVrm::*;
    let ds: [&[TenVrm]; 5] = [
        &[LeftToes, RightToes, LeftShoulder, RightShoulder, Neck],
        &[LeftFoot, LeftLowerLeg, Hips],
        &[Spine, Chest, UpperChest],
        &[LeftHand, RightIndexIntermediate, LeftThumbMetacarpal],
        &[Head, LeftUpperArm, LeftLowerArm, RightToes],
    ];
    for co_ngon in [true, false] {
        let du = khung_gia(0, co_ngon, &[]);
        for bo in ds {
            let k = khung_gia(3, co_ngon, bo);
            let bi_bo = |i: usize| du.vrm_cua(i).map_or(false, |t| bo.contains(&t));
            let giu: Vec<usize> = (0..du.so_xuong()).filter(|&i| !bi_bo(i)).collect();
            assert_eq!(k.so_xuong(), giu.len(), "{bo:?}");
            for (moi, &cu) in giu.iter().enumerate() {
                assert_eq!(k.xuong[moi].ten, du.xuong[cu].ten);
                let mut c = du.xuong[cu].cha;
                while let Some(ci) = c.filter(|&ci| bi_bo(ci)) {
                    c = du.xuong[ci].cha;
                }
                let mong = c.map(|ci| giu.iter().position(|&g| g == ci).unwrap());
                assert_eq!(k.xuong[moi].cha, mong, "{bo:?}: xương {}", du.xuong[cu].ten);
                assert!((k.dau(moi) - du.dau(cu)).length() <= 1e-7);
            }
        }
    }
}

fn fk(k: &BoKhung, cd: &ChuyenDong) -> Vec<Mat4> {
    cd.kiem(k).unwrap();
    let mut tg = Vec::new();
    the_gioi_chuyen_dong(k, cd, &mut tg);
    tg
}

/// Điểm `p` (thế giới lúc nghỉ) gắn cứng vào xương `i`, ở khung `f`.
fn diem(k: &BoKhung, tg: &[Mat4], cd: &ChuyenDong, f: usize, i: usize, p: V3) -> V3 {
    let cuc_bo = k.xuong[i].nghi.as_dmat4().inverse().transform_point3(p);
    tg[cd.o(f, i)].as_dmat4().transform_point3(cuc_bo)
}

/// Các điểm bàn chân lúc nghỉ: đầu/đuôi Foot, đuôi Foot hạ xuống sàn, đuôi Toes nếu có.
fn diem_chan(k: &BoKhung, ben: Ben) -> Vec<(usize, V3)> {
    let f = k.vrm_xuong(xuong_dong::tra_xuong::theo_ben(ben, TenVrm::LeftFoot)).unwrap();
    let mut v = vec![(f, k.dau(f).as_dvec3()), (f, k.duoi(f).as_dvec3()), (f, k.duoi(f).as_dvec3() * V3::new(1.0, 0.0, 1.0))];
    if let Some(t) = k.vrm_xuong(xuong_dong::tra_xuong::theo_ben(ben, TenVrm::LeftToes)) {
        v.push((f, k.duoi(t).as_dvec3()));
    }
    v
}

fn kiem_cham(r: &DongTacRa) {
    for c in &r.cham {
        assert!(c.tu <= c.den && c.den < r.cd.so_khung, "KhoangCham {c:?} ngoài [0, {})", r.cd.so_khung);
    }
}

#[test]
fn truot_30mm_va_chim_5mm() {
    for k in [khung_gia(0, true, &[]), khung_gia(4, false, &[TenVrm::LeftToes, TenVrm::RightToes])] {
        let n = 31;
        let r = ra_truot_gia(&k, n);
        kiem_cham(&r);
        let tg = fk(&k, &r.cd);
        let c = r.cham.iter().find(|c| c.ben == Ben::Trai).expect("chân trái có khoảng chạm");
        for (i, p) in diem_chan(&k, Ben::Trai) {
            let goc = diem(&k, &tg, &r.cd, c.tu, i, p);
            for f in c.tu..=c.den {
                let d = diem(&k, &tg, &r.cd, f, i, p) - goc;
                let mong = TRUOT_M * (f - c.tu) as f64 / (n - 1) as f64;
                assert!((d - TRUOC * mong).length() <= 1e-5, "khung {f}: dời {d:?}, mong {mong}");
            }
            let tong = (diem(&k, &tg, &r.cd, c.den, i, p) - goc).length();
            assert!((tong - 0.030).abs() <= 1e-5, "trượt cả khoảng {tong}");
        }
        for (i, p) in diem_chan(&k, Ben::Phai) {
            for f in 0..n {
                assert!((diem(&k, &tg, &r.cd, f, i, p) - p).length() <= 2e-6, "chân phải yên");
            }
        }
        let r = ra_chim_gia(&k, 12);
        kiem_cham(&r);
        let tg = fk(&k, &r.cd);
        for ben in [Ben::Trai, Ben::Phai] {
            for (i, p) in diem_chan(&k, ben) {
                for f in 0..12 {
                    let d = diem(&k, &tg, &r.cd, f, i, p) - p;
                    assert!((d - V3::new(0.0, -0.005, 0.0)).length() <= 1e-5, "chìm {d:?}");
                }
            }
        }
    }
}

#[test]
fn gai_dung_mot_khung() {
    let k = khung_gia(8, true, &[]);
    let n = 20;
    let r = ra_gai_gia(&k, n);
    kiem_cham(&r);
    let tg = fk(&k, &r.cd);
    let bat_thuong: Vec<usize> = (0..n)
        .filter(|&f| (0..k.so_xuong()).any(|i| (diem(&k, &tg, &r.cd, f, i, k.dau(i).as_dvec3()) - k.dau(i).as_dvec3()).length() > 1e-4))
        .collect();
    assert_eq!(bat_thuong, vec![n / 2], "đúng một khung bất thường");
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    let y = |f: usize| diem(&k, &tg, &r.cd, f, h, k.dau(h).as_dvec3()).y;
    let gt: Vec<f64> = (1..n - 1).map(|f| ((y(f + 1) - 2.0 * y(f) + y(f - 1)) * 900.0).abs()).collect();
    let max = gt.iter().cloned().fold(0.0, f64::max);
    assert!((max - 2.0 * GAI_M * 900.0).abs() < 1e-2, "gia tốc đỉnh {max}");
}

#[test]
fn doi_xung_lech_0_va_5mm() {
    let k = khung_gia(11, true, &[]);
    let n = 24;
    for (lech, mong) in [(0.0, 0.0), (LECH_DOI_XUNG_M, 0.005)] {
        let r = ra_doi_xung_gia(&k, n, lech);
        kiem_cham(&r);
        let tg = fk(&k, &r.cd);
        let mut lon: f64 = 0.0;
        for (t, i) in k.ten_vrm.iter().filter(|(t, _)| t.ben() == Some(Ben::Trai)) {
            let j = k.vrm_xuong(t.doi_ben()).unwrap();
            for f in 0..n {
                let a = diem(&k, &tg, &r.cd, f, *i, k.duoi(*i).as_dvec3());
                let b = diem(&k, &tg, &r.cd, f, j, k.duoi(j).as_dvec3());
                lon = lon.max((phan_chieu(a) - b).length());
            }
        }
        assert!((lon - mong).abs() <= 1e-5, "lệch {lech}: đo {lon}");
    }
}

#[test]
fn con_lac_giai_tich() {
    for (k, a, w) in [(khung_gia(2, true, &[]), 0.5, 1.0), (khung_gia(5, false, &[]), 0.9, 2.5)] {
        let i = k.vrm_xuong(TenVrm::RightLowerArm).unwrap();
        let cd = con_lac_gia(&k, i, a, w, 45, 30.0);
        let tg = fk(&k, &cd);
        let m0 = k.xuong[i].nghi.as_dmat4();
        let (y0, z0) = (m0.y_axis.truncate(), m0.z_axis.truncate());
        for f in 0..45 {
            let y = tg[cd.o(f, i)].as_dmat4().y_axis.truncate().normalize();
            let th = a * (std::f64::consts::TAU * w * f as f64 / 30.0).sin();
            assert!((goc_con_lac(a, w, f, 30.0) - th).abs() < 1e-12);
            assert!((y.dot(y0) - th.cos()).abs() < 1e-5 && (y.dot(z0) - th.sin()).abs() < 1e-5, "khung {f}");
            let con_chau = |mut j: usize| loop {
                match k.xuong[j].cha {
                    Some(c) if c == i => break true,
                    Some(c) => j = c,
                    None => break false,
                }
            };
            for j in (0..k.so_xuong()).filter(|&j| !con_chau(j)) {
                assert!((tg[cd.o(f, j)].w_axis.truncate() - k.dau(j)).length() < 2e-6, "xương {j} phải đứng yên");
            }
        }
    }
}
