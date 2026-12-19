//! KIỂM ĐỘC LẬP đợt 6: DA-2.8 (nới vùng trộn), DA-2.10 (ngón), DA-5.1 (ba dáng), qua cổng N/P (k = 6, LBS + phụ).
//! Chạy từng phần (release, tuần tự; mọi bài đều --ignored vì nặng):
//! `cargo test -p xuong-do-da --release --test kiem_da_dot6 -- --ignored --nocapture --test-threads=1 <tên>`.

mod chung_cong;
#[path = "ba_dang/bang.rs"]
mod bang;
#[path = "ba_dang/dang.rs"]
mod dang;
mod kiem_dot6;

use chung_cong::{antonia, lbs};
use dang::{nap, CUC_TRI_1, CUC_TRI_2};
use kiem_dot6::{chay, co_phu, dem_phu, dong, o_cua, so_dat, so_nan, tom_tat};
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::nguong_o;
use xuong_do_da::nguong::nhan_mm;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_do_da::{cong::ban_kinh_vung::ti_le_co, mom};
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{khop_ngon, khop_ngon_voi, them_vao, CauHinhNgon};
use xuong_phu::vung_tron::{noi_tat_ca, HE_SO_NOI};

/// Mục 1: tự đo lại các số tác giả khai cho DA-2.8 trên Antonia (khuỷu/gối 120°, ô P, số xương, cổng N).
#[test]
#[ignore = "nặng"]
fn a_vung_tron_antonia() {
    let nvp = co_phu(&antonia());
    assert_eq!(noi_tat_ca(&nvp, 0.0).unwrap(), nvp, "tắt = trùng từng bit");
    let n0 = chay(&nvp, CapCong::N);
    println!("TẮT: cổng N đạt {}/{} chung {:?}; {}", so_dat(&n0), n0.o.len(), n0.chung.truot, dem_phu(&nvp));
    let t0 = std::time::Instant::now();
    let nvn = noi_tat_ca(&nvp, HE_SO_NOI).unwrap();
    println!("BẬT {HE_SO_NOI}: dựng {:.2} s; {}", t0.elapsed().as_secs_f32(), dem_phu(&nvn));
    let (p0, p1) = (chay(&nvp, CapCong::P), chay(&nvn, CapCong::P));
    let n1 = chay(&nvn, CapCong::N);
    println!("P đạt {}/{} → {}/{}; N đạt {} → {} (trượt {:?}); nan {} {}", so_dat(&p0), p0.o.len(), so_dat(&p1), p1.o.len(),
             so_dat(&n0), so_dat(&n1), n1.chung.truot, so_nan(&p0), so_nan(&p1));
    for t in ["khuyu_120", "goi_120"] {
        for (b, (x, y)) in o_cua(&p0, t).iter().zip(o_cua(&p1, t)).enumerate() {
            println!("{t} bên{b} tắt: {}\n{t} bên{b} bật: {}", dong(&x.chi_so), dong(&y.chi_so));
        }
    }
    for (a, b) in n0.o.iter().zip(&n1.o).filter(|(_, b)| !b.truot.is_empty()) {
        println!("N trượt khi bật: {} {} {:?}\n   tắt {}\n   bật {}", b.tu_the, b.vung, b.truot, dong(&a.chi_so), dong(&b.chi_so));
    }
}

/// Mục 1 + 3: nới vùng trộn trên 2 dáng cực trị: panic/NaN, ô trượt N tắt vs bật, số liệu khuỷu/gối 120°.
#[test]
#[ignore = "nặng"]
fn b_vung_tron_cuc_tri() {
    for d in [CUC_TRI_1, CUC_TRI_2] {
        let nvp = co_phu(&nap(&d).expect("golden dáng"));
        let nvn = noi_tat_ca(&nvp, HE_SO_NOI).unwrap();
        let (a, b) = (chay(&nvp, CapCong::N), chay(&nvn, CapCong::N));
        let (ba, bb) = (bang::dung_bang("tắt", &nvp, &a), bang::dung_bang("bật", &nvn, &b));
        let tong = |k: &KetQuaCong, f: &dyn Fn(&ChiSo) -> u32| k.o.iter().map(|o| f(&o.chi_so)).sum::<u32>();
        println!("{}: ô N trượt tắt {} → bật {}; bảng 17×10 đạt N {:?} → {:?}; nan {} → {}; Σlật {} → {}; Σxuyên {} → {}; Σgiãn2 {} → {}",
                 d.ma, a.o.iter().filter(|o| !o.truot.is_empty()).count(), b.o.iter().filter(|o| !o.truot.is_empty()).count(),
                 ba.dem(), bb.dem(), so_nan(&a), so_nan(&b), tong(&a, &|c| c.lat), tong(&b, &|c| c.lat),
                 tong(&a, &|c| c.xuyen_them), tong(&b, &|c| c.xuyen_them), tong(&a, &|c| c.gian2), tong(&b, &|c| c.gian2));
        for t in ["khuyu_120", "goi_120"] {
            for (x, y) in o_cua(&a, t).iter().zip(o_cua(&b, t)) {
                println!("  {t} tắt: {}\n  {t} bật: {}", dong(&x.chi_so), dong(&y.chi_so));
            }
        }
        assert!(so_nan(&b) == 0 && b.o.iter().all(|o| o.chi_so.v_v0.is_finite()));
    }
}

/// Mục 2: nắm tay trước/sau, nhận diện ngón theo cây xương (đổi tên ngẫu nhiên trên khung Antonia thật).
#[test]
#[ignore = "nặng"]
fn c_ngon_antonia() {
    let nv = antonia();
    let mut x: u64 = 0x1234_5678_9ABC_DEF1;
    let mut xs = nv.khung.xuong.clone();
    xs.iter_mut().for_each(|b| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        b.ten = format!("q{:x}", x >> 24);
    });
    let k2 = BoKhung::moi(xs, Vec::new()).unwrap();
    println!("nhận diện: tên gốc {} khớp, tên ngẫu nhiên + bỏ VRM {} khớp; bỏ gốc {} / {}", khop_ngon(&nv.khung).len(),
             khop_ngon(&k2).len(), khop_ngon_voi(&nv.khung, false).len(), khop_ngon_voi(&k2, false).len());
    let nvp = co_phu(&nv);
    assert_eq!(them_vao(&nvp, &CauHinhNgon::default()).unwrap(), nvp, "tắt = trùng từng bit");
    let t = std::time::Instant::now();
    let nvn = them_vao(&nvp, &CauHinhNgon::KHUYEN_DUNG).unwrap();
    println!("dựng {:.2} s; {} → {}", t.elapsed().as_secs_f32(), dem_phu(&nvp), dem_phu(&nvn));
    let (p0, p1) = (chay(&nvp, CapCong::P), chay(&nvn, CapCong::P));
    println!("trước: {}\nsau:   {}", tom_tat(&p0, "nam_tay"), tom_tat(&p1, "nam_tay"));
    println!("P đạt toàn bộ {} → {}; ô P mất: {:?}", so_dat(&p0), so_dat(&p1),
             p0.o.iter().zip(&p1.o).filter(|(a, b)| a.truot.is_empty() && !b.truot.is_empty()).map(|(a, _)| (&a.tu_the, &a.vung)).collect::<Vec<_>>());
    let (n0, n1) = (chay(&nvp, CapCong::N), chay(&nvn, CapCong::N));
    println!("N đạt {} → {}; chung {:?}", so_dat(&n0), so_dat(&n1), n1.chung.truot);
    let ngay = |k: &KetQuaCong| k.o.iter().filter(|o| o.tu_the == "nam_tay" && !o.truot.is_empty()).map(|o| o.truot.len()).sum::<usize>();
    println!("nắm tay: số lỗi P {} → {}", ngay(&p0), ngay(&p1));
    assert_eq!(khop_ngon(&k2).len(), 30);
}

/// Mục 2: lồi của nắm tay với da CỨNG (k = 1) và khi đổi bán kính thước mỏm theo độ dài đốt (ĐỀ XUẤT, không sửa src).
#[test]
#[ignore = "nặng"]
fn d_ngon_thuoc_loi() {
    let nvp = co_phu(&antonia());
    let nvk = cat_nhan_vat(&nvp, 1);
    let g = lbs(&nvk);
    let t = bo_17(&nvk).unwrap().into_iter().find(|t| t.ten == "nam_tay").unwrap();
    let (moi, the_gioi, _) = gan_tu_the(&nvk, g.as_ref(), &xuong_phu::chuoi::mac_dinh(), &t).unwrap();
    let s = ti_le_co(&nvk.dinh);
    let kq6 = chay(&nvp, CapCong::P);
    let nguong = |v: &VungKhop| nhan_mm(&nguong_o("nam_tay", &chung_cong::vrm_cua_ten(&nvk.khung, &nvk.khung.xuong[v.xuong].ten), CapCong::P), s);
    println!("s = {s:.4}; k=6 tắt (cổng): {}", o_cua(&kq6, "nam_tay").iter().filter(|o| o.chi_so.loi_mm > 2.0 * s).count());
    for c in [f32::NAN, 0.5, 1.0, -1.0, -1.5, -2.0, -3.0] {
        let (mut vuot, mut tong, mut hi) = (0, 0, f32::MIN);
        for v in &t.vung {
            let vd = chuan_bi_vung(&nvk, v);
            let (own, cha) = (nvk.khung.xuong[v.xuong].dai, nvk.khung.xuong[v.xuong].cha.map_or(0.0, |p| nvk.khung.xuong[p].dai));
            let r = if c.is_nan() { vd.ban_kinh_mom } else if c < 0.0 { -c * own } else { c * own.max(cha) };
            let (loi, _) = mom::loi_lom_mm(&nvk.dinh, &moi, &vd.dinh_mom, vd.tam_nghi, the_gioi[v.xuong].w_axis.truncate(), r.min(vd.ban_kinh_mom));
            let lim = nguong(v).loi_max_mm.unwrap_or(f32::INFINITY);
            tong += 1;
            vuot += (loi > lim) as usize;
            hi = hi.max(if loi.is_nan() { f32::MIN } else { loi });
            if c.is_nan() && vuot <= 3 && loi > lim {
                println!("   ví dụ cứng: {} R_mỏm {:.3} m, lồi {loi:.2} mm (lim {lim:.2})", nvk.khung.xuong[v.xuong].ten, r);
            }
        }
        println!("da cứng k=1, R_mỏm = {}: {vuot}/{tong} ô lồi > lim; lồi max {hi:.2} mm",
                 if c.is_nan() { "cổng (0,07·s)".to_string() } else if c < 0.0 { format!("{} × đốt của vùng", -c) } else { format!("{c} × max(đốt, đốt cha)") });
    }
}

/// Mục 2 + 3: ngón bật trên hai dáng cực trị (panic/NaN, nắm tay).
#[test]
#[ignore = "nặng"]
fn e_ngon_cuc_tri() {
    for d in [CUC_TRI_1, CUC_TRI_2] {
        let nvp = co_phu(&nap(&d).expect("golden dáng"));
        let nvn = them_vao(&nvp, &CauHinhNgon::KHUYEN_DUNG).unwrap();
        let (a, b) = (chay(&nvp, CapCong::P), chay(&nvn, CapCong::P));
        println!("{}: {} → {}; nan {} → {}\n  {}\n  {}", d.ma, dem_phu(&nvp), dem_phu(&nvn), so_nan(&a), so_nan(&b),
                 tom_tat(&a, "nam_tay"), tom_tat(&b, "nam_tay"));
        assert_eq!(so_nan(&b), 0);
    }
}

#[path = "kiem_dot6/dang_do.rs"]
mod dang_do;
