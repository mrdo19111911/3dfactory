//! MAT-6.3 trên dữ liệu thật (Antonia, dáng gốc): combo 20 (`bien_do::combo_20_chi_tiet`) trên mặt ghép 8 vùng
//! (`MatGhep`), trước và sau hình sửa phối hợp THEO MỐC (`sinh_luoi`). Đo ĐỘC LẬP (`phoi_do_that`, `do_cat`).
//! Lời tiêu chuẩn (04_mat.md, quyết định 2026-12-11): trên CẢ lưới w trung gian — chấm trên lưới DÀY (MOC ∪ {0,125;
//! 0,375; 0,625; 0,875})² của combo (`phoi_do_that::diem_day`, như người kiểm đợt 16): 0 cặp tam giác da cắt THÊM so lưới nghỉ sâu > 0,1 mm (583 cặp có sẵn ghi tồn; tam giác lót khuất
//! bỏ), cạnh giãn ≤ `CANH_GIAN_TOI_DA` (2×) cho combo không há hàm và ≤ `CANH_GIAN_HA_HAM` (5×) cho combo có jawOpen
//! (người dùng 2026-12-11 qua điều phối: "há hàm, thì ngưỡng là 5 lần cơ. vì thực tiễn mà"); jawOpen = 1 + mouthClose = 1 khe môi ≤ 0,5 mm; sinh hình sửa > 20 s chỉ cảnh báo.
//! In thêm: núm đơn của combo trượt (quy lỗi vùng hay phối hợp), độ nhạy bộ sinh với làm tròn (`tron` vs `BoTron`).
//! Bảng: `cargo test -p xuong-mat-khop --release --test phoi_that -- --nocapture`.

#[path = "../../xuong-mat-vung/tests/do_cat/mod.rs"]
#[allow(dead_code, unused_imports)]
mod do_cat;
#[path = "../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
#[path = "../../xuong-mat-vung/tests/do_vung/mod.rs"]
#[allow(dead_code)]
mod do_vung;
mod nap_phoi;
#[path = "../../xuong-mat-vung/tests/nap_moi/mod.rs"]
mod nap_moi;
mod phoi_do_that;

use phoi_do_that::{chuan_bi, diem_day, Bo, Dong, NGOAI};
use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{canh_gian_toi_da, combo_20_chi_tiet, Combo, CANH_GIAN_HA_HAM, CANH_GIAN_TOI_DA, XUYEN_MOI_MM};
use xuong_mat::kieu::{HinhSua, Muc, NutArkit, RaVung, VaoVung, VungMat};
use xuong_mat_hinh::{khung_dinh::khung_dinh, kieu::Ke};
use xuong_mat_khop::kieu::CapLech;
use xuong_mat_khop::phoi_do::BoDoPhoi;
use xuong_mat_khop::phoi_kieu::{ThamSoPhoiHop, VaoPhoiHop};
use xuong_mat_khop::phoi_luoi::{DiemLuoi, MOC};
use xuong_mat_khop::phoi_sinh::{chuan_bi as chuan_bi_sinh, sinh_tu_dau_vao};
use xuong_mat_khop::phoi_luoi::diem_luoi_day;
use xuong_mat_khop::{cap_tu_dang, diem_luoi, sinh_luoi_voi, MatGhep};
use xuong_mat_vung::{ham::VungHam, luoi::VungLuoi, ma::VungMa, may::VungMay, mi::VungMi, moi::VungMoi};
use xuong_mat_vung::{mui::VungMui, nhan_cau::VungNhanCau};

/// Ngưỡng giãn cạnh, hai hằng có tên (người dùng 2026-12-11, qua điều phối, nguyên văn: "há hàm, thì ngưỡng là 5 lần
/// cơ. vì thực tiễn mà"): combo CÓ jawOpen ≤ 5×, combo không há hàm giữ 2×. Chọn theo combo: `canh_gian_toi_da`.
const GIAN_CA_HA_HAM: f32 = CANH_GIAN_HA_HAM;
const GIAN_CA_KHONG_HA: f32 = CANH_GIAN_TOI_DA;
/// Kế hoạch: jawOpen = 1 + mouthClose = 1 khe môi ≤ 0,5 mm; ngân sách sinh 12 hình (cảnh báo).
const KHE_CLOSE_MM: f32 = 0.5;
const NGAN_SACH_S: f64 = 20.0;

fn in_dong(ten: &str, d: &Dong, khe: Option<f32>) {
    let khe = khe.map_or(String::from("-"), |k| format!("{k:.3}"));
    println!("{ten:<46} {:>5} {:>4} {:>7.3} @{:.2?} | {:>6.2} @{:.2?} {:>5} | {:>4} | {:>6}", d.them, d.them_sau, d.sau_them, d.o_sau, d.gian, d.o_gian, d.qua, d.lat, khe);
}

/// Cặp giữ khép cho combo có mouthClose: cặp mà chính combo khép (so dáng combo bỏ mouthClose); rỗng nếu không có.
fn cap_giu(mat: &MatGhep, c: &Combo, la_da: &[bool], tam: &[[u32; 3]], ke: &Ke) -> CapLech {
    if !c.nut.iter().any(|x| x.0 == NutArkit::MouthClose) {
        return CapLech::default();
    }
    let mo: Vec<(NutArkit, f32)> = c.nut.iter().copied().filter(|x| x.0 != NutArkit::MouthClose).collect();
    let (a, b) = (mat.dang_doi(&mo, &[]), mat.dang_doi(&c.nut, &[]));
    cap_tu_dang(&a, &b, la_da, &khung_dinh(&a, tam, ke)).expect("cặp khép của combo")
}

/// Từng điểm lưới dày (quy lỗi đầu vào hay bộ sinh): giãn / lật trước → sau.
fn in_luoi(k: usize, ds: &[DiemLuoi], t0: &[Dong], t1: &[Dong]) {
    let o: Vec<String> = ds.iter().zip(t0.iter().zip(t1)).map(|(d, (a, b))| format!("({:.3},{:.3}) {:.2}→{:.2} lật {}→{}", d.a, d.b, a.gian, b.gian, a.lat, b.lat)).collect();
    println!("   lưới c{k}: {}", o.join("; "));
}

/// Núm đơn của combo trên lưới {0,25…1}: cặp thêm > 0,1 / sâu / giãn — quy lỗi vùng hay phối hợp.
fn nut_don(mat: &MatGhep, bo: &Bo, c: &Combo) {
    for &(n, w) in &c.nut {
        let ds: Vec<DiemLuoi> = MOC.iter().map(|&a| DiemLuoi { a, b: a, nut: vec![(n, w * a)] }).collect();
        in_dong(&format!("   núm đơn {}", n.ten()), &bo.do_luoi(mat, &ds, &[]).0, None);
    }
}

/// Độ nhạy: cùng combo sinh trên dáng `tron` và trên dáng `BoTron` (lệch làm tròn), đo cả lưới.
fn do_nhay(mat: &MatGhep, bo: &Bo, bd: &BoDoPhoi, la_da: &[bool], c: &Combo, giu: &CapLech, ts: &ThamSoPhoiHop) {
    let bt = |n: &[(NutArkit, f32)], s: &[HinhSua]| {
        let mut o = vec![Vec3::ZERO; mat.nen.len()];
        mat.dang_vao_bo_tron(&xuong_mat_khop::phoi_ghep::trong_so(n), s, &mut o).expect("BoTron");
        o
    };
    let (p1, p2) = (mat.dang_doi(&c.nut, &[]), bt(&c.nut, &[]));
    let lech = p1.iter().zip(&p2).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    let sua = sinh_luoi_voi(&bt, bd, la_da, &c.nut, giu, ts);
    let ds = diem_day(&c.nut);
    in_dong(&format!("   độ nhạy: sinh trên BoTron (lệch đầu vào {:.1e} m)", lech), &bo.do_luoi(mat, &ds, &sua).0, None);
}

#[test]
fn phoi_hop_combo_20() {
    let t_tong = Instant::now();
    let Some(du) = nap_phoi::nap() else { return };
    let nen = du.du.nv.dinh.clone();
    let vao = VaoVung { luoi: &du.du.nv, nen_goc: &nen, l3: &[], nhom: &du.du.nhom, khop: &du.du.khop, muc: Muc::Phim };
    let vung: [&dyn VungMat; 8] = [&VungMay, &VungMi, &VungNhanCau, &VungMui, &VungMa, &VungMoi, &VungHam, &VungLuoi];
    let ra: Vec<RaVung> = vung.iter().map(|v| v.dung(&vao).unwrap_or_else(|e| panic!("dựng {:?}: {e:?}", v.ten()))).collect();
    println!("8 vùng: {} hình sửa vùng", ra.iter().map(|r| r.sua.len()).sum::<usize>());
    let mat = MatGhep { vung: &vung, ra: &ra, nen: &nen };
    let (bo, la_da, dc) = chuan_bi(&du, &vao);
    let combo = combo_20_chi_tiet();
    let ts = ThamSoPhoiHop::default();
    let bd = BoDoPhoi::moi(&VaoPhoiHop { nen: &nen, tam: &bo.tam, bo_tam: &bo.khuat, dong: &la_da });
    let ke = Ke::tu_tam(&bo.tam, nen.len());
    let giu: Vec<CapLech> = combo.iter().map(|c| cap_giu(&mat, c, &la_da, &bo.tam, &ke)).collect();
    let t = Instant::now();
    // Như `sinh_nhieu`, tách hai bước để đo thời gian: chuẩn bị (dáng lưới, tuần tự) và sinh (song song theo combo).
    let dang = |n: &[(NutArkit, f32)], s: &[HinhSua]| mat.dang_doi(n, s);
    let vao: Vec<_> = combo.iter().zip(&giu).map(|(c, g)| chuan_bi_sinh(&dang, &bd, &diem_luoi_day(&c.nut), g)).collect();
    let giay_cb = t.elapsed().as_secs_f64();
    let sua_tung: Vec<Vec<HinhSua>> = std::thread::scope(|s| {
        let (bd, la_da, ts) = (&bd, &la_da, &ts);
        let h: Vec<_> = vao.iter().map(|v| s.spawn(move || sinh_tu_dau_vao(bd, la_da, v, ts))).collect();
        h.into_iter().map(|x| x.join().expect("luồng sinh")).collect()
    });
    println!("thời gian: chuẩn bị dáng lưới {giay_cb:.1} s; sinh {:.1} s", t.elapsed().as_secs_f64() - giay_cb);
    let giay = t.elapsed().as_secs_f64();
    let sua: Vec<HinhSua> = sua_tung.iter().flatten().cloned().collect();
    // Tất định: sinh lại (cùng đầu vào) phải trùng từng bit.
    let lai: Vec<Vec<HinhSua>> = std::thread::scope(|s| {
        let (bd, la_da, ts) = (&bd, &la_da, &ts);
        let h: Vec<_> = vao.iter().map(|v| s.spawn(move || sinh_tu_dau_vao(bd, la_da, v, ts))).collect();
        h.into_iter().map(|x| x.join().expect("luồng sinh")).collect()
    });
    let bit = |s: &[Vec<HinhSua>]| -> Vec<u32> { s.iter().flatten().flat_map(|h| h.hinh.chi_so.iter().copied().chain(h.hinh.delta_khung.iter().flatten().map(|x| x.to_bits()))).collect() };
    assert!(bit(&lai) == bit(&sua_tung), "sinh hai lần phải bit-giống nhau");
    let (mut g_do, t_vong) = (0.0f64, Instant::now());
    println!("DO phoi_tat_dinh=1 (hai lần sinh bit-giống)");
    println!("sinh {} hình sửa phối hợp (theo mốc): {giay:.1} s (chuẩn bị tuần tự + sinh song song theo combo, release){}", sua.len(), if giay > NGAN_SACH_S { " — CẢNH BÁO: > 20 s" } else { "" });
    println!("{:<46} {:>5} {:>4} {:>7} {:>13} | {:>6} {:>12} {:>5} | {:>4} | {:>6}", "combo (max trên lưới w)", "thêm", ">0,1", "sâu mm", "@(a,b)", "giãn", "@(a,b)", ">ngư", "lật", "khe");
    let mut hong = Vec::new();
    let (mut te_tong, mut tom) = (Vec::new(), Vec::new());
    for (k, c) in combo.iter().enumerate() {
        // Chấm trên LƯỚI DÀY (MOC ∪ NGOAI)² — gồm cả điểm w ngoài lưới mốc (lời 6.3: chấm cả ở w trung gian).
        let ds = diem_day(&c.nut);
        assert!(diem_luoi(&c.nut).iter().all(|x| ds.iter().any(|y| y.a == x.a && y.b == x.b)), "lưới dày chứa lưới mốc");
        let tg = Instant::now();
        let (g0, t0) = bo.do_luoi(&mat, &ds, &[]);
        let (g, t1) = bo.do_luoi(&mat, &ds, &sua);
        g_do += tg.elapsed().as_secs_f64();
        let khe0 = c.nut.iter().any(|x| x.0 == NutArkit::MouthClose).then(|| dc.khe(&mat.dang_doi(&c.nut, &[]), -0.7, 0.7) * 1e3);
        let khe = c.nut.iter().any(|x| x.0 == NutArkit::MouthClose).then(|| dc.khe(&mat.dang_doi(&c.nut, &sua), -0.7, 0.7) * 1e3);
        in_dong(&format!("{k:>2} {} [trước, {} điểm]", c.ten, ds.len()), &g0, khe0);
        in_dong(&format!("{k:>2} {} [sau, {} hình]", c.ten, sua_tung[k].len()), &g, khe);
        // Điểm TỆ HƠN đầu vào: sau sâu > 0,1 mm và sâu hơn trước.
        let te: Vec<String> = ds.iter().zip(t0.iter().zip(&t1)).filter(|(_, (a, b))| b.sau_them > XUYEN_MOI_MM && b.sau_them > a.sau_them + 1e-4)
            .map(|(d, (a, b))| format!("c{k}@({:.3},{:.3}) {:.3}→{:.3}", d.a, d.b, a.sau_them, b.sau_them)).collect();
        println!("DO phoi_c{k}_xuyen_them_cap={} cap", g.them_sau);
        println!("DO phoi_c{k}_xuyen_sau_mm={:.3} mm", g.sau_them);
        println!("DO phoi_c{k}_gian_x={:.2} x", g.gian);
        println!("DO phoi_c{k}_so_hinh={} hinh", sua_tung[k].len());
        if let Some(x) = khe {
            println!("DO phoi_c{k}_khe_mm={x:.3} mm");
        }
        let nguong = if canh_gian_toi_da(&c.nut) > GIAN_CA_KHONG_HA { GIAN_CA_HA_HAM } else { GIAN_CA_KHONG_HA };
        let dat = g.them_sau == 0 && g.gian <= nguong && khe.is_none_or(|x| x <= KHE_CLOSE_MM) && te.is_empty();
        te_tong.extend(te);
        tom.push((sua_tung[k].len(), g.sau_them, g.gian, g.them_sau));
        if !dat || g0.gian > 1.5 * nguong {
            in_luoi(k, &ds, &t0, &t1);
        }
        if !dat {
            hong.push(c.ten);
            nut_don(&mat, &bo, c);
            do_nhay(&mat, &bo, &bd, &la_da, c, &giu[k], &ts);
        }
    }
    eprintln!("GIO vong_cham {:.1} s (do_luoi {g_do:.1} s)", t_vong.elapsed().as_secs_f64());
    // Hình sửa phối hợp không đụng núm đơn ở mọi mức (kích = Π min(w/mốc, 1), các núm còn lại = 0 → 0).
    let muc: Vec<f32> = MOC.iter().chain(&NGOAI).chain(&[0.01, 0.99]).copied().collect();
    let lech = NutArkit::tat_ca().into_iter().flat_map(|u| muc.iter().map(move |&w| (u, w))).map(|(u, w)| {
        let (a, b) = (mat.dang_doi(&[(u, w)], &[]), mat.dang_doi(&[(u, w)], &sua));
        a.iter().zip(&b).map(|(x, y)| x.distance(*y)).fold(0.0f32, f32::max)
    }).fold(0.0f32, f32::max);
    eprintln!("GIO tong {:.1} s", t_tong.elapsed().as_secs_f64());
    println!("DO phoi_nut_don_doi_mm={:.6} mm", lech * 1e3);
    for (x, y) in [(1usize, 2usize), (4, 6), (5, 7)] {
        let (a, b): (&(usize, f32, f32, usize), &(usize, f32, f32, usize)) = (&tom[x], &tom[y]);
        println!("gương {x}↔{y}: hình {}/{}; sâu {:.3}/{:.3} mm; giãn {:.3}/{:.3}; cặp>0,1 {}/{}", a.0, b.0, a.1, b.1, a.2, b.2, a.3, b.3);
    }
    println!("DO phoi_diem_te_hon={} diem {te_tong:?}", te_tong.len());
    println!("DO phoi_tong_hinh={} hinh", sua.len());
    println!("DO phoi_combo_truot={} /20", hong.len());
    println!("DO phoi_sinh_giay={giay:.1} s");
    println!("núm đơn (w ∈ lưới): hình sửa phối hợp đổi tối đa {:.6} mm; trượt {}/20", lech * 1e3, hong.len());
    assert_eq!(lech, 0.0, "hình sửa phối hợp không được đổi núm đơn");
    assert!(hong.is_empty(), "MAT-6.3 chưa đạt (cặp thêm > 0,1 mm = 0 và giãn ≤ 2× / há hàm ≤ 5× trên lưới w; khe ≤ 0,5 mm) ở {}/20 combo: {hong:?}", hong.len());
}
