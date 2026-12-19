//! KIỂM ĐỘC LẬP DA-1.7 vòng 3 (k = 6). Tự đo: 17 tư thế chuẩn, >= 6 tư thế NGOÀI bộ (5 của người kiểm vòng 2,
//! 3 của `thu_cheo` tác giả dựng lại, 16 ngẫu nhiên tất định), `cat_k()` trả w bỏ, và ghi da cắt ra file cho
//! bản Python so (`--ignored`: `cargo test -p xuong-da --release --test kiem_da_1_7_v3 -- --ignored --nocapture`).

mod chung_cor;

use chung_cor::*;
use xuong_da::cat_k::{cat_k, cat_k_chi_tiet, K_MAC_DINH};
use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::khung::LopXuong;
use xuong_kieu::kieu::{DMat4, DQuat, DVec3};

type Bo = Vec<(String, Vec<Mat4>)>;

fn lbs_ca(a: &AntoniaPhu, d: &Da, bo: &Bo) -> Vec<Vec<Vec3>> {
    bo.iter().map(|(_, m)| {
        let mut r = vec![Vec3::ZERO; a.nv.dinh.len()];
        lbs_csr(d, m, &a.nv.dinh, &mut r);
        r
    }).collect()
}

/// (lớn nhất m, tên) của da `d` so với `goc` (LBS da không cắt) trên bộ `bo`.
fn do_lech(a: &AntoniaPhu, goc: &[Vec<Vec3>], d: &Da, bo: &Bo) -> (f32, String) {
    let mut tot = (0f32, String::new());
    for (p, (g, (t, _))) in lbs_ca(a, d, bo).iter().zip(goc.iter().zip(bo)) {
        let l = lech(p, g);
        if l > tot.0 {
            tot = (l, t.clone());
        }
    }
    tot
}

/// Áp lần lượt (xương, trục, độ) quanh đầu xương trong hệ thế giới; xương con theo xương cha.
fn tu_the(a: &AntoniaPhu, ten: &str, ops: &[(usize, DVec3, f64)]) -> (String, Vec<Mat4>) {
    let k = &a.nv.khung;
    let mut tg: Vec<DMat4> = k.xuong.iter().map(|x| x.nghi.as_dmat4()).collect();
    for &(s, ax, deg) in ops {
        let j = tg[s].w_axis.truncate();
        let bd = DMat4::from_translation(j) * DMat4::from_quat(DQuat::from_axis_angle(ax, deg.to_radians())) * DMat4::from_translation(-j);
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

fn ten_ops(a: &AntoniaPhu, ten: &str, o: &[(&str, DVec3, f64)]) -> (String, Vec<Mat4>) {
    let ops: Vec<(usize, DVec3, f64)> = o.iter().map(|(b, x, d)| (a.nv.khung.vi_tri(b).unwrap_or_else(|| panic!("xương {b}")), *x, *d)).collect();
    tu_the(a, ten, &ops)
}

fn bo_17(a: &AntoniaPhu) -> Bo {
    a.tu_the.iter().cloned().zip(a.ma_tran_da.iter().cloned()).collect()
}

/// 5 tư thế v2 + 3 tư thế `thu_cheo` của tác giả (dựng lại độc lập) + `n_ngau` tư thế ngẫu nhiên tất định.
fn ngoai(a: &AntoniaPhu, n_ngau: usize) -> Bo {
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    let mut b = vec![
        ten_ops(a, "mot_chan_xom", &[("thigh.R", x, -100.0), ("shin.R", x, 110.0), ("spine.001", x, 15.0)]),
        ten_ops(a, "nhun_vai_L_25", &[("shoulder.L", z, 25.0)]),
        ten_ops(a, "nhun_2_vai_hang_L", &[("shoulder.L", z, 20.0), ("shoulder.R", z, -20.0), ("thigh.L", z, 35.0)]),
        ten_ops(a, "tay_ra_xoay_than", &[("spine.001", y, 35.0), ("upper_arm.L", z, 80.0), ("forearm.L", x, -70.0), ("thigh.R", x, -50.0)]),
        ten_ops(a, "hang_ra_sau_gap_goi", &[("thigh.L", x, 40.0), ("shin.L", x, 100.0), ("spine.001", x, -20.0)]),
    ];
    // 3 tư thế của thu_cheo: 17 tư thế chuẩn với chân R về nghỉ (ma trận đơn vị)
    let k = &a.nv.khung;
    for t in ["ngoi_xom", "hang_90"] {
        let mut m = a.ma_tran_da[a.tu_the.iter().position(|q| q == t).unwrap()].clone();
        for (i, xs) in k.xuong.iter().enumerate() {
            if ["thigh.R", "shin.R", "foot.R", "toe.R"].iter().any(|p| xs.ten.starts_with(p)) {
                m[i] = Mat4::IDENTITY;
            }
        }
        b.push((format!("{t}_1_chan"), m));
    }
    // ngẫu nhiên: 5 xương chính, trục ngẫu nhiên, góc ±100°
    let chinh: Vec<usize> = (0..k.so_xuong()).filter(|&i| k.xuong[i].lop == LopXuong::Chinh).collect();
    let mut g = Ngau(20261210);
    for n in 0..n_ngau {
        let ops: Vec<(usize, DVec3, f64)> = (0..5)
            .map(|_| {
                let s = chinh[(g.f() * chinh.len() as f32) as usize % chinh.len()];
                let ax = DVec3::new(g.f() as f64 - 0.5, g.f() as f64 - 0.5, g.f() as f64 - 0.5).normalize_or(DVec3::X);
                (s, ax, (g.f() as f64 - 0.5) * 200.0)
            })
            .collect();
        b.push(tu_the(a, &format!("ngau{n:02}"), &ops));
    }
    b
}

/// (A) k = 6: 17 tư thế + từng tư thế ngoài: lệch luật/thường, w bỏ/dời/mất, cat_k() trả gì.
#[test]
#[ignore = "đo lại k = 6 trên 17 tư thế và tư thế ngoài (in số), chạy tay bằng --ignored"]
fn a_k6_do_lai() {
    let Some(a) = antonia_phu() else { return };
    let da = a.nv.da.as_ref().unwrap();
    assert_eq!((K_MAC_DINH, a.nv.khung.so_xuong()), (6, 174));
    let (d, tk) = cat_k_chi_tiet(da, &a.nv.khung, 6);
    let (d2, tk2) = cat_k(da, &a.nv.khung, 6);
    println!("A cat_k() trả w = {tk2:.6} ; chi_tiet bo {:.6} don {:.6} mat {:.6}; cat_k()==chi_tiet.da: {}", tk.bo_max, tk.don_max, tk.mat_max, d == d2);
    let (th, _) = da.cat_k(6);
    let b17 = bo_17(&a);
    let (l17, t17) = do_lech(&a, &lbs_ca(&a, da, &b17), &d, &b17);
    let (l17t, _) = do_lech(&a, &lbs_ca(&a, da, &b17), &th, &b17);
    println!("A 17 tư thế: LUẬT {:.3} mm ({t17}) | THƯỜNG {:.3} mm", l17 * 1e3, l17t * 1e3);
    let bn = ngoai(&a, 16);
    let goc = lbs_ca(&a, da, &bn);
    let (rl, rt) = (lbs_ca(&a, &d, &bn), lbs_ca(&a, &th, &bn));
    let (mut ml, mut mt) = (0f32, 0f32);
    for (j, (t, _)) in bn.iter().enumerate() {
        let (l, lt) = (lech(&rl[j], &goc[j]), lech(&rt[j], &goc[j]));
        println!("A ngoài {t}: LUẬT {:.3} | THƯỜNG {:.3} mm", l * 1e3, lt * 1e3);
        ml = ml.max(l);
        mt = mt.max(lt);
    }
    println!("A NGOÀI ({} tư thế) lớn nhất: LUẬT {:.3} mm | THƯỜNG {:.3} mm", bn.len(), ml * 1e3, mt * 1e3);
    assert!(ml <= 1e-3, "ngoài bộ 17 > 1 mm");
}

fn ghi_da(d: &Da, tep: &str) {
    let j = |v: Vec<String>| v.join(" ");
    let s = format!(
        "{}\n{}\n{}\n",
        j(d.con_tro.iter().map(|x| x.to_string()).collect()),
        j(d.xuong.iter().map(|x| x.to_string()).collect()),
        j(d.trong_so.iter().map(|x| format!("{x:e}")).collect())
    );
    std::fs::write(tep, s).unwrap();
}

/// (B) ghi da cắt k=6 của Rust trên `phu_antonia` (đường dẫn qua biến môi trường KIEM_RA) cho bản Python so.
#[test]
#[ignore = "ghi da cắt k = 6 ra KIEM_RA cho Python so, chạy tay bằng --ignored"]
fn b_ghi_da_cat() {
    let Some(a) = antonia_phu() else { return };
    let ra = std::env::var("KIEM_RA").expect("đặt KIEM_RA=<tệp>");
    let (d, _) = cat_k_chi_tiet(a.nv.da.as_ref().unwrap(), &a.nv.khung, 6);
    ghi_da(&d, &ra);
    println!("B đã ghi {ra}: {} đỉnh", d.so_dinh());
}
