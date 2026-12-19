//! Bảng tham số (chặng C1): thanh số / ô bật-tắt / "Đặt lại", hàm tính giá trị mới, cây AccessKit, nút "Chỉnh đèn".
mod chung;
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo};
use xuong_bang::goc_nhin::BangGocNhin;
use xuong_bang::kieu::*;
use xuong_bang::tham_so::{gia_tri_moi, so_le, BangThamSo, ThamSoXem};
use xuong_bang::gia;

/// (chữ, vai, ô, (giá trị, min, max)) của một nút AccessKit.
type Nut = (String, Role, Rect, Option<(f64, f64, f64)>);

struct Phien {
    ctx: egui::Context,
    k: usize,
    bang: BangThamSo,
    ds: Vec<ThamSoXem>,
    o: Vec<Nut>,
    con_trong: Rect,
}

impl Phien {
    fn moi(ds: Vec<ThamSoXem>) -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut p = Phien { ctx, k: 0, bang: BangThamSo::default(), ds, o: vec![], con_trong: Rect::NOTHING };
        p.chay(vec![vec![], vec![]]);
        p
    }

    fn chay(&mut self, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        let mut het = Vec::new();
        for sk in khung {
            let vao = dau_vao(400.0, 600.0, sk, self.k as f64 / 60.0);
            self.k += 1;
            let mut ra = Vec::new();
            let kq = self.ctx.clone().run_ui(vao, |ui| {
                self.bang.ve(ui, &self.ds, &mut ra);
                self.con_trong = ui.available_rect_before_wrap();
            });
            let cay = kq.platform_output.accesskit_update.clone();
            kq.drop_without_applying_deltas();
            self.o = cay.map_or(vec![], |c| {
                c.nodes.iter().filter_map(|(_, n)| {
                    let b = n.bounds()?;
                    let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                    let so = n.numeric_value().zip(n.min_numeric_value()).zip(n.max_numeric_value()).map(|((v, a), b)| (v, a, b));
                    Some((n.label().or(n.value()).unwrap_or("").to_owned(), n.role(), o, so))
                }).collect()
            });
            het.extend(ra);
        }
        het
    }

    fn tim(&self, chu: &str) -> Option<&Nut> {
        self.o.iter().find(|x| x.0 == chu)
    }

    fn bam(&mut self, chu: &str) -> Vec<Lenh> {
        let o = self.tim(chu).unwrap_or_else(|| panic!("không thấy {chu:?} trong {:?}", self.o)).2;
        let mut k = bam(o.center());
        k.extend([vec![], vec![]]);
        self.chay(k)
    }

    /// Kéo thanh `ten` từ giữa tới `den_x` (toạ độ x).
    fn keo(&mut self, ten: &str, den_x: impl Fn(Rect) -> f32) -> Vec<Lenh> {
        let o = self.tim(ten).unwrap_or_else(|| panic!("không thấy {ten:?}")).2;
        let mut k = keo(o.center(), Pos2::new(den_x(o), o.center().y), 8);
        k.push(vec![]);
        self.chay(k)
    }
}

fn dat(khoa: &str, cu: Option<f32>, moi: Option<f32>) -> Lenh {
    Lenh::DatThamSo { khoa: khoa.into(), cu, moi }
}

/// Đúng một lần kéo: BatDauKeo, các lệnh `DatThamSo` của `khoa` (cu = `cu`), KetThucKeo; trả `moi` cuối.
fn mot_lan(l: &[Lenh], khoa: &str, cu: Option<f32>) -> Option<f32> {
    assert!(l.len() >= 3, "{l:?}");
    assert_eq!((&l[0], &l[l.len() - 1]), (&Lenh::BatDauKeo, &Lenh::KetThucKeo), "{l:?}");
    assert_eq!(l.iter().filter(|x| **x == Lenh::BatDauKeo).count(), 1, "{l:?}");
    assert_eq!(l.iter().filter(|x| **x == Lenh::KetThucKeo).count(), 1, "{l:?}");
    let mut cuoi = None;
    for x in &l[1..l.len() - 1] {
        match x {
            Lenh::DatThamSo { khoa: k, cu: c, moi } => {
                assert_eq!((k.as_str(), *c), (khoa, cu), "{l:?}");
                cuoi = *moi;
            }
            _ => panic!("lệnh lạ {x:?}"),
        }
    }
    cuoi
}

#[test]
fn ds_rong_khong_lenh_khong_chiem_cho() {
    let mut p = Phien::moi(vec![]);
    let truoc = p.con_trong;
    let l = p.chay(vec![vec![], bam(Pos2::new(50.0, 20.0))[0].clone(), vec![]]);
    assert!(l.is_empty(), "{l:?}");
    assert_eq!(p.con_trong, truoc);
    assert_eq!(p.con_trong, Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 600.0)), "không chiếm chỗ");
    assert!(p.o.iter().all(|x| x.1 != Role::Slider && x.1 != Role::CheckBox), "{:?}", p.o);
}

#[test]
fn keo_thanh_mot_cap_keo_va_cu_dung() {
    let mut p = Phien::moi(gia::tham_so());
    let l = p.keo("Độ phồng", |o| o.right() + 40.0);
    assert_eq!(mot_lan(&l, "toc/toc_1/phong", None), Some(2.0));
    let mut p = Phien::moi(gia::tham_so());
    let l = p.keo("Ngọn tóc cao thấp", |o| o.left() - 40.0);
    assert_eq!(mot_lan(&l, "toc/toc_1/y_ngon", Some(0.35)), Some(-1.0));
    let mut p = Phien::moi(gia::tham_so());
    let l = p.keo("Số lọn", |o| o.right() + 40.0);
    assert_eq!(mot_lan(&l, "toc/toc_1/so_lon", None), Some(64.0));
}

#[test]
fn lam_tron_theo_buoc_nguyen_va_kep() {
    // bội của buoc tính từ min (min 0.1, buoc 0.25 ⇒ 0.1, 0.35, 0.6 …)
    assert!((gia_tri_moi(0.1, 2.0, Some(0.25), false, 0.5) - 0.6).abs() < 1e-6);
    assert!((gia_tri_moi(0.0, 2.0, Some(0.05), false, 0.5123) - 0.5).abs() < 1e-6);
    assert_eq!(gia_tri_moi(4.0, 64.0, None, true, 10.4), 10.0);
    assert_eq!(gia_tri_moi(4.0, 64.0, None, true, 10.6), 11.0);
    assert_eq!(gia_tri_moi(-1.0, 1.0, None, false, 0.3333), 0.3333);
    // kẹp (kể cả khi bội của buoc vượt max)
    assert_eq!(gia_tri_moi(0.0, 1.0, Some(0.3), false, 1.2), 1.0);
    assert_eq!(gia_tri_moi(0.0, 1.0, None, false, 7.0), 1.0);
    assert_eq!(gia_tri_moi(0.0, 1.0, None, false, -7.0), 0.0);
    assert_eq!(gia_tri_moi(4.0, 64.0, None, true, 99.0), 64.0);
    // số lẻ hiển thị
    assert_eq!(so_le(4.0, 64.0, None, true), 0);
    assert_eq!(so_le(0.0, 2.0, Some(0.05), false), 2);
    assert_eq!(so_le(0.0, 1.0, Some(0.1), false), 1);
    assert_eq!(so_le(-1.0, 1.0, None, false), 2);
    assert_eq!(so_le(0.0, 1000.0, None, false), 0);
    assert_eq!(so_le(0.0, 0.0001, None, false), 4);
}

#[test]
fn bat_tat_phat_1_hoac_0() {
    let mut p = Phien::moi(gia::tham_so()); // Đổ bóng: mac_dinh 1.0, chưa ghi đè ⇒ đang bật
    assert_eq!(p.bam("Đổ bóng"), vec![dat("anh_sang/mot_den/den.0.bong", None, Some(0.0))]);
    p.ds[3].gia_tri = Some(0.0);
    // bật lại = đúng mặc định ⇒ `moi: None` (xoá ghi đè)
    assert_eq!(p.bam("Đổ bóng"), vec![dat("anh_sang/mot_den/den.0.bong", Some(0.0), None)]);
}

#[test]
fn keo_ve_mac_dinh_phat_none() {
    let mut ds = gia::tham_so();
    (ds[1].mac_dinh, ds[1].gia_tri) = (2.0, Some(1.0)); // Độ phồng: mặc định = max, đang ghi đè 1.0
    let mut p = Phien::moi(ds);
    let l = p.keo("Độ phồng", |o| o.right() + 40.0);
    assert_eq!(mot_lan(&l, "toc/toc_1/phong", Some(1.0)), None, "về mặc định ⇒ moi: None");
    // y_ngon (min -1.8, buoc 0.01, tệp -1.35): nấc gần -1.35 nằm trong 1/1000 buoc của mặc định ⇒ bảng coi là mặc định
    assert!((gia_tri_moi(-1.8, 0.2, Some(0.01), false, -1.3512) + 1.35).abs() <= 0.01 / 1000.0);
}

#[test]
fn dat_lai_chi_hien_khi_co_ghi_de() {
    let mut ds = gia::tham_so();
    let mut p = Phien::moi(ds.clone());
    assert!(p.tim("Đặt lại").is_some());
    let l = p.bam("Đặt lại");
    assert_eq!(l, vec![Lenh::BatDauKeo, dat("toc/toc_1/y_ngon", Some(0.35), None), Lenh::KetThucKeo]);
    // hai ghi đè ⇒ một nhóm, hai lệnh
    ds[0].gia_tri = Some(30.0);
    let mut p = Phien::moi(ds.clone());
    let l = p.bam("Đặt lại");
    assert_eq!(l.len(), 4, "{l:?}");
    assert_eq!((&l[0], &l[3]), (&Lenh::BatDauKeo, &Lenh::KetThucKeo));
    assert!(l[1..3].iter().all(|x| matches!(x, Lenh::DatThamSo { moi: None, .. })), "{l:?}");
    // không còn ghi đè ⇒ không có nút
    for t in &mut ds {
        t.gia_tri = None;
    }
    let p = Phien::moi(ds);
    assert!(p.tim("Đặt lại").is_none(), "{:?}", p.o);
}

#[test]
fn accesskit_slider_dung_ten_va_khoang() {
    let p = Phien::moi(gia::tham_so());
    for (ten, min, max, v) in [("Số lọn", 4.0, 64.0, 24.0), ("Độ phồng", 0.0, 2.0, 1.0), ("Ngọn tóc cao thấp", -1.0, 1.0, 0.3499999940395355)] {
        let n = p.tim(ten).unwrap_or_else(|| panic!("không thấy {ten}: {:?}", p.o));
        assert_eq!(n.1, Role::Slider, "{ten}");
        let (gt, a, b) = n.3.expect("khoảng");
        assert_eq!((a, b), (min, max), "{ten}");
        assert!((gt - v).abs() < 1e-6, "{ten}: {gt}");
    }
    let o = p.tim("Đổ bóng").expect("ô bật-tắt");
    assert_eq!(o.1, Role::CheckBox);
}

#[test]
fn nut_chinh_den_chi_khi_co_tham_so() {
    let mut b = BangGocNhin::default();
    let mut p = chung::Phien::moi(1280.0, 800.0);
    let xem = gia::goc_nhin();
    p.khung(&mut b, &xem, vec![]);
    assert!(b.vi_tri.lay("Chỉnh đèn").is_none());
    let xem = XemGocNhin { tham_so: gia::tham_so(), ..gia::goc_nhin() };
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    let o = b.vi_tri.lay("Chỉnh đèn").expect("có nút Chỉnh đèn");
    // bấm mở popup: không lệnh nào (chưa đụng thanh), vẫn vẽ ổn
    let l = p.bam(&mut b, &xem, o.center());
    assert!(l.is_empty(), "{l:?}");
}
