//! KIỂM ĐỘC LẬP DONG-8.1 (đổi cách đo bản lề). Test của người kiểm, không phải của tác giả.
//! A phạm vi; B khung giả trùng bit; C phá thử (i)–(viii).

mod chung_8_1;

use chung_8_1::*;
use xuong_dong::gia::{hang_khung_gia, khung_gia, khung_tu_hang, truc_phu_ngau_nhien, HangKhung};
use xuong_dong::gioi_han::ban_le::{truc_hinh_hoc, trong_so};
use xuong_dong::gioi_han::{
    goc_khop, goc_khop_voi, goc_the_gioi, kep_chuyen_dong_voi, kiem_chuyen_dong_voi, thu_kep_xuong_voi, thu_kiem_xuong_voi,
    truc_khop_d,
};
use xuong_dong::gioi_han_bang::la_ban_le;
use xuong_dong::kieu::*;

fn bit3(a: [f64; 3]) -> [u64; 3] {
    a.map(f64::to_bits)
}
fn bitq(q: Q) -> [u64; 4] {
    [q.x, q.y, q.z, q.w].map(f64::to_bits)
}

// ---------------------------------------------------------------- A. phạm vi
#[test]
fn a_pham_vi_chi_khuyu_goi_va_bang_giu_nguyen() {
    let ban_le: Vec<TenVrm> = TenVrm::TAT_CA.iter().copied().filter(|t| la_ban_le(*t)).collect();
    let mut co: Vec<&str> = ban_le.iter().map(|t| t.ten()).collect();
    co.sort();
    let mut mong = vec!["leftLowerArm", "leftLowerLeg", "rightLowerArm", "rightLowerLeg"];
    mong.sort();
    assert_eq!(co, mong, "la_ban_le chỉ gồm khuỷu + gối hai bên");
    // Bảng: các số ghi trong chú thích bảng + quyết định 2026-12-11 (không đổi trong đợt 8.1).
    let gh = |t| tra_gioi_han(t).unwrap();
    let (a, l) = (gh(TenVrm::LeftLowerArm), gh(TenVrm::LeftLowerLeg));
    assert_eq!((a.xoan, a.gap, a.dang), ((-80.0, 80.0), (-5.0, 150.0), (-5.0, 5.0)));
    assert_eq!((l.xoan, l.gap, l.dang), ((-20.0, 20.0), (-5.0, 140.0), (-5.0, 5.0)));
    assert_eq!(gh(TenVrm::LeftFoot).gap, (-50.0, 30.0), "gập mu cổ chân 30 (quyết định 12-11)");
    assert_eq!(gh(TenVrm::LeftHand).xoan, (-90.0, 90.0), "xoắn bàn tay ±90 (quyết định 12-11)");
    assert_eq!(gh(TenVrm::LeftUpperArm).gap, (-60.0, 170.0));
    assert_eq!(gh(TenVrm::LeftUpperLeg).gap, (-30.0, 120.0));
    // Bên phải = gương: xoắn đổi dấu, gập/dạng giữ.
    let (ar, lr) = (gh(TenVrm::RightLowerArm), gh(TenVrm::RightLowerLeg));
    assert_eq!((ar.xoan, ar.gap, ar.dang), ((-80.0, 80.0), (-5.0, 150.0), (-5.0, 5.0)));
    assert_eq!((lr.gap, lr.dang), ((-5.0, 140.0), (-5.0, 5.0)));
    assert_eq!(bang_gioi_han().len(), 55);
}

// ---------------------------------------------------------------- B. khung giả như cũ
#[test]
fn b_khung_gia_trung_bit_nhieu_hat() {
    let bang = bang_gioi_han();
    let mut so = 0usize;
    for hat in 200..230u64 {
        for ngon in [true, false] {
            let k = khung_gia(hat, ngon, &[]);
            let mut r = Ngau(0xABCDEF ^ hat * 104729 + ngon as u64);
            let mut cd = ChuyenDong::nghi(&k, 12, 30.0, "ngau");
            for (j, x) in cd.xoay.iter_mut().enumerate() {
                // trộn: một phần nghỉ, một phần nhỏ (≤ 40°), một phần lớn (≤ 180°)
                *x = q_sang_f(match j % 3 { 0 => Q::IDENTITY, 1 => r.q(0.7), _ => r.q(3.1) });
            }
            for gh in &bang {
                let Some(i) = k.vrm_xuong(gh.ten) else { continue };
                for _ in 0..12 {
                    let q = r.q(3.14);
                    assert_eq!(bit3(goc_khop(&k, gh, i, q)), bit3(goc_khop_voi(&k, gh, i, q, CU)), "{:?}", gh.ten);
                    assert_eq!(
                        thu_kiem_xuong(&k, gh, i, q).unwrap().to_bits(),
                        thu_kiem_xuong_voi(&k, gh, i, q, CU).unwrap().to_bits()
                    );
                    assert_eq!(bitq(thu_kep_xuong(&k, gh, i, q).unwrap()), bitq(thu_kep_xuong_voi(&k, gh, i, q, CU).unwrap()));
                    so += 1;
                }
            }
            let (m, c) = (kiem_chuyen_dong(&k, &cd, &bang), kiem_chuyen_dong_voi(&k, &cd, &bang, CU));
            assert_eq!(m.len(), c.len());
            assert!(m.iter().zip(&c).all(|(a, b)| (a.khung, a.xuong, a.do_vuot.to_bits()) == (b.khung, b.xuong, b.do_vuot.to_bits())));
            let (mut c1, mut c2) = (cd.clone(), cd.clone());
            kep_chuyen_dong(&k, &mut c1, &bang);
            kep_chuyen_dong_voi(&k, &mut c2, &bang, CU);
            assert!(c1.xoay.iter().zip(&c2.xoay).all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits)));
            so += 1;
        }
    }
    println!("B: {so} ca trùng bit (30 hạt × 2 ngón) — đo + kiểm + kẹp + clip");
}

// ---------------------------------------------------------------- khung dựng
fn la_con(hang: &[HangKhung], mut j: usize, cha: usize) -> bool {
    while let Some(c) = hang[j].cha {
        if c == cha {
            return true;
        }
        j = c;
    }
    false
}

/// Khung giả, ép khuỷu và gối TRÁI nghỉ gập `g0` độ quanh n nghiêng `nghieng` so với (u × tham chiếu); bên phải = gương.
/// `g0` > 0 là gập ĐÚNG chiều (khuỷu: về trước; gối: về sau); < 0 là duỗi quá.
fn khung_gap(hat: u64, g0_do: f64, nghieng_do: f64) -> BoKhung {
    let mut hang = hang_khung_gia(true, &[]);
    for (tren, duoi, huong) in [(TenVrm::LeftUpperArm, TenVrm::LeftLowerArm, TRUOC), (TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg, -TRUOC)] {
        let pos = |t| hang.iter().position(|h: &HangKhung| h.vrm == Some(t)).unwrap();
        let (ua, la) = (pos(tren), pos(duoi));
        let u = (hang[ua].duoi - hang[ua].dau).normalize();
        let n = q_truc(u, nghieng_do.to_radians()) * u.cross(huong).normalize();
        let khuyu = hang[la].dau;
        let w_cu = (hang[la].duoi - khuyu).normalize();
        let r = Q::from_rotation_arc(w_cu, q_truc(n, g0_do.to_radians()) * u);
        for j in 0..hang.len() {
            if j == la || la_con(&hang, j, la) {
                hang[j].dau = khuyu + r * (hang[j].dau - khuyu);
                hang[j].duoi = khuyu + r * (hang[j].duoi - khuyu);
            }
        }
    }
    for j in 0..hang.len() {
        if let Some(goc) = hang[j].ten.strip_suffix("_P") {
            let t = hang.iter().position(|h| h.ten == format!("{goc}_T")).unwrap();
            let g = |v: V3| V3::new(-v.x, v.y, v.z);
            (hang[j].dau, hang[j].duoi) = (g(hang[t].dau), g(hang[t].duoi));
        }
    }
    khung_tu_hang(&hang, &truc_phu_ngau_nhien(hat, hang.len())).unwrap()
}

// ---------------------------------------------------------------- C. phá thử
#[test]
fn c1_pha_thu_khung_gia_gap_san() {
    let mut so = 0;
    for hat in [11u64, 12, 13] {
        for (g0, ng) in [(34.0, 0.0), (34.0, 50.0), (34.0, -70.0), (20.0, 20.0), (60.0, 10.0), (90.0, 0.0), (-20.0, 0.0), (-30.0, 40.0)] {
            let k = khung_gap(hat, g0, ng);
            so += pha_thu(&k, &format!("gia h{hat} g0={g0} ng={ng}"));
            so += kep_thu(&k, &format!("gia h{hat} g0={g0} ng={ng}"), hat, 60);
        }
    }
    println!("C1: {so} ca phá thử + kẹp");
    assert!(so > 3000);
}

/// (v) quét g0 từng 0,5° (và 0,01° quanh ngưỡng): kết quả đo liên tục.
#[test]
fn c2_quet_g0_lien_tuc() {
    let u = V3::new(0.0, -1.0, 0.0);
    let (mut max_buoc, mut max_buoc_min, mut max_lech_dang) = (0.0f64, 0.0f64, 0.0f64);
    for nghieng in [0.0f64, 35.0, -60.0] {
        let n = q_truc(u, nghieng.to_radians()) * u.cross(TRUOC).normalize();
        let do_g0 = |g0: f64| -> (f64, f64) {
            let d = q_truc(n, g0.to_radians()) * u;
            let cu = truc_khop_d(d, TenVrm::LeftLowerArm);
            // một độ lệch thế giới cố định: quay 20° quanh n rồi bẻ ngang 7°
            let m = d.cross(n).normalize();
            let w = q_truc(n, 0.35) * q_truc(m, 0.12);
            match truc_hinh_hoc(&cu, u) {
                Some(td) => {
                    let g = goc_the_gioi(w, &td.truc);
                    (g[1] + td.bu_gap, g[2])
                }
                None => {
                    let g = goc_the_gioi(w, &cu);
                    (g[1], g[2])
                }
            }
        };
        let mut g = 0.5;
        let mut truoc = do_g0(0.0);
        while g <= 25.0 {
            let (a, b) = do_g0(g);
            max_buoc = max_buoc.max((a - truoc.0).abs()).max((b - truoc.1).abs());
            truoc = (a, b);
            g += 0.5;
        }
        let mut g = 0.0;
        let mut truoc = do_g0(0.0);
        while g <= 25.0 {
            g += 0.01;
            let (a, b) = do_g0(g);
            max_buoc_min = max_buoc_min.max((a - truoc.0).abs()).max((b - truoc.1).abs());
            truoc = (a, b);
        }
        for g0 in [15.0, 17.0, 25.0, 40.0] {
            max_lech_dang = max_lech_dang.max((do_g0(g0).1.abs() - 6.88).abs());
        }
    }
    println!("C2: bước đo max giữa hai g0 cách 0,5° = {max_buoc:.3}° (độ dốc lý thuyết ≤ ~3,3°/°); cách 0,01° = {max_buoc_min:.4}°; lệch dạng s=1 {max_lech_dang:.2e}");
    assert!(max_buoc <= 2.0, "bước 0,5° quá lớn: {max_buoc}");
    assert!(max_buoc_min <= 0.04, "bước 0,01° quá lớn (nhảy): {max_buoc_min}");
    assert!(max_lech_dang < 0.3, "dạng s=1 lệch xa 6,88: {max_lech_dang}");
}

/// Hệ quả của trộn (không phải lỗi mã, ghi số): vùng 5° < g0 < 15° đo gập thiếu (1−s)·g0 → duỗi/ gập vượt sát biên có thể lọt.
/// Khẳng định: không tệ hơn cách cũ (thiếu ≤ g0) và ≤ 6,5°.
#[test]
fn c3_vung_tron_do_thieu_khong_te_hon_cu() {
    let mut worst = (0.0f64, 0.0f64);
    let mut g0 = 5.0;
    while g0 <= 15.0 {
        let thieu = (1.0 - trong_so(g0)) * g0;
        if thieu > worst.0 {
            worst = (thieu, g0);
        }
        assert!(thieu <= g0 + 1e-12);
        g0 += 0.5;
    }
    println!("C3: vùng trộn: gập tuyệt đối đo THIẾU tối đa {:.2}° tại g0 = {:.1}° (cách cũ thiếu g0). Gập thật 150..{:.1}° vẫn qua.", worst.0, worst.1, 150.0 + worst.0);
    assert!(worst.0 <= 6.5);
}

/// (vi) khung nghỉ duỗi quá: đo nghỉ = −g0, bắt đúng; n bị đổi dấu nhưng kết quả nhất quán.
#[test]
fn c4_khung_nghi_duoi_qua() {
    let k = khung_gap(5, -20.0, 25.0);
    for bl in cac_ban_le(&k) {
        println!("C4 {:?}: g0 = {:+.3}", bl.t, bl.g0);
        assert!((bl.g0 + 20.0).abs() < 1e-3, "g0 phải là −20: {}", bl.g0);
        let o = goc_khop_voi(&k, &bl.gh, bl.i, Q::IDENTITY, MOI);
        assert!((o[1] - bl.g0).abs() < 1e-9 && o[2].abs() < 1e-9 && o[0].abs() < 1e-9, "{o:?}");
        assert!((vuot(&k, &bl, Q::IDENTITY) - 15.0).abs() < 1e-3, "nghỉ duỗi quá −20 → vượt 15");
        // gập thêm 40° đúng chiều → +20 tuyệt đối, trong giới hạn
        let q = ve(&k, &bl, q_truc(bl.n, 40f64.to_radians()));
        assert!((goc_khop_voi(&k, &bl.gh, bl.i, q, MOI)[1] - (40.0 + bl.g0)).abs() < 1e-9);
        assert!(vuot(&k, &bl, q) < 1e-6);
    }
}

/// (vii) thẳng hàng tuyệt đối, gấp ngược hoàn toàn, NaN: không panic, không NaN lọt.
#[test]
fn c5_suy_bien_va_nan() {
    for g0 in [0.0, 1e-9, 179.9999, 180.0] {
        let k = khung_gap(3, g0, 10.0);
        for bl in cac_ban_le(&k) {
            for a in [-30.0, 0.0, 45.0, 170.0] {
                let q = ve(&k, &bl, q_truc(bl.n, (a as f64).to_radians()));
                let g = goc_khop_voi(&k, &bl.gh, bl.i, q, MOI);
                assert!(g.iter().all(|x| x.is_finite()), "g0={g0}: {g:?}");
                let kq = thu_kep_xuong_voi(&k, &bl.gh, bl.i, q, MOI).unwrap();
                assert!(kq.is_finite());
            }
        }
        // g0 đúng = 0 (gập nghỉ 0): bản lề không xác định trong khung (bl rỗng) hoặc nhánh cũ
        println!("C5: g0 = {g0}: {} bản lề xác định", cac_ban_le(&k).len());
    }
    // thuần: u = d, u = −d, u hoặc d NaN
    let cu = truc_khop_d(V3::Y, TenVrm::LeftLowerArm);
    assert!(truc_hinh_hoc(&cu, V3::Y).is_none());
    let t = truc_hinh_hoc(&cu, -V3::Y);
    println!("C5: u = −d → {:?}", t.as_ref().map(|x| x.bu_gap));
    if let Some(t) = t {
        assert!(t.truc.gap.is_finite() && t.bu_gap.is_finite());
    }
    assert!(truc_hinh_hoc(&cu, V3::new(f64::NAN, 0.0, 0.0)).is_none());
    // NaN trong clip: kiem_chuyen_dong phải báo vượt ∞, kẹp không panic
    let k = khung_gap(4, 34.0, 0.0);
    let bang = bang_gioi_han();
    let i = k.vrm_xuong(TenVrm::LeftLowerArm).unwrap();
    let mut cd = ChuyenDong::nghi(&k, 5, 30.0, "nan");
    let o = cd.o(2, i);
    cd.xoay[o] = q_sang_f(Q::from_xyzw(f64::NAN, 0.0, 0.0, 1.0));
    let v = kiem_chuyen_dong_voi(&k, &cd, &bang, MOI);
    assert!(v.iter().any(|x| x.khung == 2 && x.xuong == i && x.do_vuot.is_infinite()), "NaN lọt: {v:?}");
    kep_chuyen_dong_voi(&k, &mut cd, &bang, MOI);
}

/// kiem_xuong đơn lẻ với NaN (hàm có từ trước 8.1, không do 8.1 gây ra; ghi nhận).
#[test]
fn c6_nan_kiem_xuong_don_le() {
    let k = khung_gap(4, 34.0, 0.0);
    let i = k.vrm_xuong(TenVrm::LeftLowerArm).unwrap();
    let gh = tra_gioi_han(TenVrm::LeftLowerArm).unwrap();
    let r = thu_kiem_xuong(&k, &gh, i, Q::from_xyzw(f64::NAN, 0.0, 0.0, 1.0)).unwrap();
    println!("C5: thu_kiem_xuong(q NaN) = {r} (0 = lọt)");
    assert!(!(r == 0.0), "thu_kiem_xuong để NaN lọt thành 'trong giới hạn' (vuot_thanh_phan dùng f64::max nuốt NaN)");
}

/// Hệ quả thực của vùng trộn trên khung có g0 = 6…14°: gập THẬT 155° (vượt 5°) bị đo thấp hơn; so với cách cũ.
#[test]
fn c7_vung_tron_lot_gap_that_155() {
    let mut lot_max = 0.0f64;
    for g0 in [6.0, 8.0, 10.0, 12.0, 14.0] {
        let k = khung_gap(9, g0, 0.0);
        for bl in cac_ban_le(&k) {
            let q = ve(&k, &bl, q_truc(bl.n, (155.0 - bl.g0).to_radians()));
            let (moi, cu) = (vuot(&k, &bl, q), thu_kiem_xuong_voi(&k, &bl.gh, bl.i, q, CU).unwrap());
            if bl.gh.gap.1 == 150.0 && bl.t == TenVrm::LeftLowerArm {
                println!("C7 g0={:.2}: gập thật 155 (vượt thật 5) → đo MỚI {moi:.2} | CŨ {cu:.2}", bl.g0);
            }
            if bl.gh.gap.1 == 150.0 {
                lot_max = lot_max.max(5.0 - moi);
                assert!(5.0 - moi <= bl.g0 + 1e-6, "lọt {} nhiều hơn g0 {}", 5.0 - moi, bl.g0);
            }
        }
    }
    println!("C7: thiếu tối đa {lot_max:.2}° trên vượt thật 5°");
}
