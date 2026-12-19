//! VAI-3.4: váy nón → 12–16 chuỗi lò xo VRM trên thân GIẢ có chân (`gia_chan`): tổng trọng số 1 ± 1e-5;
//! 6 tư thế thử (tên theo bộ của DONG, chân/ngực giả): 0 đỉnh váy xuyên viên nang chân > 5 mm sau khi chuyển
//! tư thế 1 s + lắng 2 s bằng `xuong_toc::MoPhongToc` (đo với chân thật không phồng); lặp lại bit. Dữ liệu GIẢ.
//!
//! CHẤM SỐ THÔ (vòng 5, cùng thước với thân A thật `vay_than_that.rs`); số "vượt thân neo" chỉ in kèm. Ghi chú cũ:
//! thân giả CŨNG tự xuyên ở squat/ngồi — đùi gập 100°/90° quanh khớp (0,085; 0,83; 0) có đầu viên nang (r 7 cm)
//! lọt vào đáy trụ thân (y 0,90, r 0,10): đỉnh thân KHÔNG thuộc chân nằm trong viên nang đùi (test in số sâu
//! này). Váy sát eo đi theo thân nên cũng "trong đùi" ở đó. Độ sâu chấm = sâu của đỉnh váy trong viên nang chân
//! TRỪ sâu (≥ 0) của đỉnh thân neo (đỉnh thân gần nhất lúc nghỉ) trong cùng viên nang ở tư thế đó.
//! Ngưỡng 5 mm giữ nguyên.

use xuong_kieu::dong_hoc::ma_tran_da;
use xuong_kieu::kieu::{bam_f32, Vec3};
use xuong_kieu::lbs::lbs_dinh;
use xuong_toc::kieu::{KetQuaToc, MoPhongToc, ThamSoLoXoToc, DT_CHUAN};
use xuong_toc::xuat_lo_xo::xuat;
use xuong_va_cham::kieu::TruongKc;
use xuong_va_cham::the_gioi::ra_the_gioi;
use xuong_vai::va_cham_chan::vien_nang_chan_voi;
use xuong_vai::gia;
use xuong_vai::gia_chan::{noi_suy_tu_the, than_co_chan, tu_the_thu, TEN_TU_THE};
use xuong_vai::day_dinh_vay::DayDinhVay;
use xuong_vai::day_vay_than::{gan_da_vay_than, DayVayThan};
use xuong_vai::vay_lo_xo::{thu_vay_thanh_lo_xo, vay_thanh_lo_xo};

/// Ngưỡng xuyên (mét).
const NGUONG: f32 = 0.005;

fn dung(so_chuoi: u32) -> (xuong_vai::gia::ThanGia, KetQuaToc) {
    let t = than_co_chan();
    let kq = vay_thanh_lo_xo(&gia::vay_non(), &t.mac(), so_chuoi, 4, &ThamSoLoXoToc::default());
    (t, kq)
}

/// Số đo một tư thế (mm): xuyên chân THÔ max + số đỉnh > 5 mm, VƯỢT thân neo max + số đỉnh > 5 mm, thân tự
/// xuyên chân max (đỉnh thân không thuộc chân), băm bit đỉnh váy.
struct Do {
    tho: f32,
    n_tho: u32,
    vuot: f32,
    n_vuot: u32,
    than_tu_xuyen: f32,
    bam: u64,
}

/// Đỉnh thân gần nhất (lúc nghỉ) của mỗi đỉnh váy gốc — "neo" (vét cạn, hoà → chỉ số nhỏ).
fn neo(than: &[Vec3], vay: &[Vec3]) -> Vec<usize> {
    vay.iter()
        .map(|&p| (0..than.len()).min_by(|&a, &b| than[a].distance_squared(p).total_cmp(&than[b].distance_squared(p))).unwrap())
        .collect()
}

/// Chạy tư thế i (xem `Do`).
fn thu_tu_the(t: &xuong_vai::gia::ThanGia, kq: &KetQuaToc, i: usize) -> Do {
    let x = xuat(kq, &t.khung).expect("xuất lò xo");
    let mut mp = MoPhongToc::moi(&x, t.khung.so_xuong());
    let dich = tu_the_thu(&t.khung, i);
    for f in 0..60 {
        mp.dat_than(&noi_suy_tu_the(&t.khung, &dich, (f + 1) as f32 / 60.0));
        mp.buoc(DT_CHUAN);
    }
    mp.dat_than(&dich);
    for _ in 0..120 {
        mp.buoc(DT_CHUAN);
    }
    let vay = gia::vay_non();
    let vay0 = vay.dinh.clone();
    let mut ra = Vec::new();
    // Thân giả ở tư thế cuối (LBS): đầu vào bước đẩy thân + đo phần thân tự xuyên.
    let (mut md, mut than) = (Vec::new(), Vec::new());
    ma_tran_da(&t.khung, &mp.mt, &mut md);
    lbs_dinh(&t.dinh, &t.da, &md, &mut than);
    // Đường sản phẩm: gắn da + đẩy khỏi viên nang chân + đẩy khỏi hợp lưới thân.
    let day = DayDinhVay::moi(&vay, &kq.va_cham, &t.mac());
    let day_than = DayVayThan::moi(&vay, &t.mac());
    gan_da_vay_than(&mp, &vay0, kq, &day, &day_than, &than, &t.tam, &mut ra);
    // Đo với chân THẬT (không phồng), ở tư thế cuối.
    let vc = ra_the_gioi(&vien_nang_chan_voi(&t.mac(), 0.0), &mp.mt);
    let sau = |p: Vec3| -vc.kc(p).0;
    let la_chan = |k: usize| t.da.hang(k).0.iter().any(|&b| b >= 3);
    let than_tu_xuyen = (0..than.len()).filter(|&k| !la_chan(k)).map(|k| sau(than[k])).fold(0.0f32, f32::max);
    let nn = neo(&t.dinh, &vay0);
    let mut d = Do { tho: 0.0, n_tho: 0, vuot: 0.0, n_vuot: 0, than_tu_xuyen: than_tu_xuyen * 1e3, bam: 0 };
    for (p, &k) in ra.iter().zip(&nn) {
        let s = sau(*p);
        assert!(s.is_finite() && p.is_finite(), "không hữu hạn");
        let v = s - sau(than[k]).max(0.0);
        (d.tho, d.vuot) = (d.tho.max(s * 1e3), d.vuot.max(v * 1e3));
        d.n_tho += (s > NGUONG) as u32;
        d.n_vuot += (v > NGUONG) as u32;
    }
    let sai: Vec<(usize, Vec3)> = ra.iter().zip(&nn).enumerate().filter(|(_, (p, &k))| sau(**p) - sau(than[k]).max(0.0) > NGUONG).map(|(i, (p, _))| (i / 32, *p)).take(4).collect();
    if !sai.is_empty() {
        println!("  đỉnh vượt (vòng, vị trí): {sai:?}");
    }
    if i == 0 {
        let doi = ra.iter().zip(&vay0).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        println!("  tư thế A (chân như nghỉ): váy dời max {:.1} mm so với gốc", doi * 1e3);
    }
    let bit: Vec<f32> = ra.iter().flat_map(|p: &Vec3| p.to_array()).collect();
    d.bam = bam_f32(&bit);
    d
}

#[test]
fn so_chuoi_va_tong_trong_so() {
    for so in [12u32, 16] {
        let (t, kq) = dung(so);
        assert_eq!(kq.chuoi.len(), so as usize);
        assert_eq!(kq.xuong_moi.len(), so as usize * 4);
        assert_eq!(kq.da.so_dinh(), gia::vay_non().dinh.len());
        kq.da.kiem(kq.da.so_dinh(), t.khung.so_xuong() + kq.xuong_moi.len()).expect("da hợp lệ");
        let lech = (0..kq.da.so_dinh())
            .map(|i| (kq.da.hang(i).1.iter().map(|&w| w as f64).sum::<f64>() - 1.0).abs())
            .fold(0.0f64, f64::max);
        println!("{so} chuỗi: lệch tổng trọng số max {lech:.2e}; collider {}", kq.va_cham.hinh.len());
        assert!(lech <= 1e-5);
        assert_eq!(kq.va_cham.hinh.len(), 4, "4 viên nang chân");
        assert!(xuat(&kq, &t.khung).is_ok());
        // Bước đẩy đỉnh không dời đỉnh nào ở tư thế nghỉ (váy nghỉ y nguyên).
        let vay = gia::vay_non();
        let mut p = vay.dinh.clone();
        let mt: Vec<_> = t.khung.xuong.iter().map(|x| x.nghi).collect();
        assert_eq!(DayDinhVay::moi(&vay, &kq.va_cham, &t.mac()).day(&mut p, &mt), 0, "đẩy đỉnh lúc nghỉ");
        assert_eq!(p, vay.dinh);
        assert_eq!(DayVayThan::moi(&vay, &t.mac()).day(&mut p, &t.dinh, &t.tam), 0, "đẩy thân lúc nghỉ");
        assert_eq!(p, vay.dinh);
    }
}

#[test]
fn sau_tu_the_khong_xuyen_dui_qua_5mm() {
    // Chạy và in ĐỦ 12 trường hợp (12/16 chuỗi × 6 tư thế) rồi mới kết luận.
    let mut hong = Vec::new();
    for so in [12u32, 16] {
        let (t, kq) = dung(so);
        for (i, ten) in TEN_TU_THE.iter().enumerate() {
            let d = thu_tu_the(&t, &kq, i);
            println!(
                "{so} chuỗi, {ten:18}: THÔ max {:5.2} mm ({} đỉnh > 5 mm) | VƯỢT thân neo max {:5.2} mm ({} đỉnh) | thân tự xuyên chân {:5.2} mm",
                d.tho, d.n_tho, d.vuot, d.n_vuot, d.than_tu_xuyen
            );
            if d.n_tho > 0 {
                hong.push(format!("{so} chuỗi, {ten}: {} đỉnh xuyên chân > 5 mm (THÔ, max {} mm)", d.n_tho, d.tho));
            }
            if i == 3 {
                assert_eq!(d.bam, thu_tu_the(&t, &kq, i).bam, "lặp lại bit");
            }
        }
    }
    assert!(hong.is_empty(), "{} trường hợp hỏng:\n{}", hong.len(), hong.join("\n"));
}

#[test]
fn dau_vao_hong_tra_loi() {
    let t = than_co_chan();
    let mut vay = gia::vay_non();
    vay.dinh[3].x = f32::NAN;
    assert!(thu_vay_thanh_lo_xo(&vay, &t.mac(), 16, 4, &ThamSoLoXoToc::default()).is_err());
    assert!(thu_vay_thanh_lo_xo(&gia::vay_non(), &t.mac(), 0, 4, &ThamSoLoXoToc::default()).is_err());
}
