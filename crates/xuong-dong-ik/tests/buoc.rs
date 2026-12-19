//! DONG-2.2: `noi_muot`, `quy_dao_buoc`, `ban_chan_tu_mui` so golden (`vang/dong/buoc.npz`, `chan.npz`, hệ glTF)
//! < 1e-9; vận tốc điểm tì trong pha chạm = vận tốc đất ± 1e-6 m/s; đầu vào hỏng → lỗi, không panic.

use xuong_dong::gia::khung_tu_nghi;
use xuong_dong_ik::buoc::{ban_chan_tu_mui_thuan, xoay_ngang};
use xuong_dong_ik::kieu::*;
use xuong_vang::kieu::Vang;

fn nap(ca: &str) -> Vang {
    xuong_vang::nap::nap("dong", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden vang/dong/{ca}.npz"))
}

fn lech(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

#[test]
fn vang_noi_muot() {
    let v = nap("buoc");
    let mut m: f64 = 0.0;
    for ca in 0..6 {
        let u = v.f64(&format!("vao.noi_muot.ca{ca}.u")).unwrap();
        let ku = v.f64(&format!("vao.noi_muot.ca{ca}.khoa_u")).unwrap();
        let kv = v.f64(&format!("vao.noi_muot.ca{ca}.khoa_v")).unwrap();
        let ra = v.f64(&format!("ra.noi_muot.ca{ca}.v")).unwrap();
        let r: Vec<f64> = u.iter().map(|&x| noi_muot(x, &ku, &kv)).collect();
        m = m.max(lech(&r, &ra));
    }
    println!("noi_muot: lệch max {m:e}");
    assert!(m < 1e-9);
}

/// Tham số của một ca golden: khoá thiếu → mặc định Python.
fn tham_so(v: &Vang, ca: &str) -> (f64, ThamSoBuoc) {
    let g = |k: &str, md: f64| v.f64(&format!("vao.quy_dao_buoc.{ca}.ts.{k}")).map(|x| x[0]).unwrap_or(md);
    let d = ThamSoBuoc::default();
    let ts = ThamSoBuoc {
        ti_le_cham: g("ti_le_cham", d.ti_le_cham),
        truoc: g("truoc", d.truoc),
        phang: g("phang", d.phang),
        dap_got: g("dap_got", d.dap_got),
        nhac: g("nhac", d.nhac),
        goc_nhon: g("goc_nhon", d.goc_nhon),
        goc_ngua: g("goc_ngua", d.goc_ngua),
        tha_ngon: g("tha_ngon", d.tha_ngon),
    };
    (g("sai_buoc", f64::NAN), ts)
}

#[test]
fn vang_quy_dao_buoc() {
    let v = nap("buoc");
    let mut m: f64 = 0.0;
    for ca in ["p_di_bo", "p_mac_dinh", "p_khac", "p_ngan"] {
        let (s, ts) = tham_so(&v, ca);
        let r = V3::from_slice(&v.f64(&format!("vao.quy_dao_buoc.{ca}.r_got")).unwrap());
        for (u, hau) in [("vao.u", ""), ("vao.u_ngoai", ".ngoai")] {
            let q = quy_dao_buoc(&v.f64(u).unwrap(), s, r, &ts);
            for (ten, x) in [("tien", &q.tien), ("ho", &q.ho), ("goc", &q.goc), ("bam", &q.bam)] {
                let l = lech(x, &v.f64(&format!("ra.quy_dao_buoc.{ca}{hau}.{ten}")).unwrap());
                assert!(l < 1e-9, "{ca}{hau}.{ten}: lệch {l:e}");
                m = m.max(l);
            }
        }
    }
    println!("quy_dao_buoc: 4 ca × (u, u_ngoài) × 4 đầu ra, lệch max {m:e}");
}

#[test]
fn vang_ban_chan_tu_mui() {
    let v = nap("chan");
    let mut m: f64 = 0.0;
    let mut m32: f64 = 0.0;
    for ca in ["h0_ngon", "h1_ngon", "h0_thieu"] {
        let g = |s: &str| format!("vao.{ca}.khung.{s}");
        let ten = v.chuoi(&g("ten")).unwrap();
        let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
        let a = v.f64(&g("nghi")).unwrap();
        let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
        let dai = v.f64(&g("dai")).unwrap();
        let vt = v.chuoi(&g("vrm_ten")).unwrap();
        let vx = v.i64(&g("vrm_xuong")).unwrap();
        let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
        let bk = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
        let tra = |t: TenVrm| tv.iter().find(|(x, _)| *x == t).map(|(_, i)| *i);
        for (ben, s) in [(Ben::Trai, "left"), (Ben::Phai, "right")] {
            let p = |io: &str, k: &str| v.f64(&format!("{io}.{ca}.{s}.ban_chan_tu_mui.{k}")).unwrap();
            let mui: Vec<V3> = p("vao", "mui").chunks(3).map(V3::from_slice).collect();
            let (gb, bam) = (p("vao", "goc_ban"), p("vao", "bam"));
            let r = ban_chan_tu_mui_thuan(&nghi, &dai, tra, ben, &mui, &gb, &bam).unwrap();
            let co: Vec<f64> = r.co_chan.iter().flat_map(|c| c.to_array()).collect();
            // Golden lưu ma trận hàng-cột (numpy) → so với chuyển vị (glam cột-chính).
            let mt = |d: &[M3]| -> Vec<f64> { d.iter().flat_map(|x| x.transpose().to_cols_array()).collect() };
            for (ten, x) in [("co_chan", co), ("D_ban", mt(&r.d_ban)), ("D_ngon", mt(&r.d_ngon))] {
                let l = lech(&x, &p("ra", ten));
                assert!(l < 1e-9, "{ca} {s} {ten}: lệch {l:e}");
                m = m.max(l);
            }
            let r32 = ban_chan_tu_mui(&bk, ben, &mui, &gb, &bam).unwrap();
            let co32: Vec<f64> = r32.co_chan.iter().flat_map(|c| c.to_array()).collect();
            m32 = m32.max(lech(&co32, &p("ra", "co_chan")));
        }
    }
    println!("ban_chan_tu_mui: thuần f64 lệch max {m:e}; qua khung f32 cổ chân lệch {m32:e} m");
    assert!(m32 <= 2e-5);
}

/// Vận tốc (m/s) điểm tì trong pha chạm = vận tốc đất −2·S/T (hệ máy chạy bộ) ± 1e-6: mũi trong [0, ti_le_cham),
/// gót trong [1 − dap_got, 1) (gót = mũi + D·r_got).
#[test]
fn van_toc_diem_ti_bang_van_toc_dat() {
    let r_got = V3::new(-0.0065, -0.015, -0.169);
    for (s, ts, chu_ky) in [
        (0.65, ThamSoBuoc::default(), 1.083),
        (0.75, ThamSoBuoc { ti_le_cham: 0.6, phang: 0.2, dap_got: 0.12, goc_ngua: 20.0, ..Default::default() }, 0.94),
        (0.4, ThamSoBuoc { ti_le_cham: 0.5, dap_got: 0.05, goc_ngua: 10.0, ..Default::default() }, 1.6),
    ] {
        let v_dat = -2.0 * s / chu_ky;
        let h = 1e-6;
        let mut m: f64 = 0.0;
        let diem_ti = |u: f64| -> f64 {
            let q = quy_dao_buoc(&[u], s, r_got, &ts);
            if u < ts.ti_le_cham { q.tien[0] } else { q.tien[0] + (xoay_ngang(q.goc[0]) * r_got).dot(TRUOC) }
        };
        let mau: Vec<f64> = (1..1000).map(|i| i as f64 / 1000.0).collect();
        for &u in &mau {
            let trong_cham = u > h && u < ts.ti_le_cham - h || u > 1.0 - ts.dap_got + h && u < 1.0 - h;
            if !trong_cham {
                continue;
            }
            let v = (diem_ti(u + h) - diem_ti(u - h)) / (2.0 * h) / chu_ky;
            m = m.max((v - v_dat).abs());
            let q = quy_dao_buoc(&[u], s, r_got, &ts);
            assert_eq!(q.ho[0], 0.0, "pha chạm: hở sàn 0");
        }
        println!("S = {s}: |v điểm tì − v đất| max = {m:e} m/s");
        assert!(m <= 1e-6, "lệch vận tốc {m:e}");
    }
}

#[test]
fn dau_vao_hong_khong_panic() {
    assert!(noi_muot(0.5, &[0.0], &[1.0]).is_nan());
    assert!(noi_muot(0.5, &[0.0, 1.0], &[1.0]).is_nan());
    assert!(noi_muot(f64::NAN, &[0.0, 1.0], &[0.0, 1.0]).is_nan());
    assert_eq!(noi_muot(-3.0, &[0.0, 1.0], &[2.0, 5.0]), 2.0);
    assert_eq!(noi_muot(7.0, &[0.0, 1.0], &[2.0, 5.0]), 5.0);
    let q = quy_dao_buoc(&[f64::NAN, -0.25, 1.75], 0.6, V3::new(0.0, -0.015, -0.17), &ThamSoBuoc::default());
    assert!(q.tien[0].is_nan() && q.goc[0].is_nan());
    assert!((q.tien[1] - q.tien[2]).abs() < 1e-12, "u lấy modulo 1");
    let k = xuong_dong::gia::khung_gia(0, true, &[]);
    let mui = vec![V3::ZERO; 3];
    assert!(matches!(ban_chan_tu_mui(&k, Ben::Trai, &mui, &[0.0; 2], &[1.0; 3]), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(ban_chan_tu_mui(&k, Ben::Trai, &mui, &[0.0, f64::NAN, 0.0], &[1.0; 3]), Err(LoiDong::ThamSoSai(_))));
    let k2 = xuong_dong::gia::khung_gia(0, true, &[TenVrm::LeftFoot, TenVrm::LeftToes]);
    assert!(matches!(ban_chan_tu_mui(&k2, Ben::Trai, &mui, &[0.0; 3], &[1.0; 3]), Err(LoiDong::ThieuXuong(_))));
    assert_eq!(ban_chan_tu_mui(&k, Ben::Phai, &[], &[], &[]).unwrap().co_chan.len(), 0);
}
