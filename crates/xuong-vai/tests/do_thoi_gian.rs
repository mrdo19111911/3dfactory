//! Đo thời gian từng bước của đường ống thật (chỉ ĐO, không sửa sản phẩm). Chạy:
//! `cargo test --release --offline -p xuong-vai --test do_thoi_gian -- --ignored --nocapture khao_sat`
//! rồi `... do_bo` (đặt `DO_BO=<tên bộ>` để chọn bộ, mặc định lấy bộ ôm nhỏ nhất + bộ rộng lớn nhất từ khảo sát).
//! Danh sách bộ CHỈ qua `nap_kho` (`KhoThat`).
#![allow(dead_code)]
mod chung_that;
mod chung_vua;

use chung_that::bo::ThanThat;
use chung_that::buoc::{buoc_om, buoc_om_n, song_song, than_cuoi};
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::rong::{RongChay, RongGoc};
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_vua::mac;
use std::time::Instant;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::anh_da_lo::{do_da_lo_huong, HUONG};
use xuong_vai::kieu::{LoaiManh, LopDo, Manh, ThamSoAn, TuTheAn, Vec3};
use xuong_vai::mat_na_an::{thu_mat_na_an, thu_mat_na_an_nhieu};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

fn ms(t: Instant) -> f64 { t.elapsed().as_secs_f64() * 1e3 }

/// Đếm mảnh theo loại sau phân loại + vừa dáng, bước nạp/phân loại/vừa dáng bấm giờ.
fn khao_sat_bo(t: &ThanThat, kho: &KhoThat, ten: &str) -> Option<(f64, f64, f64, [usize; 3], u32, u32)> {
    let than = mac(&t.nv);
    let t0 = Instant::now();
    let (mut bo, cao) = kho.nap(ten).ok()?;
    let nap = ms(t0);
    let t1 = Instant::now();
    phan_loai_bo(&mut bo, &than, &t.kc, &[]);
    let pl = ms(t1);
    let t2 = Instant::now();
    let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    let vd = ms(t2);
    let dem = |l| moi.manh.iter().filter(|m| m.loai == l).count();
    let dinh: u32 = moi.manh.iter().map(|m| m.dinh.len() as u32).sum();
    let tam: u32 = moi.manh.iter().map(|m| m.tam.len() as u32).sum();
    Some((nap, pl, vd, [dem(LoaiManh::Om), dem(LoaiManh::Rong), dem(LoaiManh::Cung)], dinh, tam))
}

#[test]
#[ignore = "khảo sát thời gian nạp/phân loại/vừa dáng mọi bộ"]
fn khao_sat() {
    let t0 = Instant::now();
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    println!("nạp thân A + 6 tư thế + KcHop: {:.0} ms", ms(t0));
    let kho = KhoThat::mo();
    println!("bo | nap_ms | phan_loai_ms | vua_dang_ms | om/rong/cung | dinh | tam");
    for ten in kho.ten() {
        match khao_sat_bo(&t, &kho, &ten) {
            Some((a, b, c, d, e, f)) => println!("{ten} | {a:.0} | {b:.0} | {c:.0} | {d:?} | {e} | {f}"),
            None => println!("{ten} | lỗi nạp"),
        }
    }
}

#[test]
#[ignore = "đo từng bước một bộ (DO_BO=<tên>)"]
fn do_bo() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let ten = std::env::var("DO_BO").expect("đặt DO_BO=<tên bộ lấy từ khảo sát>");
    let than = mac(&t.nv);
    println!("== {ten}");
    let t0 = Instant::now();
    let (mut bo, cao) = kho.nap(&ten).expect("nạp");
    println!("nạp GLB bộ: {:.0} ms", ms(t0));
    let t1 = Instant::now();
    phan_loai_bo(&mut bo, &than, &t.kc, &[]);
    println!("phân loại: {:.0} ms", ms(t1));
    let t2 = Instant::now();
    let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    println!("vừa dáng: {:.0} ms", ms(t2));
    let loai = |l: LoaiManh| moi.manh.iter().filter(move |m| m.loai == l).collect::<Vec<&Manh>>();
    let (om, rong) = (loai(LoaiManh::Om), loai(LoaiManh::Rong));
    for m in om.iter().chain(rong.iter()) {
        println!("  mảnh {} ({:?}): {} đỉnh, {} tam giác", m.ten, m.loai, m.dinh.len(), m.tam.len());
    }
    let (mut tm, mut mt) = (Vec::new(), Vec::new());
    let den = &t.tu_the[0].1;
    // Mảnh ôm.
    if !om.is_empty() {
        let t3 = Instant::now();
        let oms: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
        println!("Om: chuyển trọng số (chuyen_trong_so): {:.0} ms", ms(t3));
        let t4 = Instant::now();
        let mut oc: Vec<OmChay> = oms.iter().map(|g| OmChay::moi(g, &than)).collect();
        println!("Om: DayAoNhanh::moi: {:.0} ms", ms(t4));
        let t5 = Instant::now();
        buoc_om(&t, &mut t.tk.clone(), &mut oc, den);
        println!("Om: 12 khung (lbs+đẩy áo, thân khung chung + mảnh song song), 1 tư thế: {:.0} ms", ms(t5));
        let t6 = Instant::now();
        let an = thu_mat_na_an(&than, &om, &ThamSoAn::default());
        println!("mặt nạ ẩn thu_mat_na_an (nghỉ): {:.0} ms ({})", ms(t6), an.is_ok());
    }
    // Mảnh rộng.
    if !rong.is_empty() {
        let t3 = Instant::now();
        let rongs: Vec<RongGoc> = rong.iter().map(|m| RongGoc::moi(m, &than)).collect();
        println!("Rộng: RongGoc::moi (proxy+ghim+khởi tạo+20 khung lắng): {:.0} ms", ms(t3));
        let mut rc: Vec<RongChay> = rongs.iter().map(RongChay::moi).collect();
        let (mut t_kc, mut t_buoc) = (0.0, 0.0);
        let t4 = Instant::now();
        for f in 1..=60 {
            than_va_ma_tran(&t.nv, &khung_chuyen(&t.nghi, den, f.min(30), 30), &mut tm, &mut mt);
            let a = Instant::now();
            let kc = KcLuoi::moi(&tm, &t.nv.tam);
            t_kc += ms(a);
            let b = Instant::now();
            song_song(&mut rc, |r| r.khung(&tm, &t.nv.tam, &kc));
            t_buoc += ms(b);
        }
        println!("Rộng: 60 khung 1 tư thế: {:.0} ms (KcLuoi::moi {:.0} ms, bo.buoc+do_vai {:.0} ms)", ms(t4), t_kc, t_buoc);
        let t5 = Instant::now();
        let kch = KcHop::moi(&tm, &t.nv.tam, 1e-6);
        println!("KcHop::moi (cuối tư thế): {:.0} ms", ms(t5));
        let t6 = Instant::now();
        let so: Vec<_> = rc.iter().map(|r| r.do_cuoi(&kch)).collect();
        println!("Rộng: đo cuối: {:.0} ms ({} mảnh)", ms(t6), so.len());
    }
    mat_na_that(&t, &om, &than);
}

/// Một tư thế của mặt nạ thật: dựng mặt nạ nhiều tư thế (1 tư thế) + đo ảnh một bộ hướng.
fn mat_na_that(t: &ThanThat, om: &[&Manh], than: &xuong_vai::kieu::ThanMac) {
    let om: Vec<&Manh> = om.iter().copied().filter(|m| m.lop == LopDo::Ngoai).collect();
    if om.is_empty() {
        println!("mặt nạ thật: không có Om/Ngoai");
        return;
    }
    let den = &t.tu_the[0].1;
    let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, than)).collect();
    let mut oc: Vec<OmChay> = goc.iter().map(|g| OmChay::moi(g, than)).collect();
    let t0 = Instant::now();
    buoc_om_n(t, &mut t.tk.clone(), &mut oc, den, 12, 2);
    let tm = than_cuoi(t, den);
    println!("mặt nạ thật: dựng 1 tư thế: {:.0} ms", ms(t0));
    let tt = vec![TuTheAn { than: tm.clone(), manh: oc.iter().map(|o| o.dinh.clone()).collect() }];
    let ts = ThamSoAn::default();
    let t1 = Instant::now();
    let an = thu_mat_na_an_nhieu(than, &om, &tt, &ts).expect("mặt nạ");
    println!("mặt nạ thật: thu_mat_na_an_nhieu (1 tư thế): {:.0} ms", ms(t1));
    let t2 = Instant::now();
    let duoi = thu_mat_na_an(than, &om, &ThamSoAn { le_mep: 0.0, ..ts }).expect("dưới áo");
    println!("mặt nạ thật: thu_mat_na_an (dưới áo): {:.0} ms", ms(t2));
    let ao: Vec<(&[Vec3], &[[u32; 3]])> = oc.iter().zip(&om).map(|(o, m)| (&o.dinh[..], &m.tam[..])).collect();
    let t3 = Instant::now();
    let kq = do_da_lo_huong((&tm, &t.nv.tam), &an, &duoi, &ao, 256, &HUONG);
    println!("mặt nạ thật: do_da_lo_huong 12 hướng 256px (1 lần): {:.0} ms (thủng {})", ms(t3), kq.thung);
    println!("(mat_na_that.rs gọi do_da_lo_huong 7 bộ hướng × 12 lần mỗi bộ áo × 6 tư thế × 2 mức s)");
}

/// Tách thời gian bên trong `DayAoNhanh::day` ở tư thế squat (khớp gập sâu): phần chỉ phụ thuộc THÂN (tam giác tính
/// sẵn, khớp cây, đánh dấu nguy) so với cả lần `day` của một mảnh. Chạy: `... do_tach_day` (DO_BO=<tên>).
#[test]
#[ignore = "tách thời gian trong day(): phần thân / phần áo (DO_BO=<tên>)"]
fn do_tach_day() {
    use xuong_vai::kieu::{DayAoNhanh, KHOANG_HO};
    use xuong_vai::mat_tam::dung_mat;
    use xuong_vai::o_than::OThan;
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let ten = std::env::var("DO_BO").expect("DO_BO");
    let than = mac(&t.nv);
    let (mut bo, cao) = kho.nap(&ten).expect("nạp");
    phan_loai_bo(&mut bo, &than, &t.kc, &[]);
    let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om).collect();
    let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
    let mut day: Vec<DayAoNhanh> = om.iter().map(|m| DayAoNhanh::moi(&m.dinh, than.dinh, than.tam).expect("day")).collect();
    let mut dinh: Vec<Vec<Vec3>> = om.iter().map(|m| m.dinh.clone()).collect();
    let mut o = OThan::moi(than.dinh, than.tam);
    let (mut tm, mut mt, mut mat) = (Vec::new(), Vec::new(), Vec::new());
    let den = &t.tu_the.iter().find(|(n, _)| n == "squat").expect("squat").1;
    let m = 2.0 * (KHOANG_HO * 1.25 + 5e-4);
    let (mut a, mut b, mut c, mut d) = (0.0, 0.0, 0.0, vec![0.0; om.len()]);
    for f in 1..=6 {
        than_va_ma_tran(&t.nv, &khung_chuyen(&t.nghi, den, f.min(5), 5), &mut tm, &mut mt);
        let t0 = Instant::now();
        dung_mat(&tm, &t.nv.tam, &mut mat);
        a += ms(t0);
        let t1 = Instant::now();
        o.khop(&tm, &t.nv.tam, &mat);
        b += ms(t1);
        let t2 = Instant::now();
        o.danh_dau_nguy(m, &tm, &t.nv.tam, &mat);
        c += ms(t2);
        for k in 0..om.len() {
            xuong_kieu::lbs::lbs_dinh(&om[k].dinh, &goc[k].da, &mt, &mut dinh[k]);
            let t3 = Instant::now();
            day[k].day(&mut dinh[k], &tm, &t.nv.tam, KHOANG_HO);
            d[k] += ms(t3);
        }
    }
    println!("{ten} squat 6 khung: dung_mat {a:.0} ms | OThan::khop {b:.0} ms | danh_dau_nguy {c:.0} ms (mỗi lần gọi cho 1 thân)");
    for k in 0..om.len() {
        println!("  mảnh {k} ({} đỉnh): day() {:.0} ms / 6 khung", om[k].dinh.len(), d[k]);
    }
}

#[test]
#[ignore = "tách thời gian một khung Om: lbs thân / lbs áo / đẩy áo (DO_BO=<tên>)"]
fn do_khung_om() {
    use xuong_kieu::lbs::lbs_dinh;
    use xuong_vai::kieu::{DayAoNhanh, KHOANG_HO};
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let ten = std::env::var("DO_BO").expect("DO_BO");
    let than = mac(&t.nv);
    let (mut bo, cao) = kho.nap(&ten).expect("nạp");
    phan_loai_bo(&mut bo, &than, &t.kc, &[]);
    let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om).collect();
    println!("thân: {} đỉnh, {} tam giác", t.nv.dinh.len(), t.nv.tam.len());
    let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
    let mut day: Vec<DayAoNhanh> = om.iter().map(|m| DayAoNhanh::moi(&m.dinh, than.dinh, than.tam).expect("day")).collect();
    let mut dinh: Vec<Vec<Vec3>> = om.iter().map(|m| m.dinh.clone()).collect();
    let (mut tm, mut mt) = (Vec::new(), Vec::new());
    let den = &t.tu_the[0].1;
    let mut tk = t.tk.clone();
    let (mut a, mut b, mut c, mut d) = (0.0, 0.0, 0.0, 0.0);
    for f in 1..=6 {
        let t0 = Instant::now();
        than_va_ma_tran(&t.nv, &khung_chuyen(&t.nghi, den, f.min(10), 10), &mut tm, &mut mt);
        a += ms(t0);
        // Phần chỉ phụ thuộc thân: MỘT lần mỗi khung cho mọi mảnh (trước đây nằm trong day() của từng mảnh).
        let t3 = Instant::now();
        tk.chuan_bi(&tm, &t.nv.tam, KHOANG_HO);
        d += ms(t3);
        for k in 0..om.len() {
            let t1 = Instant::now();
            lbs_dinh(&om[k].dinh, &goc[k].da, &mt, &mut dinh[k]);
            b += ms(t1);
            let t2 = Instant::now();
            day[k].day_voi(&mut dinh[k], &tk, &tm, &t.nv.tam);
            c += ms(t2);
        }
    }
    println!(
        "6 khung, {} mảnh: than_va_ma_tran {a:.0} ms | lbs_dinh {b:.0} ms | day() {:.0} ms (= ThanKhung::chuan_bi {d:.0} + day_voi {c:.0})",
        om.len(), c + d
    );
}
