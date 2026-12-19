//! Lỗi "đầu trọc lúc mới mở" (đợt 1812d, L3): MỌI khung có thân trên cảnh thì phải có tóc trên cảnh — lúc khởi động
//! (tóc mặc định), sau khi mặc đồ, khi mặt game về muộn (thân tính lại), khi đổi dáng. Tầng Toc giả được làm CHẬM hơn
//! cả chuỗi thân để bắt trường hợp "thân lên trước, tóc chưa xong". Bài `#[ignore]` cuối: Antonia + tóc thật.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::kieu::{DuAn, KetQuaTang, Lenh, LoiApp, MayTang, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_chay::dat_toc_mo_dau;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{UngDung, VatLieu};

const TOC: &str = "toc_gia_vua";

/// Tầng bọc: ngủ `ms` trước khi tính (tầng Toc thật đọc GLB + căn vào đầu mất vài trăm ms).
struct Cham {
    may: Box<dyn MayTang>,
    ms: Arc<AtomicU64>,
}

impl MayTang for Cham {
    fn tang(&self) -> TangId { self.may.tang() }
    fn tinh(&mut self, d: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        std::thread::sleep(Duration::from_millis(self.ms.load(Ordering::SeqCst)));
        self.may.tinh(d, vao)
    }
}

struct Khung {
    ctx: egui::Context,
    bv: BoVeGia,
    gio: f64,
    /// Số khung có thân mà không có tóc.
    troc: usize,
    co_than: usize,
}

fn co_toc(u: &UngDungXuong) -> bool {
    u.canh.vat.iter().any(|v| v.hien && matches!(v.vat_lieu, VatLieu::Toc(_)))
}

impl Khung {
    fn chay(&mut self, u: &mut UngDungXuong) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
        xuong_ve::do_khung::het_khung();
        if u.canh.the_he_tang(TangId::GanDa).is_some() {
            self.co_than += 1;
            self.troc += usize::from(!co_toc(u));
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    /// Chạy khung tới khi hết bẩn và có tóc (tối đa `han`); thêm vài khung cho chắc.
    fn yen(&mut self, u: &mut UngDungXuong, han: Duration) {
        let t = Instant::now();
        while (u.dang_tinh() || !co_toc(u)) && t.elapsed() < han {
            self.chay(u);
        }
        (0..10).for_each(|_| self.chay(u));
    }
}

/// App giả, tầng Toc chậm `ms_toc`; tóc mặc định đặt như app thật lúc khởi động.
fn mo(ms_toc: u64) -> (UngDungXuong, Khung, Arc<AtomicU64>) {
    let ms = Arc::new(AtomicU64::new(ms_toc));
    let boc = |m: Box<dyn MayTang>| -> Box<dyn MayTang> { if m.tang() == TangId::Toc { Box::new(Cham { may: m, ms: ms.clone() }) } else { m } };
    let mut u = UngDungXuong::moi_voi_may(xuong_app::ghep::tat_ca_voi(NguonGhep::gia()).into_iter().map(boc).collect(), None);
    dat_toc_mo_dau(&mut u, Some(TOC.into()));
    let k = Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), gio: 0.0, troc: 0, co_than: 0 };
    (u, k, ms)
}

#[test]
fn a_khoi_dong_khung_dau_da_co_toc() {
    let (mut u, mut k, _) = mo(150);
    k.yen(&mut u, Duration::from_secs(20));
    assert!(co_toc(&u), "tóc mặc định không bao giờ hiện; lỗi: {:?}", u.nhat_ky.xem());
    assert!(k.co_than > 0);
    assert_eq!(k.troc, 0, "{} / {} khung có thân mà đầu trọc", k.troc, k.co_than);
    assert_eq!(u.lich_su.so_buoc_lui(), 0, "tóc mặc định không vào Hoàn tác");
}

#[test]
fn b_mac_do_va_doi_dang_khong_troc() {
    let (mut u, mut k, _) = mo(150);
    k.yen(&mut u, Duration::from_secs(20));
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.yen(&mut u, Duration::from_secs(20));
    // đổi dáng: thân + xương tính lại → tóc tính lại; tóc cũ phải ở yên trên cảnh tới khi tóc mới về
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(1.0) }]);
    k.yen(&mut u, Duration::from_secs(20));
    assert!(co_toc(&u));
    assert_eq!(k.troc, 0, "{} / {} khung có thân mà đầu trọc", k.troc, k.co_than);
}

#[test]
fn c_mat_ve_muon_khong_troc() {
    let (mut u, mut k, _) = mo(150);
    // mặt game về giữa lúc khởi động (thân tính lại khi tóc đầu còn đang tính), rồi về lần nữa sau khi yên
    (0..5).for_each(|_| k.chay(&mut u));
    u.do_thi.danh_dau_tang(TangId::Than);
    k.yen(&mut u, Duration::from_secs(20));
    u.do_thi.danh_dau_tang(TangId::Than);
    k.yen(&mut u, Duration::from_secs(20));
    assert!(co_toc(&u));
    assert_eq!(k.troc, 0, "{} / {} khung có thân mà đầu trọc", k.troc, k.co_than);
}

/// Antonia + tóc trắng xoã lệch thật (app thật dựng bằng `dung_app_tai`): đo giây tới khung đầu có thân / có tóc.
/// Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_khung_dau -- --ignored --nocapture`
/// (thêm `XUONG_DO_KHUNG=1` để in ms từng tầng).
#[test]
#[ignore = "cần Antonia + tóc thật; ~20 s"]
fn d_that_khoi_dong() {
    use xuong_app::ung_dung_chay::{dung_app_tai, DoiSo};
    let goc = std::env::temp_dir().join(format!("xuong_toc_khung_dau_{}", std::process::id()));
    let t0 = Instant::now();
    let mut u = dung_app_tai(&DoiSo::default(), &goc);
    let mut k = Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), gio: 0.0, troc: 0, co_than: 0 };
    let (mut than, mut toc) = (None, None);
    while t0.elapsed() < Duration::from_secs(20) {
        k.chay(&mut u);
        if than.is_none() && u.canh.the_he_tang(TangId::GanDa).is_some() {
            than = Some(t0.elapsed().as_secs_f32());
        }
        if toc.is_none() && co_toc(&u) {
            toc = Some(t0.elapsed().as_secs_f32());
        }
    }
    println!("[THAT] thân hiện {than:?} s, tóc hiện {toc:?} s, {} / {} khung có thân mà trọc", k.troc, k.co_than);
    let _ = std::fs::remove_dir_all(&goc);
    assert!(toc.is_some());
    assert_eq!(k.troc, 0);
}
