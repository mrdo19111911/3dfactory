//! Dữ liệu giả, nhanh (không `#[ignore]`): `AoNhanh::dat_lai` đưa váy đang mô phỏng về ngay tư thế mới theo da, bước kế
//! không nổ; và chân đung đưa theo chu kỳ (đi tại chỗ) không làm váy lệch xa LBS / ra số không hữu hạn.

use xuong_kieu::dong_hoc::{ma_tran_da, the_gioi};
use xuong_kieu::kieu::{BoKhung, Mat4, Quat, TuThe};
use xuong_kieu::lbs::lbs_dinh;
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::chuyen_trong_so::chuyen_trong_so;
use xuong_vai::gia::vay_non;
use xuong_vai::gia_chan::{noi_suy_tu_the, than_co_chan, tu_the_thu};
use xuong_vai::kieu::{BoDo, Vec3};
use xuong_vai::mac_khung::DT;

fn da(k: &BoKhung, tt: &TuThe) -> Vec<Mat4> {
    let (mut tg, mut mt) = (Vec::new(), Vec::new());
    the_gioi(k, tt, &mut tg);
    ma_tran_da(k, &tg, &mut mt);
    mt
}

/// Lệch lớn nhất (m) giữa đỉnh váy mô phỏng và LBS của nó (đỉnh phải hữu hạn).
fn lech(ao: &AoNhanh, bo: &BoDo, mt: &[Mat4]) -> f32 {
    let (i, r) = &ao.mo_phong.as_ref().expect("mô phỏng").manh[0];
    let m = &bo.manh[*i];
    let mut l = Vec::new();
    lbs_dinh(&m.dinh, m.da.as_ref().expect("da"), mt, &mut l);
    assert!(r.dinh().iter().all(|p| p.is_finite()), "váy có đỉnh không hữu hạn");
    r.dinh().iter().zip(&l).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}

fn dinh(ao: &AoNhanh) -> Vec<Vec3> {
    ao.mo_phong.as_ref().expect("mô phỏng").manh[0].1.dinh().to_vec()
}

fn xa(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max)
}

fn dung() -> (xuong_vai::gia::ThanGia, BoDo) {
    let t = than_co_chan();
    let mut m = vay_non();
    m.da = Some(chuyen_trong_so(&m, &t.mac()));
    (t.clone(), BoDo { ten: "gia".into(), manh: vec![m], ..Default::default() })
}

#[test]
fn dat_lai_ve_tu_the_moi() {
    let (t, bo) = dung();
    let k = &t.khung;
    let tt = |a: f32| da(k, &noi_suy_tu_the(k, &tu_the_thu(k, 3), a));
    let mut ao = AoNhanh::moi(&bo, &t.mac());
    ao.bat_mo_phong(BoRong::moi(&bo, &t.mac()));
    for _ in 0..5 {
        ao.buoc(&tt(0.0), DT);
    }
    // Nhảy thẳng sang gập đùi 40 % squat bằng MỘT lời gọi.
    let mt = tt(0.4);
    ao.dat_lai(&mt);
    let sau = dinh(&ao);
    // Mốc: cùng váy đi CHẬM vào tư thế đó (30 khung) rồi giữ 60 khung cho lắng.
    let mut cham = AoNhanh::moi(&bo, &t.mac());
    cham.bat_mo_phong(BoRong::moi(&bo, &t.mac()));
    for f in 1..=90 {
        cham.buoc(&tt(0.4 * (f as f32 / 30.0).min(1.0)), DT);
    }
    let moc = dinh(&cham);
    // LBS của váy nón (gấu theo đùi) KHÔNG phải thế cân bằng của vải: chỉ in; so với mốc đi chậm.
    println!("sau dat_lai: lệch LBS {:.1} cm, lệch mốc đi chậm {:.1} cm (mốc lệch LBS {:.1} cm)", lech(&ao, &bo, &mt) * 100.0,
        xa(&sau, &moc) * 100.0, lech(&cham, &bo, &mt) * 100.0);
    assert!(xa(&sau, &moc) < 0.04, "dat_lai không về thế của vải đi chậm: {} m", xa(&sau, &moc));
    // Bước kế không nổ: hữu hạn, dời mỗi khung < 1 cm.
    let mut truoc = sau;
    for b in 0..12 {
        ao.buoc(&mt, DT);
        let d = dinh(&ao);
        assert!(d.iter().all(|p| p.is_finite()) && xa(&d, &truoc) < 0.01, "bước {b} sau dat_lai dời {} m", xa(&d, &truoc));
        truoc = d;
    }
}

/// Một khung dài 3 `DT` (app chậm) = 3 bước `DT` với thân đi dần: cùng vải từng bit; `doi_xa` đo đúng mức thân dời.
#[test]
fn khung_dai_buoc_bu() {
    let (t, bo) = dung();
    let k = &t.khung;
    let tt = |a: f32| da(k, &noi_suy_tu_the(k, &tu_the_thu(k, 3), a));
    let (dau, cuoi) = (tt(0.0), tt(0.1));
    let chay = |khung: &[(Vec<Mat4>, f32)]| {
        let mut ao = AoNhanh::moi(&bo, &t.mac());
        ao.bat_mo_phong(BoRong::moi(&bo, &t.mac()));
        ao.buoc(&dau, DT);
        khung.iter().for_each(|(mt, dt)| _ = ao.buoc(mt, *dt));
        ao.mo_phong.unwrap()
    };
    let giua = |w: f32| dau.iter().zip(&cuoi).map(|(a, b)| *a * (1.0 - w) + *b * w).collect::<Vec<_>>();
    let mot = chay(&[(cuoi.clone(), 3.0 * DT)]);
    let ba = chay(&[(giua(1.0 / 3.0), DT), (giua(2.0 / 3.0), DT), (cuoi.clone(), DT)]);
    let x = |b: &BoRong| b.manh[0].1.bo().mp.vai.x.iter().map(|p| p.to_array().map(f32::to_bits)).collect::<Vec<_>>();
    assert_eq!(x(&mot), x(&ba));
    assert_eq!(mot.vat.doi_xa(&cuoi), 0.0);
    let doi: Vec<Mat4> = cuoi.iter().map(|m| Mat4::from_translation(Vec3::X) * *m).collect();
    assert!((mot.vat.doi_xa(&doi) - 1.0).abs() < 1e-4, "{}", mot.vat.doi_xa(&doi));
}

/// Thân đứng yên: váy nghỉ trong 2 s, rồi bước thêm / đặt lại ở cùng tư thế không dời một bit; thân đổi tư thế thì chạy lại.
#[test]
fn dung_yen_thi_lang_roi_nghi() {
    let (t, bo) = dung();
    let k = &t.khung;
    let tt = |a: f32| da(k, &noi_suy_tu_the(k, &tu_the_thu(k, 3), a));
    let mut ao = AoNhanh::moi(&bo, &t.mac());
    ao.bat_mo_phong(BoRong::moi(&bo, &t.mac()));
    let mt = tt(0.4);
    ao.dat_lai(&mt);
    let so = (1..=121).find(|_| { ao.buoc(&mt, DT); ao.da_lang(&mt) }).expect("2 s chưa lắng");
    println!("lắng sau {so} bước");
    let x = dinh(&ao);
    ao.buoc(&mt, DT);
    ao.dat_lai(&mt);
    assert!(ao.da_lang(&mt) && x == dinh(&ao), "nghỉ rồi mà váy còn dời");
    let moi = tt(0.5);
    assert!(!ao.da_lang(&moi));
    ao.buoc(&moi, DT);
    assert!(!ao.da_lang(&moi) && x != dinh(&ao), "thân đổi tư thế mà váy không chạy lại");
}

#[test]
fn chan_dung_dua_chu_ky() {
    let (t, bo) = dung();
    let mut ao = AoNhanh::moi(&bo, &t.mac());
    ao.bat_mo_phong(BoRong::moi(&bo, &t.mac()));
    let k = &t.khung;
    let nghi = noi_suy_tu_the(k, &tu_the_thu(k, 0), 0.0);
    let mut max_lech = 0.0f32;
    for f in 1..=120 {
        let goc = 0.45 * (std::f32::consts::TAU * f as f32 / 60.0).sin() * (f as f32 / 20.0).min(1.0);
        let mut tt = nghi.clone();
        tt.cuc_bo[3].r = Quat::from_rotation_x(-goc) * tt.cuc_bo[3].r;
        tt.cuc_bo[4].r = Quat::from_rotation_x(goc) * tt.cuc_bo[4].r;
        let mt = da(k, &tt);
        ao.buoc(&mt, DT);
        max_lech = max_lech.max(lech(&ao, &bo, &mt));
    }
    println!("chân đung đưa: váy lệch LBS max {:.1} cm", max_lech * 100.0);
    assert!(max_lech < 0.3, "váy lệch LBS {max_lech} m khi chân đung đưa (nổ?)");
}
