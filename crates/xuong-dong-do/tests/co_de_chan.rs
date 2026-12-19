//! Đế chân thật tuỳ chọn (`trong_tam_ngoai_de_co_de`): không đế = số cũ; đế biết trước cho đáp số biết trước.
use xuong_dong::gia::{khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::chim::diem_ti;
use xuong_dong_do::gia::{cham_ca_clip, ra_nghi_gia};
use xuong_dong_do::kieu::*;
use xuong_dong_do::ngoai_de::{trong_tam_ngoai_de, trong_tam_ngoai_de_co_de, DeChan};

const N: usize = 4;

/// Chân trái nhấc cao, chân phải chạm và bị dịch ngang 0,2 m: trọng tâm lệch khỏi đế phải.
fn clip(k: &BoKhung) -> DongTacRa {
    let mut ra = ra_nghi_gia(k, N);
    ra.cham = cham_ca_clip(k, Ben::Trai, N);
    ra.cham.extend(cham_ca_clip(k, Ben::Phai, N));
    let (lf, rf) = (k.vrm_xuong(TenVrm::LeftFoot).unwrap(), k.vrm_xuong(TenVrm::RightFoot).unwrap());
    for f in 0..N {
        let o = ra.cd.o(f, lf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, lf, V3::Y * 0.1);
        let o = ra.cd.o(f, rf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, rf, V3::X * 0.2);
    }
    ra
}

fn tg_cua(k: &BoKhung, ra: &DongTacRa) -> Vec<Vec<M4>> {
    (0..N).map(|f| the_gioi_d(k, &ra.cd, f)).collect()
}

fn hcn(r: f64) -> [[f64; 3]; 4] {
    [[-r, 0.0, -r], [r, 0.0, -r], [-r, 0.0, r], [r, 0.0, r]]
}

#[test]
fn khong_de_trung_bit_so_cu() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k);
    let tg = tg_cua(&k, &ra);
    let a = trong_tam_ngoai_de(&k, &ra, &tg, &[]);
    let b = trong_tam_ngoai_de_co_de(&k, &ra, &tg, &[], None);
    assert_eq!(a, b);
    assert!(a.vuot_max_mm > 50.0, "{a:?}");
}

#[test]
fn de_trung_diem_cu_khong_doi_so() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k);
    let tg = tg_cua(&k, &ra);
    let cu = trong_tam_ngoai_de(&k, &ra, &tg, &[]);
    let lay = |b| {
        let d = diem_ti(&k, b);
        let l = |i: usize| [d[i].cuc_bo.x, d[i].cuc_bo.y, d[i].cuc_bo.z];
        [l(0), l(1), l(0), l(1)]
    };
    let de = DeChan { trai: lay(Ben::Trai), phai: lay(Ben::Phai) };
    let moi = trong_tam_ngoai_de_co_de(&k, &ra, &tg, &[], Some(&de));
    assert!((moi.vuot_max_mm - cu.vuot_max_mm).abs() < 1e-6 && (moi.vuot_z_max_mm - cu.vuot_z_max_mm).abs() < 1e-6, "{cu:?} {moi:?}");
    assert_eq!((moi.so_khung_xet, moi.so_khung_ngoai), (cu.so_khung_xet, cu.so_khung_ngoai));
}

#[test]
fn de_rong_giam_dung_va_khong_them_chan_nhac() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k);
    let tg = tg_cua(&k, &ra);
    let cu = trong_tam_ngoai_de(&k, &ra, &tg, &[]);
    // Hình chữ nhật to ±0,5 m quanh gốc foot: trùm cả trọng tâm → 0.
    let rong = DeChan { trai: hcn(0.5), phai: hcn(0.5) };
    let r = trong_tam_ngoai_de_co_de(&k, &ra, &tg, &[], Some(&rong));
    assert_eq!((r.vuot_max_mm, r.vuot_z_max_mm), (0.0, 0.0), "{r:?}");
    // Đế nhỏ ±1 cm: bao lồi chỉ rộng ra 1 cm so với cũ → vượt giảm tối đa ~1 cm·√2, vẫn > 0.
    let nho = DeChan { trai: hcn(0.01), phai: hcn(0.01) };
    let n = trong_tam_ngoai_de_co_de(&k, &ra, &tg, &[], Some(&nho));
    assert!(n.vuot_max_mm < cu.vuot_max_mm && n.vuot_max_mm > cu.vuot_max_mm - 15.0, "{cu:?} {n:?}");
}
