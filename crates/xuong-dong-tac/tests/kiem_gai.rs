//! Kiểm độc lập chỉ số GAI "đỉnh một khung" (đợt 5, agent kiểm): chèn gai giả vào clip THẬT của các động tác
//! (đi bộ, chạy, quay người, thử biên độ), ở nhiều khớp/khung (kể cả đầu/cuối clip không lặp, mối nối clip lặp) rồi đo
//! lại bằng `xuong-dong-do`. Phản biện: gai 2 khung liền, gai nhỏ 2–5 mm, khớp gần đứng yên, gai chỉ ở XOAY, NaN.
use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia_toc::{do_gia_toc, gia_toc_mang, thong_ke_gia_toc, vi_tri_khop};
use xuong_dong_do::lap_kin::dich_chu_ky;
use xuong_dong_tac::chay::chay;
use xuong_dong_tac::di_bo::di_bo;
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::quay_nguoi::quay_nguoi;
use xuong_dong_tac::thu_bien_do::thu_bien_do;

const NGUONG_GAI: f64 = 4.0;

fn clips(k: &BoKhung) -> Vec<(&'static str, ChuyenDong)> {
    let mut di_toi = ThamSoDiBo::default();
    di_toi.tai_cho = false;
    vec![
        ("di_bo", di_bo(k, &ThamSoDiBo::default()).unwrap().cd),
        ("di_toi", di_bo(k, &di_toi).unwrap().cd),
        ("chay", chay(k, &ThamSo::moi(30.0)).unwrap().cd),
        ("quay_nguoi", quay_nguoi(k, &ThamSo::moi(30.0)).unwrap().cd),
        ("thu_bien_do", thu_bien_do(k, 30.0).unwrap().cd),
    ]
}

/// Gai của mảng vị trí `p` (đã chèn) theo đúng đường của `do_gia_toc_chi_tiet`.
fn gai_mang(cd: &ChuyenDong, p: &[V3], b: usize, dich: V3) -> f64 {
    thong_ke_gia_toc(&gia_toc_mang(p, b, cd.fps as f64, cd.lap, dich)).gai
}
fn chen(p: &[V3], b: usize, ds: &[(usize, usize, V3)]) -> Vec<V3> {
    let mut q = p.to_vec();
    for &(f, j, d) in ds {
        q[f * b + j] += d;
    }
    q
}

#[test]
fn clip_that_tron_duoi_4_va_so_cu_moi() {
    let k = khung_gia(0, true, &[]);
    println!("clip            F  lap   a_max   gai(moi)  max/p95(cu)");
    let mut cu = vec![];
    for (ten, cd) in clips(&k) {
        let t = xuong_dong_do::gia_toc::do_gia_toc_chi_tiet(&k, &cd);
        let c = t.max / t.p95.max(1e-3);
        println!("{ten:<12} {:>4}  {:<5} {:>7.2}  {:>7.3}  {:>7.2}", cd.so_khung, cd.lap, t.max, t.gai, c);
        cu.push((ten, c));
        assert!(t.gai <= NGUONG_GAI && t.gai.is_finite(), "{ten}: gai {}", t.gai);
    }
    println!("max/p95 (cách cũ, tính lại ở đây trên p95 mọi khớp): {cu:?}");
}

/// Chèn lệch vị trí MỘT khung ở nhiều khớp/khung (lưới 462 ca mỗi mức: 5 clip × khung × 7 khớp × 2 hướng).
/// TIÊU CHUẨN (quyết định 2026-12-11, điều phối theo uỷ quyền người dùng, đổi tiêu chuẩn có nguồn):
/// từ 3 cm bắt (gai > 4) ≥ 99 % ca; từ 5 cm bắt 100 %; ca 2 cm và nhỏ hơn (1; 0,5) chỉ ghi số, không assert.
/// Ghi chú TỒN: lỗ gối/mũi chân, hai khung liền không bắt, cụm 3 khung sát đầu/cuối clip không lặp bị tính oan.
#[test]
fn gai_gia_mot_khung_vao_clip_that_bi_bat() {
    let k = khung_gia(0, true, &[]);
    let b = k.so_xuong();
    let khop: Vec<(&str, usize)> = [TenVrm::Hips, TenVrm::Head, TenVrm::LeftHand, TenVrm::RightFoot, TenVrm::LeftLowerLeg, TenVrm::RightUpperArm, TenVrm::LeftToes]
        .iter()
        .filter_map(|t| k.vrm_xuong(*t).map(|i| (t.ten(), i)))
        .collect();
    let muc = [0.5, 1.0, 2.0, 3.0, 5.0];
    let mut lot = vec![vec![]; muc.len()];
    let mut tong = 0usize;
    for (ten, cd) in clips(&k) {
        let p = vi_tri_khop(&k, &cd);
        let dich = if cd.lap { dich_chu_ky(&cd, &p, b) } else { V3::ZERO };
        let n = cd.so_khung;
        let khung_chen: Vec<usize> = if cd.lap { vec![0, 1, n / 3, n / 2, n - 2, n - 1] } else { vec![0, 1, 2, 3, n / 2, n - 4, n - 3, n - 2, n - 1] };
        for &f in &khung_chen {
            for &(tj, j) in &khop {
                for h in [V3::new(0.0, 1.0, 0.0), V3::new(0.6, 0.0, 0.8)] {
                    tong += 1;
                    for (m, &cm) in muc.iter().enumerate() {
                        let g = gai_mang(&cd, &chen(&p, b, &[(f, j, h * (cm * 0.01))]), b, dich);
                        if g <= NGUONG_GAI { lot[m].push(format!("{ten} f={f}/{n} {tj} {cm}cm gai={g:.2}")); }
                    }
                }
            }
        }
    }
    let n_muc = tong / 1; // mỗi mức có `tong` ca
    println!("{n_muc} ca mỗi mức; số ca LỌT (gai ≤ 4) theo cm: {:?}", muc.iter().zip(&lot).map(|(c, l)| (*c, l.len())).collect::<Vec<_>>());
    for (c, l) in muc.iter().zip(&lot).filter(|x| *x.0 >= 2.0) { for s in l.iter().take(6) { println!("  LỌT {c} cm: {s}"); } }
    let (l3, l5) = (lot[3].len(), lot[4].len());
    assert!(l3 * 100 <= tong, "3 cm: {l3}/{tong} ca lọt (cần ≥ 99 % bị bắt); ví dụ {:?}", &lot[3][..l3.min(6)]);
    assert!(l5 == 0, "5 cm: {l5}/{tong} ca lọt (cần 100 % bị bắt); ví dụ {:?}", &lot[4][..l5.min(6)]);
}


/// Độ nhạy: tỉ lệ ca BỊ BẮT (> 4) theo độ lệch chèn (cm), trên khung "trong" clip, 7 khớp, 4 khung; và δ nhỏ nhất bắt được MỌI ca.
#[test]
fn do_nhay_theo_do_lech() {
    let k = khung_gia(0, true, &[]);
    let b = k.so_xuong();
    let js: Vec<usize> = [TenVrm::Hips, TenVrm::Head, TenVrm::LeftHand, TenVrm::RightFoot, TenVrm::LeftLowerLeg, TenVrm::RightUpperArm, TenVrm::LeftToes].iter().filter_map(|t| k.vrm_xuong(*t)).collect();
    let cms = [0.5, 1.0, 2.0, 3.0, 5.0, 8.0, 12.0, 20.0, 50.0];
    for (ten, cd) in clips(&k) {
        let p = vi_tri_khop(&k, &cd);
        let dich = if cd.lap { dich_chu_ky(&cd, &p, b) } else { V3::ZERO };
        let n = cd.so_khung;
        let fs = [n / 5 + 2, n / 3 + 2, n / 2, 2 * n / 3 + 1];
        let mut dong = String::new();
        let mut min_het = None;
        for &cm in &cms {
            let (mut bat, mut tong) = (0, 0);
            for &f in &fs {
                for &j in &js {
                    tong += 1;
                    if gai_mang(&cd, &chen(&p, b, &[(f, j, V3::new(0.0, 1.0, 0.0) * (cm * 0.01))]), b, dich) > NGUONG_GAI { bat += 1; }
                }
            }
            if bat == tong && min_het.is_none() { min_het = Some(cm); }
            dong += &format!(" {cm}cm:{bat}/{tong}");
        }
        println!("{ten:<12} bắt được (>4):{dong}; δ nhỏ nhất bắt MỌI ca: {min_het:?} cm");
    }
}

/// Mối nối clip lặp + khung đầu/cuối clip KHÔNG lặp, tách riêng để ghi rõ lỗ hổng (nếu có).
#[test]
fn dau_cuoi_clip_khong_lap_va_moi_noi() {
    let k = khung_gia(0, true, &[]);
    let b = k.so_xuong();
    let j = k.vrm_xuong(TenVrm::LeftHand).unwrap();
    let h = V3::new(0.0, 0.02, 0.0);
    for (ten, cd) in clips(&k) {
        let p = vi_tri_khop(&k, &cd);
        let dich = if cd.lap { dich_chu_ky(&cd, &p, b) } else { V3::ZERO };
        let n = cd.so_khung;
        let g = |f: usize| gai_mang(&cd, &chen(&p, b, &[(f, j, h)]), b, dich);
        let ds: Vec<(usize, f64)> = [0, 1, 2, n - 3, n - 2, n - 1].iter().map(|&f| (f, g(f))).collect();
        println!("{ten:<12} lap={} gai khi chèn 2 cm ở tay trái tại khung 0,1,2,F-3,F-2,F-1: {ds:.1?}", cd.lap);
        if cd.lap {
            assert!(ds.iter().all(|x| x.1 > NGUONG_GAI), "{ten}: gai giả 2 cm ở mối nối/đầu/cuối clip lặp lọt (≤ 4): {ds:.2?}");
        } else {
            // Khung 0, 1, F-2, F-1 của clip không lặp: không đủ khung kề ngược chiều → ghi LỖ HỔNG nếu lọt.
            for &(f, v) in &ds {
                if v <= NGUONG_GAI { println!("  LỖ HỔNG: {ten} khung {f}/{n} (đầu/cuối clip không lặp) gai {v:.2} ≤ 4"); }
            }
            assert!(ds[2].1 > NGUONG_GAI && ds[3].1 > NGUONG_GAI, "{ten}: khung 2 và F-3 phải bắt được: {ds:?}");
        }
    }
}

/// Phản biện: gai nhỏ (2–5 mm), hai khung liền, ba khung liền, khớp gần đứng yên.
#[test]
fn phan_bien_gai_nho_hai_khung_khop_dung_yen() {
    let k = khung_gia(0, true, &[]);
    let b = k.so_xuong();
    let j_tay = k.vrm_xuong(TenVrm::LeftHand).unwrap();
    for (ten, cd) in clips(&k).into_iter().filter(|c| matches!(c.0, "di_bo" | "chay" | "quay_nguoi")) {
        let p = vi_tri_khop(&k, &cd);
        let dich = if cd.lap { dich_chu_ky(&cd, &p, b) } else { V3::ZERO };
        let n = cd.so_khung;
        let f = n / 2;
        let g0 = gai_mang(&cd, &p, b, dich);
        let up = V3::new(0.0, 1.0, 0.0);
        let nho: Vec<String> = [2.0, 3.0, 5.0, 10.0].iter().map(|mm| format!("{mm}mm→{:.2}", gai_mang(&cd, &chen(&p, b, &[(f, j_tay, up * (mm * 1e-3))]), b, dich))).collect();
        let hai: Vec<String> = [5.0, 10.0, 20.0].iter().map(|mm| format!("{mm}mm→{:.2}", gai_mang(&cd, &chen(&p, b, &[(f, j_tay, up * (mm * 1e-3)), (f + 1, j_tay, up * (mm * 1e-3))]), b, dich))).collect();
        let ba: Vec<String> = [10.0, 20.0].iter().map(|mm| format!("{mm}mm→{:.2}", gai_mang(&cd, &chen(&p, b, &[(f, j_tay, up * (mm * 1e-3)), (f + 1, j_tay, up * (mm * 1e-3)), (f + 2, j_tay, up * (mm * 1e-3))]), b, dich))).collect();
        println!("{ten:<12} nền {g0:.2}; gai nhỏ một khung tay trái: {nho:?}; HAI khung liền: {hai:?}; BA khung liền (theo quyết định không tính): {ba:?}");
        // Khớp gần đứng yên: khớp có gia tốc max nhỏ nhất nhưng > 0 trong clip.
        let a = gia_toc_mang(&p, b, cd.fps as f64, cd.lap, dich);
        let nf = a.a.len() / b;
        let mut yen: Vec<(usize, f64)> = (0..b).map(|j| (j, (0..nf).map(|ff| a.a[ff * b + j]).fold(0.0, f64::max))).filter(|x| x.1 > 1e-4).collect();
        yen.sort_by(|x, y| x.1.total_cmp(&y.1));
        if let Some(&(jy, am)) = yen.first() {
            let rs: Vec<String> = [2.0, 5.0, 10.0, 20.0].iter().map(|mm| format!("{mm}mm→{:.1}", gai_mang(&cd, &chen(&p, b, &[(f, jy, V3::new(0.0, mm * 1e-3, 0.0))]), b, dich))).collect();
            println!("   khớp gần đứng yên nhất: {} (gia tốc max {am:.4}): {rs:?}", k.xuong[jy].ten);
        }
    }
}

/// Gai chỉ ở XOAY: đổi xoay một khung (±15° quanh x) của xương có con (bàn tay) và xương lá (ngón xa / mũi chân).
#[test]
fn gai_chi_o_xoay() {
    let k = khung_gia(0, true, &[]);
    for (ten, cd0) in clips(&k).into_iter().filter(|c| matches!(c.0, "di_bo" | "quay_nguoi")) {
        let (_, g0) = do_gia_toc(&k, &cd0);
        let n = cd0.so_khung;
        for (nhan, t) in [("LeftHand (có ngón con)", TenVrm::LeftHand), ("LeftUpperArm", TenVrm::LeftUpperArm), ("LeftToes (lá)", TenVrm::LeftToes), ("LeftIndexDistal (lá)", TenVrm::LeftIndexDistal)] {
            let Some(i) = k.vrm_xuong(t) else { continue };
            let mut cd = cd0.clone();
            let o = cd.o(n / 2, i);
            cd.xoay[o] = cd.xoay[o] * glam::Quat::from_axis_angle(glam::Vec3::X, 15f32.to_radians());
            let (am, g) = do_gia_toc(&k, &cd);
            println!("{ten:<10} xoay một khung +15° tại {nhan}: gia tốc max {am:.2}, gai {g:.2} (nền {g0:.2}){}", if g <= NGUONG_GAI { "  → LỖ HỔNG (không bắt)" } else { "" });
        }
    }
}

/// NaN ở bất kỳ vị trí/khung nào → gai = +∞ (FAIL), cả đường ChuyenDong.
#[test]
fn nan_la_fail() {
    let k = khung_gia(0, true, &[]);
    let b = k.so_xuong();
    for (ten, cd) in clips(&k) {
        let p = vi_tri_khop(&k, &cd);
        let dich = if cd.lap { dich_chu_ky(&cd, &p, b) } else { V3::ZERO };
        for f in [0, cd.so_khung / 2, cd.so_khung - 1] {
            let g = gai_mang(&cd, &chen(&p, b, &[(f, 3, V3::NAN)]), b, dich);
            assert!(g.is_infinite() && g > 0.0, "{ten} f={f}: NaN → gai {g}");
        }
        let mut c2 = cd.clone();
        let o = c2.o(cd.so_khung / 2, 0);
        c2.tinh_tien[o] = glam::Vec3::NAN;
        let (_, g) = do_gia_toc(&k, &c2);
        println!("{ten:<12} tinh_tien NaN một khung → gai {g}");
        assert!(g.is_infinite(), "{ten}: do_gia_toc không báo NaN");
    }
}
