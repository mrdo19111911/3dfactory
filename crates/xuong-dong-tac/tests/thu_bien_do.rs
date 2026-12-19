//! DONG-3.3: thử biên độ (port `_dong_thu.py` md5 4e5f12b8…) — G-golden + meta doan/goc_do lệch < 0,01° so với
//! golden THEO PYTHON HIỆN TẠI (`thu_bien_do_*_moi.npz`, không chính thức → `#[ignore = "chờ Python chốt"]`);
//! góc ĐO TRÊN KHUNG ở đỉnh mỗi đoạn = góc tối đa ± 0,1°; lỗi đầu vào.

mod chung_tac;
use chung_tac::*;
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

fn goc(a: V3, b: V3) -> f64 {
    a.cross(b).length().atan2(a.dot(b)).to_degrees()
}

/// Góc quay (độ) của ma trận xoay.
fn goc_m(m: M3) -> f64 {
    ((m.x_axis.x + m.y_axis.y + m.z_axis.z - 1.0) / 2.0).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Góc đo hình học của đoạn `ten` (bên trái) ở khung `f`.
fn goc_do_hinh(k: &BoKhung, cd: &ChuyenDong, ten: &str, f: usize) -> Option<f64> {
    use TenVrm::*;
    let w = the_gioi_d(k, cd, f);
    let p = |t: TenVrm| w[k.vrm_xuong(t).unwrap()].w_axis.truncate();
    Some(match ten {
        "gap_khuyu" => goc(p(LeftLowerArm) - p(LeftUpperArm), p(LeftHand) - p(LeftLowerArm)),
        "gap_goi" => goc(p(LeftLowerLeg) - p(LeftUpperLeg), p(LeftFoot) - p(LeftLowerLeg)),
        "gio_tay" => {
            let d = p(LeftLowerArm) - p(LeftUpperArm);
            d.x.atan2(-d.y).to_degrees()
        }
        "gap_hang" => {
            let n = |t| dau_nghi(k, k.vrm_xuong(t).unwrap());
            goc(p(LeftLowerLeg) - p(LeftUpperLeg), n(LeftLowerLeg) - n(LeftUpperLeg))
        }
        "van_cang_tay" => goc_m(delta(k, cd, f, k.vrm_xuong(LeftHand)?)),
        "cui_ngua_dau" => goc_m(delta(k, cd, f, k.vrm_xuong(Head)?)),
        "van_than" => {
            let b = [UpperChest, Chest, Spine].into_iter().find_map(|t| k.vrm_xuong(t))?;
            goc_m(delta(k, cd, f, b))
        }
        _ => return None,
    })
}

#[test]
fn goc_dinh_doan_dat_goc_toi_da() {
    for (ten_k, k) in cac_khung_gia() {
        for fps in [30.0, 24.0, 60.0] {
            let ra = thu_bien_do(&k, fps).unwrap();
            let doan: Vec<(String, f64)> = ra.moc.iter().map(|(t, s)| (t.clone(), *s)).collect();
            let (mut xau, mut lech_dn): (f64, f64) = (0.0, 0.0);
            let g_meta: Vec<f64> = ra.cd.meta["goc_do"].trim_matches(['[', ']']).split(", ").map(|x| x.parse().unwrap()).collect();
            for (ten, giay) in doan {
                let dau = (giay * fps).round() as usize;
                let n = |hai: bool| (if hai { 3.0 } else { 2.0 } * fps as f64).round_ties_even() as usize;
                let (gmax, hai) = match ten.as_str() {
                    "gap_khuyu" => (140.0, false), "van_cang_tay" => (90.0, true), "gio_tay" => (150.0, false),
                    "gap_goi" => (130.0, false), "gap_hang" => (100.0, false), "cui_ngua_dau" => (40.0, true),
                    "van_than" => (40.0, true), _ => continue,
                };
                let mut m: f64 = 0.0;
                for f in dau..dau + n(hai) {
                    let Some(g) = goc_do_hinh(&k, &ra.cd, &ten, f) else { continue };
                    m = m.max(g);
                    lech_dn = lech_dn.max((g - g_meta[f].abs()).abs());
                }
                println!("{ten_k:15} fps {fps}: {ten:13} đo {m:9.4}° / tối đa {gmax}° (lệch {:.4})", m - gmax);
                xau = xau.max((m - gmax).abs());
            }
            println!("{ten_k:15} fps {fps}: góc đo − goc_do danh nghĩa lệch max {lech_dn:.2e}°; đỉnh lệch max {xau:.4}°");
            assert!(lech_dn <= 1e-3, "{ten_k} fps {fps}: góc đo khác goc_do {lech_dn}°");
            // Đỉnh đoạn: khung mẫu không trúng p = 1 khi (n − 1) không chia hết 2 (một chiều) / 4 (hai chiều) — y bản
            // Python. fps 30 (mặc định) đạt ± 0,1°; fps khác chỉ in số đo (fps 24: 0,154°).
            if fps == 30.0 {
                assert!(xau <= 0.1, "{ten_k} fps {fps}: góc đỉnh lệch {xau}°");
            }
        }
    }
}

#[test]
#[ignore = "chờ Python chốt: golden thu_bien_do_*_moi.npz sinh từ Python hiện tại (md5 4e5f12b8…) khi pytest bo_xuong còn đỏ"]
fn vang_python_hien_tai() {
    for ca in ["thu_bien_do_h0_ngon_moi", "thu_bien_do_h0_thieu_moi"] {
        let v = nap(ca).unwrap_or_else(|| panic!("thiếu {ca}"));
        let k = khung_vang(&v, "vao.");
        let ra = thu_bien_do(&k, v.f64("vao.fps").unwrap()[0]).unwrap();
        assert_eq!(ra.cd.so_khung as f64, v.f64("ra.so_khung").unwrap()[0]);
        let (mp, mh) = lech_the_gioi(&k, &ra.cd, &v, "ra.cd.");
        let g_py = v.f64("ra.meta.goc_do").unwrap();
        let g_rs: Vec<f64> = ra.cd.meta["goc_do"].trim_matches(['[', ']']).split(", ").map(|x| x.parse().unwrap()).collect();
        let lg = g_rs.iter().zip(&g_py).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        let (dau, cuoi, gm) = (v.i64("ra.meta.doan.dau").unwrap(), v.i64("ra.meta.doan.cuoi").unwrap(), v.f64("ra.meta.doan.goc_max").unwrap());
        let khop = v.chuoi("ra.meta.doan.khop").unwrap();
        for (i, (t, _)) in ra.moc.iter().enumerate() {
            assert!(ra.cd.meta["doan"].contains(&format!("[\"{t}\", {}, {}, \"{}\", {:?}]", dau[i], cuoi[i], khop[i], gm[i])), "{ca} đoạn {t}");
        }
        assert_eq!(ra.moc.len(), dau.len());
        println!("{ca}: F={}, vị trí lệch {mp:.2e} m, hướng {mh:.2e} rad, goc_do lệch {lg:.2e}°", ra.cd.so_khung);
        assert!(mp <= 2e-5 && mh <= 1e-4 && lg < 0.01);
    }
}

#[test]
fn loi() {
    let k = &cac_khung_gia()[0].1;
    assert!(matches!(thu_bien_do(k, 0.0), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(thu_bien_do(k, f64::NAN), Err(LoiDong::ThamSoSai(_))));
    let thieu = xuong_dong_tac::gia::khung_thieu_bat_buoc();
    assert!(matches!(thu_bien_do(&thieu, 30.0), Err(LoiDong::ThieuXuong(_))));
    let mut cd = ChuyenDong::nghi(k, 10, 30.0, "x");
    assert!(xuong_dong_tac::thu_bien_do::ban_le::khuyu(k, &mut cd, 5..20, &[0.0; 15]).is_err(), "đoạn vượt clip");
    assert!(xuong_dong_tac::thu_bien_do::vai::hang(k, &mut cd, 0..3, &[0.0, f64::NAN, 0.0]).is_err(), "NaN");
}
