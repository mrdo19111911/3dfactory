//! DONG-8.1: đo bản lề theo hình học (`TuyChonDo::HINH_HOC` = MẶC ĐỊNH từ 2026-12-12; `TuyChonDo::CU` để so).
//! (a) khung giả (10 hạt × có/không ngón, tư thế ngẫu nhiên): hàm mặc định (mới) TRÙNG BIT nhánh `CU`;
//! (b) khung tổng hợp khuỷu nghỉ gập 34° trên mặt phẳng nghiêng: quay thuần quanh n → gập tuyệt đối đúng, dạng ≈ 0;
//! (c) cờ mặc định = cũ; (d) trộn quanh ngưỡng g0 liên tục; kẹp nhất quán với đo.

use xuong_dong::gia::{hang_khung_gia, khung_gia, khung_tu_hang, truc_phu_ngau_nhien};
use xuong_dong::gioi_han::ban_le::{truc_hinh_hoc, G0_CAO_DO, G0_THAP_DO};
use xuong_dong::gioi_han::{
    goc_khop, goc_khop_voi, goc_the_gioi, kiem_chuyen_dong_voi, thu_kep_xuong_voi, thu_kiem_xuong_voi, truc_khop_d,
    CachDoBanLe, TuyChonDo,
};
use xuong_dong::kieu::*;
use xuong_dong::xoay_tg::q_the_gioi_thuan;

const MOI: TuyChonDo = TuyChonDo::HINH_HOC;
const CU: TuyChonDo = TuyChonDo::CU;

/// xorshift64 → [−1, 1).
struct Ngau(u64);
impl Ngau {
    fn so(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
    fn q(&mut self) -> Q {
        let v = V3::new(self.so(), self.so(), self.so());
        q_truc(if v.length() < 1e-3 { V3::X } else { v }, self.so() * std::f64::consts::PI)
    }
}

fn bit3(a: [f64; 3]) -> [u64; 3] {
    a.map(f64::to_bits)
}

#[test]
fn a_khung_gia_trung_bit() {
    let bang = bang_gioi_han();
    let mut so_ca = 0usize;
    for hat in 0..10u64 {
        for co_ngon in [true, false] {
            let k = khung_gia(hat, co_ngon, &[]);
            let mut r = Ngau(0x9E37_79B9 ^ (hat * 7919 + co_ngon as u64));
            let mut cd = ChuyenDong::nghi(&k, 20, 30.0, "ngau");
            for x in cd.xoay.iter_mut() {
                *x = q_sang_f(r.q());
            }
            for gh in &bang {
                let Some(i) = k.vrm_xuong(gh.ten) else { continue };
                for _ in 0..50 {
                    let q = r.q();
                    assert_eq!(bit3(goc_khop(&k, gh, i, q)), bit3(goc_khop_voi(&k, gh, i, q, CU)), "{:?}", gh.ten);
                    let (a, b) = (thu_kiem_xuong(&k, gh, i, q).unwrap(), thu_kiem_xuong_voi(&k, gh, i, q, CU).unwrap());
                    assert_eq!(a.to_bits(), b.to_bits());
                    let (a, b) = (thu_kep_xuong(&k, gh, i, q).unwrap(), thu_kep_xuong_voi(&k, gh, i, q, CU).unwrap());
                    assert_eq!([a.x, a.y, a.z, a.w].map(f64::to_bits), [b.x, b.y, b.z, b.w].map(f64::to_bits));
                    so_ca += 1;
                }
            }
            let (moi, cu) = (kiem_chuyen_dong(&k, &cd, &bang), kiem_chuyen_dong_voi(&k, &cd, &bang, CU));
            assert_eq!(cu.len(), moi.len());
            for (a, b) in cu.iter().zip(&moi) {
                assert_eq!((a.khung, a.xuong, a.do_vuot.to_bits()), (b.khung, b.xuong, b.do_vuot.to_bits()));
            }
            let (mut c1, mut c2) = (cd.clone(), cd.clone());
            kep_chuyen_dong(&k, &mut c1, &bang);
            xuong_dong::gioi_han::kep_chuyen_dong_voi(&k, &mut c2, &bang, CU);
            assert!(c1.xoay.iter().zip(&c2.xoay).all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits)));
        }
    }
    println!("trùng bit: {so_ca} ca (goc/kiem/kep) + 20 clip × 20 khung");
    assert!(so_ca > 30_000);
}

/// Khung giả, khuỷu TRÁI và PHẢI gập nghỉ `g0_do` quanh trục n nghiêng `nghieng_do` quanh cánh tay.
fn khung_khuyu_gap(hat: u64, g0_do: f64, nghieng_do: f64) -> BoKhung {
    let mut hang = hang_khung_gia(true, &[]);
    let (ua, la) = (bat_hang(&hang, TenVrm::LeftUpperArm), bat_hang(&hang, TenVrm::LeftLowerArm));
    let u = (hang[ua].duoi - hang[ua].dau).normalize();
    let n0 = u.cross(TRUOC).normalize();
    let n = q_truc(u, nghieng_do.to_radians()) * n0;
    let khuyu = hang[la].dau;
    let w_cu = (hang[la].duoi - khuyu).normalize();
    let w_moi = q_truc(n, g0_do.to_radians()) * u;
    let r = Q::from_rotation_arc(w_cu, w_moi);
    for j in 0..hang.len() {
        if j == la || la_con(&hang, j, la) {
            hang[j].dau = khuyu + r * (hang[j].dau - khuyu);
            hang[j].duoi = khuyu + r * (hang[j].duoi - khuyu);
        }
    }
    // Bên phải = gương x của bên trái.
    for j in 0..hang.len() {
        if let Some(goc) = hang[j].ten.strip_suffix("_P") {
            let ten_t = format!("{goc}_T");
            let t = hang.iter().position(|h| h.ten == ten_t).unwrap();
            let g = |v: V3| V3::new(-v.x, v.y, v.z);
            (hang[j].dau, hang[j].duoi) = (g(hang[t].dau), g(hang[t].duoi));
        }
    }
    khung_tu_hang(&hang, &truc_phu_ngau_nhien(hat, hang.len())).unwrap()
}

fn bat_hang(hang: &[xuong_dong::gia::HangKhung], t: TenVrm) -> usize {
    hang.iter().position(|h| h.vrm == Some(t)).unwrap()
}

fn la_con(hang: &[xuong_dong::gia::HangKhung], mut j: usize, cha: usize) -> bool {
    while let Some(c) = hang[j].cha {
        if c == cha {
            return true;
        }
        j = c;
    }
    false
}

#[test]
fn b_khuyu_gap_san_mat_nghieng() {
    for hat in [0u64, 3, 7] {
        let k = khung_khuyu_gap(hat, 34.0, 50.0);
        for t in [TenVrm::LeftLowerArm, TenVrm::RightLowerArm] {
            let (i, c) = (bat(&k, t).unwrap(), bat(&k, theo_ben(t.ben().unwrap(), TenVrm::LeftUpperArm)).unwrap());
            let gh = tra_gioi_han(t).unwrap();
            let (u, d) = (xoay_nghi(&k, c).y_axis.normalize(), xoay_nghi(&k, i).y_axis.normalize());
            let (n, g0) = (u.cross(d).normalize(), u.angle_between(d).to_degrees());
            assert!((g0 - 34.0).abs() < 1e-3, "g0 {g0}");
            let tr_cu = truc_khop_d(d, t);
            println!("[{t:?} hạt {hat}] g0 {g0:.3}°, góc(n, trục gập cũ) {:.2}°", n.angle_between(tr_cu.gap).to_degrees());
            for (alpha, vuot_mong) in [(12.0f64, 0.0), (140.0, 0.0), (160.0, 10.0)] {
                let q = q_the_gioi_thuan(xoay_nghi(&k, i), q_truc(n, (alpha - g0).to_radians()));
                let moi = goc_khop_voi(&k, &gh, i, q, MOI);
                let v_moi = thu_kiem_xuong_voi(&k, &gh, i, q, MOI).unwrap();
                let cu = goc_khop_voi(&k, &gh, i, q, CU);
                let v_cu = thu_kiem_xuong_voi(&k, &gh, i, q, CU).unwrap();
                // Mặc định (không `_voi`) phải là cách mới.
                assert_eq!(bit3(goc_khop(&k, &gh, i, q)), bit3(moi));
                println!(
                    "   α={alpha:>5.1}° MỚI gập {:+.2} dạng {:+.2} xoắn {:+.2} vượt {:.2} | CŨ gập {:+.2} dạng {:+.2} xoắn {:+.2} vượt {:.2}",
                    moi[1], moi[2], moi[0], v_moi, cu[1], cu[2], cu[0], v_cu
                );
                assert!((moi[1] - alpha).abs() < 1e-6 && moi[2].abs() < 1e-6 && moi[0].abs() < 1e-6, "{moi:?}");
                assert!((v_moi - vuot_mong).abs() < 1e-6, "vượt {v_moi}");
                assert!((cu[1] - alpha).abs() > 5.0 || cu[2].abs() > 5.0, "nhánh cũ phải khác: {cu:?}");
                // Kẹp cùng định nghĩa: sau kẹp đo lại = biên, không vượt; kẹp lặp lại không đổi.
                let kq = thu_kep_xuong_voi(&k, &gh, i, q, MOI).unwrap();
                assert!(thu_kiem_xuong_voi(&k, &gh, i, kq, MOI).unwrap() <= 1e-9);
                assert!((goc_khop_voi(&k, &gh, i, kq, MOI)[1] - alpha.min(150.0)).abs() < 1e-6);
                assert_eq!(thu_kep_xuong_voi(&k, &gh, i, kq, MOI).unwrap(), kq);
            }
            // Đứng nghỉ (q đơn vị) → gập tuyệt đối = g0, không vượt.
            let o = goc_khop_voi(&k, &gh, i, Q::IDENTITY, MOI);
            assert!((o[1] - g0).abs() < 1e-9 && o[2].abs() < 1e-12);
        }
    }
}

#[test]
fn c_co_mac_dinh_la_moi() {
    // Cũ → mới, người dùng duyệt 2026-12-12: mặc định = HinhHoc; Cu giữ làm tuỳ chọn.
    assert_eq!(TuyChonDo::default().ban_le, CachDoBanLe::HinhHoc);
    assert_eq!(CachDoBanLe::default(), CachDoBanLe::HinhHoc);
    assert_eq!(TuyChonDo::default(), MOI);
    assert_eq!(CU.ban_le, CachDoBanLe::Cu);
    assert!(xuong_dong::gioi_han_bang::la_ban_le(TenVrm::RightLowerLeg));
    assert!(!xuong_dong::gioi_han_bang::la_ban_le(TenVrm::LeftUpperArm));
}

/// Gập tuyệt đối đo cho cùng một độ lệch thế giới, khi g0 nghỉ = `g0` (độ), trục n nghiêng 50° so với trục cũ.
fn gap_theo_g0(g0: f64) -> f64 {
    let u = V3::new(0.6, -0.8, 0.0);
    let n = q_truc(u, 50f64.to_radians()) * u.cross(TRUOC).normalize();
    let d = q_truc(n, g0.to_radians()) * u;
    let cu = truc_khop_d(d, TenVrm::LeftLowerArm);
    let w = q_truc(n, 0.3);
    match truc_hinh_hoc(&cu, u) {
        Some(td) => goc_the_gioi(w, &td.truc)[1] + td.bu_gap,
        None => goc_the_gioi(w, &cu)[1],
    }
}

#[test]
fn d_tron_lien_tuc_quanh_nguong() {
    for g in [G0_THAP_DO, G0_CAO_DO] {
        let (a, b) = (gap_theo_g0(g - 1e-6), gap_theo_g0(g + 1e-6));
        assert!((a - b).abs() < 1e-4, "gãy ở {g}: {a} vs {b}");
    }
    assert!(truc_hinh_hoc(&truc_khop_d(V3::Y, TenVrm::LeftLowerArm), V3::Y).is_none());
}
