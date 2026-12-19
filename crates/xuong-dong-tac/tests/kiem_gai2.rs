//! Kiểm độc lập chỉ số GAI (đợt 6, phần đếm): chỉ ĐO và in (không hạ yêu cầu của `kiem_gai.rs`, vẫn đỏ nếu còn ca lọt).
//! - số ca lọt (gai ≤ 4) theo mức lệch 0,5/1/2/3/5 cm, trên cùng lưới clip × khung × khớp × hướng với `kiem_gai.rs`;
//! - danh sách ca lọt ở 2 cm;
//! - hai khung liền, cụm 3 khung (giữa clip và gần đầu/cuối clip không lặp).
use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia_toc::{gia_toc_mang, thong_ke_gia_toc, vi_tri_khop};
use xuong_dong_do::lap_kin::dich_chu_ky;
use xuong_dong_tac::chay::chay;
use xuong_dong_tac::di_bo::di_bo;
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::quay_nguoi::quay_nguoi;
use xuong_dong_tac::thu_bien_do::thu_bien_do;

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
fn gai(cd: &ChuyenDong, p: &[V3], b: usize, dich: V3) -> f64 {
    thong_ke_gia_toc(&gia_toc_mang(p, b, cd.fps as f64, cd.lap, dich)).gai
}
fn chen(p: &[V3], b: usize, ds: &[(usize, usize, V3)]) -> Vec<V3> {
    let mut q = p.to_vec();
    for &(f, j, d) in ds {
        q[f * b + j] += d;
    }
    q
}
const HUONG: [(&str, V3); 2] = [("dọc", V3::new(0.0, 1.0, 0.0)), ("ngang", V3::new(0.6, 0.0, 0.8))];

#[test]
fn dem_lot_theo_muc_lech() {
    let k = khung_gia(0, true, &[]);
    let b = k.so_xuong();
    let tens = [TenVrm::Hips, TenVrm::Head, TenVrm::LeftHand, TenVrm::RightFoot, TenVrm::LeftLowerLeg, TenVrm::RightUpperArm, TenVrm::LeftToes];
    let khop: Vec<(&str, usize)> = tens.iter().filter_map(|t| k.vrm_xuong(*t).map(|i| (t.ten(), i))).collect();
    let muc = [0.5, 1.0, 2.0, 3.0, 5.0];
    let mut lot_theo_muc = vec![(0usize, 0usize); muc.len()];
    let mut ds2 = vec![];
    let mut ds1_khop: std::collections::BTreeMap<String, usize> = Default::default();
    for (ten, cd) in clips(&k) {
        let p = vi_tri_khop(&k, &cd);
        let dich = if cd.lap { dich_chu_ky(&cd, &p, b) } else { V3::ZERO };
        let n = cd.so_khung;
        let fs: Vec<usize> = if cd.lap { vec![0, 1, n / 3, n / 2, n - 2, n - 1] } else { vec![0, 1, 2, 3, n / 2, n - 4, n - 3, n - 2, n - 1] };
        for &f in &fs {
            for &(tj, j) in &khop {
                for (hn, h) in HUONG {
                    for (m, &cm) in muc.iter().enumerate() {
                        let g = gai(&cd, &chen(&p, b, &[(f, j, h * (cm * 0.01))]), b, dich);
                        lot_theo_muc[m].1 += 1;
                        if g <= 4.0 {
                            lot_theo_muc[m].0 += 1;
                            if cm == 2.0 { ds2.push(format!("{ten} f={f}/{n} {tj} {hn} gai={g:.2}")); }
                            if cm == 1.0 { *ds1_khop.entry(format!("{ten}/{tj}")).or_default() += 1; }
                        }
                    }
                }
            }
        }
    }
    for (m, &cm) in muc.iter().enumerate() {
        println!("lệch {cm} cm: {} / {} ca lọt (gai ≤ 4)", lot_theo_muc[m].0, lot_theo_muc[m].1);
    }
    println!("ca lọt ở 2 cm ({}):", ds2.len());
    for x in &ds2 { println!("  {x}"); }
    println!("ca lọt ở 1 cm theo clip/khớp: {ds1_khop:?}");
}

/// Hai khung liền và cụm 3 khung (2 cm): giữa clip; clip không lặp gần đầu/cuối (khung 0..2, 1..3, 2..4, F−5..F−3, F−3..F−1).
#[test]
fn hai_khung_lien_va_cum_ba_khung() {
    let k = khung_gia(0, true, &[]);
    let b = k.so_xuong();
    let tens = [TenVrm::LeftHand, TenVrm::RightFoot, TenVrm::Head, TenVrm::LeftLowerLeg];
    for (ten, cd) in clips(&k) {
        let p = vi_tri_khop(&k, &cd);
        let dich = if cd.lap { dich_chu_ky(&cd, &p, b) } else { V3::ZERO };
        let n = cd.so_khung;
        let up = V3::new(0.0, 0.02, 0.0);
        let mut hai: Vec<f64> = vec![];
        let mut ba: Vec<(String, f64)> = vec![];
        for t in tens {
            let Some(j) = k.vrm_xuong(t) else { continue };
            let g = |fs: &[usize]| gai(&cd, &chen(&p, b, &fs.iter().map(|&f| (f, j, up)).collect::<Vec<_>>()), b, dich);
            hai.push(g(&[n / 2, n / 2 + 1]));
            ba.push((format!("{} giữa", t.ten()), g(&[n / 2, n / 2 + 1, n / 2 + 2])));
            if !cd.lap {
                for tu in [0usize, 1, 2, n - 5, n - 4, n - 3] {
                    ba.push((format!("{} [{tu}..{}]", t.ten(), tu + 2), g(&[tu, tu + 1, tu + 2])));
                }
            }
        }
        let max_ba_giua = ba.iter().filter(|x| x.0.ends_with("giữa")).map(|x| x.1).fold(0.0, f64::max);
        let max_ba_bien = ba.iter().filter(|x| !x.0.ends_with("giữa")).map(|x| x.1).fold(0.0, f64::max);
        println!("{ten:<12} (F={n}, lap={}): HAI khung liền 2 cm: {:.2}..{:.2}; BA khung giữa clip max {max_ba_giua:.2}; BA khung ở biên clip không lặp max {max_ba_bien:.2}",
            cd.lap, hai.iter().cloned().fold(f64::MAX, f64::min), hai.iter().cloned().fold(0.0, f64::max));
        if !cd.lap {
            let xau: Vec<_> = ba.iter().filter(|x| !x.0.ends_with("giữa") && x.1 > 4.0).collect();
            println!("   cụm 3 khung ở biên có gai > 4: {xau:.2?}");
        }
        assert!(max_ba_giua <= 4.0, "{ten}: cụm 3 khung GIỮA clip phải không tính: {max_ba_giua}");
    }
}
