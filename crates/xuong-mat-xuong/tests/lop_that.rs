//! MAT-4.3 trên dữ liệu thật (Antonia): 83 rigify + lớp mới rải trên 16 đường. Tiêu chí (04_mat.md): tổng 150–200
//! xương; khoảng cách đều ±15 % trên mỗi đường; Eyes big +1 thì xương bờ mí vẫn trên da < 0,2 mm. Độ đều đo ĐỘC LẬP
//! với hàm rải (`do_deu`): cung thật = đa tuyến điểm của đường trên CHÍNH dáng đó, tham số cung của đầu xương =
//! chiếu vị trí đầu xương lên đa tuyến (không dùng `tren_duong`/`s_cua`/hàm nào của `rai`); in thêm dây cung 3D
//! (ở khoé môi góc nhọn dây ≪ cung là hình học). Bảng: `cargo test -p xuong-mat-xuong --release --test lop_that -- --nocapture`.

#[allow(dead_code)]
mod chung;
mod kc_da;
mod nap_mat;

use kc_da::LuoiBam;
use std::collections::BTreeSet;
use xuong_kieu::kieu::Vec3;
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::cay::kiem_cay;
use xuong_mat_xuong::duong::vi_tri_be_mat;
use xuong_mat_xuong::kieu::{BoXuongPhim, SO_XUONG_RIGIFY};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::rigify::dung_rigify;

const DEU: f32 = 0.15;
const TREN_DA_MI: f64 = 2e-4;

/// (tham số cung, khoảng cách) của điểm gần `q` nhất trên đa tuyến `p` (kín: thêm đoạn khép).
fn chieu_cung(p: &[Vec3], kin: bool, q: Vec3) -> (f32, f32) {
    let so = if kin { p.len() } else { p.len() - 1 };
    let (mut s, mut tot) = (0.0f32, (0.0f32, f32::INFINITY));
    for k in 0..so {
        let (a, b) = (p[k], p[(k + 1) % p.len()]);
        let e = b - a;
        let t = if e.length_squared() > 0.0 { ((q - a).dot(e) / e.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        let kc = (a + e * t).distance(q);
        if kc < tot.1 {
            tot = (s + t * e.length(), kc);
        }
        s += e.length();
    }
    tot
}

/// Độ đều ĐỘC LẬP: (max |khoảng cung/tb − 1|, max |dây 3D/tb − 1|, đầu xương cách đường xa nhất (m)) của các
/// đầu xương `q` (theo thứ tự) trên đường điểm `p`. Đường kín tính cả khoảng khép.
fn do_deu(p: &[Vec3], kin: bool, q: &[Vec3]) -> (f32, f32, f32) {
    let dai: f32 = p.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() + if kin { p[0].distance(p[p.len() - 1]) } else { 0.0 };
    let sc: Vec<(f32, f32)> = q.iter().map(|&x| chieu_cung(p, kin, x)).collect();
    let mut cung: Vec<f32> = sc.windows(2).map(|w| w[1].0 - w[0].0).collect();
    let mut day: Vec<f32> = q.windows(2).map(|w| w[0].distance(w[1])).collect();
    if kin {
        cung = cung.iter().map(|c| c.rem_euclid(dai)).collect();
        cung.push((sc[0].0 - sc[sc.len() - 1].0).rem_euclid(dai));
        day.push(q[q.len() - 1].distance(q[0]));
    }
    assert!(cung.iter().all(|&c| c > 0.0), "đầu xương không theo thứ tự dọc đường: {cung:?}");
    let lech = |v: &[f32]| {
        let tb = v.iter().sum::<f32>() / v.len() as f32;
        v.iter().map(|x| (x / tb - 1.0).abs()).fold(0.0, f32::max)
    };
    (lech(&cung), lech(&day), sc.iter().map(|x| x.1).fold(0.0, f32::max))
}

/// Đầu xương lớp mới trên đường `ten` (theo thứ tự rải) ở lưới `dinh`.
fn dau_tren(bo: &BoXuongPhim, ten: &str, dinh: &[Vec3]) -> Vec<Vec3> {
    (0..bo.tren_duong.len()).filter(|&k| bo.tren_duong[k].duong == ten).map(|k| bo.xuong[bo.so_rigify + k].dau.vi_tri(dinh)).collect()
}

#[test]
fn lop_that() {
    let Some(du) = nap_mat::nap() else { return };
    let nen = &du.dang[0];
    let be = BeMat::moi(nen, &du.tam_da).unwrap();
    let duong = dung_duong_mat(&be, &du.moc).expect("16 đường");
    let rig = dung_rigify(&du.nguon.khop, &du.nguon.nhom).expect("rigify");
    let t0 = std::time::Instant::now();
    let bo = dung_lop(&be, &duong, &rig.xuong, &bang_lop()).expect("lớp xương");
    let ms = t0.elapsed().as_secs_f64() * 1e3;

    // 1. Tổng, tên duy nhất, cây hợp lệ, khớp hợp lệ.
    let tong = bo.xuong.len();
    println!("xương: rigify {} + lớp mới {} = {tong} (tiêu chí 150–200; đích 170 ± 20); rải {ms:.1} ms", bo.so_rigify, tong - bo.so_rigify);
    assert_eq!(bo.so_rigify, SO_XUONG_RIGIFY);
    assert!((150..=200).contains(&tong), "{tong}");
    let ten: BTreeSet<&str> = bo.xuong.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten.len(), tong, "tên xương trùng");
    kiem_cay(&bo.xuong).unwrap();
    assert!(bo.xuong.iter().all(|x| x.dau.kiem(nen.len()).is_ok() && x.duoi.kiem(nen.len()).is_ok()));
    assert!(bo.xuong[bo.so_rigify..].iter().all(|x| x.dau.vi_tri(nen).distance(x.duoi.vi_tri(nen)) > 1e-4));

    // 2. Cách đều ±15 % theo cung thật trên mỗi đường (đo độc lập), ở mọi dáng; tiêu chí ở lưới nghỉ.
    println!("{:<16} {:>4} {}", "đường", "xương", du.ten_dang.iter().map(|t| format!("{t:>22}")).collect::<String>());
    println!("{:<21} {}", "", du.ten_dang.iter().map(|_| format!("{:>22}", "cung% / dây%")).collect::<String>());
    let (mut cung_max, mut cach_duong, mut day_ho) = (vec![0.0f32; du.dang.len()], 0.0f32, 0.0f32);
    for d in &duong {
        let mut dong = String::new();
        let so = dau_tren(&bo, &d.ten, nen).len();
        for (k, dinh) in du.dang.iter().enumerate() {
            let (c, y, kc) = do_deu(&vi_tri_be_mat(d, dinh).unwrap(), d.kin, &dau_tren(&bo, &d.ten, dinh));
            cung_max[k] = cung_max[k].max(c);
            if k == 0 && !d.kin {
                day_ho = day_ho.max(y);
            }
            cach_duong = cach_duong.max(kc);
            dong += &format!("{:>22}", format!("{:.2} / {:.1}", c * 100.0, y * 100.0));
        }
        println!("{:<16} {so:>4} {dong}", d.ten);
    }
    println!("lệch đều theo cung thật max mỗi dáng (%): {:?}", cung_max.iter().map(|x| (x * 1e4).round() / 100.0).collect::<Vec<_>>());
    println!("đầu xương cách đường (đa tuyến) xa nhất: {:.5} mm", cach_duong * 1e3);
    assert!(cach_duong < 1e-4, "đầu xương không nằm trên đường");
    // Tiêu chí đo trên lưới nghỉ (nơi rải). Dáng khác: xương gắn tổ hợp đỉnh nên co giãn theo da (mí ở Eyes big ±1
    // lệch tới ~40 %) — chỉ in, chờ người dùng quyết có cần giữ đều ở mọi dáng không.
    assert!(cung_max[0] <= DEU, "lệch đều lưới nghỉ {} > 15 %", cung_max[0]);
    // Dây 3D: đường hở cũng đều ±15 %; vòng viền môi ngoài thì không (hai xương kẹp khoé miệng nằm trên hai nhánh
    // của góc nhọn ~16°, dây ≪ cung là hình học).
    println!("lệch đều theo dây 3D max, đường hở, lưới nghỉ: {:.2} %", day_ho * 100.0);
    assert!(day_ho <= DEU, "dây 3D đường hở lệch {day_ho}");

    // Đối xứng số xương: mỗi nhóm <vùng>.<hàng> có số xương .L = .R; hai đầu xương lớp mới không trùng nhau.
    let mut dem: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    for x in &bo.xuong[bo.so_rigify..] {
        let ps: Vec<&str> = x.ten.split('.').collect();
        let e = dem.entry(format!("{}.{}", ps[0], ps[1])).or_default();
        if ps[2] == "L" { e.0 += 1 } else { e.1 += 1 }
    }
    println!("số xương L/R mỗi nhóm: {dem:?}");
    assert!(dem.values().all(|(l, r)| l == r), "lệch số xương L/R");
    let moi: Vec<Vec3> = bo.xuong[bo.so_rigify..].iter().map(|x| x.dau.vi_tri(nen)).collect();
    let gan = (0..moi.len()).flat_map(|i| (i + 1..moi.len()).map(move |j| (i, j))).map(|(i, j)| (moi[i].distance(moi[j]), i, j)).fold((f32::INFINITY, 0, 0), |a, b| if b.0 < a.0 { b } else { a });
    let ten_moi = |k: usize| &bo.xuong[bo.so_rigify + k].ten;
    println!("hai đầu xương lớp mới gần nhau nhất: {:.3} mm ({} – {})", gan.0 * 1e3, ten_moi(gan.1), ten_moi(gan.2));

    // 3. Đầu/đuôi mọi xương lớp mới trên da ở mọi dáng; bờ mí ở Eyes big +1 < 0,2 mm.
    let mo = du.ten_dang.iter().position(|t| t == "eyes_big_p1").expect("dáng eyes_big_p1");
    for (k, dinh) in du.dang.iter().enumerate() {
        let bam = LuoiBam::moi(dinh, &du.tam_da, 0.004);
        let (mut mi, mut tat) = (0.0f64, 0.0f64);
        for (x, c) in bo.xuong[bo.so_rigify..].iter().zip(&bo.tren_duong) {
            let kc = bam.kc(x.dau.vi_tri(dinh).as_dvec3()).max(bam.kc(x.duoi.vi_tri(dinh).as_dvec3()));
            tat = tat.max(kc);
            if c.duong.starts_with("bo_mi_") {
                mi = mi.max(kc);
            }
        }
        println!("dáng {:<14} cách da max: xương bờ mí {:.5} mm, mọi xương lớp mới {:.5} mm", du.ten_dang[k], mi * 1e3, tat * 1e3);
        if k == mo {
            assert!(mi < TREN_DA_MI, "bờ mí Eyes big +1 cách da {mi}");
        }
        assert!(tat < TREN_DA_MI);
    }
}
