//! Test thường của nguồn "kẽ" (`xuong_hinh_sua::ke`, DA-5.2 đợt 14) trên Antonia + phụ mặc định + `GOC_GON`, k = 6:
//! 1. TẮT (`boc(.., None, ..)`) trùng LBS từng bit ở cả 17 tư thế chuẩn.
//! 2. BẬT: lúc nghỉ hình sửa = 0 từng bit; ở tư thế không quay ngón cái (vd khuỷu 90) cũng = 0 từng bit.
//! 3. BẬT ở nắm tay: có sửa (≥ 1 đỉnh dời), độ dời đối xứng trái/phải (gương x) trong 1e-4 m.
//! Thiếu golden → bỏ qua (in cảnh báo).
#![allow(dead_code)]

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;

use xuong_do_da::cong::{cat::cat_nhan_vat, gan_tu_the};
use xuong_do_da::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_hinh_sua::ke::{boc, CauHinhKe, GanKe};
use xuong_hinh_sua::kieu::*;

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

fn nen() -> Option<NhanVat> {
    let Some(nv0) = nap::nap_nv("lbs_antonia", "antonia") else {
        eprintln!("CẢNH BÁO: thiếu golden lbs_antonia — bỏ qua");
        return None;
    };
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv0).unwrap();
    Some(cat_nhan_vat(&xuong_phu::ngon::them_vao(&nvp, &xuong_phu::ngon::CauHinhNgon::GOC_GON).unwrap(), 6))
}

fn dat(nv: &NhanVat, g: &dyn GanDa, t: &TuTheChuan) -> Vec<Vec3> {
    gan_tu_the(nv, g, &xuong_phu::chuoi::mac_dinh(), t).unwrap().0
}

fn bit(a: &[Vec3], b: &[Vec3]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits))
}

#[test]
fn tat_trung_bit_va_nghi_bang_0() {
    let Some(nv) = nen() else { return };
    let (g0, tat) = (lbs(&nv), boc(lbs(&nv), None, &nv));
    let bat = GanKe::moi(lbs(&nv), CauHinhKe::default(), &nv);
    assert_eq!(bat.vung.chuoi.len(), 2, "đúng 2 chuỗi lệch (hai ngón cái)");
    assert!(!bat.vung.truot.is_empty());
    for t in bo_17(&nv).unwrap() {
        let x = dat(&nv, g0.as_ref(), &t);
        assert!(bit(&x, &dat(&nv, tat.as_ref(), &t)), "TẮT phải trùng từng bit ở {}", t.ten);
        if t.ten != "nam_tay" {
            assert!(bit(&x, &dat(&nv, &bat, &t)), "BẬT không được đổi tư thế không quay ngón cái: {}", t.ten);
        }
    }
    // lúc nghỉ: ma trận da đơn vị
    let m = vec![Mat4::IDENTITY; nv.khung.so_xuong()];
    let (mut a, mut b) = (vec![Vec3::ZERO; nv.dinh.len()], vec![Vec3::ZERO; nv.dinh.len()]);
    g0.gan(&m, &nv.dinh, &mut a);
    bat.gan(&m, &nv.dinh, &mut b);
    assert!(bit(&a, &b), "hình sửa lúc nghỉ phải = 0");
    assert!(bat.kich(&m).iter().all(|&l| l == 0.0));
}

#[test]
fn doi_xung_nam_tay() {
    let Some(nv) = nen() else { return };
    let t = xuong_do_da::tu_the_chuan::bo_ten(&nv, &["nam_tay"], Default::default()).unwrap().remove(0);
    let bat = GanKe::moi(lbs(&nv), CauHinhKe::default(), &nv);
    let (x, y) = (dat(&nv, lbs(&nv).as_ref(), &t), dat(&nv, &bat, &t));
    let d: Vec<Vec3> = x.iter().zip(&y).map(|(a, b)| *b - *a).collect();
    let doi = xuong_do_da::doi_xung::bang_doi(&nv.dinh, 1e-5);
    let (mut so, mut lech) = (0, 0f32);
    for (v, dv) in d.iter().enumerate().filter(|(_, dv)| dv.length() > 1e-6) {
        so += 1;
        if let Some(u) = doi[v] {
            let g = d[u as usize] * Vec3::new(-1.0, 1.0, 1.0);
            lech = lech.max((*dv - g).length());
        }
    }
    println!("nắm tay: {so} đỉnh dời, lệch gương lớn nhất {lech:.2e} m");
    assert!(so > 0, "BẬT phải sửa ở nắm tay");
    assert!(lech <= 1e-4, "độ dời phải đối xứng T/P: lệch {lech}");
}
