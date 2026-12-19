//! MAT-6.1 trên dữ liệu thật (Antonia, mặt gốc): 24 núm có L3, chỉ xương (177 xương mặt của MAT-4.3, trọng số
//! MAT-4.4, ≤ 8 ảnh hưởng). Tiêu chí (phương án A): chấm trên đỉnh DA (mảnh loại 0 của `mat_vat_lieu`) — max ≤ 3 mm,
//! RMS ≤ 1,0 mm trên vùng đích; lưới RĂNG kiểm cứng: lệch khỏi chuyển động cứng (Kabsch từng thành phần liên thông
//! của mảnh răng) ≤ 0,05 mm tuyệt đối; xương răng KHOÁ (`khoa_rang`): khối răng dời = 0 ở mọi núm (không núm hàm); thời gian khớp cả 24 núm chấm theo SONG SONG ≤ 10 s (in thêm một luồng).
//! Đo ĐỘC LẬP với bộ giải: tự áp LBS (`gia_luoi::lbs_gia`) rồi so từng đỉnh với nền + L3; vùng đích = đỉnh có
//! |L3| ≥ 2 % |L3| lớn nhất (tự tính); rò = dời lớn nhất ngoài vùng đích. Lưỡi mềm: không kiểm cứng.
//! Bảng: `cargo test -p xuong-mat-khop --release --test khop_l3_that -- --nocapture`.

#[path = "../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
mod cung;
#[path = "../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;

use glam::DVec3;
use std::time::Instant;
use xuong_kieu::kieu::{Hinh, Vec3};
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_khop::gia_luoi::lbs_gia;
use xuong_mat_khop::kieu::{TuyChonKhop, VaoKhop};
use xuong_mat_khop::{dich_cua_nut, duoc_doi_khoa_rang, khop_nhieu, khop_nhieu_luong, nut_co_l3};
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::kieu::{ThamSoTrongSo, VaoTrongSo};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::mat_na::y_moi_duoi;
use xuong_mat_xuong::rigify::dung_rigify;
use xuong_mat_xuong::trong_so_mat::dung_trong_so;

const RMS_MM: f64 = 1.0;
const MAX_MM: f64 = 3.0;
const CUNG_MM: f64 = 0.05;
const GIAY: f64 = 10.0;
/// Dời khối răng tối đa ở núm không có hàm (mm): 1 µm = "bằng 0" tới làm tròn f32 của LBS ở toạ độ ~1,5 m.
const DOI_RANG_MM: f64 = 1e-3;

/// 33 hình L3 (hệ glTF) từ `vang/nguon/mat_l3.npz`.
fn nap_l3() -> Option<Vec<Hinh>> {
    let v = xuong_vang::nap::nap("nguon", "mat_l3").expect("đọc mat_l3")?;
    assert_eq!(v.truc(), "gltf");
    let (ten, ct, cs, dl) = (v.chuoi("ra.ten").unwrap(), v.i64("ra.con_tro").unwrap(), v.i64("ra.chi_so").unwrap(), v.vec3("ra.delta").unwrap());
    Some(ten.into_iter().enumerate().map(|(k, ten)| {
        let r = ct[k] as usize..ct[k + 1] as usize;
        Hinh { ten, chi_so: cs[r.clone()].iter().map(|&i| i as u32).collect(), delta: dl[r].to_vec() }
    }).collect())
}

/// Số đo một núm (mm).
struct SoDo {
    max_da: f64,
    rms_da: f64,
    rms_doi_da: f64,
    ro_da: f64,
    ro_moi: f64,
    max_moi: f64,
    /// Kabsch lớn nhất của từng mảnh răng (theo thứ tự `rang`), của nghiệm và của chính hình L3.
    cung: Vec<f64>,
    cung_l3: Vec<f64>,
    /// Dời lớn nhất của từng mảnh răng (mm) — răng đi cứng nhưng có thể bị kéo theo cả khối.
    doi_rang: Vec<f64>,
    dem_vung: usize,
}

/// Đo độc lập: `dat` = lưới sau LBS; `la_da` theo mảnh; `rang[k]` = các thành phần liên thông của mảnh răng k.
fn do_nut(dat: &[Vec3], nen: &[Vec3], dich: &Hinh, la_da: &[bool], rang: &[Vec<Vec<usize>>]) -> SoDo {
    let goc: Vec<DVec3> = nen.iter().map(|p| p.as_dvec3()).collect();
    let mut muc = goc.clone();
    dich.chi_so.iter().zip(&dich.delta).for_each(|(&i, d)| muc[i as usize] += d.as_dvec3());
    let sau: Vec<DVec3> = dat.iter().map(|p| p.as_dvec3()).collect();
    let lon = muc.iter().zip(&goc).map(|(a, b)| a.distance(*b)).fold(0.0, f64::max);
    let (mut s, mut ro_da, mut ro_moi, mut max_moi) = ([0.0f64; 4], 0.0f64, 0.0f64, 0.0f64);
    let mut max_da = 0.0f64;
    for i in 0..goc.len() {
        let e = sau[i].distance(muc[i]) * 1e3;
        let (l3, doi) = (muc[i].distance(goc[i]), sau[i].distance(goc[i]) * 1e3);
        max_moi = max_moi.max(e);
        let vung = l3 >= 0.02 * lon;
        if !vung {
            ro_moi = ro_moi.max(doi);
        }
        if la_da[i] {
            max_da = max_da.max(e);
            if vung {
                (s[0], s[1]) = (s[0] + e * e, s[1] + 1.0);
            } else {
                ro_da = ro_da.max(doi);
            }
            if l3 > 1e-7 || doi > 1e-4 {
                (s[2], s[3]) = (s[2] + e * e, s[3] + 1.0);
            }
        }
    }
    let cung_cua = |q: &[DVec3]| rang.iter().map(|tp| tp.iter().map(|ds| cung::lech_cung(&goc, q, ds)).fold(0.0, f64::max)).collect();
    SoDo {
        max_da,
        rms_da: (s[0] / s[1].max(1.0)).sqrt(),
        rms_doi_da: (s[2] / s[3].max(1.0)).sqrt(),
        ro_da,
        ro_moi,
        max_moi,
        cung: cung_cua(&sau),
        cung_l3: cung_cua(&muc),
        doi_rang: rang.iter().map(|tp| tp.iter().flatten().map(|&i| sau[i].distance(goc[i]) * 1e3).fold(0.0, f64::max)).collect(),
        dem_vung: s[1] as usize,
    }
}

#[test]
fn khop_l3_that() {
    let (Some(du), Some(l3)) = (nap_mat::nap(), nap_l3()) else { return };
    cung::tu_kiem();
    let nen = &du.dang[0];
    let n = nen.len();
    assert!(l3.iter().all(|h| h.chi_so.iter().all(|&i| (i as usize) < n)), "L3 khác lưới");
    let t0 = Instant::now();
    let be = BeMat::moi(nen, &du.tam_da).unwrap();
    let duong = dung_duong_mat(&be, &du.moc).expect("đường mặt");
    let rig = dung_rigify(&du.nguon.khop, &du.nguon.nhom).expect("rigify");
    let bo = dung_lop(&be, &duong, &rig.xuong, &bang_lop()).expect("lớp xương");
    let ke = Ke::tu_tam(&du.tam_da, n);
    let y_moi = y_moi_duoi(&bo, nen).expect("xương môi");
    let vao_ts = VaoTrongSo { dinh: nen, ke_da: &ke, bo: &bo, nhom: &du.nguon.nhom, da_than: &du.da_than, ten_than: &du.ten_than, y_moi_duoi: y_moi, manh: &du.manh };
    let dm = dung_trong_so(&vao_ts, &ThamSoTrongSo::default()).expect("trọng số");
    println!("dựng xương + trọng số (MAT-4.x, ngoài thời gian khớp): {:.1} s; {} xương mặt; {} đỉnh răng cứng", t0.elapsed().as_secs_f64(), bo.xuong.len(), dm.bao.so_dinh_cung);

    // Mảnh da (loại 0) và thành phần liên thông của từng mảnh răng (loại 2), từ dữ liệu vật liệu — không từ hàm trọng số.
    let la_da: Vec<bool> = du.manh.iter().map(|&m| du.loai_manh[m as usize] == 0).collect();
    let rang: Vec<Vec<Vec<usize>>> = (0..du.loai_manh.len() as u32).filter(|&m| du.loai_manh[m as usize] == 2).map(|m| cung::thanh_phan(&du.manh, &du.tam, m)).collect();
    println!("mảnh răng: {:?} thành phần (đỉnh: {:?})", rang.iter().map(|t| t.len()).collect::<Vec<_>>(), rang.iter().map(|t| t.iter().map(|d| d.len()).collect::<Vec<_>>()).collect::<Vec<_>>());

    // Xương thân: đầu không dùng (không được dời); xương mặt b → chỉ số so_than + b.
    let mut dau = vec![Vec3::ZERO; dm.so_than];
    dau.extend(bo.xuong.iter().map(|x| x.dau.vi_tri(nen)));
    // Xương răng khoá (luật chung theo gốc tên, `khoa_rang`): khối răng không dời ở núm không có hàm.
    let duoc_doi = duoc_doi_khoa_rang((0..dau.len()).map(|b| b.checked_sub(dm.so_than).map(|m| bo.xuong[m].ten.as_str())));
    let vao = VaoKhop { nen, da: &dm.da, dau: &dau, duoc_doi: &duoc_doi };
    let tc = TuyChonKhop::default();
    let ds = nut_co_l3();
    let dich: Vec<Hinh> = ds.iter().map(|&n| dich_cua_nut(n, &l3).expect("hình đích")).collect();
    let t = Instant::now();
    let kq = khop_nhieu(&vao, &dich, &tc);
    let tong_s = t.elapsed().as_secs_f64();
    let t1 = Instant::now();
    let kq1 = khop_nhieu_luong(&vao, &dich, &tc, 1);
    let mot_s = t1.elapsed().as_secs_f64();
    assert_eq!(kq, kq1, "song song khác một luồng (mất tất định)");

    let (mut dat_ca, mut truot) = (0usize, Vec::new());
    println!("nang_ngoai {}; {:<20} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6}  {:>13} {:>13}  {}", tc.nang_ngoai, "núm", "maxDa", "RMSda", "RMSdời", "ròDa", "ròMọi", "maxMọi", "cứng T/B", "cứng L3 T/B", "dời răng T/B; đạt");
    for ((nut, dich), k) in ds.iter().zip(&dich).zip(kq) {
        let k = k.expect("khớp");
        let dat = lbs_gia(nen, &dm.da, &dau, &k.xuong);
        let s = do_nut(&dat, nen, dich, &la_da, &rang);
        let rms0 = do_nut(nen, nen, dich, &la_da, &rang).rms_da;
        let cung_dat = s.cung.iter().all(|&c| c <= CUNG_MM);
        let dat_nut = s.rms_da <= RMS_MM && s.max_da <= MAX_MM && cung_dat;
        dat_ca += dat_nut as usize;
        if !dat_nut {
            truot.push(nut.ten());
        }
        let ht = |v: &[f64]| v.iter().map(|c| format!("{c:.3}")).collect::<Vec<_>>().join("/");
        println!("DO khop_l3_{}_rms_mm={:.3} mm", nut.ten(), s.rms_da);
        println!("DO khop_l3_{}_max_mm={:.3} mm", nut.ten(), s.max_da);
        println!("{:<20} {:>6.3} {:>6.3} {:>6.3} {:>6.3} {:>6.3} {:>6.3}  {:>13} {:>13}  {:>11}  {} ({} đỉnh da vùng đích; RMS0 {rms0:.3}{})",
            nut.ten(), s.max_da, s.rms_da, s.rms_doi_da, s.ro_da, s.ro_moi, s.max_moi, ht(&s.cung), ht(&s.cung_l3), ht(&s.doi_rang),
            if dat_nut { "ĐẠT" } else { "KHÔNG" }, s.dem_vung, if k.lat_guong { ", lật gương" } else { "" });
        assert!(s.rms_da.is_finite() && s.rms_da < rms0, "{}: khớp không giảm sai số", nut.ten());
        // 24 núm L3 không có núm hàm: khối răng (trên lẫn dưới) phải đứng yên.
        assert!(s.doi_rang.iter().all(|&d| d <= DOI_RANG_MM), "{}: khối răng dời {:?} mm", nut.ten(), s.doi_rang);
    }
    let luong = std::thread::available_parallelism().map_or(1, |n| n.get());
    println!("DO khop_l3_nut_dat={dat_ca} /{}", ds.len());
    println!("DO khop_l3_giay_song_song={tong_s:.2} s");
    println!("DO khop_l3_giay_mot_luong={mot_s:.2} s");
    println!("thời gian khớp {} núm: song song {luong} luồng {tong_s:.2} s (chấm, ≤ {GIAY}); một luồng {mot_s:.2} s; đạt {dat_ca}/{}; trượt: {truot:?}", ds.len(), ds.len());
    assert!(tong_s <= GIAY, "chậm quá {GIAY} s");
    assert_eq!(dat_ca, ds.len(), "đạt {dat_ca}/24, trượt {truot:?} (da: RMS ≤ {RMS_MM} / max ≤ {MAX_MM} mm; răng cứng ≤ {CUNG_MM} mm) — nay 24/24 là điều kiện đóng MAT-6.2");
}
