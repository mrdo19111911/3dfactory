//! Bố cục v2 (sửa lỗi 2026-12-16): cột trái không đè ở 1280×800, hàng thanh cùng một lưới, thanh gộp Chân dài / Tay dài
//! (một lần kéo = một bước hoàn tác), nút "xoá lọc" chỉ hiện khi có chữ, thư viện rỗng không hiện, tổng 709.
mod chung;
use chung::*;
use egui::Event;
use std::collections::HashSet;
use xuong_bang::bo_cuc::{BangBoCuc, The};
use xuong_bang::gia;
use xuong_bang::kieu::*;
use xuong_bang::tao_than::{dem_muc, BangTaoThan};
use xuong_bang::thanh_keo::{hang_thanh_g, DangSo};
use xuong_bang::ten_viet;

const CHAN: [&str; 4] = ["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"];
const TAY: [&str; 4] = ["MR dai canh tay L", "MR dai canh tay R", "MR dai cang tay L", "MR dai cang tay R"];

fn thanh(ten: &str, nhom: &str, gia_tri: f32) -> ThanhXem {
    ThanhXem { ten: ten.into(), nhom: nhom.into(), min: -1.0, max: 1.0, mac_dinh: 0.0, gia_tri }
}

/// Thân giả có đủ thanh gộp: 8 thanh dài + vài thanh chính + 2 thanh vùng khác. Chân: các giá trị `chan`.
fn xem_gop(chan: [f32; 4]) -> XemTaoThan {
    let mut v: Vec<ThanhXem> = CHAN.iter().zip(chan).map(|(t, g)| thanh(t, "Chân", g)).collect();
    v.extend(TAY.iter().map(|t| thanh(t, "Tay", 0.0)));
    v.extend(["MR rong vai", "Breast big", "Waist narrow", "Hip wide", "Athletic", "Chubby", "Thin", "Head big", "Neck scale Y", "Hourglass"].iter().map(|t| thanh(t, "cu", 0.0)));
    ten_viet::xep_thanh(&mut v);
    XemTaoThan { thanh: v, ..Default::default() }
}

#[test]
fn cot_trai_khong_de_len_nhau_o_1280x800() {
    let xem = gia::bo_cuc();
    for the in The::TAT_CA {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangBoCuc { the, ..Default::default() };
        // Mở cả Cài đặt lẫn Thông tin (mặc định đóng sẵn trong bố cục).
        b.cai_dat.dong_san = false;
        b.thong_tin.dong_san = false;
        for _ in 0..3 {
            p.khung(&mut b, &xem, vec![]);
        }
        let (duoi, tren) = (b.o_duoi, b.o_buoc);
        println!("[1280×800] thẻ {the:?}: đáy {duoi:?}, phần thẻ {tren:?}");
        assert!(duoi.height() > 40.0 && tren.height() > 100.0, "thẻ {the:?}: đáy {duoi:?}, thẻ {tren:?}");
        // Nút "Xương" (thẻ cuối) nằm trên đáy khi không cuộn; Cài đặt thật sự mở (thấy ô LBS).
        let k = The::TAT_CA.iter().position(|t| *t == The::Xuong).unwrap();
        assert!(b.o_the[k].bottom() <= duoi.top() + 0.5 || the == The::Tao, "nút Xương bị đáy che: {:?}", b.o_the[k]);
        assert!(b.cai_dat.vi_tri.lay("LBS").is_some(), "Cài đặt không mở");
    }
}

/// Bảng thử: ba hàng (tên ngắn, tên dài, tên rất dài) cùng bề rộng.
struct BaHang(Vec<(Rect, Rect)>);
use egui::Rect;
impl Bang for BaHang {
    type Xem = ();
    fn ten(&self) -> &'static str {
        "ba_hang"
    }
    fn ve(&mut self, ui: &mut egui::Ui, _: &(), _: &mut Vec<Lenh>) {
        self.0.clear();
        for (k, ten) in ["Mắt cao", "Lông mày trong nhích lên trái", "Lông mày trong nhích lên trái phải rất là dài dòng văn tự"].iter().enumerate() {
            let h = hang_thanh_g(ui, egui::Id::unique(("hang", k)), ten, 0.0, -1.0..=1.0, false, DangSo::HAI_SO, true);
            self.0.push((h.o, h.o_ten));
        }
    }
}

#[test]
fn hang_thanh_cung_mot_luoi() {
    let mut p = Phien::moi(300.0, 400.0);
    let mut b = BaHang(vec![]);
    p.khung(&mut b, &(), vec![]);
    p.khung(&mut b, &(), vec![]);
    let (o0, t0) = b.0[0];
    for (o, t) in &b.0 {
        assert_eq!((o.left(), o.right()), (o0.left(), o0.right()), "bề rộng hàng khác nhau: {:?}", b.0);
        assert_eq!((t.left(), t.right()), (t0.left(), t0.right()), "cột tên không thẳng: {:?}", b.0);
    }
    assert!(b.0[1].0.height() > b.0[0].0.height(), "tên dài phải xuống dòng trong ô tên");
    assert!(b.0[2].0.height() <= 2.0 * 24.0, "tên cực dài chỉ tối đa 2 dòng: {:?}", b.0[2].0);
}

#[test]
fn thanh_gop_keo_dat_du_4_thanh_mot_buoc() {
    let xem = xem_gop([0.0; 4]);
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangTaoThan::default());
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    assert_eq!(b.ds.da_gop.len(), 2, "Chân dài + Tay dài: {:?}", b.ds.da_gop);
    let (g, o) = b.ds.da_gop[0];
    assert_eq!(b.ds.gop[g as usize].ten, "Chân dài");
    let (tu, toi) = diem_keo(o);
    let l = p.keo(&mut b, &xem, tu, toi);
    assert_eq!(l.first(), Some(&Lenh::BatDauKeo));
    assert_eq!(l.last(), Some(&Lenh::KetThucKeo));
    let mut cuoi = std::collections::BTreeMap::new();
    for x in &l[1..l.len() - 1] {
        let Lenh::DatThanh { tang: TangId::Than, ten, moi: Some(v), .. } = x else { panic!("lệnh lạ giữa lần kéo: {x:?}") };
        assert!(CHAN.contains(&ten.as_str()), "{ten}");
        cuoi.insert(ten.clone(), *v);
    }
    assert_eq!(cuoi.len(), 4, "đủ 4 thành phần: {cuoi:?}");
    let v0 = *cuoi.values().next().unwrap();
    assert!(v0 > 0.0 && cuoi.values().all(|v| *v == v0), "cùng một giá trị: {cuoi:?}");
    assert_eq!(l.iter().filter(|x| **x == Lenh::BatDauKeo).count(), 1, "đúng một nhóm hoàn tác");
}

#[test]
fn thanh_gop_trung_binh_cham_cam_va_dat_lai() {
    let xem = xem_gop([0.2, 0.4, 0.0, 0.0]);
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangTaoThan::default());
    p.khung(&mut b, &xem, vec![]);
    let hang = &b.ds.gop[0];
    assert!((hang.gia_tri - 0.15).abs() < 1e-6, "trung bình 4 thành phần: {}", hang.gia_tri);
    let d = dem_muc(&xem.thanh);
    assert_eq!(d[0], (10, 1), "10 thanh chính, 1 có thành phần đã chỉnh");
    p.khung(&mut b, &xem, vec![]);
    let o = b.nut_tat_ca.center();
    let l = p.bam(&mut b, &xem, o);
    let moi: Vec<_> = l.iter().filter_map(|x| if let Lenh::DatThanh { ten, moi: None, .. } = x { Some(ten.as_str()) } else { None }).collect();
    assert_eq!(moi, ["MR dai dui L", "MR dai dui R"], "chỉ đưa các thành phần đang lệch về mặc định: {l:?}");
    assert_eq!((l.first(), l.last()), (Some(&Lenh::BatDauKeo), Some(&Lenh::KetThucKeo)));
}

#[test]
fn tong_sau_vung_van_709_thanh_gop_khong_tinh() {
    let mut t: Vec<ThanhXem> = include_str!("du_lieu/thanh_709.txt").lines().map(|s| thanh(s, "cu", 0.0)).collect();
    ten_viet::xep_thanh(&mut t);
    let d = dem_muc(&t);
    assert_eq!(d[1..].iter().map(|x| x.0).sum::<u32>(), 709);
    let ten: HashSet<_> = ten_viet::thanh_chinh().iter().copied().collect();
    assert_eq!(ten.len(), 10);
    for k in ["Chân dài", "Tay dài", "Athletic"] {
        assert!(ten.contains(k), "{k}");
    }
    assert!(!ten.contains("Neck scale Y") && !ten.contains("Hourglass"));
    assert_eq!(d[0].0, 10);
}

#[test]
fn nut_xoa_loc_chi_hien_khi_co_chu() {
    let xem = xem_gop([0.0; 4]);
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangTaoThan::default());
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    assert!(!b.loc.o_xoa.is_positive(), "ô rỗng: không có nút xoá lọc");
    let o = b.loc.o;
    p.go(&mut b, &xem, o, "eo");
    assert!(b.loc.o_xoa.is_positive(), "có chữ: có nút");
    let c = b.loc.o_xoa.center();
    p.bam(&mut b, &xem, c);
    assert!(b.loc.chu().is_empty());
    p.khung(&mut b, &xem, vec![]);
    assert!(!b.loc.o_xoa.is_positive(), "đã xoá: nút biến mất");
}

#[test]
fn thu_vien_rong_khong_hien_co_mau_thi_dong_san() {
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangBoCuc::default());
    let rong = gia::bo_cuc_rong();
    assert!(rong.thu_vien.mau.is_empty());
    for _ in 0..3 {
        p.khung(&mut b, &rong, vec![]);
    }
    assert!(b.thu_vien.vi_tri.lay("Thân").is_none(), "không có mẫu: không hiện thư viện");
    let co = gia::bo_cuc();
    assert!(!co.thu_vien.mau.is_empty());
    for _ in 0..3 {
        p.khung(&mut b, &co, vec![]);
    }
    assert!(b.thu_vien.vi_tri.lay("Thân").is_none(), "có mẫu: hiện dạng đóng sẵn (chưa thấy thẻ Thân)");
}

/// Mở hết Cài đặt + Thông tin + Báo lỗi ở 1100×700: cả cột là một vùng cuộn, nút nào cũng tới được (cuộn tới cuối thì Báo lỗi nằm trong vùng thấy).
#[test]
fn cot_buoc_mo_het_1100x700_moi_muc_toi_duoc() {
    let xem = gia::bo_cuc();
    let mut p = Phien::moi(1100.0, 700.0);
    let mut b = BangBoCuc { the: The::Tao, ..Default::default() };
    (b.cai_dat.dong_san, b.thong_tin.dong_san, b.bao_loi.dong_san) = (false, false, false);
    for _ in 0..3 {
        p.khung(&mut b, &xem, vec![]);
    }
    let k = The::TAT_CA.iter().position(|t| *t == The::Xuong).unwrap();
    assert!(b.o_the[k].bottom() <= b.o_duoi.top() + 0.5, "thẻ Xương {:?} đè lên đáy {:?}", b.o_the[k], b.o_duoi);
    let cot = b.o_buoc;
    assert!(cot.height() > 400.0, "cột phải chiếm gần hết chiều cao: {cot:?}");
    assert!(b.o_duoi.height() > cot.height(), "mở hết thì đáy dài hơn cột (phải cuộn): {:?} / {cot:?}", b.o_duoi);
    // Cuộn tới cuối: phần thấy phải chứa đáy khối Báo lỗi.
    let tong = b.o_duoi.bottom() - cot.top();
    let cuon = (tong - cot.height()).max(0.0);
    let cuoi = vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -(cuon + 50.0)), modifiers: Default::default() }];
    p.khung(&mut b, &xem, vec![Event::PointerMoved(cot.center())].into_iter().chain(cuoi).collect());
    p.khung(&mut b, &xem, vec![]);
    assert!(b.o_duoi.bottom() <= cot.bottom() + 1.0 && b.o_duoi.bottom() >= cot.bottom() - 40.0, "sau cuộn đáy phải nằm trong vùng thấy: {:?} / {cot:?}", b.o_duoi);
}

/// Ô "Chỉ hiện thanh đã chỉnh (N)": kéo 3 thanh (Chân dài = 4 thành phần, Tay dài = 4 thành phần, 1 thanh lẻ) → đếm 3, không phải 9.
#[test]
fn dem_thanh_da_chinh_theo_hang_nhin_thay() {
    let mut xem = xem_gop([0.5; 4]);
    for t in xem.thanh.iter_mut().filter(|t| TAY.contains(&t.ten.as_str()) || t.ten == "Athletic") {
        t.gia_tri = 0.5;
    }
    let mut b = BangTaoThan::default();
    b.ds.dat_gop(&xem);
    assert_eq!(b.ds.so_da_chinh(&xem.thanh), 3);
}
