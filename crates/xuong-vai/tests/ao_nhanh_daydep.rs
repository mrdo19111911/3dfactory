//! Dữ liệu giả, nhanh (không `#[ignore]`): `DayDep::dinh_nhanh_vong(.., VONG_DEP)` (đường nhanh, dự phòng đủ vòng) cho lưới hiển thị TRÙNG BIT `dinh_voi`
//! (đường cũ) qua một chuỗi khung có chân gập vào váy (đẩy, trượt, giới hạn dự phòng đều chạy), với `VatNang`.

use xuong_kieu::dong_hoc::{ma_tran_da, the_gioi};
use xuong_kieu::kieu::{BoKhung, Mat4, TuThe};
use xuong_vai::buoc_nhanh::BuocNhanh;
use xuong_vai::day_dep::{DayDep, VONG_DEP};
use xuong_vai::gia::vay_non;
use xuong_vai::gia_chan::{noi_suy_tu_the, than_co_chan, tu_the_thu};
use xuong_vai::kieu::{ThamSoVai, Vec3};
use xuong_vai::kieu_rong::{BoMoPhongRong, MEM_UON_RONG};
use xuong_kieu::lbs::lbs_dinh;
use xuong_vai::mac_khung::{DT, MAT_DO};
use xuong_vai::vai_rong::thu_khoi_tao_voi;
use xuong_vai::vat_nang::{VatNang, BIEN_LUOI};

fn da(k: &BoKhung, tt: &TuThe) -> Vec<Mat4> {
    let (mut tg, mut mt) = (Vec::new(), Vec::new());
    the_gioi(k, tt, &mut tg);
    ma_tran_da(k, &tg, &mut mt);
    mt
}

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

#[test]
fn dinh_nhanh_trung_bit_dinh_voi() {
    let t = than_co_chan();
    let than = t.mac();
    let m = vay_non();
    let mp = thu_khoi_tao_voi(&m, &than, &ThamSoVai::default(), MAT_DO, MEM_UON_RONG).expect("khởi tạo").0;
    let mut bo = BoMoPhongRong::tu_mp(mp, 0);
    let mut vat = VatNang::moi(&than, &m.dinh);
    let mut d0 = DayDep::moi(&bo.mp, &t.dinh, &t.tam).expect("đẩy").vo_cung(&bo.mp, &m.tam).voi_canh(&m.dinh, &m.tam);
    let mut d1 = d0.clone();
    let mut bn = BuocNhanh::default();
    let (mut so_khung_day, mut than_k) = (0, Vec::new());
    for f in 1..=40 {
        let a = (f as f32 / 20.0).min(1.0) * 0.6;
        let mt = da(&t.khung, &noi_suy_tu_the(&t.khung, &tu_the_thu(&t.khung, 3), a));
        lbs_dinh(&t.dinh, &t.da, &mt, &mut than_k);
        vat.cap_nhat(&mt);
        bn.buoc(&mut bo, &than_k, &t.tam, &vat, 4, DT).expect("bước");
        let (a0, _) = d0.dinh_voi(&bo.mp, &[], &[], &vat);
        let (a1, _) = d1.dinh_nhanh_vong(&bo.mp, &vat, Some(BIEN_LUOI), VONG_DEP);
        assert_eq!(bit(&a0), bit(&a1), "khung {f}: dinh_nhanh lệch bit dinh_voi");
        so_khung_day += (a0.iter().zip(&xuong_vai::proxy::ap_proxy(&bo.mp.proxy, &bo.mp.vai.x)).any(|(p, q)| p != q)) as u32;
    }
    assert!(so_khung_day > 0, "phép thử phải có khung bị đẩy");
}

mod chung_that;
mod chung_vua;

/// Như trên trên váy + công sở THẬT, chuyển động nghỉ → squat (30 khung) → giữ 30: trùng bit từng khung.
#[test]
#[ignore = "cần model thật"]
fn dinh_nhanh_trung_bit_that() {
    use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
    let t = chung_that::than_bat_buoc();
    let than = chung_vua::mac(&t.nv);
    let kho = chung_that::kho::KhoThat::mo();
    let squat = &t.tu_the.iter().find(|x| x.0 == "squat").expect("squat").1;
    for ten in ["vay_xanh_mu", "bo_cong_so"] {
        let (bo_do, cao) = kho.nap(ten).expect("nạp");
        let (bo_do, _) = xuong_vai::mac_nghi::mac_nghi_co_da(bo_do, &than, &t.kc, cao);
        let m = bo_do.manh.iter().find(|m| m.loai == xuong_vai::kieu::LoaiManh::Rong).expect("rộng");
        let mp = thu_khoi_tao_voi(m, &than, &ThamSoVai::default(), MAT_DO, MEM_UON_RONG).expect("khởi tạo").0;
        let mut bo = BoMoPhongRong::tu_mp(mp, 0);
        let mut vat = VatNang::moi(&than, &m.dinh);
        let mut d0 = DayDep::moi(&bo.mp, than.dinh, than.tam).expect("đẩy").vo_cung(&bo.mp, &m.tam).voi_canh(&m.dinh, &m.tam);
        let mut d1 = d0.clone();
        let (mut bn, mut tm, mut mt) = (BuocNhanh::default(), Vec::new(), Vec::new());
        for f in 1..=60 {
            than_va_ma_tran(&t.nv, &khung_chuyen(&t.nghi, squat, f.min(30), 30), &mut tm, &mut mt);
            vat.cap_nhat(&mt);
            bn.buoc(&mut bo, &tm, than.tam, &vat, 4, DT).expect("bước");
            let (a0, _) = d0.dinh_voi(&bo.mp, &[], &[], &vat);
            let (a1, _) = d1.dinh_nhanh_vong(&bo.mp, &vat, Some(BIEN_LUOI), VONG_DEP);
            assert_eq!(bit(&a0), bit(&a1), "[{ten}] khung {f}: dinh_nhanh lệch bit dinh_voi");
        }
        println!("[{ten}] 60 khung trùng bit");
    }
}
