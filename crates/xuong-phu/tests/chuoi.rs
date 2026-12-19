//! DA-2.7 — chuỗi + nướng: Antonia 174 xương (54 chính + 24 xoắn + 96 sửa), khung/da/nướng trùng golden (so CHÍNH
//! với `phu_*_f32.npz` — đầu vào ép f32, ngưỡng gốc; PHỤ với `phu_*.npz` đầu vào f64, da nới);
//! tính phụ 1 khung ≤ 0,2 ms (bản release). Cần DA-2.5/2.6 (nhóm B) xong mới qua.

mod chung_a;

use std::time::Instant;

use chung_a as c;
use xuong_kieu::kieu::{tu_the_khung, LopXuong, NhanVat, TuThe};
use xuong_phu::chuoi::{mac_dinh, tao, them_chuoi, tinh_ghi};
use xuong_phu::kieu::{nuong, GhiPhu, XuongPhu};
use xuong_vang::so::so_quat;

fn ba_loai() -> Vec<Box<dyn XuongPhu>> {
    ["xoan", "ban_le", "khop_cau"].iter().map(|l| tao(l).unwrap()).collect()
}

/// So nhân vật có phụ + nướng với golden `ca`; trả (khung, da, xoay rad, tịnh tiến m) lệch lớn nhất.
fn so_ca(ca: &str, ds: &[Box<dyn XuongPhu>]) -> (NhanVat, [f64; 4]) {
    let v = c::nap(ca);
    let nv = c::nv_goc(&v);
    let np = them_chuoi(&nv, ds).unwrap();
    let kp = c::khung(&v, "ra.khung_phu");
    let ten: Vec<&str> = np.khung.xuong.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten, kp.xuong.iter().map(|x| x.ten.as_str()).collect::<Vec<_>>(), "{ca}: tên xương");
    let mut lk = 0.0f32;
    for (a, g) in np.khung.xuong.iter().zip(&kp.xuong) {
        assert_eq!((a.cha, a.lop), (g.cha, g.lop), "{ca}: {}", a.ten);
        lk = lk.max((a.nghi - g.nghi).abs().to_cols_array().iter().fold((a.dai - g.dai).abs(), |m, x| m.max(*x)));
    }
    let (lw, khac) = c::so_hang(&c::hang_da(np.da.as_ref().unwrap()), &c::hang_vang(&v, nv.dinh.len()), None);
    assert_eq!(khac, 0, "{ca}: tập xương da khác ở {khac} đỉnh");
    if std::env::var("DO_CHI_TIET").is_ok() {
        let (hr, gv) = (c::hang_da(np.da.as_ref().unwrap()), c::hang_vang(&v, nv.dinh.len()));
        let (i, d) = (0..hr.len()).map(|i| (i, hr[i].iter().map(|(k, x)| (x - gv[i][k]).abs()).fold(0.0, f64::max)))
            .max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        println!("CHI_TIET {ca}: dinh {i} lech {d:e}\n  rust {:?}\n  vang {:?}", hr[i], gv[i]);
    }
    let (cd, cd_g) = (c::chuyen_dong(&v, "vao"), c::chuyen_dong(&v, "ra"));
    let ra = nuong(&np, &cd);
    let lq = so_quat("xoay", &ra.xoay, &cd_g.xoay, 1e-5);
    let lt = ra.tinh_tien.iter().zip(&cd_g.tinh_tien).map(|(a, b)| (*a - *b).abs().max_element()).fold(0.0f32, f32::max);
    println!("DO chuoi {ca}: {} xuong; khung={lk:e} da={lw:e} nuong xoay={:e} rad ({}) tinh_tien={lt:e} m",
             np.khung.so_xuong(), lq.lech_max, lq.ghi_chu);
    (np, [lk as f64, lw, lq.lech_max, lt as f64])
}

#[test]
fn antonia_174_trung_golden() {
    // CHÍNH: đầu vào ép f32, ngưỡng gốc 02_da.md (da 1e-6).
    let (np, l) = so_ca("phu_antonia_f32", &ba_loai());
    assert!(l[0] <= 1e-6 && l[1] <= 1e-6 && l[2] <= 1e-5 && l[3] <= 1e-5, "phu_antonia_f32: {l:?}");
    // PHỤ: đáp án đầu vào f64.
    let (_, l64) = so_ca("phu_antonia", &ba_loai());
    let dem = |lop| np.khung.xuong.iter().filter(|x| x.lop == lop).count();
    assert_eq!((np.khung.so_xuong(), dem(LopXuong::Chinh), dem(LopXuong::Xoan), dem(LopXuong::Sua)), (174, 54, 24, 96));
    let ghi = GhiPhu::doc_tu(&np).unwrap();
    let loai: Vec<&str> = ghi.iter().map(|g| g.loai.as_str()).collect();
    assert_eq!(loai, [["xoan"; 8].as_slice(), &["ban_le"; 4], &["khop_cau"; 4]].concat());
    // Phép so PHỤ, da 5e-6 (không 1e-6): đầu vào NhanVat f32 bị khuếch đại bởi độ dốc trọng số trong dải khuỷu ±2r —
    // lệch 2,6e-6 ở đỉnh 19930 (xương sửa khuỷu phải), không phải lỗi thuật toán (kiem/bien_ban/DA-2.7.toml, DA-2.5.toml).
    assert!(l64[0] <= 1e-6 && l64[1] <= 5e-6 && l64[2] <= 1e-5 && l64[3] <= 1e-5, "phu_antonia: {l64:?}");
}

#[test]
fn gia_trung_golden() {
    for (ca, f32) in ["phu_ong", "phu_vai", "phu_hang"].iter().flat_map(|c| c::hai_ban(c)) {
        // Chuỗi mặc định đủ 4 loại: ống/vai/háng giả không có ngón → như Python. Da: CHÍNH (`_f32`) 1e-6; PHỤ (đầu vào
        // f64) 2e-6 vì làm tròn đầu vào f32 (kiem/bien_ban/DA-2.5.toml).
        let (_, l) = so_ca(&ca, &mac_dinh());
        let nguong_da = if f32 { 1e-6 } else { 2e-6 };
        assert!(l[0] <= 1e-6 && l[1] <= nguong_da && l[2] <= 1e-5 && l[3] <= 1e-5, "{ca}: {l:?}");
    }
}

#[test]
fn tinh_mot_khung_bang_nuong() {
    let v = c::nap("phu_antonia_f32");
    let nv = c::nv_goc(&v);
    let ds = ba_loai();
    let np = them_chuoi(&nv, &ds).unwrap();
    let ghi = GhiPhu::doc_tu(&np).unwrap();
    let cd = c::chuyen_dong(&v, "vao");
    let ra = nuong(&np, &cd);
    let (mut lq, mut lt) = (0.0f64, 0.0f32);
    let mut tt = TuThe::default();
    for f in 0..cd.so_khung {
        let mut mong = TuThe::default();
        tu_the_khung(&np, &ra, f, &mut mong);
        tu_the_khung(&nv, &cd, f, &mut tt); // chỉ xương chính; tinh_ghi nối thêm xương phụ
        tinh_ghi(&np.khung, &ghi, &ds, &mut tt).unwrap();
        let r = |t: &TuThe| t.cuc_bo.iter().map(|x| x.r).collect::<Vec<_>>();
        lq = lq.max(so_quat("tinh", &r(&tt), &r(&mong), 1e-5).lech_max);
        lt = tt.cuc_bo.iter().zip(&mong.cuc_bo).map(|(a, b)| (a.t - b.t).abs().max_element()).fold(lt, f32::max);
    }
    // Thời gian: tính phụ 1 khung (xương chính đã đặt), trung bình 2000 lần.
    let mut goc = TuThe::default();
    tu_the_khung(&np, &ra, 4, &mut goc);
    let n = 2000;
    let t0 = Instant::now();
    for _ in 0..n {
        tt.clone_from(&goc);
        tinh_ghi(&np.khung, &ghi, &ds, &mut tt).unwrap();
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3 / n as f64;
    let tran = if cfg!(debug_assertions) { 5.0 } else { 0.2 };
    println!("DO chuoi tinh 1 khung: xoay lech={lq:e} rad, tinh_tien lech={lt:e} m; {ms:.4} ms/khung (tran {tran})");
    assert!(lq <= 1e-5 && lt <= 1e-5 && ms <= tran);
}
