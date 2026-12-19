//! DONG-6.4: gán sang khung VRM — nguồn = đích → y nguyên (≤ 1e-9); nguồn T-pose (phóng 1,15×, roll khác) →
//! đích A-pose: hướng đoạn thế giới lệch ≤ 1° TB, ≤ 3° max; độ dài xương đích không đổi; gốc theo tỉ lệ cao hông.

use std::collections::BTreeMap;
use xuong_dong::gia::{chuyen_dong_nghi_gia, hang_khung_gia, khung_gia, khung_tu_hang, truc_phu_ngau_nhien};
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_nhap::kieu::*;

struct Ngau(u64);
impl Ngau {
    fn so(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

fn anh_xa_vrm(k: &BoKhung) -> BTreeMap<TenVrm, usize> {
    TenVrm::TAT_CA.iter().filter_map(|&t| k.vrm_xuong(t).map(|i| (t, i))).collect()
}

/// Clip ngẫu nhiên: mọi xương VRM lệch cục bộ ≤ ~30°, hông dời ≤ 10 cm (gốc `dat` không VRM đứng yên).
fn clip_ngau(k: &BoKhung, n: usize, r: &mut Ngau) -> ChuyenDong {
    let mut cd = chuyen_dong_nghi_gia(k, n, 30.0);
    let hip = k.vrm_xuong(TenVrm::Hips).unwrap();
    for f in 0..n {
        for &t in TenVrm::TAT_CA.iter() {
            let Some(b) = k.vrm_xuong(t) else { continue };
            let v = V3::new(r.so(), r.so(), r.so()) * 0.3;
            let o = cd.o(f, b);
            cd.xoay[o] = q_sang_f(Q::from_scaled_axis(v));
        }
        let o = cd.o(f, hip);
        cd.tinh_tien[o] = sang_f(V3::new(r.so(), r.so() * 0.5, r.so()) * 0.1);
    }
    cd
}

#[test]
fn nguon_bang_dich_y_nguyen() {
    let mut r = Ngau(7);
    for (hat, ngon) in [(0u64, true), (3, false)] {
        let k = khung_gia(hat, ngon, &[]);
        let cd = clip_ngau(&k, 20, &mut r);
        let ra = gan_vrm(&k, &cd, &anh_xa_vrm(&k), &k);
        let (mut mq, mut mt) = (0f64, 0f64);
        let l = |q: Q| glam::DVec4::from(q).abs().max_element();
        for f in 0..cd.so_khung {
            for b in 0..k.so_xuong() {
                let (a, c) = (q_sang_d(cd.xoay[cd.o(f, b)]), q_sang_d(ra.xoay[ra.o(f, b)]));
                mq = mq.max(l(a - c).min(l(a + c)));
                mt = mt.max((sang_d(cd.tinh_tien[cd.o(f, b)]) - sang_d(ra.tinh_tien[ra.o(f, b)])).length());
            }
        }
        println!("hạt {hat}: nguồn = đích: quaternion lệch max {mq:e}; tịnh tiến lệch max {mt:e} m");
        assert!(mq <= 1e-9 && mt <= 1e-9);
    }
}

/// Khung nguồn: như khung giả (dáng A) nhưng hai cánh tay quay quanh vai ra NGANG (dáng T), phóng 1,15×, roll khác.
fn khung_t(ngon: bool) -> BoKhung {
    let mut hang = hang_khung_gia(ngon, &[]);
    for (ben, x) in [(TenVrm::LeftUpperArm, 1.0), (TenVrm::RightUpperArm, -1.0)] {
        let i = hang.iter().position(|h| h.vrm == Some(ben)).unwrap();
        let (vai, khuyu) = (hang[i].dau, hang[i].duoi);
        let q = Q::from_rotation_arc((khuyu - vai).normalize(), V3::new(x, 0.0, 0.0));
        let la_tay = |t: TenVrm| t.ben() == ben.ben() && t != TenVrm::LeftEye && t != TenVrm::RightEye && {
            let k = (t as usize - 9) % 23;
            (1..=3).contains(&k) || k >= 8
        };
        let tay: Vec<usize> = (0..hang.len()).filter(|&j| hang[j].vrm.is_some_and(la_tay)).collect();
        for j in tay {
            hang[j].dau = vai + q * (hang[j].dau - vai);
            hang[j].duoi = vai + q * (hang[j].duoi - vai);
        }
    }
    for h in &mut hang {
        h.dau *= 1.15;
        h.duoi *= 1.15;
    }
    khung_tu_hang(&hang, &truc_phu_ngau_nhien(99, hang.len())).unwrap()
}

/// Đầu xương VRM gần nhất là tổ tiên (theo `cha_chuan`) có trong khung.
fn cha_vrm(k: &BoKhung, t: TenVrm) -> Option<usize> {
    let mut c = t.cha_chuan();
    while let Some(x) = c {
        if let Some(i) = k.vrm_xuong(x) {
            return Some(i);
        }
        c = x.cha_chuan();
    }
    None
}

#[test]
fn t_sang_a_huong_doan_va_goc() {
    let mut r = Ngau(2024);
    for ngon in [true, false] {
        let (kn, kd) = (khung_t(ngon), khung_gia(1, ngon, &[]));
        let cd = clip_ngau(&kn, 30, &mut r);
        let ra = gan_vrm(&kn, &cd, &anh_xa_vrm(&kn), &kd);
        let (mut tong, mut so, mut lon, mut dai_lech, mut goc_lech) = (0f64, 0usize, 0f64, 0f64, 0f64);
        let (hn, hd) = (kn.vrm_xuong(TenVrm::Hips).unwrap(), kd.vrm_xuong(TenVrm::Hips).unwrap());
        let ti_le = (kd.dau(hd).y / kn.dau(hn).y) as f64;
        for f in 0..cd.so_khung {
            let (wn, wd) = (the_gioi_d(&kn, &cd, f), the_gioi_d(&kd, &ra, f));
            let p = |w: &[M4], i: usize| w[i].w_axis.truncate();
            for &t in TenVrm::TAT_CA.iter() {
                let (Some(dn), Some(dd)) = (kn.vrm_xuong(t), kd.vrm_xuong(t)) else { continue };
                let (Some(cn), Some(cdd)) = (cha_vrm(&kn, t), cha_vrm(&kd, t)) else { continue };
                let g = (p(&wn, dn) - p(&wn, cn)).angle_between(p(&wd, dd) - p(&wd, cdd)).to_degrees();
                tong += g;
                so += 1;
                lon = lon.max(g);
                let l0 = (dau_nghi(&kd, dd) - dau_nghi(&kd, cdd)).length();
                dai_lech = dai_lech.max(((p(&wd, dd) - p(&wd, cdd)).length() - l0).abs());
            }
            let dn = p(&wn, hn) - dau_nghi(&kn, hn);
            goc_lech = goc_lech.max((p(&wd, hd) - dau_nghi(&kd, hd) - dn * ti_le).length());
        }
        println!("T(1,15×) → A, ngón {ngon}: hướng đoạn lệch TB {:.4}°, max {lon:.4}° ({so} đoạn·khung); độ dài lệch {dai_lech:.2e} m; hông lệch tỉ lệ {goc_lech:.2e} m (tỉ lệ {ti_le:.4})", tong / so as f64);
        assert!(tong / so as f64 <= 1.0 && lon <= 3.0 && dai_lech <= 1e-5 && goc_lech <= 1e-6);
        assert!((ti_le - 1.0 / 1.15).abs() < 1e-6);
    }
}

#[test]
fn dau_vao_lech_khong_panic() {
    let k = khung_gia(0, false, &[]);
    let cd = chuyen_dong_nghi_gia(&khung_gia(0, true, &[]), 3, 30.0);
    let ra = gan_vrm(&k, &cd, &anh_xa_vrm(&k), &k);
    let nghi = chuyen_dong_nghi_gia(&k, 3, 30.0);
    assert_eq!((ra.xoay, ra.tinh_tien), (nghi.xoay, nghi.tinh_tien), "cd lệch khung nguồn → clip nghỉ");
    let mut xa = anh_xa_vrm(&k);
    xa.insert(TenVrm::Head, 999);
    let cd = chuyen_dong_nghi_gia(&k, 2, 30.0);
    let ra = gan_vrm(&k, &cd, &xa, &k);
    assert_eq!(ra.so_khung, 2);
    let rong = gan_vrm(&k, &chuyen_dong_nghi_gia(&k, 0, 30.0), &BTreeMap::new(), &k);
    assert_eq!(rong.so_khung, 0);
}
