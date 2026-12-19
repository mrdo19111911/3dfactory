//! Đối chiếu đường nhanh của xem với bản THAM CHIẾU của lõi `xuong-kieu` (KIEN_TRUC §6, `lbs.rs` của lõi:
//! đường nhanh phải so với `lbs_dinh` ≤ 1e-5 m). Ghi số lệch lớn nhất ra stdout (`--nocapture`).
//!
//! Vì sao xem KHÔNG gọi thẳng hàm lõi (dù trùng nghĩa): lõi đòi dữ liệu đúng bất biến (`ra[i]`, `v[k0]`
//! panic khi chỉ số sai / kênh ngắn), còn xem phải bỏ qua dữ liệu hỏng của GLB lạ mà không panic; lõi
//! cộng Σ w·(M·p) còn xem trộn ma trận trước (nhanh hơn), lệch vài ulp sẽ đổi ảnh chuẩn.

mod ngau;

use glam::{Mat4, Vec3};
use std::path::Path;
use xuong_xem::da::{cong_hinh, gan_da, phap_tuyen, the_gioi};
use xuong_xem::doc::doc_glb;
use xuong_xem::gia::nhan_vat_gia;
use xuong_xem::hoat::lay_mau;
use xuong_xem::kieu::*;

const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";

/// Lệch đỉnh lớn nhất (m) giữa `gan_da` của xem và `cong_hinh` + `lbs_dinh` của lõi ở tư thế `tt`.
fn lech_lbs(nv: &NhanVat, tt: &TuThe) -> f32 {
    let mut ra = LuoiRa::default();
    gan_da(nv, tt, &mut ra);
    let Some(da) = &nv.da else { return 0.0 };
    let mut goc = Vec::new();
    cong_hinh(nv, tt, &mut goc);
    let ma: Vec<Mat4> = the_gioi(nv, tt).iter().zip(&nv.xuong).map(|(tg, x)| *tg * x.nghich_gan).collect();
    let mut loi = Vec::new();
    xuong_kieu::lbs::lbs_dinh(&goc, da, &ma, &mut loi);
    ra.dinh.iter().zip(&loi).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}

/// Lệch pháp tuyến lớn nhất giữa `phap_tuyen` của xem và của lõi (lưới chỉ số đúng).
fn lech_phap(dinh: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    phap_tuyen(dinh, tam, &mut a);
    xuong_kieu::lbs::phap_tuyen(dinh, tam, &mut b);
    a.iter().zip(&b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

/// Lệch (TRS lớn nhất, đỉnh lớn nhất) giữa `lay_mau` của xem và `lay_mau_nghi` của lõi tại `giay`.
fn lech_lay_mau(nv: &NhanVat, ha: &HoatAnh, giay: f32) -> (f32, f32) {
    let nghi: Vec<Trs> = nv.xuong.iter().map(|x| x.nghi).collect();
    let (mut a, mut b) = (TuThe::default(), TuThe::default());
    lay_mau(nv, ha, giay, &mut a);
    xuong_kieu::doi_hoat::lay_mau_nghi(&nghi, nv.hinh.len(), ha, giay, &mut b);
    let trs = a.cuc_bo.iter().zip(&b.cuc_bo).map(|(x, y)| {
        // khoảng cách quaternion có xét dấu (q và −q cùng một phép xoay); acos gần 1 ở f32 quá thô
        let r = (x.r - y.r).length().min((x.r + y.r).length());
        x.t.distance(y.t).max(x.s.distance(y.s)).max(r)
    });
    let h = a.hinh.iter().zip(&b.hinh).map(|(x, y)| (x - y).abs());
    let lech_trs = trs.chain(h).fold(0.0, f32::max);
    let (mut la, mut lb) = (LuoiRa::default(), LuoiRa::default());
    gan_da(nv, &a, &mut la);
    gan_da(nv, &b, &mut lb);
    let lech_dinh = la.dinh.iter().zip(&lb.dinh).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max);
    (lech_trs, lech_dinh)
}

/// Các thời điểm thử: đúng khung, nửa khung, 0,25 s (ảnh chuẩn), sát vòng lặp, âm.
fn cac_giay(ha: &HoatAnh) -> Vec<f32> {
    let mut v: Vec<f32> = (0..ha.so_khung.min(40)).flat_map(|k| [k as f32 / ha.fps, (k as f32 + 0.37) / ha.fps]).collect();
    v.extend([0.25, ha.dai_giay() - 1e-4, -0.3, 0.123_456]);
    v
}

fn bao(ten: &str, nv: &NhanVat) -> (f32, f32, f32) {
    let mut lbs: f32 = lech_lbs(nv, &nv.tu_the_nghi());
    let (mut trs, mut dinh) = (0.0f32, 0.0f32);
    for ha in &nv.hoat_anh {
        for g in cac_giay(ha) {
            let mut tt = TuThe::default();
            lay_mau(nv, ha, g, &mut tt);
            lbs = lbs.max(lech_lbs(nv, &tt));
            let (a, b) = lech_lay_mau(nv, ha, g);
            trs = trs.max(a);
            dinh = dinh.max(b);
        }
    }
    println!("{ten}: lệch LBS {lbs:.3e} m; lấy mẫu: TRS {trs:.3e}, đỉnh {dinh:.3e} m");
    (lbs, trs, dinh)
}

#[test]
fn lbs_nhanh_trung_tham_chieu_loi() {
    let (lbs, _, _) = bao("giả", &nhan_vat_gia(16, 27));
    assert!(lbs <= 1e-5, "giả: {lbs}");
    let nv = ngau::luoi_ngau(2_000, 3_000, 40, 12, 4, 100);
    let mut lon = 0.0f32;
    for hat in 0..6 {
        lon = lon.max(lech_lbs(&nv, &ngau::tu_the_ngau(&nv, hat)));
    }
    println!("ngẫu nhiên 12 xương/đỉnh: lệch LBS {lon:.3e} m");
    assert!(lon <= 1e-5, "ngẫu nhiên: {lon}");
    let p = lech_phap(&nv.dinh, &nv.tam);
    println!("pháp tuyến (ngẫu nhiên): lệch {p:.3e}");
    assert!(p <= 1e-5);
}

#[test]
fn lbs_va_lay_mau_tren_nguoi_khung() {
    if !Path::new(NGUOI).exists() {
        println!("bỏ qua: không có {NGUOI}");
        return;
    }
    let nv = doc_glb(Path::new(NGUOI)).expect("đọc được nguoi_khung.glb");
    let (lbs, _, _) = bao("nguoi_khung", &nv);
    assert!(lbs <= 1e-5, "nguoi_khung: {lbs}");
}
