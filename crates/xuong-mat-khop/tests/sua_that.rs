//! MAT-6.2 trên dữ liệu thật (Antonia): hình sửa từ phần dư sau khớp xương MAT-6.1 (xương răng khoá).
//! Tiêu chí (04_mat.md): xương + sửa so với L3: RMS ≤ 0,2 mm, max ≤ 0,8 mm (chấm trên đỉnh DA như MAT-6.1: RMS trên
//! vùng đích |L3| ≥ 2 % max, max trên mọi đỉnh da); ở Eyes big +1 vẫn khép mí ≤ 0,3 mm (eyeBlink L/R = 1, xương ở
//! dáng mới + hình sửa đưa sang dáng mới bằng `sua_theo_dang`). Khe mắt đo ĐỘC LẬP bằng phép đo của MAT-5.2
//! (`xuong-mat-vung/tests/do_mat::khe_cot`: cột 1 mm nhìn thẳng −z, nhãn cầu thấy trước da), giữa hai khoé.
//! Lưới cứng: hình sửa không đụng đỉnh không phải da → răng vẫn đứng yên (dời = 0) và cứng (Kabsch).
//! Bảng: `cargo test -p xuong-mat-khop --release --test sua_that -- --nocapture`.

#[path = "../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
mod cung;
#[path = "../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
mod dung;
#[path = "../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;

use dung::CaThat;
use glam::DVec3;
use std::time::Instant;
use xuong_kieu::kieu::{Hinh, Vec3};
use xuong_mat_hinh::khung_dinh::khung_dinh;
use xuong_mat_khop::gia_luoi::lbs_gia;
use xuong_mat_khop::cap_khep::TY_LE_GAN;
use xuong_mat_khop::kieu::{HinhSua, KhungDinh, NutArkit};
use xuong_mat_khop::sua::TY_LE_BO;
use xuong_mat_khop::{ap_hinh_sua, cap_khep_tu_hinh, sua_theo_dang, sua_tu_khop, NhanCau};

const RMS_MM: f64 = 0.2;
const MAX_MM: f64 = 0.8;
const KHE_MM: f32 = 0.3;
/// Dời khối răng tối đa (mm): như MAT-6.1, 1 µm = "bằng 0" tới làm tròn f32 của LBS ở toạ độ ~1,5 m.
const DOI_RANG_MM: f64 = 1e-3;

/// Sai số trên da (mm): (max mọi đỉnh da, RMS vùng đích da).
fn do_da(dat: &[Vec3], nen: &[Vec3], dich: &Hinh, la_da: &[bool]) -> (f64, f64) {
    let mut muc: Vec<DVec3> = nen.iter().map(|p| p.as_dvec3()).collect();
    dich.chi_so.iter().zip(&dich.delta).for_each(|(&i, d)| muc[i as usize] += d.as_dvec3());
    let l3 = |i: usize| muc[i].distance(nen[i].as_dvec3());
    let lon = (0..nen.len()).map(l3).fold(0.0, f64::max);
    let (mut mx, mut s, mut d) = (0.0f64, 0.0f64, 0usize);
    for i in (0..nen.len()).filter(|&i| la_da[i]) {
        let e = dat[i].as_dvec3().distance(muc[i]) * 1e3;
        mx = mx.max(e);
        if l3(i) >= 0.02 * lon {
            (s, d) = (s + e * e, d + 1);
        }
    }
    (mx, (s / d.max(1) as f64).sqrt())
}

/// Khe mắt lớn nhất (mm) bên `ben` (0 = L, +x) trên lưới `p` của dáng `k`: cột 1 mm giữa hai khoé (khớp
/// `joint_lid.T.{B}_head` / `.003_tail` ở dáng `k`), da trong 60 mm quanh tâm mắt, mắt cùng bên.
fn khe(ca: &CaThat, k: usize, p: &[Vec3], ben: usize) -> f32 {
    let nen = &ca.du.dang[k];
    let ben_cua = |i: u32| usize::from(nen[i as usize].x < 0.0);
    let mat: Vec<[u32; 3]> = ca.du.tam.iter().copied().filter(|t| t.iter().all(|&i| ca.loai[i as usize] == 1 && ben_cua(i) == ben)).collect();
    let dm: Vec<u32> = mat.iter().flatten().copied().collect();
    let c = dm.iter().map(|&i| nen[i as usize]).sum::<Vec3>() / dm.len() as f32;
    let tg = |ds: &[[u32; 3]], r: f32| -> Vec<[Vec3; 3]> {
        ds.iter().filter(|t| t.iter().any(|&i| nen[i as usize].distance(c) < r)).map(|t| t.map(|i| p[i as usize])).collect()
    };
    let (da, mt) = (tg(&ca.du.tam_da, 0.06), tg(&mat, 0.02));
    let b = ["L", "R"][ben];
    let kx = |t: &str| ca.du.nguon.khop.tim(&format!("joint_lid.T.{b}{t}")).expect("khớp khoé").vi_tri(nen).x;
    let (x0, x1) = (kx("_head").min(kx(".003_tail")), kx("_head").max(kx(".003_tail")));
    let (mut lon, mut x) = (0.0f32, x0);
    while x < x1 {
        lon = lon.max(do_mat::khe_cot(&da, &mt, x, 1e-3, (c.y - 0.015, c.y + 0.015), 2e-5));
        x += 1e-3;
    }
    lon * 1e3
}

/// Nhãn cầu hai bên ở dáng `k`: tâm = khớp `joint_eye.{B}_head` (đi theo dáng), bán kính = xa nhất tới đỉnh mắt.
fn nhan_cau(ca: &CaThat, k: usize) -> Vec<NhanCau> {
    let p = &ca.du.dang[k];
    ["L", "R"].iter().enumerate().map(|(ben, b)| {
        let tam = ca.du.nguon.khop.tim(&format!("joint_eye.{b}_head")).expect("khớp mắt").vi_tri(p);
        let r = (0..p.len()).filter(|&i| ca.loai[i] == 1 && usize::from(p[i].x < 0.0) == ben).map(|i| p[i].distance(tam)).fold(0.0f32, f32::max);
        NhanCau { tam, ban_kinh: r }
    }).collect()
}

/// Lún vào nhãn cầu bên `ben` (thông tin, không phải tiêu chí 6.2): trong các đỉnh `ds`, số đỉnh da nằm trong
/// nhãn cầu ở `p` mà lúc nghỉ (dáng `k`) còn ngoài, và độ lún sâu nhất (mm).
fn lun(ca: &CaThat, k: usize, p: &[Vec3], ben: usize, ds: &[u32]) -> (usize, f32) {
    let nen = &ca.du.dang[k];
    let mat: Vec<[u32; 3]> = ca.du.tam.iter().copied().filter(|t| t.iter().all(|&i| ca.loai[i as usize] == 1 && usize::from(nen[i as usize].x < 0.0) == ben)).collect();
    let (m0, m1) = (do_mat::MatDo::moi(nen, &mat), do_mat::MatDo::moi(p, &mat));
    ds.iter().map(|&i| i as usize).filter(|&i| ca.loai[i] == 0 && m0.kc(nen[i]) >= 0.0).map(|i| m1.kc(p[i])).filter(|&d| d < 0.0)
        .fold((0, 0.0f32), |(c, s), d| (c + 1, s.max(-d * 1e3)))
}

/// Dời lớn nhất (mm) của đỉnh răng và Kabsch lớn nhất (mm) của các thành phần răng: `p` so với `nen`.
fn rang(ca: &CaThat, nen: &[Vec3], p: &[Vec3], tp: &[Vec<usize>]) -> (f64, f64) {
    let (g, q): (Vec<DVec3>, Vec<DVec3>) = (nen.iter().map(|v| v.as_dvec3()).collect(), p.iter().map(|v| v.as_dvec3()).collect());
    let doi = (0..nen.len()).filter(|&i| ca.loai[i] == 2).map(|i| g[i].distance(q[i]) * 1e3).fold(0.0, f64::max);
    (doi, tp.iter().map(|d| cung::lech_cung(&g, &q, d)).fold(0.0, f64::max))
}

/// Bảng 24 núm ở mặt gốc: chỉ xương vs xương + sửa (sau `sua_theo_dang` ở chính mặt gốc). Trả các núm trượt.
fn bang_24(ca: &CaThat, sua: &[HinhSua], dat: &[Vec<Vec3>], khung: &[KhungDinh], tp: &[Vec<usize>]) -> Vec<&'static str> {
    let (nen, la_da) = (&ca.du.dang[0], ca.la_da());
    let mut truot = Vec::new();
    println!("{:<20} {:>7} {:>7} {:>8} {:>8} {:>6} {:>5} {:>9} {:>9}", "núm", "maxX", "RMSX", "maxX+S", "RMSX+S", "đỉnhS", "cặp", "dờiRăng", "KabschR");
    for (k, nut) in ca.nut.iter().enumerate() {
        let mut out = dat[k].clone();
        ap_hinh_sua(&sua[k], 1.0, khung, &mut out);
        let (a, b) = (do_da(&dat[k], nen, &ca.dich[k], &la_da), do_da(&out, nen, &ca.dich[k], &la_da));
        let r = rang(ca, nen, &out, tp);
        let cap = cap_khep_tu_hinh(nen, &ca.dich[k], &la_da, khung, TY_LE_GAN).expect("cặp khép");
        let dat_nut = b.0 <= MAX_MM && b.1 <= RMS_MM && r.0 <= DOI_RANG_MM;
        println!("DO sua_l3_{}_rms_mm={:.4} mm", nut.ten(), b.1);
        println!("DO sua_l3_{}_max_mm={:.4} mm", nut.ten(), b.0);
        println!("DO sua_rang_doi_{}_mm={:.6} mm", nut.ten(), r.0);
        println!("{:<20} {:>7.3} {:>7.3} {:>8.4} {:>8.4} {:>6} {:>5} {:>9.6} {:>9.6} {}", nut.ten(), a.0, a.1, b.0, b.1, sua[k].hinh.chi_so.len(), cap.tren.len(), r.0, r.1, if dat_nut { "ĐẠT" } else { "KHÔNG" });
        if !dat_nut {
            truot.push(nut.ten());
        }
    }
    truot
}


#[test]
fn sua_that() {
    let Some(ca) = CaThat::dung() else { return };
    cung::tu_kiem();
    let (nen, la_da) = (&ca.du.dang[0], ca.la_da());
    let tp: Vec<Vec<usize>> = (0..ca.du.loai_manh.len() as u32).filter(|&m| ca.du.loai_manh[m as usize] == 2).flat_map(|m| cung::thanh_phan(&ca.du.manh, &ca.du.tam, m)).collect();
    let khung0 = khung_dinh(nen, &ca.du.tam_da, &ca.ke_da);
    let dau0 = ca.dau(0);
    let dat: Vec<Vec<Vec3>> = ca.khop.iter().map(|k| lbs_gia(nen, &ca.da, &dau0, &k.xuong)).collect();
    let t = Instant::now();
    let sua: Vec<HinhSua> = ca.nut.iter().zip(&ca.dich).zip(&dat).map(|((&n, d), x)| sua_tu_khop(n, nen, d, x, &khung0, &la_da, TY_LE_BO).expect("hình sửa")).collect();
    let caps: Vec<_> = ca.dich.iter().map(|d| cap_khep_tu_hinh(nen, d, &la_da, &khung0, TY_LE_GAN).expect("cặp")).collect();
    println!("khớp 24 núm (MAT-6.1) {:.2} s; hình sửa + cặp khép 24 núm {:.3} s", ca.giay_khop, t.elapsed().as_secs_f64());
    let lai: Vec<_> = ca.dich.iter().map(|d| cap_khep_tu_hinh(nen, d, &la_da, &khung0, TY_LE_GAN).expect("cặp")).collect();
    assert_eq!(caps, lai, "cặp khép mất tất định");
    let truot = bang_24(&ca, &sua, &dat, &khung0, &tp);
    // Khép mí ở các dáng: xương ở dáng mới (đầu xương bám lưới) + hình sửa đưa sang dáng mới.
    let mut khe_big = Vec::new();
    for ten in ["goc", "eyes_big_p1", "eyes_big_m1", "eyes_round_p1"] {
        let kd = ca.dang(ten);
        let moi = &ca.du.dang[kd];
        let (dau, khung, mat) = (ca.dau(kd), khung_dinh(moi, &ca.du.tam_da, &ca.ke_da), nhan_cau(&ca, kd));
        for (ben, nut) in [NutArkit::EyeBlinkLeft, NutArkit::EyeBlinkRight].into_iter().enumerate() {
            let k = ca.nut.iter().position(|&n| n == nut).expect("blink có L3");
            let x = lbs_gia(moi, &ca.da, &dau, &ca.khop[k].xuong);
            let (mut xk, mut xs) = (x.clone(), x.clone());
            ap_hinh_sua(&sua[k], 1.0, &khung, &mut xk);
            let t = Instant::now();
            let s2 = sua_theo_dang(&sua[k], &caps[k], moi, &x, &ca.ke_da, &khung, &mat).expect("sửa theo dáng");
            let ms = t.elapsed().as_secs_f64() * 1e3;
            assert_eq!(s2, sua_theo_dang(&sua[k], &caps[k], moi, &x, &ca.ke_da, &khung, &mat).expect("lần 2"), "mất tất định");
            ap_hinh_sua(&s2, 1.0, &khung, &mut xs);
            let lech = xs.iter().zip(&xk).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max) * 1e3;
            let r = rang(&ca, moi, &xs, &tp);
            let kq = khe(&ca, kd, &xs, ben);
            let (lk, ls) = (lun(&ca, kd, &xk, ben, &s2.hinh.chi_so), lun(&ca, kd, &xs, ben, &s2.hinh.chi_so));
            println!("DO sua_khe_{ten}_{}_mm={kq:.3} mm", nut.ten());
            println!("dáng {ten:<14} {:<14} khe nghỉ {:.3}; chỉ xương {:.3}; xương + sửa (khung) {:.3}; + khép theo dáng {kq:.3} mm (bù lớn nhất {lech:.3} mm, {ms:.0} ms; răng dời {:.6} / Kabsch {:.6} mm)",
                nut.ten(), khe(&ca, kd, moi, ben), khe(&ca, kd, &x, ben), khe(&ca, kd, &xk, ben), r.0, r.1);
            println!("    lún nhãn cầu (thông tin; số đỉnh da mới lún, sâu nhất mm): xương + sửa (khung) {lk:?}; + khép theo dáng {ls:?}");
            if ten == "goc" {
                // Mặt gốc: cặp gần đúng lệch đích (chỉ sai phần dư nhỏ đã bỏ) → bù rất nhỏ, vẫn đạt tiêu chí so L3.
                let (mx, rms) = do_da(&xs, moi, &ca.dich[k], &ca.la_da());
                println!("DO sua_goc_khep_max_mm={mx:.4} mm");
                println!("DO sua_goc_khep_rms_mm={rms:.4} mm");
                println!("    mặt gốc sau khép theo dáng: max da {mx:.4} / RMS {rms:.4} mm so L3");
                assert!(mx <= MAX_MM && rms <= RMS_MM, "mặt gốc: khép theo dáng làm hỏng tiêu chí ({mx}, {rms})");
            }
            if ten == "eyes_big_p1" {
                khe_big.push((nut.ten(), kq));
            }
        }
    }
    println!("DO sua_nut_dat={} /24", 24 - truot.len());
    println!("đạt bảng 24 núm: {}/24; trượt {truot:?}; Eyes big +1 khe: {khe_big:?} (≤ {KHE_MM})", 24 - truot.len());
    assert!(truot.is_empty(), "trượt {truot:?}");
    assert!(khe_big.iter().all(|k| k.1 <= KHE_MM), "Eyes big +1 chưa khép: {khe_big:?}");
}
