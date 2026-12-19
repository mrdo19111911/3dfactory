//! Test DA-1.7 vòng 2 (cắt k: chọn tập giữ + khớp lại trọng số minimax trên tư thế ngẫu nhiên tổng quát): hàng ≤ k
//! giữ nguyên, k = 0 = lõi, Σw = 1 ± 1e-5, w ≥ 0, ≤ k, tất định; xương chuyển động trùng nhau được gộp không lệch;
//! Antonia + phụ (174 xương): lệch LBS 17 tư thế (chỉ để ĐO) so cách cắt thường (`-- --nocapture`).
//! Tiêu chuẩn 1 mm ở k = `K_MAC_DINH` = 6 (đã chốt, ĐẠT). Hồ sơ k = 4 (CHƯA ĐẠT, 2,588 mm) và thử chéo trên tư thế
//! ngoài bộ 17: `antonia_phu_k4_ho_so`, `thu_cheo` (`-- --ignored --nocapture`).

mod chung_cor;

use chung_cor::*;
use xuong_da::cat_k::{cat_k_chi_tiet, ThongKeCat, K_MAC_DINH};
use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::khung::{LopXuong, Xuong};

fn kiem_tong(d: &Da, k: usize) {
    for i in 0..d.so_dinh() {
        let (xs, ws) = d.hang(i);
        assert!(k == 0 || xs.len() <= k, "đỉnh {i}: {} xương", xs.len());
        assert!(ws.windows(2).all(|c| c[0] >= c[1]) && ws.iter().all(|&w| w >= 0.0), "đỉnh {i}: {ws:?}");
        let s: f64 = ws.iter().map(|&w| w as f64).sum();
        assert!(xs.is_empty() || (s - 1.0).abs() <= 1e-5, "đỉnh {i}: Σw = {s}");
    }
}

/// Khung tự dựng: 0 gốc → 1 thân → 2 ngực → 6 vai (chính, nối dọc trục Y); 3, 4, 5 = ba xương sửa con của 1, đầu
/// lệch khỏi mọi xương chính (không có xương dẫn → đi cứng theo thân).
fn khung_thu() -> BoKhung {
    let x = |ten: &str, cha: Option<usize>, y: f32, x0: f32, lop| Xuong { ten: ten.into(), cha, nghi: Mat4::from_translation(Vec3::new(x0, y, 0.0)), dai: 0.1, lop };
    let xs = vec![
        x("goc", None, 0.0, 0.0, LopXuong::Chinh),
        x("than", Some(0), 0.1, 0.0, LopXuong::Chinh),
        x("nguc", Some(1), 0.2, 0.0, LopXuong::Chinh),
        x("sua1", Some(1), 0.15, 0.05, LopXuong::Sua),
        x("sua2", Some(1), 0.15, -0.05, LopXuong::Sua),
        x("sua3", Some(1), 0.15, 0.08, LopXuong::Sua),
        x("vai", Some(2), 0.3, 0.0, LopXuong::Chinh),
    ];
    BoKhung::moi(xs, Vec::new()).unwrap()
}

fn da_mot(xs: &[u32], ws: &[f32]) -> Da {
    Da { con_tro: vec![0, xs.len() as u32], xuong: xs.to_vec(), trong_so: ws.to_vec() }
}

fn w_cua(d: &Da, b: u32) -> f32 {
    let (xs, ws) = d.hang(0);
    xs.iter().position(|&x| x == b).map_or(0.0, |j| ws[j])
}

/// (1) k = 0 = `Da::cat_k(0)` của lõi; hàng ≤ k giữ nguyên tập xương; ống giả Σw = 1.
#[test]
fn k0_va_hang_ngan() {
    let nv = gia::ong_3_xuong();
    let da = nv.da.as_ref().unwrap();
    assert_eq!(cat_k(da, &nv.khung, 0).0, da.cat_k(0).0);
    let (d4, bo) = cat_k(da, &nv.khung, 4);
    assert_eq!(d4, da.cat_k(0).0, "hàng ≤ 2 xương phải giữ nguyên");
    assert_eq!(bo, 0.0);
    kiem_tong(&d4, 4);
}

/// (2) Xương sửa không có xương dẫn chuyển động trùng thân → bỏ chúng, trọng số về thân; ngực/vai giữ nguyên.
/// Số đo: w bỏ = tổng trọng số xương bị bỏ, w mất = 0 (mọi xương trong khung); xương ngoài khung bỏ → mất.
#[test]
fn gop_xuong_trung_chuyen_dong() {
    let k = khung_thu();
    let (d, tk) = cat_k_chi_tiet(&da_mot(&[1, 3, 4, 5, 2, 6], &[0.3, 0.2, 0.1, 0.1, 0.18, 0.12]), &k, 4);
    println!("{:?} {tk:?}", d.hang(0));
    kiem_tong(&d, 4);
    let nhom: f32 = [1u32, 3, 4, 5].iter().map(|&b| w_cua(&d, b)).sum();
    assert!((nhom - 0.7).abs() < 1e-3 && (w_cua(&d, 2) - 0.18).abs() < 1e-3 && (w_cua(&d, 6) - 0.12).abs() < 1e-3);
    assert!(tk.bo_max >= 0.1 - 1e-6 && tk.mat_max == 0.0);
    let (d, tk) = cat_k_chi_tiet(&da_mot(&[0, 99], &[0.8, 0.2]), &k, 1);
    assert_eq!(d.hang(0).0, &[0]);
    assert!((tk.mat_max - 0.2).abs() < 1e-6 && (tk.bo_max - 0.2).abs() < 1e-6);
}

/// (3) Tất định: hai lần chạy trùng bit.
#[test]
fn tat_dinh() {
    let k = khung_thu();
    let da = da_mot(&[1, 3, 4, 5, 2, 6], &[0.3, 0.2, 0.15, 0.1, 0.14, 0.11]);
    assert_eq!(cat_k(&da, &k, 4), cat_k(&da, &k, 4));
    assert_eq!(cat_k(&da, &k, 3), cat_k(&da, &k, 3));
}

/// Lệch lớn nhất (m) giữa LBS da gốc và da `b` trên bộ tư thế `bo`, kèm tên tư thế tệ nhất.
fn lech_bo(a: &AntoniaPhu, b: &Da, bo: &[(String, Vec<Mat4>)]) -> (f32, String) {
    let n = a.nv.dinh.len();
    let (mut ra, mut rb) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    let mut tot = (0f32, String::new());
    for (t, m) in bo {
        lbs_csr(a.nv.da.as_ref().unwrap(), m, &a.nv.dinh, &mut ra);
        lbs_csr(b, m, &a.nv.dinh, &mut rb);
        let l = lech(&ra, &rb);
        if l > tot.0 {
            tot = (l, t.clone());
        }
    }
    tot
}

fn bo_17(a: &AntoniaPhu) -> Vec<(String, Vec<Mat4>)> {
    a.tu_the.iter().cloned().zip(a.ma_tran_da.iter().cloned()).collect()
}

fn do_antonia(k: usize) -> Option<(ThongKeCat, f32, String, f32, f32)> {
    let a = antonia_phu()?;
    let da = a.nv.da.as_ref().unwrap();
    assert_eq!(a.nv.khung.so_xuong(), 174);
    let t0 = std::time::Instant::now();
    let (d, tk) = cat_k_chi_tiet(da, &a.nv.khung, k);
    let tg = t0.elapsed();
    kiem_tong(&d, k);
    let (l, tt) = lech_bo(&a, &d, &bo_17(&a));
    let (thuong, cat_thuong) = da.cat_k(k);
    let (lt, ttt) = lech_bo(&a, &thuong, &bo_17(&a));
    println!("k={k} LUẬT [{tg:.2?}]: w bỏ {:.4}, w dời {:.4}, w mất {:.4}; lệch {:.3} mm ({tt})", tk.bo_max, tk.don_max, tk.mat_max, l * 1e3);
    println!("k={k} THƯỜNG: w cắt {cat_thuong:.4}; lệch {:.3} mm ({ttt})", lt * 1e3);
    Some((tk, l, tt, cat_thuong, lt))
}

/// (4) TIÊU CHUẨN (đã chốt k = `K_MAC_DINH` = 6): Antonia + phụ, Σw = 1 ± 1e-5, ≤ 6, w ≥ 0; w mất = 0; lệch LBS
/// ≤ 1 mm trên 17 tư thế (đo 0,179 mm) và tốt hơn cắt thường. w bỏ (≈ 3,94 %) chỉ in ra, không khoá 3 %.
#[test]
fn antonia_phu_k6_tieu_chuan_1mm() {
    assert_eq!(K_MAC_DINH, 6);
    let Some((tk, l, tt, _, lt)) = do_antonia(K_MAC_DINH) else { return };
    assert_eq!(tk.mat_max, 0.0);
    assert!(l <= 1e-3, "lệch {:.3} mm ở {tt} > 1 mm", l * 1e3);
    assert!(l < lt, "lệch {l} (thường {lt})");
}

/// (5) HỒ SƠ k = 4 (không dùng): lệch 2,588 mm > 1 mm — CHƯA ĐẠT; w bỏ ≈ 28 %. Chỉ khoá: tốt hơn cắt thường và
/// ≤ nền cũ 5,92 mm. Chạy: `cargo test -p xuong-da --test cat_k -- --ignored --nocapture antonia_phu_k4_ho_so`.
#[test]
#[ignore = "hồ sơ k = 4 (không dùng), chưa đạt 1 mm; chạy tay: -- --ignored --nocapture"]
fn antonia_phu_k4_ho_so() {
    let Some((tk, l, _, _, lt)) = do_antonia(4) else { return };
    assert_eq!(tk.mat_max, 0.0);
    assert!(l < lt && l <= 5.92e-3, "lệch {l} (thường {lt})");
    assert!(l > 1e-3, "k=4 đã đạt 1 mm ({:.3} mm) — xem lại quyết định k = 6", l * 1e3);
}

/// Tư thế NGOÀI bộ 17 (thử chéo; test được dùng tên, luật thì không): squat một chân, hông 90° một chân,
/// nhún vai trái 25°.
fn tu_the_ngoai(a: &AntoniaPhu) -> Vec<(String, Vec<Mat4>)> {
    let k = &a.nv.khung;
    let tt = |t: &str| a.ma_tran_da[a.tu_the.iter().position(|x| x == t).unwrap()].clone();
    let mot_chan = |mut m: Vec<Mat4>| {
        for (i, x) in k.xuong.iter().enumerate() {
            if ["thigh.R", "shin.R", "foot.R", "toe.R"].iter().any(|p| x.ten.starts_with(p)) {
                m[i] = Mat4::IDENTITY;
            }
        }
        m
    };
    let s = k.vi_tri("shoulder.L").unwrap();
    let h = k.dau(s);
    let r = Mat4::from_translation(h) * Mat4::from_rotation_z(25f32.to_radians()) * Mat4::from_translation(-h);
    let (mut nhun, mut con) = (vec![Mat4::IDENTITY; k.so_xuong()], vec![false; k.so_xuong()]);
    for i in 0..k.so_xuong() {
        con[i] = i == s || k.xuong[i].cha.is_some_and(|c| con[c]);
        if con[i] {
            nhun[i] = r;
        }
    }
    vec![("ngoi_xom_1_chan".into(), mot_chan(tt("ngoi_xom"))), ("hang_90_1_chan".into(), mot_chan(tt("hang_90"))), ("nhun_vai_25".into(), nhun)]
}

/// (6) Thử chéo: luật không thấy tư thế nào; đo trên 17 tư thế chuẩn và 3 tư thế ngoài, k = 4, 5, 6.
#[test]
#[ignore = "thử chéo 17 tư thế + 3 tư thế ngoài, k = 4..6; nặng, chạy tay bằng --ignored"]
fn thu_cheo() {
    let Some(a) = antonia_phu() else { return };
    let da = a.nv.da.as_ref().unwrap();
    let (b17, ngoai) = (bo_17(&a), tu_the_ngoai(&a));
    for k in [4usize, 5, 6] {
        let t0 = std::time::Instant::now();
        let (d, tk) = cat_k_chi_tiet(da, &a.nv.khung, k);
        let tg = t0.elapsed();
        let (thuong, wt) = da.cat_k(k);
        for (ten, x) in [("LUẬT", &d), ("THƯỜNG", &thuong)] {
            let (l, tt) = lech_bo(&a, x, &b17);
            let o: Vec<String> = ngoai.iter().map(|p| format!("{}={:.2}", p.0, lech_bo(&a, x, std::slice::from_ref(p)).0 * 1e3)).collect();
            println!("k={k} {ten}: 17 tư thế {:.3} mm ({tt}); ngoài {}", l * 1e3, o.join(" "));
        }
        println!("k={k} LUẬT [{tg:.2?}] w bỏ {:.4} w mất {:.4} | THƯỜNG w cắt {wt:.4}", tk.bo_max, tk.mat_max);
    }
}
