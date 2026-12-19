//! Thanh "Chiều cao" (hàng ảo phóng đều cả người, hiện cm), phần trăm của thanh gộp khi các thành phần khác đầu thanh,
//! và tam giác gập/mở của cây xương.
mod chung;
use chung::*;
use xuong_bang::cay_xuong::BangCayXuong;
use xuong_bang::kieu::*;
use xuong_bang::nhom_thanh::gop::{lenh, tinh, CHIEU_CAO};
use xuong_bang::tao_than::BangTaoThan;

fn thanh(ten: &str, dau: f32, gia_tri: f32) -> ThanhXem {
    ThanhXem { ten: ten.into(), nhom: "Chân".into(), min: -dau, max: dau, mac_dinh: 0.0, gia_tri }
}

/// Chân dài: đùi đầu thanh 1,5, cẳng 3,5 (như Antonia), cùng ở `p` lần đầu thanh.
fn chan(p: f32) -> Vec<ThanhXem> {
    [("MR dai dui L", 1.5), ("MR dai dui R", 1.5), ("MR dai cang chan L", 3.5), ("MR dai cang chan R", 3.5)].map(|(t, d)| thanh(t, d, p * d)).into()
}

fn xem(k: f32) -> XemTaoThan {
    XemTaoThan { thanh: chan(0.0), co_nguoi: k, cao_goc_m: 1.7, ..Default::default() }
}

#[test]
fn chieu_cao_dung_dau_thanh_chinh_va_keo_mot_nhom() {
    let (mut p, mut b, x) = (Phien::moi(1280.0, 800.0), BangTaoThan::default(), xem(1.0));
    p.khung(&mut b, &x, vec![]);
    p.khung(&mut b, &x, vec![]);
    let (g, o) = b.ds.da_gop[0];
    let h = &b.ds.gop[g as usize];
    assert_eq!((h.ten.as_str(), h.min, h.max, h.gia_tri), (CHIEU_CAO, 150.0, 220.0, 170.0), "hàng đầu của Thanh chính");
    let (tu, toi) = diem_keo(o);
    let l = p.keo(&mut b, &x, tu, toi);
    assert!(dung_mot_lan_keo(&l, |l| matches!(l, Lenh::DatCoNguoi { cu, .. } if *cu == 1.0)), "{l:?}");
    let Lenh::DatCoNguoi { moi, .. } = l[l.len() - 2] else { panic!() };
    assert!(moi > 1.02 && moi <= 220.0 / 170.0 + 1e-6, "{moi}");
}

#[test]
fn chieu_cao_dat_lai_va_tim_thay() {
    let (mut p, mut b, x) = (Phien::moi(1280.0, 800.0), BangTaoThan::default(), xem(1.1));
    let ve_1 = [Lenh::BatDauKeo, Lenh::DatCoNguoi { cu: 1.1, moi: 1.0 }, Lenh::KetThucKeo];
    p.khung(&mut b, &x, vec![]);
    let o = b.nut_tat_ca.center();
    assert_eq!(p.bam(&mut b, &x, o), ve_1, "Đặt lại mục này");
    b.ds.chi_da_chinh = true;
    p.khung(&mut b, &x, vec![]);
    p.khung(&mut b, &x, vec![]);
    assert_eq!((b.ds.da_gop.len(), b.ds.da_ve.len()), (1, 0), "chỉ Chiều cao đã chỉnh");
    let o = b.nut_tat_ca.center();
    assert_eq!(p.bam(&mut b, &x, o), ve_1, "Đặt lại tất cả");
    b.ds.chi_da_chinh = false;
    b.loc.dat("chieu cao");
    p.khung(&mut b, &x, vec![]);
    assert_eq!((b.ds.da_gop.len(), b.ds.da_ve.len()), (1, 0), "ô tìm thấy Chiều cao");
    // k = 1: không còn gì để đặt lại; chưa biết chiều cao gốc: không có hàng này
    b.loc.dat("");
    assert!(p.bam(&mut b, &xem(1.0), o).is_empty());
    p.khung(&mut b, &XemTaoThan { cao_goc_m: 0.0, ..xem(1.0) }, vec![]);
    assert!(b.ds.gop.iter().all(|t| t.ten != CHIEU_CAO));
}

#[test]
fn thanh_gop_theo_phan_tram_tung_thanh_phan() {
    for p in [1.0, 2.0, -1.0, 0.5] {
        let (h, _) = tinh(&chan(p), "Chân dài").unwrap();
        assert_eq!((h.min, h.max), (-1.0, 1.0));
        assert!((h.gia_tri - p).abs() < 1e-6, "mọi thành phần {p} → gộp {}", h.gia_tri);
    }
    let moi: Vec<_> = lenh(&chan(0.0), "Chân dài", Some(1.0)).into_iter().filter_map(|l| if let Lenh::DatThanh { moi, .. } = l { moi } else { None }).collect();
    assert_eq!(moi, [1.5, 1.5, 3.5, 3.5], "100 % = đầu thanh của chính nó");
}

#[test]
fn cay_xuong_bam_tam_giac_gap_mo() {
    let (mut p, mut b, x) = (Phien::moi(1280.0, 800.0), BangCayXuong::default(), cay_lon(13, &[], None));
    p.khung(&mut b, &x, vec![]);
    p.khung(&mut b, &x, vec![]);
    assert!(b.o_ten.len() > 1);
    let (o, dem) = (b.o_ten[0].1, b.o_ten.len());
    let nut = egui::pos2(o.left() - 9.0, o.center().y);
    p.bam(&mut b, &x, nut);
    assert_eq!(b.o_ten.len(), 1, "gập gốc: chỉ còn một hàng");
    p.bam(&mut b, &x, nut);
    assert_eq!(b.o_ten.len(), dem, "mở lại");
}
