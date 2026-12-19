//! Nút + popup "Tách tam giác" trên dải Góc nhìn (GIAO_DIEN_TACH.md T-6): mở phát nháp mặc định đúng một lần; kéo thanh phát
//! `TachNhap` ngay (không `DatTach`); "Tách" / "Bỏ tách" phát `DatTach`; popup không đóng khi bấm ra ngoài, đóng phát `TachNhap(None)`.
mod chung;
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo};
use xuong_bang::gia;
use xuong_bang::goc_nhin::BangGocNhin;
use xuong_bang::kieu::*;
use xuong_bang::kieu_xem::TachXem;

struct Phien {
    ctx: egui::Context,
    k: usize,
    b: BangGocNhin,
    /// (nhãn, vai trò, ô, bị mờ) của cây AccessKit khung vừa rồi.
    o: Vec<(String, Role, Rect, bool)>,
}

impl Phien {
    fn moi() -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut p = Phien { ctx, k: 0, b: BangGocNhin::default(), o: vec![] };
        p.chay(&gia::goc_nhin(), vec![vec![], vec![]]);
        p
    }

    fn chay(&mut self, xem: &XemGocNhin, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        let mut het = Vec::new();
        for sk in khung {
            let vao = dau_vao(1280.0, 800.0, sk, self.k as f64 / 60.0);
            self.k += 1;
            let mut ra = Vec::new();
            let kq = self.ctx.clone().run_ui(vao, |ui| self.b.ve(ui, xem, &mut ra));
            let cay = kq.platform_output.accesskit_update.clone();
            kq.drop_without_applying_deltas();
            self.o = cay.map_or(vec![], |c| {
                c.nodes.iter().filter_map(|(_, n)| {
                    let b = n.bounds()?;
                    let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                    Some((n.label().or(n.value()).unwrap_or("").to_owned(), n.role(), o, n.is_disabled()))
                }).collect()
            });
            het.extend(ra);
        }
        het
    }

    fn nut(&self, chu: &str) -> &(String, Role, Rect, bool) {
        self.o.iter().find(|x| x.0 == chu).unwrap_or_else(|| panic!("không thấy {chu:?}: {:?}", self.o))
    }

    fn co(&self, chu: &str) -> bool {
        self.o.iter().any(|x| x.0 == chu)
    }

    fn bam_vao(&mut self, xem: &XemGocNhin, diem: Pos2) -> Vec<Lenh> {
        let mut k = bam(diem);
        k.extend([vec![], vec![]]);
        self.chay(xem, k)
    }

    fn bam(&mut self, xem: &XemGocNhin, chu: &str) -> Vec<Lenh> {
        let d = self.nut(chu).2.center();
        self.bam_vao(xem, d)
    }

    fn mo(&mut self, xem: &XemGocNhin) -> Vec<Lenh> {
        self.bam(xem, "Tách tam giác")
    }
}

fn xem(ap: Option<NguongTach>, so_vuot: Option<usize>, so_tam: (usize, usize)) -> XemGocNhin {
    XemGocNhin { tach: TachXem { ap, so_vuot, so_tam, cham_tran: false }, ..gia::goc_nhin() }
}

fn nhap(n: NguongTach) -> Lenh {
    Lenh::Xem(LenhXem::TachNhap(Some(n)))
}

#[test]
fn mo_popup_phat_dung_mot_nhap_mac_dinh() {
    let mut p = Phien::moi();
    let x = xem(None, None, (0, 0));
    assert!(!p.co("Cạnh dài hơn"), "popup phải đóng lúc đầu");
    assert_eq!(p.mo(&x), vec![nhap(NguongTach::default())]);
    for t in ["Cạnh dài hơn", "Lệch hơn"] {
        assert_eq!(p.nut(t).1, Role::Slider, "{t}");
    }
    // các khung sau không phát lặp
    assert!(p.chay(&x, vec![vec![], vec![], vec![]]).is_empty());
}

#[test]
fn mo_khi_da_tach_lay_nhap_bang_ap() {
    let ap = NguongTach { canh_mm: 12.0, goc_do: 30.0 };
    let mut p = Phien::moi();
    assert_eq!(p.mo(&xem(Some(ap), None, (1, 2))), vec![nhap(ap)]);
}

#[test]
fn keo_thanh_phat_nhap_ngay_khong_dat_tach() {
    let mut p = Phien::moi();
    let x = xem(None, None, (0, 0));
    p.mo(&x);
    let o = p.nut("Cạnh dài hơn").2;
    // chuột còn giữ ở cuối rãnh: đã có TachNhap mới, tuyệt không có DatTach
    let mut k = keo(o.center(), Pos2::new(o.right() + 200.0, o.center().y), 8);
    let tha = k.pop().expect("khung thả");
    let l = p.chay(&x, k);
    assert!(!l.is_empty(), "kéo phải phát ngay, không chờ thả tay");
    assert!(l.iter().all(|c| matches!(c, Lenh::Xem(LenhXem::TachNhap(Some(_))))), "{l:?}");
    assert_eq!(l.last(), Some(&nhap(NguongTach { canh_mm: TACH_CANH_MM.1, ..NguongTach::default() })));
    assert!(p.chay(&x, vec![tha, vec![], vec![]]).iter().all(|c| !matches!(c, Lenh::DatTach { .. })));
    // thanh thứ hai: kéo về đầu trái
    let o = p.nut("Lệch hơn").2;
    let l = p.chay(&x, keo(o.center(), Pos2::new(o.left() - 200.0, o.center().y), 8));
    let cuoi = NguongTach { canh_mm: TACH_CANH_MM.1, goc_do: TACH_GOC_DO.0 };
    assert_eq!(l.last(), Some(&nhap(cuoi)), "{l:?}");
}

#[test]
fn bam_tach_phat_dat_tach_voi_nhap() {
    let mut p = Phien::moi();
    let x = xem(None, Some(7), (0, 0));
    p.mo(&x);
    assert!(!p.nut("Tách").3, "nháp ≠ ap (None) nên Tách phải bật");
    assert_eq!(p.bam(&x, "Tách"), vec![Lenh::DatTach { cu: None, moi: Some(NguongTach::default()) }]);
    // đã áp đúng nháp: Tách mờ; áp ngưỡng khác: bấm Tách → cu = ap
    let ap = NguongTach { canh_mm: 9.0, goc_do: 20.0 };
    let mut p = Phien::moi();
    let x2 = xem(Some(ap), None, (1, 2));
    p.mo(&x2);
    assert!(p.nut("Tách").3, "nháp == ap nên Tách phải mờ");
    let o = p.nut("Cạnh dài hơn").2;
    p.chay(&x2, keo(o.center(), Pos2::new(o.right() + 200.0, o.center().y), 8));
    p.chay(&x2, vec![vec![], vec![]]);
    let moi = NguongTach { canh_mm: TACH_CANH_MM.1, ..ap };
    let x3 = xem(Some(ap), Some(3), (1, 2));
    assert_eq!(p.bam(&x3, "Tách"), vec![Lenh::DatTach { cu: Some(ap), moi: Some(moi) }]);
}

#[test]
fn bo_tach_chi_bat_khi_co_ap() {
    let mut p = Phien::moi();
    p.mo(&xem(None, None, (0, 0)));
    assert!(p.nut("Bỏ tách").3, "chưa tách thì Bỏ tách mờ");
    let ap = NguongTach::default();
    let mut p = Phien::moi();
    let x = xem(Some(ap), None, (1, 2));
    p.mo(&x);
    assert!(!p.nut("Bỏ tách").3);
    assert_eq!(p.bam(&x, "Bỏ tách"), vec![Lenh::DatTach { cu: Some(ap), moi: None }]);
}

#[test]
fn bam_ra_ngoai_khong_dong_dong_thi_phat_none() {
    let mut p = Phien::moi();
    let x = xem(None, None, (0, 0));
    p.mo(&x);
    // bấm vào chỗ trống phía dưới (vùng 3D): popup vẫn mở, không phát gì
    assert!(p.bam_vao(&x, Pos2::new(600.0, 600.0)).is_empty());
    assert!(p.co("Cạnh dài hơn"), "bấm ra ngoài không được đóng popup");
    // "Đóng" (ghi tên "Đóng tách" ở vi_tri)
    assert!(p.b.vi_tri.lay("Đóng tách").is_some());
    assert_eq!(p.bam(&x, "Đóng tách"), vec![Lenh::Xem(LenhXem::TachNhap(None))]);
    assert!(!p.co("Cạnh dài hơn"), "Đóng phải đóng popup");
    assert!(p.chay(&x, vec![vec![], vec![]]).is_empty(), "đóng rồi không phát lặp");
    // mở lại bằng nút, đóng bằng bấm lại nút
    assert_eq!(p.mo(&x), vec![nhap(NguongTach::default())]);
    assert_eq!(p.mo(&x), vec![Lenh::Xem(LenhXem::TachNhap(None))]);
}

#[test]
fn dong_trang_thai_hien_trong_popup() {
    let ap = NguongTach::default();
    let tran = XemGocNhin { tach: TachXem { cham_tran: true, ..xem(Some(ap), None, (70_000, 1_500_000)).tach }, ..gia::goc_nhin() };
    for (x, mong) in [
        (xem(None, Some(66_772), (0, 0)), "sẽ tách 66.772 tam giác"),
        (xem(None, None, (0, 0)), "đang đo…"),
        (xem(Some(ap), None, (70_000, 1_234_567)), "đã tách: 70.000 → 1.234.567 tam giác"),
        (tran, "đã tách: 70.000 → 1.500.000 tam giác (có lưới chạm trần 1,5 triệu)"),
        (xem(Some(ap), None, (0, 0)), "đang tách…"),
    ] {
        let mut p = Phien::moi();
        p.mo(&x);
        assert!(p.co(mong), "thiếu dòng {mong:?}: {:?}", p.o.iter().map(|x| &x.0).collect::<Vec<_>>());
    }
}

#[test]
fn nut_tach_chi_bat_khi_co_so_vuot_duong() {
    for (sv, bat) in [(None, false), (Some(0), false), (Some(5), true)] {
        let mut p = Phien::moi();
        let x = xem(None, sv, (0, 0));
        p.mo(&x);
        assert_eq!(!p.nut("Tách").3, bat, "so_vuot {sv:?}");
    }
}

#[test]
fn chu_thich_co_mat_va_khong_nong_popup() {
    let (mut p, mut q) = (Phien::moi(), Phien::moi());
    p.mo(&xem(None, Some(5), (0, 0)));
    assert!(p.co(xuong_bang::chia_nho::CHU_THICH), "thiếu chú thích");
    let rong = |p: &Phien, ten: &str| p.nut(ten).2.width();
    // thanh và chú thích cùng bề rộng popup: chú thích không rộng hơn thanh
    let chu = p.o.iter().find(|x| x.0 == xuong_bang::chia_nho::CHU_THICH).unwrap().2;
    let thanh = p.nut("Cạnh dài hơn").2;
    assert!(chu.right() <= thanh.right() + 1.0, "chú thích {chu:?} rộng hơn thanh {thanh:?}");
    q.mo(&xem(None, Some(5), (0, 0)));
    assert_eq!(rong(&p, "Cạnh dài hơn"), rong(&q, "Cạnh dài hơn"));
}

#[test]
fn ba_ten_truy_cap_dung_vai_tro() {
    let mut p = Phien::moi();
    p.mo(&xem(None, Some(5), (0, 0)));
    for t in ["Cạnh dài hơn", "Lệch hơn"] {
        let n = p.nut(t);
        assert_eq!(n.1, Role::Slider, "{t}");
        assert!(!n.3, "{t}");
    }
    assert_eq!(p.nut("Đóng tách").1, Role::Button);
}

#[test]
fn keo_toi_bien_nhap_bang_bien() {
    let mut p = Phien::moi();
    let x = xem(None, None, (0, 0));
    p.mo(&x);
    for (t, trai, phai) in [("Cạnh dài hơn", TACH_CANH_MM.0, TACH_CANH_MM.1), ("Lệch hơn", TACH_GOC_DO.0, TACH_GOC_DO.1)] {
        for (huong, mong) in [(-1.0, trai), (1.0, phai)] {
            let o = p.nut(t).2;
            let l = p.chay(&x, keo(o.center(), Pos2::new(o.center().x + huong * 600.0, o.center().y), 8));
            let Some(Lenh::Xem(LenhXem::TachNhap(Some(n)))) = l.last() else { panic!("{t}: {l:?}") };
            let v = if t == "Cạnh dài hơn" { n.canh_mm } else { n.goc_do };
            assert_eq!(v, mong, "{t} hướng {huong}");
            p.chay(&x, vec![vec![], vec![]]);
        }
    }
}
