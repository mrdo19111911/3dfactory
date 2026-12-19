//! DA-2.2 — trọng số bộ ba: trùng golden ≤ 1e-6, Σw mỗi đỉnh = 1 ± 1e-5.
//! Chạy: `cargo test -p xuong-phu --test trong_so -- --nocapture` (in dòng `DO ...`).

mod chung_a;

use chung_a as c;
use xuong_kieu::kieu::{LopXuong, Mat4, Vec3};
use xuong_phu::kieu::BoBa;
use xuong_phu::trong_so::{bo_ba_thanh_da, da_bo_ba, mu, mui, noi_xuong, thay_cot, tong_theo_dinh, xuong_phu_con};

const CA: [&str; 4] = ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"];

#[test]
fn bo_ba_khu_hoi_golden() {
    for ca in CA {
        let v = c::nap(ca);
        let csr = c::da_csr(&v, "ra.da_phu");
        let n = csr.so_dinh();
        // CSR golden → bộ ba: trùng từng ô, đúng thứ tự (đỉnh, rồi giảm dần trong hàng).
        let bb = da_bo_ba(&csr);
        let dv: Vec<u32> = v.i64("ra.da.dinh").unwrap().iter().map(|&x| x as u32).collect();
        let xv: Vec<u32> = v.i64("ra.da.xuong").unwrap().iter().map(|&x| x as u32).collect();
        let wv = v.f64("ra.da.w").unwrap();
        assert_eq!(bb.hang, dv, "{ca}: hàng");
        assert_eq!(bb.cot, xv, "{ca}: cột");
        let lw = bb.gt.iter().zip(&wv).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        // Bộ ba golden → Da: trùng CSR golden.
        let gold = BoBa { hang: dv, cot: xv, gt: wv };
        let da = bo_ba_thanh_da(&gold, n, None);
        da.kiem(n, usize::MAX).unwrap();
        let (l, khac) = c::so_hang(&c::hang_da(&da), &c::hang_da(&csr), None);
        let tong = c::lech_tong(&da);
        // Cắt k = 4: mỗi hàng ≤ 4 ô, vẫn Σw = 1, giảm dần.
        let d4 = bo_ba_thanh_da(&gold, n, Some(4));
        let giam = (0..n).all(|i| d4.hang(i).1.windows(2).all(|w| w[0] >= w[1]));
        println!("DO trong_so {ca}: bo_ba lech={lw:e}; da lech={l:e} khac_tap={khac}; |Σw-1|={tong:e}; \
                  k4: max={} |Σw-1|={:e}", d4.nhieu_nhat(), c::lech_tong(&d4));
        assert!(lw == 0.0 && l <= 1e-6 && khac == 0 && tong <= 1e-5);
        assert!(d4.nhieu_nhat() <= 4 && c::lech_tong(&d4) <= 1e-5 && giam);
    }
}

#[test]
fn mui_va_ban_kinh_trung_golden() {
    let v = c::nap("phu_antonia");
    let nv = c::nv_goc(&v);
    let kp = c::khung(&v, "ra.khung_phu");
    let json = c::phu_json(&v);
    let ds = xuong_phu::luat::luat_xoan_mac_dinh(&nv.khung);
    let (nx, _) = xuong_phu::xoan::them_xoan(&nv, &ds, 3, None).unwrap();
    let bb = da_bo_ba(nx.da.as_ref().unwrap());
    let (mut ln, mut lr) = (0.0f64, 0.0f64);
    for m in c::muc_json(&json, "sua") {
        let (tren, duoi) = (&c::chuoi_json(&m, "tren")[0], &c::chuoi_json(&m, "duoi")[0]);
        let (it, idu) = (nx.khung.vi_tri(tren).unwrap(), nx.khung.vi_tri(duoi).unwrap());
        let mu4 = mui(&nx.khung, &nx.dinh, idu);
        assert!(mu4.w.iter().all(|w| (w.iter().sum::<f64>() - 1.0).abs() < 1e-12));
        let ten = c::mang_json(&m, "ten");
        for k in 0..4 {
            let g = kp.xuong[kp.vi_tri(&ten[k]).unwrap()].nghi;
            ln = ln.max((mu4.nghi[k] - g).abs().to_cols_array().iter().fold(0.0f32, |a, b| a.max(*b)) as f64);
        }
        if m.contains("\"kieu\"") {
            continue; // khớp cầu đo bán kính theo phần chia thân (nhóm B)
        }
        let ho = |i: usize| -> Vec<u32> {
            std::iter::once(i).chain(xuong_phu_con(&nx.khung, i, LopXuong::Xoan)).map(|x| x as u32).collect()
        };
        let n = nx.dinh.len();
        let (wt, wd) = (tong_theo_dinh(&bb, &ho(it), n), tong_theo_dinh(&bb, &ho(idu), n));
        let nh: Vec<f64> = wt.iter().zip(&wd).map(|(a, b)| a.min(*b)).collect();
        let bk = mu4.r.iter().zip(&nh).map(|(r, w)| r * w).sum::<f64>() / nh.iter().sum::<f64>();
        let g = c::so_json(&m, "ban_kinh")[0];
        lr = lr.max(((bk - g) / g).abs());
    }
    println!("DO trong_so mui: nghi lech={ln:e}; ban_kinh lech tuong doi={lr:e}");
    assert!(ln <= 1e-6 && lr <= 1e-6);
}

#[test]
fn mu_thay_cot_tong() {
    let m = mu(&[-0.5, 0.0, 0.25, 0.5, 1.0, 2.0], 3);
    let mong = [1., 0., 0., 1., 0., 0., 0.5, 0.5, 0., 0., 1., 0., 0., 0., 1., 0., 0., 1.];
    assert!(m.iter().zip(mong).all(|(a, b)| (a - b).abs() < 1e-15), "{m:?}");
    let bb = BoBa { hang: vec![0, 0, 1], cot: vec![5, 7, 5], gt: vec![0.6, 0.4, 1.0] };
    let he = [0.25, 0.75, 1.0, 0.0];
    let r = thay_cot(&bb, 5, &[8, 9], &he);
    assert_eq!((r.hang.clone(), r.cot.clone()), (vec![0, 0, 0, 1, 1], vec![7, 8, 9, 8, 9]));
    assert!(r.gt.iter().zip([0.4, 0.15, 0.45, 1.0, 0.0]).all(|(a, b)| (a - b).abs() < 1e-15));
    assert_eq!(tong_theo_dinh(&r, &[8, 9], 3), vec![0.6, 1.0, 0.0]);
    let da = bo_ba_thanh_da(&r, 3, None); // ô 0 bị bỏ, đỉnh 2 rỗng
    assert_eq!((da.con_tro.clone(), da.xuong.clone()), (vec![0, 3, 4, 4], vec![9, 7, 8, 8]));
}

#[test]
fn noi_xuong_cuoi_danh_sach() {
    let nv = xuong_phu::gia::ong_thu();
    let k = &nv.khung;
    let b = k.so_xuong();
    let ten = vec!["a".to_string(), "b".to_string()];
    let nghi = [Mat4::from_translation(Vec3::X), Mat4::IDENTITY];
    let k2 = noi_xuong(k, &ten, &[1, 1], &nghi, &[0.1, 0.2], LopXuong::Xoan).unwrap();
    assert_eq!(k2.so_xuong(), b + 2);
    assert_eq!(&k2.xuong[..b], &k.xuong[..]);
    assert_eq!((k2.xuong[b].cha, k2.xuong[b + 1].lop, k2.vi_tri("b")), (Some(1), LopXuong::Xoan, Some(b + 1)));
    assert_eq!(k2.ten_vrm, k.ten_vrm);
    assert_eq!(xuong_phu_con(&k2, 1, LopXuong::Xoan), vec![b, b + 1]);
    assert!(xuong_phu_con(&k2, 1, LopXuong::Sua).is_empty());
    assert!(noi_xuong(k, &ten, &[1], &nghi, &[0.1, 0.2], LopXuong::Xoan).is_err());
    assert!(noi_xuong(k, &["dui".to_string()], &[0], &nghi[..1], &[0.1], LopXuong::Xoan).is_err(), "tên trùng");
}
