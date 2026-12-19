//! Kiểm độc lập DONG-5.3 (vòng 4): gia tốc tại mối (FK + sai phân bậc 2 TỰ VIẾT, tại fps của clip) trên dai THỰC PHÁT (meta
//! `chuyen_tiep`); luật dai tối thiểu có "ghi cứng theo clip" không (cặp clip tự dựng, 30/60/120 fps sinh thật); bất biến theo
//! fps bằng gia tốc tuyệt đối; meta; trước/sau cửa sổ; nghỉ→đi→nghỉ sau bam_san; ca xấu.
mod chung_tron;

use chung_tron::{cham_theo_pha, nap_di};
use glam::{Quat, Vec3};
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_tron::chuyen_tiep::{dai_toi_thieu, KHOA_CHUYEN_TIEP};
use xuong_dong_tron::kieu::*;

const KIEU: [KieuChuyenTiep; 2] = [KieuChuyenTiep::TronCheo, KieuChuyenTiep::QuanTinh];
const DAI: [f64; 4] = [0.1, 0.2, 0.3, 0.5];

fn pos(k: &BoKhung, cd: &ChuyenDong) -> Vec<Vec<V3>> {
    (0..cd.so_khung).map(|f| the_gioi_d(k, cd, f).iter().map(|m| m.w_axis.truncate()).collect()).collect()
}
fn dinh(p: &[Vec<V3>], fps: f64, tu: usize, den: usize) -> f64 {
    (tu.max(1)..=den.min(p.len().saturating_sub(2)))
        .flat_map(|f| (0..p[f].len()).map(move |b| (p[f + 1][b] - p[f][b] * 2.0 + p[f - 1][b]).length() * fps * fps).collect::<Vec<_>>())
        .fold(0.0, f64::max)
}
fn max_clip(k: &BoKhung, c: &ChuyenDong) -> f64 {
    dinh(&pos(k, c), c.fps as f64, 1, c.so_khung - 2)
}
/// Số trong meta JSON `chuyen_tiep` (khoá phẳng).
fn so_meta(cd: &ChuyenDong, khoa: &str) -> f64 {
    let s = &cd.meta[KHOA_CHUYEN_TIEP];
    let i = s.find(&format!("\"{khoa}\":")).unwrap_or_else(|| panic!("thiếu {khoa} trong {s}")) + khoa.len() + 3;
    s[i..].split([',', '}']).next().unwrap().trim().parse().unwrap()
}
/// (tỉ số cửa sổ [mối − 1, mối + dai thực + 1], tỉ số riêng hai mối ±1 khung, dai thực).
fn ti_so(k: &BoKhung, a: &ChuyenDong, b: &ChuyenDong, tai: f64, dai: f64, kieu: KieuChuyenTiep) -> (f64, f64, f64) {
    let m = max_clip(k, a).max(max_clip(k, b));
    let cd = chuyen_tiep(a, b, tai, dai, kieu);
    let (p, fps, dt) = (pos(k, &cd), cd.fps as f64, so_meta(&cd, "dai_giay"));
    let (moc, het) = ((tai * fps).round() as usize, ((tai + dt) * fps).round() as usize);
    let cs = dinh(&p, fps, moc.saturating_sub(1), het + 1) / m;
    let mo = dinh(&p, fps, moc.saturating_sub(1), moc + 1).max(dinh(&p, fps, het.saturating_sub(1), het + 1)) / m;
    (cs, mo, dt)
}
#[test]
fn gia_toc_dai_thuc_di_di_va_nghi_di() {
    let (k, p1) = nap_di("di_bo_p1_tai_cho_chot_sau");
    let (_, p2) = nap_di("di_bo_p2_tai_cho_chot_sau");
    let (_, t1) = nap_di("di_bo_p1_tien_chot_sau");
    let (_, t3) = nap_di("di_bo_p3_tien_chot_sau");
    let nghi = ChuyenDong::nghi(&k, 30, 30.0, "nghi");
    let mut xau = 0f64;
    for (ten, a, b, tai) in [("đi P1→P2", &p1, &p2, 32.0 / 30.0), ("đi P1→P3 tiến", &t1, &t3, 64.0 / 30.0), ("nghỉ→đi P1", &nghi, &p1, 0.5), ("đi P1→nghỉ", &p1, &nghi, 32.0 / 30.0)] {
        for kieu in KIEU {
            let mut s = format!("{ten:<14} {kieu:<9?}");
            for dai in DAI {
                let (cs, mo, dt) = ti_so(&k, a, b, tai, dai, kieu);
                s += &format!(" | xin {dai}: thực {dt:.3} cửa sổ {cs:.2}× mối {mo:.2}×");
                xau = xau.max(cs).max(mo);
            }
            println!("{s}");
        }
    }
    println!("tỉ số xấu nhất (dai thực phát, 30 fps, hai kiểu, dai xin 0,1–0,5): {xau:.2}");
    assert!(xau <= 1.5);
    // dai xin 0,1 nghỉ↔đi được nâng lên ≈ 0,2 s và dai_toi_thieu khớp meta.
    let c = chuyen_tiep(&nghi, &p1, 0.5, 0.1, KieuChuyenTiep::QuanTinh);
    println!("nghỉ→đi xin 0,1: dai_toi_thieu {:.3}, meta dai_giay {:.3}, dai_xin {:.3}", dai_toi_thieu(&nghi, &p1, 0.5), so_meta(&c, "dai_giay"), so_meta(&c, "dai_xin"));
    assert!((0.19..=0.22).contains(&so_meta(&c, "dai_giay")) && (so_meta(&c, "dai_giay") - dai_toi_thieu(&nghi, &p1, 0.5).max(0.1)).abs() < 1e-9);
}

/// Cặp clip tự dựng (lặp 1 s, F = fps, MỌI fps sinh thật): chín khớp, hai sóng, biên độ/pha ngẫu nhiên.
struct Ngau(u64);
impl Ngau {
    fn u(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }
}
fn clip_gia(k: &BoKhung, r: &mut Ngau, fps: usize, tinh: bool) -> ChuyenDong {
    use TenVrm::*;
    let ds = [Spine, Chest, Neck, LeftUpperArm, RightUpperArm, LeftUpperLeg, RightUpperLeg, LeftLowerLeg, LeftLowerArm];
    let mut cd = ChuyenDong::nghi(k, fps, fps as f32, "gia");
    let tham: Vec<[f64; 6]> = ds.iter().map(|_| [r.u(0.05, 0.9), r.u(0.05, 0.6), (1 + (r.u(0.0, 2.0) as u32)) as f64, (1 + (r.u(0.0, 2.0) as u32)) as f64, r.u(0.0, 6.28), r.u(0.0, 6.28)]).collect();
    for f in 0..fps {
        let t = f as f64 / fps as f64;
        for (j, t_) in ds.iter().enumerate() {
            let p = &tham[j];
            let (a, b) = if tinh { (p[0] * p[4].sin(), p[1] * p[5].sin()) } else { (p[0] * (std::f64::consts::TAU * p[2] * t + p[4]).sin(), p[1] * (std::f64::consts::TAU * p[3] * t + p[5]).sin()) };
            let o = cd.o(f, k.vrm_xuong(*t_).unwrap());
            cd.xoay[o] = Quat::from_rotation_x(a as f32) * Quat::from_rotation_z(b as f32);
        }
        let o = cd.o(f, 0);
        cd.tinh_tien[o] = Vec3::new(0.02 * (std::f64::consts::TAU * t).sin() as f32, 0.01 * (std::f64::consts::TAU * 2.0 * t).cos() as f32, 0.0);
    }
    cd
}

/// Luật dai tối thiểu KHÔNG ghi cứng theo clip golden: cặp tự dựng (tư thế tĩnh lệch lớn / chuyển động ngẫu nhiên) ở 30, 60, 120 fps SINH THẬT.
#[test]
fn luat_dai_khong_ghi_cung_theo_clip() {
    let k = khung_gia(0, true, &[]);
    let mut r = Ngau(2024);
    let (mut xau, mut tong, mut chi_tiet, mut xau_tinh) = (0usize, 0usize, vec![], 0usize);
    let (mut worst, mut worst_s) = (0f64, String::new());
    for fps in [30usize, 60, 120] {
        for n in 0..8 {
            let tinh = n % 2 == 0;
            let (a, b) = (clip_gia(&k, &mut r, fps, tinh), clip_gia(&k, &mut r, fps, tinh && n % 4 == 0));
            let tai = r.u(0.3, 0.9);
            for kieu in KIEU {
                for dai in [0.1, 0.3] {
                    let (cs, mo, dt) = ti_so(&k, &a, &b, tai, dai, kieu);
                    tong += 1;
                    let g = cs.max(mo);
                    let dong = !tinh;
                    if !dong { xau_tinh += (g > 1.5) as usize; continue; }
                    if g > worst { worst = g; worst_s = format!("fps {fps} cặp {n} {kieu:?} xin {dai} thực {dt:.3}") }
                    if g > 1.5 { xau += 1; chi_tiet.push(format!("fps {fps} cặp {n} (tĩnh {tinh}) {kieu:?} xin {dai} thực {dt:.3}: {g:.2}×")); }
                }
            }
        }
    }
    println!("{tong} chuyển tiếp tự dựng (30/60/120 fps × 8 cặp × 2 kiểu × dai xin 0,1/0,3): cặp ĐỘNG: {xau} vượt 1,5×, xấu nhất {worst:.4}× ({worst_s}); cặp TĨNH (hai tư thế gần như đứng yên, mẫu số ≈ 0 nên tiêu chuẩn suy biến): {xau_tinh} vượt");
    for c in chi_tiet.iter().take(10) { println!("  VƯỢT {c}"); }
    assert_eq!(xau, 0, "luật dai tối thiểu để lọt {xau}/{tong} ca > 1,5×");
}

/// Bất biến theo fps: cùng chuyển tiếp (nghỉ → sóng giải tích) dựng ở 30/120/240 fps: gia tốc TUYỆT ĐỐI (m/s²) đỉnh của cửa sổ.
#[test]
fn gia_toc_tuyet_doi_bat_bien_theo_fps() {
    let k = khung_gia(0, true, &[]);
    let x = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let mut xau = 0f64;
    for kieu in KIEU {
        for dai in DAI {
            let mut v = vec![];
            for fps in [30usize, 120, 240] {
                let a = ChuyenDong::nghi(&k, fps, fps as f32, "nghi");
                let mut b = ChuyenDong::nghi(&k, fps, fps as f32, "song");
                for f in 0..fps {
                    let o = b.o(f, x);
                    b.xoay[o] = Quat::from_rotation_x((0.6 * (std::f64::consts::TAU * f as f64 / fps as f64 + 0.7).sin()) as f32);
                }
                let cd = chuyen_tiep(&a, &b, 0.5, dai, kieu);
                let (p, f) = (pos(&k, &cd), fps as f64);
                let dt = so_meta(&cd, "dai_giay");
                v.push((dinh(&p, f, (0.5 * f) as usize - 1, ((0.5 + dt) * f) as usize + 1), max_clip(&k, &b), dt));
            }
            println!("{kieu:<9?} xin {dai}: dai thực {:.3}/{:.3}/{:.3}; gia tốc đỉnh 30/120/240 fps = {:.1} / {:.1} / {:.1} m/s² (clip đích {:.1}); tỉ số 240/30 = {:.2}, tỉ số so clip ở 120/240 fps = {:.2}/{:.2}", v[0].2, v[1].2, v[2].2, v[0].0, v[1].0, v[2].0, v[0].1, v[2].0 / v[0].0, v[1].0 / v[1].1, v[2].0 / v[2].1);
            xau = xau.max(v[1].0 / v[1].1).max(v[2].0 / v[2].1).max((v[2].0 / v[0].0 - 1.0).abs() + 1.0);
        }
    }
    // Mẫu số bị phồng khi dựng clip fps cao bằng doi_fps (nội suy tuyến tính → gia tốc dồn ở các nút 30 fps)?
    let (kd, p1) = nap_di("di_bo_p1_tai_cho_chot_sau");
    let m30 = max_clip(&kd, &p1);
    let m: Vec<f64> = [120.0, 240.0].iter().map(|&f| max_clip(&kd, &doi_fps(&p1, f))).collect();
    println!("gia tốc max đi P1: 30 fps thật {m30:.1}; doi_fps 120 → {:.1} ({:.2}×); doi_fps 240 → {:.1} ({:.2}×) (phồng do điểm gãy nội suy tuyến tính)", m[0], m[0] / m30, m[1], m[1] / m30);
    println!("xấu nhất (tỉ số so clip ở 120/240 fps; 1 + |lệch tuyệt đối 240/30|): {xau:.2}");
    assert!(xau <= 1.5, "gia tốc ở fps cao khác/lớn hơn 30 fps: {xau:.2}");
}

#[test]
fn meta_ra() {
    let k = khung_gia(0, true, &[]);
    let mut a = ChuyenDong::nghi(&k, 30, 30.0, "a");
    let mut b = ChuyenDong::nghi(&k, 30, 30.0, "b");
    for (c, v) in [(&mut a, "1"), (&mut b, "2")] {
        c.meta.insert("chung".into(), "\"x\"".into());
        c.meta.insert("rieng".into(), v.into());
        c.meta.insert("quang_duong_chu_ky".into(), "0.6".into());
        c.meta.insert("lech_pha".into(), "0.1".into());
    }
    a.meta.insert("chi_a".into(), "A".into());
    b.meta.insert("chi_b".into(), "B".into());
    for kieu in KIEU {
        let r = chuyen_tiep(&a, &b, 0.5, 0.3, kieu);
        let m = &r.meta;
        println!("{kieu:?}: khoá {:?}; chuyen_tiep = {}", m.keys().collect::<Vec<_>>(), m[KHOA_CHUYEN_TIEP]);
        assert_eq!((m["chi_a"].as_str(), m["chi_b"].as_str(), m["rieng"].as_str(), m["sau.rieng"].as_str(), m["chung"].as_str()), ("A", "B", "1", "2", "\"x\""));
        assert!(!m.contains_key("quang_duong_chu_ky") && !m.contains_key("lech_pha") && !m.contains_key("sau.quang_duong_chu_ky") && !m.contains_key("sau.lech_pha") && !r.lap);
        let (tai, xin, dai) = (so_meta(&r, "tai_giay"), so_meta(&r, "dai_xin"), so_meta(&r, "dai_giay"));
        assert!((tai - 0.5).abs() < 1e-12 && (xin - 0.3).abs() < 1e-12 && dai >= xin - 1e-12 && dai <= 29.0 / 30.0 + 1e-9);
        assert!(m[KHOA_CHUYEN_TIEP].contains(&format!("{kieu:?}").to_lowercase()) || m[KHOA_CHUYEN_TIEP].to_lowercase().contains("kieu"), "ghi kiểu");
    }
    // tai kẹp / dai xin 0 bị nâng và ghi: dai_xin = 0 được giữ nguyên trong meta.
    let r = chuyen_tiep(&a, &b, 99.0, 0.0, KieuChuyenTiep::TronCheo);
    println!("tai 99 → {}, dai xin 0 → dai thực {:.3}", so_meta(&r, "tai_giay"), so_meta(&r, "dai_giay"));
    assert!(so_meta(&r, "tai_giay") <= 64.0 + 1e-9 && so_meta(&r, "dai_xin") == 0.0);
}

#[test]
fn truoc_va_sau_cua_so_va_nghi_di_nghi_bam_san() {
    let (k, p1) = nap_di("di_bo_p1_tai_cho_chot_sau");
    let (_, p2) = nap_di("di_bo_p2_tai_cho_chot_sau");
    let (tai, dai) = (32.0 / 30.0, 0.3);
    for kieu in KIEU {
        let cd = chuyen_tiep(&p1, &p2, tai, dai, kieu);
        let (moc, dt) = ((tai * 30.0).round() as usize, so_meta(&cd, "dai_giay"));
        for f in 0..moc {
            for b in 0..cd.so_xuong {
                assert_eq!(cd.xoay[cd.o(f, b)].to_array().map(f32::to_bits), p1.xoay[p1.o(f % p1.so_khung, b)].to_array().map(f32::to_bits));
            }
        }
        let het = ((tai + dt) * 30.0).round() as usize + 1;
        let mut sau = 0f64;
        for f in het..cd.so_khung {
            for b in 0..cd.so_xuong {
                let (qb, qc) = (p2.xoay[p2.o(f - moc, b)].as_dquat(), cd.xoay[cd.o(f, b)].as_dquat());
                sau = sau.max((qb - qc).length().min((qb + qc).length()));
            }
        }
        println!("{kieu:?}: dai thực {dt:.3}; sau cửa sổ ({} khung) khớp b {sau:e}", cd.so_khung - het);
        assert!(sau < 1e-5);
    }
    // nghỉ → đi → nghỉ rồi bám sàn thật (đo cả theo khoảng tự dò và khoảng chạm theo pha của đoạn đi).
    let nghi = ChuyenDong::nghi(&k, 30, 30.0, "nghi");
    for kieu in KIEU {
        let c1 = chuyen_tiep(&nghi, &p1, 0.5, 0.3, kieu);
        let mut cd = chuyen_tiep(&c1, &nghi, xuong_dong_tron::noi_suy::thoi_luong(&c1), 0.3, kieu);
        let truoc = cd.clone();
        let dung = xuong_dong_ik::bam_san::bam_san(&k, &mut cd, None);
        let t_dung = xuong_dong_do::kieu::do_truot(&k, &DongTacRa { cd: cd.clone(), cham: dung, moc: vec![] });
        let t_truoc = xuong_dong_do::kieu::do_truot(&k, &DongTacRa { cd: truoc.clone(), cham: xuong_dong_ik::bam_san::do_khoang_cham(&k, &truoc), moc: vec![] });
        let chim = xuong_dong_do::kieu::do_chim(&k, &cd);
        // Khoảng chạm THẬT của đoạn đi (suy từ pha của p1, dời khung theo mốc 0,5 s = 15 khung).
        let that: Vec<KhoangCham> = cham_theo_pha(&p1).into_iter().filter(|c| c.tu <= c.den).filter(|c| c.tu >= 9).map(|c| KhoangCham { tu: c.tu + 15, den: (c.den + 15).min(cd.so_khung - 1), ..c }).collect();
        let t_that = xuong_dong_do::kieu::do_truot(&k, &DongTacRa { cd: cd.clone(), cham: that, moc: vec![] });
        println!("{kieu:?}: nghỉ→đi→nghỉ: trượt trước bam_san {t_truoc:.3} mm, SAU {t_dung:.3} mm (khoảng tự dò), {t_that:.3} mm (khoảng theo pha p1); chìm {chim:.3} mm");
        assert!(t_dung <= 3.0 && chim >= -0.5);
    }
}

#[test]
fn ca_xau_khong_panic() {
    let k = khung_gia(0, true, &[]);
    let ok = clip_gia(&k, &mut Ngau(1), 30, false);
    let b0 = k.vrm_xuong(TenVrm::Chest).unwrap();
    let mut cac: Vec<(&str, ChuyenDong)> = vec![
        ("0 khung", ChuyenDong::nghi(&k, 0, 30.0, "x")), ("1 khung", ChuyenDong::nghi(&k, 1, 30.0, "x")), ("2 khung", ChuyenDong::nghi(&k, 2, 30.0, "x")),
        ("fps 0", ChuyenDong { fps: 0.0, ..ok.clone() }), ("fps NaN", ChuyenDong { fps: f32::NAN, ..ok.clone() }),
        ("ít xương", ChuyenDong::nghi(&khung_gia(2, false, &[TenVrm::LeftHand, TenVrm::RightHand, TenVrm::Spine]), 20, 24.0, "it")),
        ("xoay ngắn", ChuyenDong { xoay: ok.xoay[..9].to_vec(), ..ok.clone() }),
    ];
    let mut nan = ok.clone();
    nan.xoay.iter_mut().for_each(|q| *q = Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0));
    cac.push(("NaN", nan));
    let mut ln = ok.clone();
    ln.hinh = vec![("a".into(), vec![1.0; 3])];
    cac.push(("hình ngắn", ln));
    let _ = b0;
    let mut dem = vec![];
    for (ten, h) in &cac {
        for kieu in KIEU {
            for (tai, dai) in [(0.5, 0.2), (0.0, 0.0), (-1.0, -1.0), (f64::NAN, f64::NAN), (1e3, 0.5), (0.5, 1e3), (0.5, f64::INFINITY), (0.5, 1e-9)] {
                for (a, b, tag) in [(&ok, h, "b hỏng"), (h, &ok, "a hỏng"), (h, h, "cả hai")] {
                    if catch_unwind(AssertUnwindSafe(|| (chuyen_tiep(a, b, tai, dai, kieu), dai_toi_thieu(a, b, tai)))).is_err() {
                        dem.push(format!("{ten}/{tag}/{kieu:?}/tai {tai}/dai {dai}"));
                    }
                }
            }
        }
    }
    dem.truncate(10);
    println!("ca panic (tối đa 10): {dem:#?}");
    assert!(dem.is_empty());
    let r = chuyen_tiep(&ok, &cac[0].1, 0.5, 0.2, KieuChuyenTiep::QuanTinh);
    assert_eq!(r.xoay, ok.xoay, "clip hỏng thay bằng bản sao clip kia");
}
