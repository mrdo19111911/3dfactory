//! Tách tam giác tất định (X-7, đợt 1812d): bảng chia chỉ phụ thuộc dự án, không phụ thuộc lúc bấm hay đồng hồ.
//! (a) mặt game về muộn (hình môi đổi mà id lưới giữ) → lập lại ĐÚNG MỘT lần, == bảng của phiên mà mặt về từ trước;
//! (b) mở dự án ĐANG Tách; (c) GanDa lỗi một lần rồi hết → hoãn nhả, bảng đúng. Dữ liệu giả; không cần GPU.
//! Bài `#[ignore]` cuối: Antonia thật, mặt game thật về sau ~10 s.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::chia_nho_canh::CHIA_NHO_YEN_KHUNG;
use xuong_app::kieu::{DuAn, KetQuaTang, Lenh, LoiApp, MayTang, NguongTach, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{AnhRgba8, BoVe, IdAnh, IdLuoi, LuoiVe, UngDung, Vec3};

/// `BoVeGia` + bản chép lưới còn sống theo id.
#[derive(Default)]
struct Dem {
    gia: BoVeGia,
    luoi: BTreeMap<IdLuoi, LuoiVe>,
}

impl BoVe for Dem {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        let id = self.gia.tai_luoi(l);
        self.luoi.insert(id, l.clone());
        id
    }
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) { self.gia.ghi_dinh(id, dau, vi_tri, phap) }
    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh { self.gia.tai_anh(a) }
    fn bo(&mut self, id: IdLuoi) {
        self.gia.bo(id);
        self.luoi.remove(&id);
    }
    fn bo_anh(&mut self, id: IdAnh) { self.gia.bo_anh(id) }
}

/// Cờ điều khiển tầng GanDa giả: `mo` = cổng (đóng = còn đang tính), `loi` = lỗi MỘT lần, `lech` = hình nghỉ vùng môi
/// đã đổi (giả lập mặt game về: lưới 0 gợn sóng, cùng số đỉnh / tam giác).
#[derive(Clone)]
struct Co {
    mo: Arc<AtomicBool>,
    loi: Arc<AtomicBool>,
    lech: Arc<AtomicBool>,
}

struct Chan {
    may: Box<dyn MayTang>,
    co: Co,
}

impl MayTang for Chan {
    fn tang(&self) -> TangId { self.may.tang() }
    fn tinh(&mut self, d: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        while !self.co.mo.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        if self.co.loi.swap(false, Ordering::SeqCst) {
            return Err(LoiApp::Tang { tang: TangId::GanDa, noi_dung: "thử: GanDa lỗi một lần".into() });
        }
        let mut kq = self.may.tinh(d, vao)?;
        if self.co.lech.load(Ordering::SeqCst) {
            for v in &mut kq.luoi[0].vi_tri {
                v.x *= 1.0 + 0.3 * (v.y * 15.0).sin();
            }
        }
        Ok(kq)
    }
}

const NGUONG: NguongTach = NguongTach { canh_mm: 1.0, goc_do: 15.0 };

struct Khung {
    ctx: egui::Context,
    bv: Dem,
    gio: f64,
}

impl Khung {
    fn chay(&mut self, u: &mut UngDungXuong) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
    }
    fn nhieu(&mut self, u: &mut UngDungXuong, n: usize) { (0..n).for_each(|_| self.chay(u)) }
    /// Chờ tính xong rồi chạy đủ khung để dấu nghỉ yên quá ngưỡng.
    fn yen(&mut self, u: &mut UngDungXuong) {
        assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
        self.nhieu(u, 2 * CHIA_NHO_YEN_KHUNG as usize + 2);
    }
    fn tai(&self) -> usize { self.bv.gia.so_tai_luoi }
    fn con(&self, u: &UngDungXuong) -> Vec<IdLuoi> {
        let c = u.canh.canh().vat;
        c.iter().zip(&u.canh.vat).filter(|(a, b)| a.luoi != b.luoi).map(|(a, _)| a.luoi).collect()
    }
}

type Bang = ((usize, usize), Vec<LuoiVe>);

fn bang(u: &UngDungXuong, k: &Khung) -> Bang {
    (u.canh.chia.so_tam(), k.con(u).iter().map(|id| k.bv.luoi[id].clone()).collect())
}

/// App giả, tầng GanDa đi qua `Chan`. `tach_san`: mở sẵn dự án ĐANG Tách. Chưa chạy khung nào.
fn mo(lech: bool, tach_san: bool) -> (UngDungXuong, Khung, Co) {
    let co = Co { mo: Arc::new(AtomicBool::new(true)), loi: Arc::default(), lech: Arc::new(AtomicBool::new(lech)) };
    let chan = |m: Box<dyn MayTang>| -> Box<dyn MayTang> { if m.tang() == TangId::GanDa { Box::new(Chan { may: m, co: co.clone() }) } else { m } };
    let (n, xem) = (NguonGhep::gia(), xuong_app::ghep::danh_muc(&NguonGhep::gia()));
    let mut u = UngDungXuong::moi_voi_may(xuong_app::ghep::tat_ca_voi(n).into_iter().map(chan).collect(), None);
    u.xem.chuyen_dong = xem.chuyen_dong;
    if tach_san {
        u.du_an.tach = Some(NGUONG);
    }
    (u, Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: Dem::default(), gio: 0.0 }, co)
}

fn bam_tach(u: &mut UngDungXuong, k: &mut Khung) {
    u.xu_ly(&[Lenh::DatTach { cu: u.du_an.tach, moi: Some(NGUONG) }]);
    k.nhieu(u, 2);
}

fn thanh(u: &mut UngDungXuong, v: f32) {
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(v) }]);
}

/// Đối chứng: phiên mới, tính xong (hình `lech` / thanh `phinh = v` từ đầu) rồi mới bấm Tách.
fn chuan(lech: bool, v: f32) -> Bang {
    let (mut u, mut k, _) = mo(lech, false);
    k.yen(&mut u);
    if v != 0.0 {
        thanh(&mut u, v);
        k.yen(&mut u);
    }
    bam_tach(&mut u, &mut k);
    k.yen(&mut u);
    bang(&u, &k)
}

/// (a) Mặt game về muộn: hình môi đổi, dấu dự án y nguyên, id lưới giữ → lập lại một lần == phiên mặt về từ trước.
#[test]
fn a_mat_game_ve_muon_lap_lai_mot_lan() {
    let (mut u, mut k, co) = mo(false, false);
    k.yen(&mut u);
    bam_tach(&mut u, &mut k);
    k.yen(&mut u);
    let (truoc, tai) = (bang(&u, &k), k.tai());
    assert!(tai > 0 && !truoc.1.is_empty(), "phải có lưới con trước khi mặt về");
    co.lech.store(true, Ordering::SeqCst); // luồng nền dựng xong mặt: Than tính lại ra hình môi khác
    u.canh.chia.co_mat_moi(); // đúng việc `khung` làm khi `co_mat_moi()` bật
    u.do_thi.danh_dau_tang(TangId::Than);
    k.yen(&mut u);
    let (sau, tai_sau) = (bang(&u, &k), k.tai());
    let moc = chuan(true, 0.0);
    assert_ne!(moc, truoc, "hình môi đổi phải đổi bảng (nếu không bài này không chứng minh gì)");
    assert!(sau == moc, "bảng sau khi mặt về phải == bảng phiên có mặt từ trước: {:?} / {:?}", sau.0, moc.0);
    k.nhieu(&mut u, 5 * CHIA_NHO_YEN_KHUNG as usize);
    assert_eq!(k.tai(), tai_sau, "lập lại đúng MỘT lần, không mỗi khung");
    assert!(tai_sau > tai, "đã lập lại sau khi mặt về");
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

/// (b) Mở dự án ĐANG Tách: khung đầu có hình đã vẽ bằng nhánh Tách; yên rồi bảng == bảng khi bấm Tách trên cùng dự án.
#[test]
fn b_mo_du_an_dang_tach_bang_bang_khi_bam() {
    let (mut u, mut k, _) = mo(false, true);
    let t = Instant::now();
    while u.canh.canh().vat.is_empty() {
        assert!(t.elapsed() < Duration::from_secs(30), "cảnh không lên");
        k.chay(&mut u);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(u.canh.chia.bat, "khung đầu có hình phải đã ở chế độ Tách");
    assert!(std::ptr::eq(u.canh.canh().vat.as_ptr(), u.canh.chia.vat.as_ptr()), "cảnh phải vẽ vật của nhánh Tách");
    k.yen(&mut u);
    assert!(!u.canh.chia.hoan());
    let mo_san = bang(&u, &k);
    assert!(!mo_san.1.is_empty(), "phải có lưới con");
    assert!(mo_san == chuan(false, 0.0), "mở dự án đang Tách ≠ bấm Tách: {:?}", mo_san.0);
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

/// (c) GanDa lỗi MỘT lần sau lúc đã chốt thế hệ chờ (Than/Da đã về, GanDa còn đang tính): không kẹt hoãn; GanDa tính lại
/// được thì bảng == bảng của hình mới.
#[test]
fn c_ganda_loi_mot_lan_roi_het_nha_hoan() {
    let (mut u, mut k, co) = mo(false, false);
    k.yen(&mut u);
    bam_tach(&mut u, &mut k);
    k.yen(&mut u);
    co.mo.store(false, Ordering::SeqCst);
    thanh(&mut u, 3.0);
    let het = Instant::now() + Duration::from_secs(30);
    while [TangId::Than, TangId::Da, TangId::Mat].iter().any(|t| u.do_thi.la_ban(*t)) {
        assert!(Instant::now() < het, "tầng Than/Da/Mat không về");
        k.chay(&mut u);
        std::thread::sleep(Duration::from_millis(2));
    }
    k.nhieu(&mut u, 3 * CHIA_NHO_YEN_KHUNG as usize);
    assert!(u.canh.chia.hoan(), "GanDa còn đang tính: phải hoãn");
    co.loi.store(true, Ordering::SeqCst); // GanDa trả lỗi (một lần)
    co.mo.store(true, Ordering::SeqCst);
    for _ in 0..100 {
        k.chay(&mut u); // lỗi về qua luồng nền (tầng lỗi vẫn bẩn nên `cho_tinh_xong` không dùng được)
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!u.canh.chia.hoan(), "GanDa lỗi: không được kẹt hoãn chờ một hình không bao giờ tới");
    thanh(&mut u, 3.5); // hết lỗi: tính lại bình thường
    k.yen(&mut u);
    assert!(!u.canh.chia.hoan());
    let (b, c) = (bang(&u, &k), chuan(false, 3.5));
    assert!(b == c, "bảng sau khi GanDa hồi phục phải == bảng của hình mới: {:?} / {:?}", b.0, c.0);
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

/// Antonia thật: Tách bật ngay khi mở (bảng lập lúc chưa có mặt game, mặt về sau ~10 s) vs bấm Tách sau khi mặt đã về.
fn chay_that(bam_sau: bool) -> (usize, usize) {
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&xuong_app::ghep::goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: Dem::default(), gio: 0.0 };
    if !bam_sau {
        u.du_an.tach = Some(NGUONG);
    }
    let dau = Instant::now();
    let mut da_bam = !bam_sau;
    while dau.elapsed() < Duration::from_secs(120) || u.dang_tinh() {
        k.chay(&mut u);
        if bam_sau && !da_bam && dau.elapsed() > Duration::from_secs(80) && !u.dang_tinh() {
            u.xu_ly(&[Lenh::DatTach { cu: None, moi: Some(NGUONG) }]);
            da_bam = true;
        }
        std::thread::sleep(Duration::from_millis(16));
        assert!(dau.elapsed() < Duration::from_secs(900), "quá lâu");
    }
    k.nhieu(&mut u, 3 * CHIA_NHO_YEN_KHUNG as usize);
    u.canh.chia.so_tam()
}

#[test]
#[ignore = "cần Antonia thật + ~4 phút: mặt game thật dựng ở luồng nền"]
fn d_antonia_that_mat_ve_muon_bang_bang_bam_sau() {
    let (mo_san, bam_sau) = (chay_that(false), chay_that(true));
    println!("[THAT] mở sẵn Tách: {mo_san:?}; bấm Tách sau khi mặt về: {bam_sau:?}");
    assert!(mo_san.1 > mo_san.0, "phải chia được");
    assert_eq!(mo_san, bam_sau);
}
