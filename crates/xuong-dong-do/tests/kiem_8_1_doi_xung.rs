//! KIỂM ĐỘC LẬP DONG-8.1 (thước đối xứng `ChuanHoaDai` mặc định). Test của người kiểm.
//! B: khung giả như cũ; D: phá thử lệch THẬT phải bị bắt; (iii) khung lệch dài lớn; (iv) lệch tĩnh về hướng nghỉ.

use xuong_dong::gia::{delta_tu_xoay_tg_nghi, hang_khung_gia, khung_gia, khung_tu_hang, truc_phu_ngau_nhien, HangKhung};
use xuong_dong_do::doi_xung::{do_doi_xung, do_doi_xung_cu, do_doi_xung_tuy, KieuDoiXung};
use xuong_dong_do::kieu::*;

type Kq = (f64, f64);

fn vrm(k: &BoKhung, t: TenVrm) -> usize {
    k.vrm_xuong(t).unwrap()
}

fn ba(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64) -> (Kq, Kq, Kq) {
    (
        do_doi_xung_tuy(k, cd, lech_pha, KieuDoiXung::Cu),
        do_doi_xung_tuy(k, cd, lech_pha, KieuDoiXung::ChuanHoaDai),
        do_doi_xung_tuy(k, cd, lech_pha, KieuDoiXung::SoGocKhop),
    )
}

/// Dời xương dưới tay phải (và cây con) `mm` theo hướng liên kết: chỉ đổi chiều dài, giữ hướng.
fn keo_dai_tay_phai(k: &mut BoKhung, mm: f32) {
    let (up, lo) = (vrm(k, TenVrm::RightUpperArm), vrm(k, TenVrm::RightLowerArm));
    let v = (k.dau(lo) - k.dau(up)).normalize() * (mm / 1000.0);
    let n = k.so_xuong();
    let mut trong = vec![false; n];
    for b in 0..n {
        trong[b] = b == lo || k.xuong[b].cha.is_some_and(|c| trong[c]);
        if trong[b] {
            k.xuong[b].nghi.w_axis += v.extend(0.0);
        }
    }
    k.xuong[up].dai += mm / 1000.0;
}

/// Lệch tĩnh về HƯỚNG nghỉ: xoay cánh tay trên PHẢI cùng cây con `do_` độ quanh trục z thế giới tại vai (không gương).
fn lech_huong_tay_phai(do_: f64) -> BoKhung {
    let mut hang = hang_khung_gia(true, &[]);
    let up = hang.iter().position(|h: &HangKhung| h.vrm == Some(TenVrm::RightUpperArm)).unwrap();
    let goc = hang[up].dau;
    let r = q_truc(V3::Z, do_.to_radians());
    for j in 0..hang.len() {
        let mut x = j;
        let con = loop {
            if x == up {
                break true;
            }
            match hang[x].cha {
                Some(c) => x = c,
                None => break false,
            }
        };
        if con {
            hang[j].dau = goc + r * (hang[j].dau - goc);
            hang[j].duoi = goc + r * (hang[j].duoi - goc);
        }
    }
    khung_tu_hang(&hang, &truc_phu_ngau_nhien(0, hang.len())).unwrap()
}

/// Thông số "đi bộ tại chỗ" đối xứng; mỗi trường là một lỗi cố ý.
#[derive(Clone, Copy)]
struct Di {
    tay_l: f64,
    tay_r: f64,
    chan_l: f64,
    chan_r: f64,
    pha_tay_r: f64, // số khung lệch (có thể lẻ)
    hips_dx: f64,   // m
}
const CHUAN: Di = Di { tay_l: 0.5, tay_r: 0.5, chan_l: 0.4, chan_r: 0.4, pha_tay_r: 0.0, hips_dx: 0.0 };

/// Tay/chân vung quanh trục x (giao hoán với gương): trái = A·sin φ, phải = A·sin(φ + π) → đối xứng đúng ở lệch pha 0,5.
fn di_bo(k: &BoKhung, n: usize, p: Di) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, n, 30.0, "di_bo_kiem");
    let tau = std::f64::consts::TAU;
    let dat = |cd: &mut ChuyenDong, t: TenVrm, a: f64, pha: f64| {
        let i = vrm(k, t);
        for f in 0..n {
            let g = a * (tau * (f as f64 + pha) / n as f64).sin();
            let o = cd.o(f, i);
            cd.xoay[o] = delta_tu_xoay_tg_nghi(k, i, Q::from_axis_angle(TRAI, g));
        }
    };
    dat(&mut cd, TenVrm::LeftUpperArm, p.tay_l, 0.0);
    dat(&mut cd, TenVrm::RightUpperArm, -p.tay_r, p.pha_tay_r);
    dat(&mut cd, TenVrm::LeftUpperLeg, p.chan_l, 0.0);
    dat(&mut cd, TenVrm::RightUpperLeg, -p.chan_r, 0.0);
    if p.hips_dx != 0.0 {
        let h = vrm(k, TenVrm::Hips);
        for f in 0..n {
            let o = cd.o(f, h);
            cd.tinh_tien[o].x += p.hips_dx as f32;
        }
    }
    cd
}

// ---------------------------------------------------------------- B
#[test]
fn b_khung_gia_moi_trung_cu() {
    let (mut lech, mut so) = (0.0f64, 0usize);
    for hat in 300..325u64 {
        for ngon in [true, false] {
            let k = khung_gia(hat, ngon, &[]);
            let mut cac: Vec<(ChuyenDong, f64)> = vec![(di_bo(&k, 24, CHUAN), 0.5), (di_bo(&k, 24, CHUAN), 0.0)];
            // clip hoàn toàn ngẫu nhiên (không đối xứng) + tịnh tiến
            let mut s = 0x1234_5678_9ABC_DEF1u64 ^ hat.wrapping_mul(6364136223846793005);
            let mut r = || {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
            };
            for lp in [0.0, 0.25, 0.5] {
                let mut cd = ChuyenDong::nghi(&k, 16, 30.0, "ngau");
                for x in cd.xoay.iter_mut() {
                    *x = q_sang_f(q_truc(V3::new(r(), r(), r() + 2.0).normalize(), r() * 1.0));
                }
                for t in cd.tinh_tien.iter_mut() {
                    *t = xuong_dong::kieu::sang_f(V3::new(r(), r(), r()) * 0.02);
                }
                cd.lap = r() > 0.0;
                cac.push((cd, lp));
            }
            for (cd, lp) in &cac {
                let (cu, moi) = (do_doi_xung_cu(&k, cd, *lp), do_doi_xung(&k, cd, *lp));
                lech = lech.max((cu.0 - moi.0).abs()).max((cu.1 - moi.1).abs());
                so += 1;
                assert_eq!(do_doi_xung_tuy(&k, cd, *lp, KieuDoiXung::Cu).0.to_bits(), cu.0.to_bits());
            }
        }
    }
    println!("B: {so} clip trên khung giả; lệch lớn nhất Cu vs mặc định = {lech:.3e} (mm hoặc độ)");
    assert!(lech <= 1e-3);
}

// ---------------------------------------------------------------- D
const LOI: [(&str, Di); 8] = [
    ("tay P biên độ +10%", Di { tay_r: 0.55, ..CHUAN }),
    ("tay P biên độ -10%", Di { tay_r: 0.45, ..CHUAN }),
    ("tay P lệch pha 1 khung", Di { pha_tay_r: 1.0, ..CHUAN }),
    ("tay P lệch pha 2 khung", Di { pha_tay_r: 2.0, ..CHUAN }),
    ("hông lệch ngang 3 mm", Di { hips_dx: 0.003, ..CHUAN }),
    ("chân P bước ngắn 1 cm", CHUAN), // chỉnh chan_r theo chiều dài chân bên dưới
    ("chân P bước ngắn 1 cm (biên độ nhỏ)", CHUAN),
    ("hông lệch ngang 1 mm", Di { hips_dx: 0.001, ..CHUAN }),
];

fn chan_ngan(k: &BoKhung, p: Di, cm: f64) -> Di {
    // đầu bàn chân cách háng L m: giảm biên độ δ làm mũi chân lệch δ·L = cm
    let l = (k.dau(vrm(k, TenVrm::RightFoot)) - k.dau(vrm(k, TenVrm::RightUpperLeg))).length() as f64;
    Di { chan_r: p.chan_r - cm / l, ..p }
}

fn bang_loi(k: &BoKhung, nhan: &str, bat_buoc: bool) {
    println!("--- {nhan} ---");
    let chuan = ba(k, &di_bo(k, 40, CHUAN), 0.5);
    println!("{:<38} cũ {:>9.4} mm {:>7.4}° | mới(a) {:>9.4} mm {:>7.4}° | (b) {:>9.4} mm {:>7.4}°", "ĐI BỘ CHUẨN", chuan.0 .0, chuan.0 .1, chuan.1 .0, chuan.1 .1, chuan.2 .0, chuan.2 .1);
    if bat_buoc {
        assert!(chuan.1 .0 <= 1.0 && chuan.1 .1 <= 0.5, "đi bộ chuẩn phải qua: {:?}", chuan.1);
    }
    for (i, (ten, p)) in LOI.iter().enumerate() {
        let p = if i == 5 { chan_ngan(k, *p, 0.01) } else if i == 6 { chan_ngan(k, *p, 0.003) } else { *p };
        let (cu, moi, b) = ba(k, &di_bo(k, 40, p), 0.5);
        println!("{ten:<38} cũ {:>9.4} mm {:>7.4}° | mới(a) {:>9.4} mm {:>7.4}° | (b) {:>9.4} mm {:>7.4}°", cu.0, cu.1, moi.0, moi.1, b.0, b.1);
        if i <= 5 {
            assert!(moi.0 > 1.0 || moi.1 > 0.5, "{nhan}: LỌT lỗi '{ten}': {moi:?}");
        }
    }
}

#[test]
fn d1_khung_gia_doi_xung() {
    bang_loi(&khung_gia(0, true, &[]), "khung giả đối xứng", true);
}

#[test]
fn d2_khung_gia_lech_dai_6mm() {
    let mut k = khung_gia(0, true, &[]);
    keo_dai_tay_phai(&mut k, 6.0);
    bang_loi(&k, "khung giả lệch dài tay P 6 mm", true);
}

#[test]
fn d3_khung_gia_lech_dai_50mm_che_loi_khong() {
    let mut k = khung_gia(0, true, &[]);
    keo_dai_tay_phai(&mut k, 50.0);
    // chuyển động đối xứng về góc: cũ báo lệch dài ~50 mm, mới (a) ≈ 0 (đã trừ)
    let ba_ = ba(&k, &di_bo(&k, 40, CHUAN), 0.5);
    println!("D3 lệch dài 50 mm, chuyển động đối xứng góc: cũ {:?} | mới(a) {:?} | (b) {:?}", ba_.0, ba_.1, ba_.2);
    assert!(ba_.0 .0 > 30.0, "cũ phải thấy lệch dài");
    assert!(ba_.1 .0 <= 1.0 && ba_.1 .1 <= 0.5, "(a) trừ lệch dài, phải qua");
    // lệch thật chồng lên: vẫn phải bắt
    bang_loi(&k, "khung giả lệch dài tay P 50 mm", false);
}

/// (iv) lệch tĩnh về HƯỚNG nghỉ (không phải chiều dài): không được trừ; ghi số.
#[test]
fn d4_lech_huong_nghi_van_bi_bat() {
    for do_ in [1.0, 3.0] {
        let k = lech_huong_tay_phai(do_);
        let (cu, moi, b) = ba(&k, &di_bo(&k, 40, CHUAN), 0.5);
        println!("D4 lệch hướng nghỉ tay P {do_}°: cũ {cu:?} | mới(a) {moi:?} | (b) {b:?}");
        assert!(moi.0 > 1.0 || moi.1 > 0.5, "lệch hướng nghỉ {do_}° bị che: {moi:?}");
    }
}

#[test]
fn d5_nan_va_roi_loan() {
    let k = khung_gia(0, true, &[]);
    for kieu in [KieuDoiXung::Cu, KieuDoiXung::ChuanHoaDai] {
        for hong in 0..3 {
            let mut cd = di_bo(&k, 12, CHUAN);
            let o = cd.o(3, vrm(&k, TenVrm::LeftLowerArm));
            match hong {
                0 => cd.xoay[o] = q_sang_f(Q::from_xyzw(f64::NAN, 0.0, 0.0, 1.0)),
                1 => cd.tinh_tien[o].x = f32::NAN,
                _ => cd.tinh_tien[o].y = f32::INFINITY,
            }
            let r = do_doi_xung_tuy(&k, &cd, 0.5, kieu);
            assert!(r.0.is_nan() || r.1.is_nan(), "{kieu:?} hỏng {hong}: {r:?}");
        }
        assert_eq!(do_doi_xung_tuy(&k, &di_bo(&k, 12, CHUAN), f64::NAN, kieu).0.is_nan(), true);
        assert_eq!(do_doi_xung_tuy(&k, &ChuyenDong::nghi(&k, 0, 30.0, "x"), 0.5, kieu), (0.0, 0.0));
    }
}
