//! Chẩn đoán (`#[ignore]`, CHỈ IN SỐ, không ngưỡng): áo lệch thân sau `mac_nghi` (2026-12-15). Ba bộ chuẩn trên thân A,
//! mỗi mảnh ở từng giai đoạn: `tho` (GLB thô) → `co` (×tỉ lệ cao) → `mac` (đường app CŨ, giữ lại trong test: phân loại
//! trên hình thô, không căn) → `mac_moi` (`mac_nghi` thật: căn cứng cả bộ + giày + tu_the) → `tu_the` (như mac cũ,
//! bật `ThamSoVua::tu_the`) → thử căn cứng cả bộ: `doi` (co + MỘT phép tịnh tiến cả bộ, `lech_cung::uoc_doi_cung`
//! trên mọi đỉnh) → `doi_mac` (bộ đã dời qua đường cũ, cao = None) → `doi_tt` (như doi_mac, bật tu_the).
//! Cuối mỗi bộ in bảng so sánh cũ → mới (p50/p95 mm từng mảnh + TONG, thời gian mặc ms).
//! In hộp bao, tâm hộp, |kc| p50/p95 (mm), kc có dấu p50; góc tay (0° = buông, 90° = chữ T) của thân và của áo.
//! Ghi `xuong/_thu/vai/lech_ao/{manh,bo}.csv`. Chạy: `bash xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai
//! --release --test chan_doan_lech_ao -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use std::fmt::Write as _;
use std::time::Instant;
use xuong_vai::kiem_dau_vao::loc_manh_hong;
use xuong_vai::kieu::{BoDo, LoaiManh, ThanMac, TruongKc, Vec3};
use xuong_vai::lech_cung::uoc_doi_cung;
use xuong_vai::mac_nghi::mac_nghi;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];

fn hop(d: &[Vec3]) -> (Vec3, Vec3) {
    d.iter().filter(|p| p.is_finite()).fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |a, p| (a.0.min(*p), a.1.max(*p)))
}

/// (|kc| p50, |kc| p95, kc có dấu p50) theo mm.
fn phan_vi(d: &[Vec3], kc: &dyn TruongKc) -> (f32, f32, f32) {
    let mut ky: Vec<f32> = d.iter().filter(|p| p.is_finite()).map(|p| kc.kc(*p).0).filter(|x| x.is_finite()).collect();
    if ky.is_empty() {
        return (f32::NAN, f32::NAN, f32::NAN);
    }
    let mut ab: Vec<f32> = ky.iter().map(|x| x.abs()).collect();
    ky.sort_by(|a, b| a.total_cmp(b));
    ab.sort_by(|a, b| a.total_cmp(b));
    let q = |v: &[f32], f: f32| v[((v.len() - 1) as f32 * f) as usize] * 1e3;
    (q(&ab, 0.5), q(&ab, 0.95), q(&ky, 0.5))
}

/// Góc trục chính (PCA, lặp luỹ thừa f64) của các điểm so với trục đứng, độ; < 30 điểm → NaN.
fn goc_truc(ds: &[Vec3]) -> f32 {
    if ds.len() < 30 {
        return f32::NAN;
    }
    let n = ds.len() as f64;
    let c = ds.iter().fold([0.0f64; 3], |a, p| [a[0] + p.x as f64 / n, a[1] + p.y as f64 / n, a[2] + p.z as f64 / n]);
    let mut m = [[0.0f64; 3]; 3];
    for p in ds {
        let v = [p.x as f64 - c[0], p.y as f64 - c[1], p.z as f64 - c[2]];
        (0..9).for_each(|k| m[k / 3][k % 3] += v[k / 3] * v[k % 3]);
    }
    let mut x = [0.577f64, 0.577, 0.577];
    for _ in 0..100 {
        let y: Vec<f64> = (0..3).map(|i| (0..3).map(|j| m[i][j] * x[j]).sum()).collect();
        let l = (y[0] * y[0] + y[1] * y[1] + y[2] * y[2]).sqrt().max(1e-30);
        x = [y[0] / l, y[1] / l, y[2] / l];
    }
    (x[1].abs().min(1.0).acos().to_degrees()) as f32
}

/// Góc tay hai bên (trái = x > 0, phải = x < 0) của tập đỉnh: đỉnh |x| > `vai_x` + 4 cm và y > `y_hong`.
fn goc_tay<'a>(dinh: impl Iterator<Item = &'a Vec3> + Clone, vai_x: f32, y_hong: f32) -> (f32, f32) {
    let ben = |s: f32| goc_truc(&dinh.clone().filter(|p| p.is_finite() && s * p.x > vai_x + 0.04 && p.y > y_hong).copied().collect::<Vec<_>>());
    (ben(1.0), ben(-1.0))
}

/// Ghi một dòng/mảnh + dòng TONG cho cả bộ ở giai đoạn `gd`; in bảng gọn.
fn do_bo(bo: &BoDo, gd: &str, kc: &dyn TruongKc, ms: f64, csv: &mut String) {
    let mut tat_ca = Vec::new();
    for m in &bo.manh {
        tat_ca.extend_from_slice(&m.dinh);
        dong(&bo.ten, gd, &m.ten, m.loai.ten(), &m.dinh, kc, f64::NAN, csv);
    }
    dong(&bo.ten, gd, "TONG", "-", &tat_ca, kc, ms, csv);
}

#[allow(clippy::too_many_arguments)]
fn dong(bo: &str, gd: &str, manh: &str, loai: &str, d: &[Vec3], kc: &dyn TruongKc, ms: f64, csv: &mut String) {
    let ((lo, hi), (p50, p95, ky)) = (hop(d), phan_vi(d, kc));
    let tam = (lo + hi) * 0.5;
    let ten: String = manh.split('|').next().unwrap_or(manh).chars().take(24).collect();
    println!("  {gd:<8} {ten:<24} {loai:<4} n={:<6} hộp x[{:.2},{:.2}] y[{:.2},{:.2}] z[{:.2},{:.2}] tâm ({:.3},{:.3},{:.3}) |kc| p50 {p50:.1} p95 {p95:.1} dấu-p50 {ky:.1} mm{}",
        d.len(), lo.x, hi.x, lo.y, hi.y, lo.z, hi.z, tam.x, tam.y, tam.z, if ms.is_finite() { format!(" | {ms:.0} ms") } else { String::new() });
    let _ = writeln!(csv, "{bo},{gd},\"{}\",{loai},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{p50:.1},{p95:.1},{ky:.1},{ms:.0}",
        manh.replace('"', "'"), d.len(), lo.x, lo.y, lo.z, hi.x, hi.y, hi.z, tam.x, tam.y, tam.z);
}

/// Đường `mac_nghi` nhưng tham số vừa dáng tuỳ chọn (để bật `tu_the`); trả (bộ, ms).
fn mac_voi(mut bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>, tu_the: bool) -> (BoDo, f64) {
    let t0 = Instant::now();
    phan_loai_bo(&mut bo, than, kc, &[]);
    let (bo, _) = loc_manh_hong(&bo, kc, ti_le_cao(than, cao));
    let (moi, _) = vua_dang_do(&bo, than, kc, &ThamSoVua { cao_nguon: cao, tu_the, ..Default::default() });
    (moi, t0.elapsed().as_secs_f64() * 1e3)
}

/// In so sánh |kc| p50/p95 (mm) từng mảnh (khớp theo tên) và cả bộ: `cu` → `moi`; mảnh bị loại ghi "-".
fn so_sanh(cu: &BoDo, moi: &BoDo, kc: &dyn TruongKc, ms: (f64, f64)) {
    let pv = |b: &BoDo, ten: &str| b.manh.iter().find(|m| m.ten == ten).map(|m| (m.loai.ten(), phan_vi(&m.dinh, kc)));
    let o = |x: Option<(&str, (f32, f32, f32))>| x.map_or(String::from("-"), |(l, p)| format!("{l} {:.1}/{:.1}", p.0, p.1));
    println!("  SO SÁNH [{}] cũ → mới (p50/p95 mm):", moi.ten);
    let mut ten: Vec<&str> = cu.manh.iter().map(|m| m.ten.as_str()).collect();
    for m in &moi.manh {
        if !ten.contains(&m.ten.as_str()) {
            ten.push(&m.ten);
        }
    }
    for t in ten {
        let ngan: String = t.split('|').next().unwrap_or(t).chars().take(24).collect();
        println!("    {ngan:<24} {:<22} → {}", o(pv(cu, t)), o(pv(moi, t)));
    }
    let tong = |b: &BoDo| phan_vi(&b.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect::<Vec<_>>(), kc);
    let (a, b) = (tong(cu), tong(moi));
    println!("    TONG {:.1}/{:.1} → {:.1}/{:.1} | mặc {:.0} → {:.0} ms", a.0, a.1, b.0, b.1, ms.0, ms.1);
}

/// Bộ đã co theo `s` rồi dời `t`.
fn bien(bo: &BoDo, s: f32, t: Vec3) -> BoDo {
    let mut b = bo.clone();
    b.manh.iter_mut().flat_map(|m| m.dinh.iter_mut()).for_each(|p| *p = *p * s + t);
    b
}

#[test]
#[ignore = "chẩn đoán lệch áo–thân"]
fn chan_doan_lech_ao() {
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let kc = &t.kc;
    let (lo, hi) = hop(than.dinh);
    let cao_than = hi.y - lo.y;
    // Mốc tay thân: xương có tên chứa "upper"+"arm" (đầu xương = vai) và "hand" (cổ tay).
    let xu = &than.khung.xuong;
    let tim = |f: &dyn Fn(&str) -> bool, s: f32| xu.iter().filter(|x| f(&x.ten.to_lowercase()) && s * x.nghi.w_axis.x > 0.0).map(|x| x.nghi.w_axis.truncate()).next();
    let mut vai_x = 0.15f32;
    let mut goc_xuong = [f32::NAN; 2];
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        if let (Some(v), Some(h)) = (tim(&|n| n.contains("upper") && n.contains("arm"), s), tim(&|n| n.contains("hand") && !n.contains("index") && !n.contains("thumb"), s)) {
            vai_x = vai_x.max(v.x.abs());
            goc_xuong[k] = (h - v).normalize().dot(-Vec3::Y).clamp(-1.0, 1.0).acos().to_degrees();
        }
    }
    let y_hong = lo.y + 0.5 * cao_than;
    let gt = goc_tay(than.dinh.iter(), vai_x, y_hong);
    println!("THÂN A: cao {cao_than:.3} m, hộp x[{:.3},{:.3}] y[{:.3},{:.3}] z[{:.3},{:.3}], tâm ({:.3},{:.3},{:.3}); vai |x| {vai_x:.3}",
        lo.x, hi.x, lo.y, hi.y, lo.z, hi.z, (lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, (lo.z + hi.z) / 2.0);
    println!("  góc tay thân: theo xương trái {:.0}° phải {:.0}°; theo đỉnh trái {:.0}° phải {:.0}° (0 = buông, 90 = chữ T)", goc_xuong[0], goc_xuong[1], gt.0, gt.1);
    let kho = KhoThat::mo();
    let ten = kho.ten();
    let ra = chung_that::thu_muc_ra().join("lech_ao");
    std::fs::create_dir_all(&ra).expect("tạo lech_ao");
    let mut csv = String::from("bo,giai_doan,manh,loai,so_dinh,min_x,min_y,min_z,max_x,max_y,max_z,tam_x,tam_y,tam_z,p50_mm,p95_mm,ky_p50_mm,ms\n");
    let mut csv_bo = String::from("bo,cao_nguon_m,ti_le,doi_x,doi_y,doi_z,doi_m,goc_tay_trai_ao,goc_tay_phai_ao,goc_tay_trai_than,goc_tay_phai_than,ms_mac,ms_mac_moi,ms_tu_the,ms_doi_mac,ms_doi_tt\n");
    for b in BA_BO {
        assert!(ten.iter().any(|x| x == b), "thiếu bộ {b} trong kho (qua nap_kho)");
        let (mut bo, cao) = kho.nap(b).expect("nạp bộ");
        bo.ten = b.into();
        let s = ti_le_cao(&than, cao);
        println!("\n== {b} ({}): cao nguồn {cao:?}, tỉ lệ co {s:.4}", kho.glb(b));
        do_bo(&bo, "tho", kc, f64::NAN, &mut csv);
        let co = bien(&bo, s, Vec3::ZERO);
        do_bo(&co, "co", kc, f64::NAN, &mut csv);
        let ga = goc_tay(co.manh.iter().flat_map(|m| m.dinh.iter()), vai_x, y_hong);
        println!("  góc tay áo (sau co): trái {:.0}° phải {:.0}°", ga.0, ga.1);
        let (m1, ms_mac) = mac_voi(bo.clone(), &than, kc, cao, false);
        do_bo(&m1, "mac", kc, ms_mac, &mut csv);
        let t0 = Instant::now();
        let (mm, hong) = mac_nghi(bo.clone(), &than, kc, cao);
        let ms_moi = t0.elapsed().as_secs_f64() * 1e3;
        println!("  mac_nghi mới loại {} mảnh: {:?}", hong.len(), hong.iter().map(|h| format!("{} {:.1} cm", h.0, h.1 * 100.0)).collect::<Vec<_>>());
        do_bo(&mm, "mac_moi", kc, ms_moi, &mut csv);
        let xuyen_cung = |b: &BoDo| -> Vec<String> { b.manh.iter().filter(|m| m.loai == LoaiManh::Cung).map(|m| format!("{}:{}", m.ten.split('|').next().unwrap_or(""), m.dinh.iter().filter(|p| p.is_finite() && kc.kc(**p).0 < 0.0).count())).collect() };
        println!("  XUYÊN CỨNG ở nghỉ (đỉnh kc<0; số 'trước' xem dòng ĐẨY CỨNG ở stderr): mac_moi (sau đẩy) {:?}", xuyen_cung(&mm));
        let (m2, ms_tt) = mac_voi(bo.clone(), &than, kc, cao, true);
        do_bo(&m2, "tu_the", kc, ms_tt, &mut csv);
        let tat_ca: Vec<Vec3> = bo.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect();
        let d = uoc_doi_cung(&tat_ca, s, kc).map_or(Vec3::ZERO, |d| d.doi);
        println!("  dời cứng cả bộ: ({:.3},{:.3},{:.3}) |{:.3}| m", d.x, d.y, d.z, d.length());
        let doi = bien(&bo, s, d);
        do_bo(&doi, "doi", kc, f64::NAN, &mut csv);
        let (m3, ms_dm) = mac_voi(doi.clone(), &than, kc, None, false);
        do_bo(&m3, "doi_mac", kc, ms_dm, &mut csv);
        let (m4, ms_dt) = mac_voi(doi, &than, kc, None, true);
        do_bo(&m4, "doi_tt", kc, ms_dt, &mut csv);
        // Thử khoá trục đứng khi bộ chạm sàn (đáy hộp sau co < 3 cm): chỉ dời x, z.
        if hop(&co.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect::<Vec<_>>()).0.y < 0.03 {
            let (m5, ms5) = mac_voi(bien(&bo, s, Vec3::new(d.x, 0.0, d.z)), &than, kc, None, true);
            do_bo(&m5, "doi_y0_tt", kc, ms5, &mut csv);
        }
        so_sanh(&m1, &mm, kc, (ms_mac, ms_moi));
        let _ = writeln!(csv_bo, "{b},{},{s:.4},{:.4},{:.4},{:.4},{:.4},{:.1},{:.1},{:.1},{:.1},{ms_mac:.0},{ms_moi:.0},{ms_tt:.0},{ms_dm:.0},{ms_dt:.0}",
            cao.map_or(String::from("-"), |c| format!("{c:.3}")), d.x, d.y, d.z, d.length(), ga.0, ga.1, gt.0, gt.1);
    }
    std::fs::write(ra.join("manh.csv"), csv).expect("ghi manh.csv");
    std::fs::write(ra.join("bo.csv"), csv_bo).expect("ghi bo.csv");
    println!("\nĐã ghi {}", ra.display());
}
