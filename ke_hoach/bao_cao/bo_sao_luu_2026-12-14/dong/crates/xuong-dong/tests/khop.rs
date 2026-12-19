//! DONG-1.2: khớp bản lề vòng 2 (`phan_ra` + `q_gap`) — góc tuyệt đối đo trên hình SAU khi quay, độ mượt, bất biến
//! (phép cứng, roll trên khung giả 10 hạt), suy biến, so bản sinh thử / golden chính thức (chờ Python chốt).

use std::path::Path;
use xuong_dong::gia::khung_gia;
use xuong_dong::khop::*;
use xuong_dong::kieu::*;
use xuong_dong::xoay_tg::{fk_thuan, q_the_gioi_thuan, KhungD};
use xuong_vang::kieu::Vang;

const GAP: [f64; 4] = [0.0, 2.0, 5.0, 20.0];
const PHIA: [(f64, &str); 4] = [(0.0, "truoc"), (45.0, "cheo"), (90.0, "ngang"), (180.0, "nguoc")];
const LECH: [f64; 3] = [1.0, 0.5, 0.0];

fn r(d: f64) -> f64 {
    d.to_radians()
}
/// Hướng đoạn trên thử (chi buông xuống, nghiêng, gần ngang).
fn ds_u() -> [V3; 3] {
    [V3::new(0.0, -1.0, 0.0), V3::new(0.3, -0.9, 0.2).normalize(), V3::new(0.9, -0.3, -0.25).normalize()]
}
/// Ba điểm: đoạn dưới gập sẵn `g` (độ, âm = phía đối diện) theo phía `phia` (độ) đo từ `toi`⊥ về f = u × toi⊥.
fn ba_diem(u: V3, toi: V3, g: f64, phia: f64) -> (V3, V3, V3) {
    let tv = (toi - toi.dot(u) * u).normalize();
    let d = r(phia).cos() * tv + r(phia).sin() * u.cross(tv);
    let a = V3::new(0.1, 1.2, -0.05);
    let b = a + 0.3 * u;
    (a, b, b + 0.27 * (r(g).cos() * u + r(g).sin() * d))
}
/// Góc tuyệt đối (độ) đo TRỰC TIẾP trên hai đoạn sau khi quay đoạn dưới bằng q (quanh đầu giữa).
fn goc_thuc(q: Q, (a, b, c): (V3, V3, V3)) -> f64 {
    let (u, w) = ((b - a).normalize(), q * (c - b).normalize());
    u.cross(w).length().atan2(u.dot(w)).to_degrees()
}
/// Khoảng cách góc (rad) giữa hai phép quay, q ≡ −q, dạng atan2 (không nhạy √eps quanh 0 như acos).
fn goc_q(p: Q, q: Q) -> f64 {
    let d = p.conjugate() * q;
    2.0 * V3::new(d.x, d.y, d.z).length().atan2(d.w.abs())
}

#[test]
fn goc_tuyet_doi_dat_chinh_xac_16_to_hop() {
    println!("gập sẵn | phía   | sai góc lớn nhất (độ, lưới 0–150° bước 2,5°, u×3, toi ±TRUOC, lech 1/0,5/0)");
    let mut tong: f64 = 0.0;
    for g in GAP {
        for (phia, ten) in PHIA {
            let mut m: f64 = 0.0;
            for u in ds_u() {
                for toi in [TRUOC, -TRUOC] {
                    let p3 = ba_diem(u, toi, g, phia);
                    let pr = phan_ra_diem(p3.0, p3.1, p3.2, toi).unwrap();
                    for lech in LECH {
                        for i in 0..=60 {
                            let a = 2.5 * i as f64;
                            let q = q_gap_phan_ra(&pr, r(a), lech);
                            m = m.max((goc_thuc(q, p3) - a).abs());
                            // chiều gập: đoạn dưới sau khi quay không nằm phía ngược `toi` (φ ≥ 0).
                            let w = q * (p3.2 - p3.1).normalize();
                            assert!(w.dot(pr.v) >= -1e-12, "g={g} {ten} a={a}: ngược phía toi");
                        }
                    }
                }
            }
            println!("{g:>6}° | {ten:<6} | {m:.3e}");
            tong = tong.max(m);
        }
    }
    assert!(tong < 0.01, "sai góc {tong}°");
}

#[test]
fn qua_chi_thang_hai_phia_van_chinh_xac_va_muot() {
    // Quét gập sẵn −30…30° mọi phía: trục f, góc đạt, khoảng cách phép quay đầu ra giữa hai bước liền kề.
    // q_gap có điểm gãy dạng √ khi |cosα/cosλ| → 1 (φ = acos(·): g0 = α với λ0 ≈ g0, hoặc α = π − |λ|): ngoài
    // dải |cosα/cosλ| > 0,999 đo tốc độ (rad/°); mọi nơi đo LIÊN TỤC: bước nhảy lớn nhất phải giảm khi giảm bước (δ 0,1° → 0,025°).
    let (mut df, mut sai, mut toc) = (0.0f64, 0.0f64, 0.0f64);
    let (mut nhay, mut noi) = ([0.0f64; 2], String::new());
    for (phia, ten) in PHIA {
        for u in ds_u() {
            for toi in [TRUOC, -TRUOC] {
                for a in [0.0, 1.0, 30.0, 90.0, 150.0] {
                    for lech in LECH {
                        let tai = |g: f64| {
                            let p3 = ba_diem(u, toi, g, phia);
                            let pr = phan_ra_diem(p3.0, p3.1, p3.2, toi).unwrap();
                            let q = q_gap_phan_ra(&pr, r(a), lech);
                            let lam = lech * pr.lam0 * (r(a) / pr.g0.max(1e-12)).min(1.0);
                            (pr.f, q, goc_thuc(q, p3), (r(a).cos() / lam.cos()).abs() > 0.999)
                        };
                        for i in 0..2400 {
                            let g = -30.0 + 0.025 * i as f64;
                            let ((f0, q0, a0, b0), (f1, q1, ..), (_, q4, _, b4)) = (tai(g), tai(g + 0.025), tai(g + 0.1));
                            df = df.max((f1 - f0).length() / 0.025);
                            sai = sai.max((a0 - a).abs());
                            if !b0 && !b4 {
                                toc = toc.max(goc_q(q0, q4) / 0.1);
                            }
                            if goc_q(q0, q4) > nhay[0] {
                                noi = format!("g0 {g:.3}° {ten} α {a}° lech {lech}");
                            }
                            nhay = [nhay[0].max(goc_q(q0, q4)), nhay[1].max(goc_q(q0, q1))];
                        }
                    }
                }
            }
        }
    }
    println!("đạo hàm trục f: {df:.3e} /°; sai góc: {sai:.3e}°; tốc độ đổi phép quay ngoài điểm gãy: {toc:.4} rad/°");
    println!("bước nhảy lớn nhất: {:.4} rad (δ 0,1°), {:.4} rad (δ 0,025°), tại {noi}", nhay[0], nhay[1]);
    assert!(df <= 0.2 && sai < 0.01);
    assert!(toc <= 0.2, "phép quay đầu ra đổi {toc} rad/°");
    assert!(nhay[1] <= 0.6 * nhay[0], "giảm bước không giảm bước nhảy: {nhay:?}");
}

#[test]
fn bat_bien_phep_cung() {
    let rr = Q::from_axis_angle(V3::new(0.3, -0.7, 0.5).normalize(), 1.234);
    let t = V3::new(0.4, -2.0, 0.7);
    let (mut m, mut sat) = (0.0f64, 0.0f64);
    for (phia, _) in PHIA {
        for g in [0.0, 5.0, 20.0, 75.0, 140.0] {
            let (a, b, c) = ba_diem(ds_u()[1], TRUOC, g, phia);
            let p = phan_ra_diem(a, b, c, TRUOC).unwrap();
            let q2 = phan_ra_diem(rr * a + t, rr * b + t, rr * c + t, rr * TRUOC).unwrap();
            m = m.max((rr * p.f - q2.f).length()).max((rr * p.v - q2.v).length());
            let dphi = (p.phi0 - q2.phi0 + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            m = m.max((p.lam0 - q2.lam0).abs()).max(dphi.abs());
            m = m.max((p.g0.cos() - q2.g0.cos()).abs()); // g0 = acos như Python: nhạy √eps ở chi thẳng
            for a_do in [0.0, 30.0, 120.0] {
                let (x, y) = (q_gap_phan_ra(&p, r(a_do), 1.0), q_gap_phan_ra(&q2, r(a_do), 1.0));
                let lam = p.lam0 * (r(a_do) / p.g0.max(1e-12)).min(1.0);
                let d = goc_q(rr * x * rr.inverse(), y);
                // ô φ = acos(≈1) (ngang, α ≤ g0): nhạy √eps như cờ sat_bien của golden → ngưỡng 1e-7
                if (r(a_do).cos() / lam.cos()).abs() > 1.0 - 1e-9 { sat = sat.max(d) } else { m = m.max(d) }
            }
        }
    }
    println!("bất biến phép cứng: {m:.3e} (ô sát biên acos: {sat:.3e})");
    assert!(m <= 1e-12 && sat <= 1e-7, "{m} {sat}");
}

#[test]
fn bat_bien_roll_khung_gia_10_hat() {
    let mut chuan: Option<Vec<V3>> = None;
    let mut m: f64 = 0.0;
    let mut sai_goc: f64 = 0.0;
    for hat in 0..10 {
        let k = khung_gia(hat, true, &[]);
        let kd = KhungD::tu_khung(&k).truc_chuan();
        let mut huong_ra = Vec::new();
        for (tren, giua, duoi, toi) in [
            (TenVrm::LeftUpperArm, TenVrm::LeftLowerArm, TenVrm::LeftHand, TRUOC),
            (TenVrm::RightUpperArm, TenVrm::RightLowerArm, TenVrm::RightHand, TRUOC),
            (TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg, TenVrm::LeftFoot, -TRUOC),
            (TenVrm::RightUpperLeg, TenVrm::RightLowerLeg, TenVrm::RightFoot, -TRUOC),
        ] {
            let (t, g, d) = (bat(&k, tren).unwrap(), bat(&k, giua).unwrap(), bat(&k, duoi).unwrap());
            for a in [0.0, 8.0, 45.0, 120.0] {
                let q = q_gap(&k, t, g, d, toi, r(a), 1.0).unwrap();
                let mut xoay = vec![Q::IDENTITY; kd.nghi.len()];
                xoay[g] = q_the_gioi_thuan(kd.r0(g), q);
                let w = fk_thuan(&kd, &xoay, &vec![V3::ZERO; kd.nghi.len()]);
                let (pa, pb, pc) = (w[t].w_axis.truncate(), w[g].w_axis.truncate(), w[d].w_axis.truncate());
                sai_goc = sai_goc.max(((pb - pa).angle_between(pc - pb).to_degrees() - a).abs());
                huong_ra.push((pc - pb).normalize());
            }
        }
        match &chuan {
            None => chuan = Some(huong_ra),
            Some(c) => m = c.iter().zip(&huong_ra).fold(m, |s, (x, y)| s.max((*x - *y).length())),
        }
    }
    println!("roll 10 hạt: lệch hướng {m:.3e}; sai góc trên khung giả {sai_goc:.3e}°");
    assert!(m <= 1e-9 && sai_goc < 0.01);
}

#[test]
fn suy_bien_khong_panic() {
    let (a, b, c) = (V3::new(0.0, 1.0, 0.0), V3::new(0.0, 0.7, 0.0), V3::new(0.0, 0.4, 0.05));
    let ca = [(a, a, c, TRUOC), (a, a, a, TRUOC), (a, b, c, LEN), (a, b, c, V3::ZERO), (a, b, b, TRUOC)];
    for (i, (x, y, z, toi)) in ca.into_iter().enumerate() {
        let p = phan_ra_diem(x, y, z, toi);
        assert_eq!(p.is_err(), i < 4, "ca {i}: {p:?}");
        if let Ok(p) = p {
            let q = q_gap_phan_ra(&p, r(40.0), 1.0);
            assert!(q.is_finite() && (q.length() - 1.0).abs() < 1e-12);
        }
        assert!(goc_gap_diem(x, y, z).is_finite());
        assert!(quay_toi_goc_diem(x, y, z, TRAI, 0.5).is_finite());
        assert!(quay_toi_goc_diem(x, y, z, V3::ZERO, 0.5).is_finite());
        assert!(q_xoan_ve_diem(x, y, TRAI, Q::IDENTITY, toi).map_or(true, |q| q.is_finite()));
    }
    let k = khung_gia(0, true, &[]);
    let (tr, gi) = (bat(&k, TenVrm::LeftUpperArm).unwrap(), bat(&k, TenVrm::LeftLowerArm).unwrap());
    let (t, g0) = truc_ban_le(&k, tr, tr, gi, TRUOC); // xương "dài 0"
    assert!(t.is_finite() && g0.is_finite() && (t.length() - 1.0).abs() < 1e-9);
    assert!(q_xoan_ve(&k, tr, tr, TRAI, Q::IDENTITY, TRUOC).is_finite());
}

#[test]
fn ham_mot_truc_cu_bao_so() {
    // Chỉ BÁO (quyết định 2026-12-11 bỏ ngưỡng 0,5° cho hàm một trục): sai góc khi quay quanh f bằng quay_toi_goc.
    for g in GAP {
        let mut dong = format!("{g:>4}°");
        for (phia, ten) in PHIA {
            let (a, b, c) = ba_diem(ds_u()[0], TRUOC, g, phia);
            let f = phan_ra_diem(a, b, c, TRUOC).unwrap().f;
            let m = (0..=30).map(|i| 5.0 * i as f64).fold(0.0f64, |m, al| {
                let th = quay_toi_goc_diem(a, b, c, f, r(al));
                m.max((goc_thuc(Q::from_axis_angle(f, th), (a, b, c)) - al).abs())
            });
            dong += &format!(" | {ten} {m:.3}°");
            if phia == 0.0 || phia == 180.0 {
                assert!(m < 1e-6, "một trục trong mặt phẳng gập phải đúng: {m}");
            }
        }
        println!("một trục: {dong}");
    }
}

// ---------------- so bản sinh thử / golden ----------------
const THU: &str = r"C:\Users\Ryzen\AppData\Local\Temp\claude\s\622584946987\scratchpad\vang_thu\dong\khop_chot_sau.npz";

/// So mọi ca chuỗi tổng hợp của `v` với port Rust; trả (lệch thường, lệch ô sát biên).
fn so_vang(v: &Vang) -> (f64, f64) {
    let ff = |k: &str| v.f64(k).unwrap();
    let (ta, gi, du, toi, qt) = (ff("vao.dau_tren"), ff("vao.dau_giua"), ff("vao.dau_duoi"), ff("vao.toi"), ff("vao.q_tren"));
    let (goc, lech) = (ff("vao.goc_tuyet_doi"), ff("vao.lech"));
    let (rf, rv, rl, rp, rg) = (ff("ra.phan_ra.f"), ff("ra.phan_ra.v"), ff("ra.phan_ra.lam0"), ff("ra.phan_ra.phi0"), ff("ra.phan_ra.g0"));
    let (rgap, rq, rqs, rx, sb) = (ff("ra.goc_gap"), ff("ra.q_gap.q"), ff("ra.q_gap.sat_bien"), ff("ra.q_xoan_ve.q"), ff("ra.phan_ra.sat_bien"));
    let v3 = |a: &[f64], i: usize| V3::from_slice(&a[3 * i..3 * i + 3]);
    let q4 = |a: &[f64], i: usize| Q::from_slice(&a[4 * i..4 * i + 4]);
    let (nl, ng) = (lech.len(), goc.len());
    let (mut thuong, mut sat): (f64, f64) = (0.0, 0.0);
    for i in 0..rgap.len() {
        let (a, b, c, t) = (v3(&ta, i), v3(&gi, i), v3(&du, i), v3(&toi, i));
        let p = phan_ra_diem(a, b, c, t).unwrap();
        let mut l = (p.f - v3(&rf, i)).length().max((p.v - v3(&rv, i)).length());
        l = l.max((p.lam0 - rl[i]).abs()).max((p.phi0 - rp[i]).abs()).max((goc_gap_diem(a, b, c) - rgap[i]).abs());
        l = l.max(goc_q(q_xoan_ve_diem(a, b, p.f, q4(&qt, i), t).unwrap(), q4(&rx, i)));
        thuong = thuong.max(l);
        let lg = (p.g0 - rg[i]).abs();
        if sb[i] > 0.5 { sat = sat.max(lg) } else { thuong = thuong.max(lg) }
        for (j, &le) in lech.iter().enumerate() {
            for (k, &al) in goc.iter().enumerate() {
                let o = (i * nl + j) * ng + k;
                let d = goc_q(q_gap_phan_ra(&p, al, le), q4(&rq, o));
                if rqs[o] > 0.5 || sb[i] > 0.5 { sat = sat.max(d) } else { thuong = thuong.max(d) }
            }
        }
    }
    (thuong, sat)
}

#[test]
fn so_ban_sinh_thu_khong_chinh_thuc() {
    if !Path::new(THU).exists() {
        eprintln!("BỎ QUA: không có bản sinh thử {THU}");
        return;
    }
    let (t, s) = so_vang(&Vang::mo(Path::new(THU)).unwrap());
    println!("bản sinh thử (KHÔNG chính thức): lệch ô thường {t:.3e} rad, ô sát biên {s:.3e} rad");
    assert!(t < 1e-9 && s < 1e-7);
}

#[test]
#[ignore = "chờ Python chốt: golden chính thức vang/dong/khop_chot_sau.npz còn là API cũ (truc_ban_le), sinh lại khi pytest xanh"]
fn so_golden_chinh_thuc() {
    let v = xuong_vang::nap::nap("dong", "khop_chot_sau").unwrap().expect("thiếu golden");
    let (t, s) = so_vang(&v);
    println!("golden chính thức: lệch ô thường {t:.3e} rad, ô sát biên {s:.3e} rad");
    assert!(t < 1e-9 && s < 1e-7);
}
