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

/// Mọi chỗ báo "đã chỉnh" (chấm hàng, đếm, nút Đặt lại, chấm mục con) theo cùng một số đang hiện:
/// kéo lên 100 rồi về 0 bằng chuột (không trúng đúng 0,000) → hết chấm, đếm 0.
#[test]
fn keo_ve_khong_thi_het_da_chinh() {
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangTaoThan::default());
    let ap = |x: &mut XemTaoThan, l: &[Lenh]| {
        for l in l {
            if let Lenh::DatThanh { ten, moi, .. } = l {
                x.thanh.iter_mut().filter(|t| t.ten == *ten).for_each(|t| t.gia_tri = moi.unwrap_or(t.mac_dinh));
            }
        }
    };
    let mut x = xem(1.0);
    p.khung(&mut b, &x, vec![]);
    p.khung(&mut b, &x, vec![]);
    let (_, o) = b.ds.da_gop.iter().find(|(g, _)| b.ds.gop[*g as usize].ten == "Chân dài").copied().unwrap();
    let (tu, toi) = diem_keo(o);
    let l = p.keo(&mut b, &x, tu, toi); // kéo sang phải
    ap(&mut x, &l);
    assert!(x.thanh.iter().all(|t| t.gia_tri > 0.0));
    // "về 0" của chuột: sót 0,3 % đầu thanh ở mỗi thành phần (hiện "0%")
    for t in &mut x.thanh {
        t.gia_tri = 0.003 * t.max;
    }
    p.khung(&mut b, &x, vec![]);
    p.khung(&mut b, &x, vec![]);
    let (h, lech) = tinh(&x.thanh, "Chân dài").unwrap();
    assert!(!lech && h.gia_tri.abs() < 0.005, "gộp: {lech} {}", h.gia_tri);
    assert_eq!(b.ds.so_da_chinh(&x.thanh), 0, "đếm");
    assert!(!b.ds.lech_i(&x.thanh, x.thanh.len()), "chấm hàng gộp");
    assert!(b.ds.lenh_dat_lai(&x.thanh, x.thanh.len()).is_empty(), "nút Đặt lại hàng gộp");
    assert!((0..x.thanh.len()).all(|i| !b.ds.lech_i(&x.thanh, i) && b.ds.lenh_dat_lai(&x.thanh, i).is_empty()), "thanh lẻ");
    assert!(xuong_bang::tao_than::dem_muc(&x.thanh).iter().all(|d| d.1 == 0), "chấm mục con");
    let nut = b.nut_tat_ca.center();
    assert!(p.bam(&mut b, &x, nut).is_empty(), "Đặt lại mục này");
    // chiều cao về gốc theo số cm hiện (170,4 → 170 = gốc 170,0)
    let cao = XemTaoThan { co_nguoi: 1.002, ..x.clone() };
    assert!(!xuong_bang::nhom_thanh::gop::cao_lech(&cao));
    assert!(xuong_bang::nhom_thanh::gop::cao_lech(&XemTaoThan { co_nguoi: 1.01, ..x.clone() }));
    // chỉnh thật (5 %) vẫn có chấm (thành phần của gộp: tính ở hàng gộp)
    x.thanh[0].gia_tri = 0.05 * x.thanh[0].max;
    assert!(tinh(&x.thanh, "Chân dài").unwrap().1);
}
