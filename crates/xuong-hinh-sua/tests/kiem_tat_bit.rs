//! KIỂM ĐỘC LẬP vòng cuối (2026-12-12): hình sửa TẮT phải trùng TỪNG BIT với "không có hình sửa".
//! 1. `ke_none_trung_bit_17_tu_the`: `boc(.., None, ..)` trả nguyên bộ LBS, đỉnh 17 tư thế chuẩn trùng bit (có và không GOC_GON).
//! 2. `nep_va_cham_none_trung_bit_khong_nguon`: `dung_dich` mặc định (nep = None, va_cham = None) so TỪNG BIT (`KetQuaDich ==`)
//!    với bản BẬT cờ nhưng KHÔNG sinh nguồn nào (`nep.cac_muc` rỗng; `va_cham.so_vong = 0` ⇒ không đỉnh dời ⇒ không thêm "vc");
//!    tắt: không lựa chọn nào có cách "nep*"/"vc*". Nặng: --release -- --ignored --nocapture --test-threads=1.
#![allow(dead_code)]

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;

use xuong_do_da::cong::{cat::cat_nhan_vat, gan_tu_the, CauHinhCong};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::ke::boc;
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::nep::CauHinhNep;
use xuong_hinh_sua::va_cham::CauHinhVaCham;

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

fn bit(a: &[Vec3], b: &[Vec3]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits))
}

fn nvk(goc_gon: bool) -> NhanVat {
    let nv0 = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let mut nv = xuong_phu::cau_hinh::them_mac_dinh(&nv0).expect("phụ");
    if goc_gon {
        nv = xuong_phu::ngon::them_vao(&nv, &xuong_phu::ngon::CauHinhNgon::GOC_GON).expect("ngón");
    }
    cat_nhan_vat(&nv, CauHinhCong::default().k)
}

#[test]
fn ke_none_trung_bit_17_tu_the() {
    let phu = xuong_phu::chuoi::mac_dinh();
    for goc_gon in [false, true] {
        let nv = nvk(goc_gon);
        let (g0, tat) = (lbs(&nv), boc(lbs(&nv), None, &nv));
        let mut dem = 0;
        for t in bo_17(&nv).unwrap() {
            let x = gan_tu_the(&nv, g0.as_ref(), &phu, &t).unwrap().0;
            let y = gan_tu_the(&nv, tat.as_ref(), &phu, &t).unwrap().0;
            assert!(bit(&x, &y), "ke = None phải trùng bit LBS ở {} (GOC_GON {goc_gon})", t.ten);
            dem += 1;
        }
        println!("KT ke=None trùng bit {dem} tư thế (GOC_GON {goc_gon})");
        assert_eq!(dem, 17);
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn nep_va_cham_none_trung_bit_khong_nguon() {
    let nv = nvk(false);
    let phu = xuong_phu::chuoi::mac_dinh();
    let tat = dung_dich(&nv, &phu, &CauHinhDich::default()).expect("tắt");
    assert!(tat.chon.iter().all(|c| !c.cach.starts_with("nep") && !c.cach.starts_with("vc")), "cờ tắt mà có nguồn nep/vc");
    let nep0 = dung_dich(&nv, &phu, &CauHinhDich { nep: Some(CauHinhNep { cac_muc: vec![], ..CauHinhNep::default() }), ..CauHinhDich::default() }).expect("nep rỗng");
    println!("KT nep=None == nep bật không nguồn: {}", tat == nep0);
    assert!(tat == nep0, "nep = None phải trùng từng bit bản bật không sinh nguồn");
    let vc0 = dung_dich(&nv, &phu, &CauHinhDich { va_cham: Some(CauHinhVaCham { so_vong: 0, ..CauHinhVaCham::default() }), ..CauHinhDich::default() }).expect("vc 0 vòng");
    println!("KT va_cham=None == va_cham bật 0 vòng: {}", tat == vc0);
    assert!(tat == vc0, "va_cham = None phải trùng từng bit bản bật không dời đỉnh nào");
    println!("KT số mẫu {} số đích {} số lựa chọn {}", tat.mau.len(), tat.dich.len(), tat.chon.len());
}
