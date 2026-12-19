//! KIỂM ĐỘC LẬP DA-2.2 (trọng số bộ ba), DA-2.3 (luật), DA-2.4 (xoắn). In dòng `KIEM ...`.

use super::chay::*;
use super::*;
use xuong_kieu::kieu::{tu_the_khung, ChuyenDong, TuThe, Vec3};
use xuong_phu::kieu::{BoBa, LuatPhu};
use xuong_phu::luat::{luat_khop_mac_dinh, luat_ngon_mac_dinh, luat_sua_mac_dinh, luat_xoan_mac_dinh};
use xuong_phu::trong_so::{bo_ba_thanh_da, da_bo_ba, mu, mui, noi_xuong, tong_theo_dinh, thay_cot};
use xuong_phu::xoan::{them_xoan, Xoan};
use xuong_phu::xoan_tinh::{goc_van_chuoi, nghi_mot, nuong_xoan, tinh_xoan};

const CA: [&str; 4] = ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"];

#[test]
fn t22_trong_so() {
    for ca in CA {
        let mut g = G::mo(ca);
        let csr = da_csr(&mut g, "ra.da_phu");
        let n = csr.so_dinh();
        let (d, x, w) = (g.i("ra.da.dinh"), g.i("ra.da.xuong"), g.f("ra.da.w"));
        let bb = BoBa { hang: d.iter().map(|&a| a as u32).collect(), cot: x.iter().map(|&a| a as u32).collect(), gt: w.clone() };
        let da = bo_ba_thanh_da(&bb, n, None);
        da.kiem(n, usize::MAX).unwrap();
        let (l, khac) = so_hang(&hang_da(&da), &hang_da(&csr), None);
        let b2 = da_bo_ba(&csr);
        let lw = lech(&b2.gt, &w);
        assert_eq!((&b2.hang, &b2.cot), (&bb.hang, &bb.cot), "{ca}: da_bo_ba(csr) ≠ bộ ba golden");
        let d4 = bo_ba_thanh_da(&bb, n, Some(4));
        let giam = (0..n).all(|i| d4.hang(i).1.windows(2).all(|p| p[0] >= p[1]));
        println!("KIEM DA-2.2 {ca}: da lech={l:e} khac_tap={khac} bo_ba lech={lw:e} |Σw-1|={:e}; k4 max={} |Σw-1|={:e}",
                 lech_tong(&da), d4.nhieu_nhat(), lech_tong(&d4));
        assert!(l <= 1e-7 && khac == 0 && lw == 0.0 && lech_tong(&da) <= 1e-5);
        assert!(d4.nhieu_nhat() <= 4 && lech_tong(&d4) <= 1e-5 && giam);
        assert_eq!(hang_da(&da), hang_da(&bo_ba_thanh_da(&bb, n, None)), "tất định");
    }
}

#[test]
fn t22_mu_mui_thay_cot() {
    // mu: Σ = 1, tối đa 2 nút ≠ 0, nội suy tuyến tính (Σ_j w_j·j/(n−1) = clamp(t)).
    for so_nut in 2..7usize {
        let t: Vec<f64> = (-5..=25).map(|i| i as f64 / 20.0).collect();
        let m = mu(&t, so_nut);
        for (x, h) in t.iter().zip(m.chunks(so_nut)) {
            let tong: f64 = h.iter().sum();
            let tt: f64 = h.iter().enumerate().map(|(j, w)| w * j as f64 / (so_nut - 1) as f64).sum();
            assert!((tong - 1.0).abs() < 1e-14 && (tt - x.clamp(0.0, 1.0)).abs() < 1e-14 && h.iter().filter(|&&w| w > 0.0).count() <= 2);
        }
    }
    // mui trên Antonia: nghi 4 múi trùng `*_sua1..4` / `*_khop1..4` của golden; Σw = 1; đỉnh nằm đúng hướng.
    let mut g = G::mo("phu_antonia");
    let (nv, kp) = (nv_goc(&mut g), khung(&mut g, "ra.khung_phu"));
    let mut ln = 0.0f32;
    let mut dem = 0;
    for (j, x) in kp.xuong.iter().enumerate() {
        let Some(duoi) = x.ten.strip_suffix("_sua1").or_else(|| x.ten.strip_suffix("_khop1")) else { continue };
        let idu = nv.khung.vi_tri(duoi).unwrap();
        let m = mui(&nv.khung, &nv.dinh, idu);
        for k in 0..4 {
            ln = ln.max((m.nghi[k] - kp.xuong[j + k].nghi).abs().to_cols_array().iter().fold(0.0, |a, b| a.max(*b)));
        }
        assert!(m.w.iter().all(|w| (w.iter().sum::<f64>() - 1.0).abs() < 1e-12 && w.iter().all(|&a| a >= 0.0)));
        let (o, tr) = (nv.khung.xuong[idu].nghi.as_dmat4(), nv.khung.xuong[idu].nghi.as_dmat4().y_axis.truncate());
        for (i, p) in nv.dinh.iter().enumerate().step_by(97) {
            let q = p.as_dvec3() - o.w_axis.truncate();
            let r = (q - tr * q.dot(tr)).length();
            assert!((r - m.r[i]).abs() < 1e-9);
        }
        let huong = [o.x_axis, o.z_axis, -o.x_axis, -o.z_axis].map(|h| h.truncate());
        for (k, h) in huong.iter().enumerate() {
            let p = vec![Vec3::new(0.0, 0.0, 0.0) + (o.w_axis.truncate() + *h * 0.05 + tr * 0.1).as_vec3()];
            let w = mui(&nv.khung, &p, idu).w[0];
            assert!(w[k] > 0.999, "{duoi}: đỉnh trên hướng {k} → w {w:?}");
        }
        dem += 1;
    }
    println!("KIEM DA-2.2 mui: {dem} khớp, nghi lech={ln:e}");
    assert!(dem == 8 && ln <= 1e-6);
    // thay_cot / tong_theo_dinh / noi_xuong.
    let bb = BoBa { hang: vec![0, 0, 1], cot: vec![5, 7, 5], gt: vec![0.6, 0.4, 1.0] };
    let r = thay_cot(&bb, 5, &[8, 9], &[0.25, 0.75, 1.0, 0.0]);
    assert_eq!(tong_theo_dinh(&r, &[8, 9], 3), vec![0.6, 1.0, 0.0]);
    assert!((r.gt.iter().sum::<f64>() - 2.0).abs() < 1e-15, "thay_cot bảo toàn tổng");
    let a = antonia();
    assert_eq!(&a.n1.khung.xuong[..54], &a.v0.khung.xuong[..], "noi_xuong giữ xương cũ");
    let loi = noi_xuong(&a.v0.khung, &["x".into()], &[0, 0], &[glam::Mat4::IDENTITY], &[0.1], xuong_kieu::kieu::LopXuong::Xoan);
    assert!(loi.is_err());
}

fn cap(ds: &[LuatPhu]) -> Vec<(String, Option<String>)> {
    ds.iter().map(|l| (l.tren.clone(), l.duoi.clone())).collect()
}

#[test]
fn t23_luat() {
    for ca in CA {
        let mut g = G::mo(ca);
        let k = khung(&mut g, "vao.khung");
        let s = g.mot("ra.phu_json");
        let px: Vec<_> = muc_json(&s, "xoan").into_iter().map(|(t, _, n, _)| { let d = (n != t).then_some(n); (t, d) }).collect();
        let pm = muc_json(&s, "sua");
        let pb: Vec<_> = pm.iter().filter(|m| !m.3.contains("\"kieu\"")).map(|m| (m.0.clone(), Some(m.2.clone()))).collect();
        let pc: Vec<_> = pm.iter().filter(|m| m.3.contains("\"kieu\"")).map(|m| (m.0.clone(), Some(m.2.clone()))).collect();
        assert_eq!(cap(&luat_xoan_mac_dinh(&k)), px, "{ca} xoắn");
        assert_eq!(cap(&luat_sua_mac_dinh(&k)), pb, "{ca} bản lề");
        let kc = cap(&luat_khop_mac_dinh(&k));
        assert!(pc.iter().all(|p| kc.contains(p)), "{ca} khớp cầu");
        println!("KIEM DA-2.3 {ca}: xoan {} ban_le {} khop_cau {} (py {})", px.len(), pb.len(), kc.len(), pc.len());
        if ca == "phu_antonia" {
            assert_eq!((px.len(), pb.len(), kc.len(), luat_ngon_mac_dinh(&k).len()), (8, 4, 4, 30));
            assert!(luat_xoan_mac_dinh(&k).iter().all(|l| l.loai == "xoan"));
            // Đổi tên mọi xương → luật vẫn trỏ đúng cùng chỉ số (không phụ thuộc tên xương riêng).
            let doi: Vec<_> = k.xuong.iter().enumerate().map(|(i, x)| xuong_kieu::kieu::Xuong { ten: format!("b{i}"), ..x.clone() }).collect();
            let k2 = BoKhung::moi(doi, k.ten_vrm.clone()).unwrap();
            let ix = |kk: &BoKhung, ds: Vec<LuatPhu>| -> Vec<(usize, Option<usize>)> {
                ds.iter().map(|l| (kk.vi_tri(&l.tren).unwrap(), l.duoi.as_ref().map(|d| kk.vi_tri(d).unwrap()))).collect()
            };
            for f in [luat_xoan_mac_dinh, luat_sua_mac_dinh, luat_khop_mac_dinh, luat_ngon_mac_dinh] {
                assert_eq!(ix(&k, f(&k)), ix(&k2, f(&k2)));
            }
            // Gương trái/phải: nửa trái và nửa phải cùng kiểu, chỉ đổi left ↔ right (theo tên VRM).
            let vrm = |kk: &BoKhung, ds: Vec<LuatPhu>| -> Vec<String> {
                ds.iter().map(|l| kk.vrm_cua(kk.vi_tri(&l.tren).unwrap()).unwrap().ten().to_string()).collect()
            };
            for f in [luat_xoan_mac_dinh, luat_sua_mac_dinh, luat_ngon_mac_dinh] {
                let v = vrm(&k, f(&k));
                let (t, p) = v.split_at(v.len() / 2);
                assert!(t.iter().zip(p).all(|(a, b)| a.replacen("left", "right", 1) == *b), "{v:?}");
            }
            // Thiếu rightLowerArm → bỏ luật xoắn LowerArm bên phải và bản lề phải, các luật khác giữ.
            let vt: Vec<_> = k.ten_vrm.iter().copied().filter(|(t, _)| t.ten() != "rightLowerArm").collect();
            let k3 = BoKhung::moi(k.xuong.clone(), vt).unwrap();
            assert_eq!((luat_xoan_mac_dinh(&k3).len(), luat_sua_mac_dinh(&k3).len()), (7, 3));
        }
    }
}

/// Phần Python-f32 (cùng đầu vào f32 như Rust) của da xoắn-riêng và khung xoắn.
#[test]
fn t24_xoan_da_khung() {
    let (a, mut g) = (antonia(), G::mo("phu_antonia"));
    let (nx, ghi) = (&a.n1, &a.g1);
    let n = nx.dinh.len();
    // (1) so với Python f32-đầu-vào (bản tách "sai số f32" khỏi "lỗi thuật toán"): mọi đỉnh.
    let mut r = G::rieng("f32chain.npz");
    let (h, c, w) = (r.i("x32_h"), r.i("x32_c"), r.f("x32_g"));
    let (l32, khac32) = so_hang(&hang_da(nx.da.as_ref().unwrap()), &hang_ba(&h, &c, &w, n), None);
    // (2) so với golden (Python f64) trên đỉnh chưa bị bản lề/khớp cầu chạm.
    let (d, x, gw) = (g.i("ra.da.dinh"), g.i("ra.da.xuong"), g.f("ra.da.w"));
    let gv = hang_ba(&d, &x, &gw, n);
    let chon: Vec<bool> = gv.iter().map(|h| h.keys().all(|&k| k < 78)).collect();
    let (l64, khac64) = so_hang(&hang_da(nx.da.as_ref().unwrap()), &gv, Some(&chon));
    // (3) khung + hệ số.
    let kp = khung(&mut g, "ra.khung_phu");
    let (mut ln, mut ld) = (0.0f32, 0.0f32);
    for (p, q) in nx.khung.xuong.iter().zip(&kp.xuong[..78]) {
        assert_eq!((&p.ten, p.cha, p.lop), (&q.ten, q.cha, q.lop));
        ln = ln.max((p.nghi - q.nghi).abs().to_cols_array().iter().fold(0.0, |m, v| m.max(*v)));
        ld = ld.max((p.dai - q.dai).abs());
    }
    let s = g.mot("ra.phu_json");
    let mut lh = 0.0f64;
    for (gi, m) in ghi.iter().zip(muc_json(&s, "xoan")) {
        let h = so_json(&m.3, "he_so");
        lh = gi.he_so.iter().zip(&h).fold(lh, |a, (p, q)| a.max((*p as f64 - q).abs()));
        assert_eq!((gi.tren.as_str(), gi.duoi.as_deref().unwrap_or(&gi.tren)), (m.0.as_str(), m.2.as_str()));
    }
    println!("KIEM DA-2.4 da: vs Python-f32 lech={l32:e} (khac_tap {khac32}); vs golden-f64 lech={l64:e} (khac {khac64}, \
              {} dinh); khung nghi={ln:e} dai={ld:e} he_so={lh:e}; |Σw-1|={:e}", chon.iter().filter(|&&b| b).count(), lech_tong(nx.da.as_ref().unwrap()));
    assert!(l32 <= 1e-7 && khac32 == 0 && khac64 == 0 && ln <= 1e-6 && ld <= 1e-6 && lh <= 1e-7);
    assert!(l64 <= 2e-6, "{l64:e}");
}

fn quay_y(t: f64) -> xuong_kieu::kieu::Quat {
    xuong_kieu::kieu::Quat::from_xyzw(0.0, (t / 2.0).sin() as f32, 0.0, (t / 2.0).cos() as f32)
}

#[test]
fn t24_goc_van() {
    let (a, mut g) = (antonia(), G::mo("phu_antonia"));
    let kp = khung(&mut g, "ra.khung_phu");
    let ds = g.ten_tu_the();
    let (cd, cg) = (chuyen_dong(&mut g, "vao", &ds), chuyen_dong(&mut g, "ra", &ds));
    let mut ra = ChuyenDong { xoay: vec![xuong_kieu::kieu::Quat::IDENTITY; cd.so_khung * 174], tinh_tien: vec![Vec3::ZERO; cd.so_khung * 174], so_xuong: 174, ..cd.clone() };
    for gi in &a.g1 {
        nuong_xoan(gi, &a.v0.khung, &kp, &cd, &mut ra);
    }
    let (mut lq, mut lt, mut c_tong) = (0.0f64, 0.0f64, 0);
    let nvp = NhanVat { khung: kp.clone(), ..a.v0.clone() };
    for f in 0..cd.so_khung {
        let (u, v): (Vec<_>, Vec<_>) = (54..78).map(|j| (ra.xoay[ra.o(f, j)], cg.xoay[cg.o(f, j)])).unzip();
        lq = lq.max(lech_q(&u, &v));
        let mut tg = TuThe::default();
        tu_the_khung(&nvp, &cg, f, &mut tg);
        let mut tt = tg.clone();
        (54..78).for_each(|j| tt.cuc_bo[j] = nghi_mot(&kp, j));
        a.g1.iter().for_each(|gi| tinh_xoan(gi, &kp, &mut tt).unwrap());
        let (p, q): (Vec<_>, Vec<_>) = (54..78).map(|j| (tt.cuc_bo[j].r, tg.cuc_bo[j].r)).unzip();
        lt = lt.max(lech_q(&p, &q));
        c_tong += 24;
    }
    println!("KIEM DA-2.4 goc van: nuong lech={lq:e} rad, tinh 1 khung lech={lt:e} rad ({} tu the, {c_tong} xuong-khung)", cd.so_khung);
    assert!(lq <= 1e-5 && lt <= 1e-5);
    // Unwrap: θ_f = 0,7·f (≈ 4,6 vòng), q lật dấu ngẫu nhiên từ khung 1 — chuỗi trả về phải bằng θ_f (liên tục).
    let q: Vec<_> = (0..42).map(|f| { let q = quay_y(0.7 * f as f64); if f % 3 == 1 { -q } else { q } }).collect();
    let gv = goc_van_chuoi(&q);
    let l = gv.iter().enumerate().map(|(f, &x)| (x as f64 - 0.7 * f as f64).abs()).fold(0.0, f64::max);
    // Ngược chiều và quanh π.
    let q2: Vec<_> = (0..30).map(|f| quay_y(3.0 - 0.45 * f as f64)).collect();
    let l2 = goc_van_chuoi(&q2).iter().enumerate().map(|(f, &x)| (x as f64 - (3.0 - 0.45 * f as f64)).abs()).fold(0.0, f64::max);
    println!("KIEM DA-2.4 unwrap: quay xuôi lech={l:e}, quay ngược lech={l2:e}");
    assert!(l <= 1e-4 && l2 <= 1e-4);
}

/// Xoắn trên nhân vật khác: Σw = 1 sau mọi bước, lưới nghỉ không đổi, k_toi_da=4, lỗi luật.
#[test]
fn t24_tinh_chat() {
    let a = antonia();
    assert_eq!(a.n1.dinh, a.v0.dinh);
    let k4 = chay_tu(&a.v0, Some(4));
    for (ten, nv) in [("xoan", &a.n1), ("ban_le", &a.n2), ("khop_cau", &a.n3), ("k4", &k4.n3)] {
        let da = nv.da.as_ref().unwrap();
        println!("KIEM DA-2.4 tinh chat {ten}: |Σw-1|={:e} k_max={}", lech_tong(da), da.nhieu_nhat());
        assert!(lech_tong(da) <= 1e-5);
        nv.kiem().unwrap();
    }
    assert!(k4.n3.da.as_ref().unwrap().nhieu_nhat() <= 4);
    let luat = luat_xoan_mac_dinh(&a.v0.khung);
    let mut hai = luat.clone();
    hai.push(luat[0].clone());
    assert!(them_xoan(&a.v0, &hai, 3, None).is_err(), "mỗi xương một luật");
    assert!(them_xoan(&a.n1, &luat, 3, None).is_err(), "đã có xoắn");
    assert!(Xoan::default().so_doan == 3);
}
