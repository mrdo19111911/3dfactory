//! KIỂM ĐỘC LẬP DA-1.7 vòng 2 (cắt k). Tự đo: 17 tư thế chuẩn k=4,5,6 (luật vs thường, w bỏ/mất, tất định) và
//! tư thế NGOÀI bộ 17 tự dựng. Chạy: `cargo test -p xuong-da --release --test kiem_da_1_7_v2 -- --ignored --nocapture`.

mod chung_cor;

use chung_cor::*;
use xuong_da::cat_k::cat_k_chi_tiet;
use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::kieu::{DMat4, DQuat, DVec3};

type Bo = Vec<(String, Vec<Mat4>)>;

fn lbs_ca(a: &AntoniaPhu, d: &Da, bo: &Bo) -> Vec<Vec<Vec3>> {
    bo.iter().map(|(_, m)| {
        let mut r = vec![Vec3::ZERO; a.nv.dinh.len()];
        lbs_csr(d, m, &a.nv.dinh, &mut r);
        r
    }).collect()
}

/// (lệch lớn nhất m, tên tư thế, số đỉnh > 1 mm) của da `d` so da gốc (không cắt).
fn do_lech(a: &AntoniaPhu, goc: &[Vec<Vec3>], d: &Da, bo: &Bo) -> (f32, String, usize) {
    let r = lbs_ca(a, d, bo);
    let mut tot = (0f32, String::new());
    for (p, (g, (t, _))) in r.iter().zip(goc.iter().zip(bo)) {
        let l = lech(p, g);
        if l > tot.0 {
            tot = (l, t.clone());
        }
    }
    let so = (0..a.nv.dinh.len()).filter(|&i| r.iter().zip(goc).any(|(p, g)| (p[i] - g[i]).length() > 1e-3)).count();
    (tot.0, tot.1, so)
}

/// Tư thế tự dựng: danh sách (tên xương, trục, độ) áp lần lượt trong hệ thế giới quanh đầu xương (cha trước con).
fn tu_the(a: &AntoniaPhu, ten: &str, ops: &[(&str, DVec3, f64)]) -> (String, Vec<Mat4>) {
    let k = &a.nv.khung;
    let mut tg: Vec<DMat4> = k.xuong.iter().map(|x| x.nghi.as_dmat4()).collect();
    for (b, ax, deg) in ops {
        let Some(s) = k.vi_tri(b) else { panic!("không có xương {b}") };
        let j = tg[s].w_axis.truncate();
        let bd = DMat4::from_translation(j) * DMat4::from_quat(DQuat::from_axis_angle(*ax, deg.to_radians())) * DMat4::from_translation(-j);
        let mut con = vec![false; k.so_xuong()];
        for i in 0..k.so_xuong() {
            con[i] = i == s || k.xuong[i].cha.is_some_and(|c| con[c]);
            if con[i] {
                tg[i] = bd * tg[i];
            }
        }
    }
    (ten.into(), gia::ma_tran_da_tu(k, &tg))
}

fn ngoai(a: &AntoniaPhu) -> Bo {
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    vec![
        tu_the(a, "mot_chan_xom", &[("thigh.R", x, -100.0), ("shin.R", x, 110.0), ("spine.001", x, 15.0)]),
        tu_the(a, "nhun_vai_L_25", &[("shoulder.L", z, 25.0)]),
        tu_the(a, "nhun_2_vai_hang_L", &[("shoulder.L", z, 20.0), ("shoulder.R", z, -20.0), ("thigh.L", z, 35.0)]),
        tu_the(a, "tay_ra_xoay_than", &[("spine.001", y, 35.0), ("upper_arm.L", z, 80.0), ("forearm.L", x, -70.0), ("thigh.R", x, -50.0)]),
        tu_the(a, "hang_ra_sau_gap_goi", &[("thigh.L", x, 40.0), ("shin.L", x, 100.0), ("spine.001", x, -20.0)]),
    ]
}

fn bo_17(a: &AntoniaPhu) -> Bo {
    a.tu_the.iter().cloned().zip(a.ma_tran_da.iter().cloned()).collect()
}

/// (1) 17 tư thế chuẩn, k = 4,5,6: lệch luật/thường, w bỏ, w mất, số đỉnh > 1 mm, tất định (2 lần trùng).
#[test]
#[ignore = "đo thăm dò 17 tư thế k = 4,5,6 (in số, nặng), chạy tay bằng --ignored"]
fn k_17_tu_the() {
    let Some(a) = antonia_phu() else { return };
    let da = a.nv.da.as_ref().unwrap();
    assert_eq!(a.nv.khung.so_xuong(), 174);
    let b = bo_17(&a);
    let goc = lbs_ca(&a, da, &b);
    for k in [4usize, 5, 6] {
        let (d, tk) = cat_k_chi_tiet(da, &a.nv.khung, k);
        let (d2, tk2) = cat_k_chi_tiet(da, &a.nv.khung, k);
        assert!(d == d2 && tk == tk2, "k={k} KHÔNG tất định");
        for i in 0..d.so_dinh() {
            let (xs, ws) = d.hang(i);
            let s: f64 = ws.iter().map(|&w| w as f64).sum();
            assert!(xs.len() <= k && (s - 1.0).abs() <= 1e-5 && ws.iter().all(|&w| w >= 0.0));
        }
        let (th, wt) = da.cat_k(k);
        let (l, t, n) = do_lech(&a, &goc, &d, &b);
        let (lt, tt, nt) = do_lech(&a, &goc, &th, &b);
        let (_, mat) = xuong_da::cat_k::cat_k(da, &a.nv.khung, k);
        println!("K17 k={k} LUAT {:.3} mm ({t}) #>1mm {n} w_bo {:.4} w_don {:.4} w_mat {:.4} cat_k.mat_max {mat} | THUONG {:.3} mm ({tt}) #>1mm {nt} w_cat {wt:.4}", l * 1e3, tk.bo_max, tk.don_max, tk.mat_max, lt * 1e3);
    }
}

/// (2) Tư thế NGOÀI bộ 17 tự dựng, k = 4,5 (và 6): luật vs thường, từng tư thế.
#[test]
#[ignore = "đo thăm dò tư thế ngoài bộ 17 (in số, nặng), chạy tay bằng --ignored"]
fn k_tu_the_ngoai() {
    let Some(a) = antonia_phu() else { return };
    let da = a.nv.da.as_ref().unwrap();
    let b = ngoai(&a);
    let goc = lbs_ca(&a, da, &b);
    for k in [4usize, 5, 6] {
        let (d, _) = cat_k_chi_tiet(da, &a.nv.khung, k);
        let (th, _) = da.cat_k(k);
        let (rl, rt) = (lbs_ca(&a, &d, &b), lbs_ca(&a, &th, &b));
        for (j, (t, _)) in b.iter().enumerate() {
            println!("NGOAI k={k} {t}: LUAT {:.3} mm | THUONG {:.3} mm", lech(&rl[j], &goc[j]) * 1e3, lech(&rt[j], &goc[j]) * 1e3);
        }
    }
}
