//! Test MAT-6.1 trên lưới giả có nghiệm biết trước. Mọi phép đo tự làm bằng `lbs_gia` (LBS tham chiếu viết riêng):
//! so trực tiếp vị trí đỉnh sau LBS với đích, không đọc số tự báo của bộ giải.

use crate::gia_luoi::{hinh_tu_luoi, lbs_gia, lech_max_mm, luoi_gia, LuoiGia};
use crate::khop_l3::{chon_xuong, khop_hinh};
use crate::nhieu::{khop_nhieu, khop_nhieu_luong};
use crate::kieu::{Hinh, KhopXuong, Trs, TuyChonKhop, VaoKhop, Vec3};
use glam::Quat;
use std::time::Instant;

/// Tư thế biết trước ở bên trái (+x): 5 xương, dời ≤ 4 mm, xoay ≤ 8°.
fn tu_the_trai() -> Vec<(u32, Trs)> {
    let tt = |t: [f32; 3], truc: Vec3, do_: f32| Trs { t: Vec3::from(t) * 1e-3, r: Quat::from_axis_angle(truc.normalize(), do_.to_radians()), s: Vec3::ONE };
    vec![
        (4, tt([1.5, 2.0, -0.5], Vec3::new(1.0, 0.3, 0.0), 6.0)),
        (5, tt([3.0, 1.0, 0.0], Vec3::new(0.0, 1.0, 0.2), -8.0)),
        (9, tt([0.5, -1.0, 1.0], Vec3::new(0.2, 0.0, 1.0), 5.0)),
        (10, tt([2.5, -2.0, -1.0], Vec3::new(1.0, 1.0, 1.0), 4.0)),
        (15, tt([1.0, 3.0, 0.5], Vec3::new(0.0, 0.0, 1.0), -7.0)),
    ]
}

fn vao<'a>(g: &'a LuoiGia, duoc_doi: &'a [bool]) -> VaoKhop<'a> {
    VaoKhop { nen: &g.nen, da: &g.da, dau: &g.dau, duoc_doi }
}

/// (RMS trên đỉnh có |đích| > 0, max mọi đỉnh) mm, đo độc lập.
fn do_doc_lap(g: &LuoiGia, k: &KhopXuong, dich: &Hinh) -> (f32, f32) {
    let dat = lbs_gia(&g.nen, &g.da, &g.dau, &k.xuong);
    let mut muc = g.nen.clone();
    dich.chi_so.iter().zip(&dich.delta).for_each(|(&i, d)| muc[i as usize] += *d);
    let e: Vec<f32> = dich.chi_so.iter().map(|&i| dat[i as usize].distance(muc[i as usize]) * 1000.0).collect();
    ((e.iter().map(|x| x * x).sum::<f32>() / e.len().max(1) as f32).sqrt(), lech_max_mm(&dat, &muc))
}

fn mat_na_mat(g: &LuoiGia) -> Vec<bool> {
    (0..g.dau.len()).map(|b| b != 0).collect()
}

#[test]
fn khoi_phuc_bien_doi_biet_truoc() {
    let g = luoi_gia();
    let that = tu_the_trai();
    let dich = hinh_tu_luoi("gia", &g.nen, &lbs_gia(&g.nen, &g.da, &g.dau, &that));
    let mat = mat_na_mat(&g);
    let v = vao(&g, &mat);
    let tc = TuyChonKhop { dieu_hoa: 0.0, ..Default::default() };
    let t0 = Instant::now();
    let k = khop_hinh(&v, &dich, &mat, &tc).unwrap();
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let (rms, max) = do_doc_lap(&g, &k, &dich);
    println!("khôi phục: RMS {rms:.2e} mm, max {max:.2e} mm, {} vòng, {ms:.1} ms", k.so_vong);
    assert!(rms < 1e-3 && max < 1e-3, "rms {rms} max {max}");
    for (b, trs) in &k.xuong {
        let mong = that.iter().find(|x| x.0 == *b).map_or(Trs::DON_VI, |x| x.1);
        let (dt, dg) = (trs.t.distance(mong.t) * 1000.0, trs.r.angle_between(mong.r).to_degrees());
        assert!(dt < 0.01 && dg < 0.1, "xương {b}: lệch dời {dt} mm, góc {dg}°");
    }
}

#[test]
fn chon_xuong_dung_va_dieu_hoa_mac_dinh_van_khop() {
    let g = luoi_gia();
    let that = tu_the_trai();
    let dich = hinh_tu_luoi("gia", &g.nen, &lbs_gia(&g.nen, &g.da, &g.dau, &that));
    let tat_ca = vec![true; g.dau.len()];
    let v = vao(&g, &tat_ca);
    let tc = TuyChonKhop::default();
    let chon = chon_xuong(&v, &dich, &tc).unwrap();
    assert!(that.iter().all(|x| chon[x.0 as usize]), "{chon:?}");
    // Hình chỉ dời một xương mép (không xoay): `head` (trọng số nền rộng khắp) phải bị loại.
    let doi = [(that[1].0, Trs { r: Quat::IDENTITY, ..that[1].1 })];
    let mot = hinh_tu_luoi("mot", &g.nen, &lbs_gia(&g.nen, &g.da, &g.dau, &doi));
    let chon_mot = chon_xuong(&v, &mot, &tc).unwrap();
    assert!(!chon_mot[0] && chon_mot[that[1].0 as usize], "{chon_mot:?}");
    let k = khop_hinh(&v, &dich, &chon, &tc).unwrap();
    let (rms, max) = do_doc_lap(&g, &k, &dich);
    println!("chọn {} xương: RMS {rms:.4} mm, max {max:.4} mm (tự báo {:.4}/{:.4})", k.xuong.len(), k.rms_mm, k.max_mm);
    assert!(rms < 0.05 && max < 0.2, "rms {rms} max {max}");
    assert!((rms - k.rms_mm).abs() < 0.02 && (max - k.max_mm).abs() < 0.02, "số tự báo lệch số đo độc lập");
}

#[test]
fn trai_phai_guong_nhau() {
    let g = luoi_gia();
    let trai = hinh_tu_luoi("trai", &g.nen, &lbs_gia(&g.nen, &g.da, &g.dau, &tu_the_trai()));
    let phai = Hinh {
        ten: "phai".into(),
        chi_so: trai.chi_so.iter().map(|&i| g.guong_dinh[i as usize]).collect(),
        delta: trai.delta.iter().map(|d| Vec3::new(-d.x, d.y, d.z)).collect(),
    };
    let tat_ca = vec![true; g.dau.len()];
    let v = vao(&g, &tat_ca);
    let tc = TuyChonKhop::default();
    let giai = |h: &Hinh| khop_hinh(&v, h, &chon_xuong(&v, h, &tc).unwrap(), &tc).unwrap();
    let (kt, kp) = (giai(&trai), giai(&phai));
    assert_eq!(kt.xuong.len(), kp.xuong.len());
    let mut lech = 0.0f32;
    for (b, t) in &kt.xuong {
        let c = g.guong_xuong[*b as usize];
        let p = kp.xuong.iter().find(|x| x.0 == c).expect("xương gương được chọn").1;
        let (a, goc) = t.r.to_axis_angle();
        let guong_r = Quat::from_axis_angle(Vec3::new(a.x, -a.y, -a.z), goc);
        let (dt, dg) = (Vec3::new(-t.t.x, t.t.y, t.t.z).distance(p.t) * 1000.0, guong_r.angle_between(p.r).to_degrees());
        lech = lech.max(dt).max(dg);
    }
    // Lưới đạt: đỉnh i bên trái ↔ đỉnh gương bên phải (x đổi dấu).
    let (dt, dp) = (lbs_gia(&g.nen, &g.da, &g.dau, &kt.xuong), lbs_gia(&g.nen, &g.da, &g.dau, &kp.xuong));
    let lech_dinh = (0..g.nen.len())
        .map(|i| { let q = dp[g.guong_dinh[i] as usize]; Vec3::new(-q.x, q.y, q.z).distance(dt[i]) * 1000.0 })
        .fold(0.0f32, f32::max);
    println!("lệch gương L/R: đỉnh {lech_dinh:.2e} mm; tham số xương {lech:.2e} (mm hoặc °)");
    assert!(lech_dinh < 1e-3 && lech < 0.1, "đỉnh {lech_dinh}, tham số {lech}");
    // Nhiều hình: `phai` là gương của `trai` đứng trước → lấy nghiệm lật gương (gương đúng tới làm tròn f32);
    // `trai` thứ hai không còn bạn ghép → giải riêng, giống hệt `kt`. Song song == một luồng, đúng thứ tự.
    let ss = khop_nhieu(&v, &[trai.clone(), phai.clone(), trai.clone()], &tc);
    assert_eq!(ss.len(), 3);
    assert_eq!(ss[0].as_ref().unwrap(), &kt);
    assert_eq!(ss[2].as_ref().unwrap(), &kt);
    let lat = ss[1].as_ref().unwrap();
    assert!(lat.lat_guong && !kt.lat_guong && lat.so_vong == 0);
    let dl = lbs_gia(&g.nen, &g.da, &g.dau, &lat.xuong);
    let lech_lat = (0..g.nen.len())
        .map(|i| { let q = dl[g.guong_dinh[i] as usize]; Vec3::new(-q.x, q.y, q.z).distance(dt[i]) * 1000.0 })
        .fold(0.0f32, f32::max);
    let (rms, max) = do_doc_lap(&g, lat, &phai);
    println!("lật gương: lệch đỉnh {lech_lat:.2e} mm; sai số với đích phải RMS {rms:.4} / max {max:.4} (tự báo {:.4}/{:.4})", lat.rms_mm, lat.max_mm);
    assert!(lech_lat < 1e-3 && (max - lat.max_mm).abs() < 0.02 && max < 0.2);
    assert_eq!(khop_nhieu_luong(&v, &[trai.clone(), phai.clone(), trai], &tc, 1), ss);
}

#[test]
fn hinh_khong_dat_duoc_van_giam_sai_so() {
    let g = luoi_gia();
    // Gồ Gauss 3 mm theo pháp tuyến, tâm lệch khỏi mọi xương, σ = 4 mm (hẹp hơn σ da).
    let tam = Vec3::new(0.022, 0.007, 0.0);
    let dat: Vec<Vec3> = g.nen.iter().map(|p| *p + p.normalize() * 0.003 * (-(p.truncate().distance_squared(tam.truncate())) / (2.0 * 1.6e-5)).exp()).collect();
    let dich = hinh_tu_luoi("go", &g.nen, &dat);
    let tat_ca = vec![true; g.dau.len()];
    let v = vao(&g, &tat_ca);
    let tc = TuyChonKhop::default();
    let k = khop_hinh(&v, &dich, &chon_xuong(&v, &dich, &tc).unwrap(), &tc).unwrap();
    let truoc = do_doc_lap(&g, &KhopXuong::default(), &dich);
    let sau = do_doc_lap(&g, &k, &dich);
    println!("gồ: trước RMS {:.3} / max {:.3} mm → sau {:.3} / {:.3} mm", truoc.0, truoc.1, sau.0, sau.1);
    assert!(sau.0 < 0.8 * truoc.0 && sau.1 < truoc.1 && sau.0.is_finite());
}

#[test]
fn dau_vao_xau_tra_err() {
    let g = luoi_gia();
    let tat_ca = vec![true; g.dau.len()];
    let v = vao(&g, &tat_ca);
    let tc = TuyChonKhop::default();
    let tot = Hinh { ten: "x".into(), chi_so: vec![0], delta: vec![Vec3::X * 1e-3] };
    assert!(khop_hinh(&v, &tot, &tat_ca[1..], &tc).is_err(), "mặt nạ ngắn");
    let ngoai = Hinh { chi_so: vec![g.nen.len() as u32], ..tot.clone() };
    assert!(chon_xuong(&v, &ngoai, &tc).is_err(), "chỉ số ngoài lưới");
    let nan = Hinh { delta: vec![Vec3::NAN], ..tot.clone() };
    assert!(khop_hinh(&v, &nan, &tat_ca, &tc).is_err(), "NaN");
    let lech = Hinh { delta: vec![], ..tot.clone() };
    assert!(khop_hinh(&v, &lech, &tat_ca, &tc).is_err(), "delta thiếu");
    let ngan = VaoKhop { nen: &v.nen[1..], ..v };
    assert!(khop_hinh(&ngan, &tot, &tat_ca, &tc).is_err(), "da dài hơn lưới");
    let sai_tc = TuyChonKhop { canh_tay: 0.0, ..tc };
    assert!(khop_hinh(&v, &tot, &tat_ca, &sai_tc).is_err(), "cánh tay 0");
    let lon = Hinh { delta: vec![Vec3::X * 1e30], ..tot.clone() };
    assert!(khop_hinh(&v, &lon, &tat_ca, &tc).is_err() && chon_xuong(&v, &lon, &tc).is_err(), "delta 1e30");
    let mut lap = g.da.clone();
    let i = (0..g.nen.len()).find(|&i| lap.hang(i).0.len() >= 2).unwrap();
    let a = lap.con_tro[i] as usize;
    lap.xuong[a + 1] = lap.xuong[a];
    let v_lap = VaoKhop { da: &lap, ..v };
    let loi = khop_hinh(&v_lap, &tot, &tat_ca, &tc).unwrap_err();
    assert!(format!("{loi:?}").contains("lặp"), "xương lặp trong hàng da: {loi:?}");
    let rong = Hinh { ten: "rong".into(), chi_so: vec![], delta: vec![] };
    let k = khop_hinh(&v, &rong, &chon_xuong(&v, &rong, &tc).unwrap(), &tc).unwrap();
    assert!(k.xuong.is_empty() && k.max_mm == 0.0);
}
