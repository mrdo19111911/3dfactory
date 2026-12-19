//! Ô tìm thanh dáng: tên Việt khớp theo ĐẦU TỪ ("eo" không ra "Quầng vú"); tên gốc ngắn (<3 chữ) cũng theo đầu từ.
mod chung;
use chung::*;
use xuong_bang::kieu::*;
use xuong_bang::tao_than::BangTaoThan;

fn xem_mau() -> XemTaoThan {
    let t = ["Waist narrow", "Aureola big", "Belly flat", "Athletic head only"];
    let mut t: Vec<ThanhXem> =
        t.iter().map(|s| ThanhXem { ten: s.to_string(), nhom: "cu".into(), min: -1.0, max: 1.0, mac_dinh: 0.0, gia_tri: 0.0 }).collect();
    xuong_bang::ten_viet::xep_thanh(&mut t);
    XemTaoThan { thanh: t, ..Default::default() }
}

#[test]
fn eo_khong_ra_quang_vu_va_mat_san_chac_o_nhom_dau() {
    let xem = xem_mau();
    let (mut p, mut b) = (Phien::moi(1280.0, 3000.0), BangTaoThan::default());
    p.khung(&mut b, &xem, vec![]);
    let o = b.loc.o;
    assert!(p.go(&mut b, &xem, o, "eo").is_empty());
    let ra: Vec<_> = b.ds.da_ve.iter().map(|(i, _)| xem.thanh[*i as usize].ten.as_str()).collect();
    assert_eq!(ra, ["Waist narrow"], "{ra:?}");
    assert_eq!(xuong_bang::ten_viet::nhom_cua("Athletic head only"), Some("Đầu và mặt"));
}
