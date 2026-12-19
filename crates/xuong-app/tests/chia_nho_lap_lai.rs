//! Tách tam giác (`Lenh::DatTach`) tự lập lại bảng khi HÌNH NGHỈ đổi (X-7): lập lại sau `CHIA_NHO_YEN_KHUNG` khung yên;
//! đổi liên tục / phát clip → không; hoãn (kéo, chớp mắt THẬT, hình mới chưa lên cảnh) → bảng sau == bảng không hoãn; Mat
//! bẩn mỗi khung vẫn lập được. Dữ liệu giả (`NguonGhep::gia`; tầng GanDa có cổng chặn để giả lập về trễ). Không cần GPU.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::chia_nho_canh::CHIA_NHO_YEN_KHUNG;
use xuong_app::gia_ghep::CLIP_GIA;
use xuong_app::kieu::{DuAn, KetQuaTang, Lenh, LoiApp, MayTang, NguongTach, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{AnhRgba8, BoVe, IdAnh, IdLuoi, LuoiVe, UngDung, Vec3};

/// `BoVeGia` + bản chép lưới còn sống + số lần `ghi_dinh` theo id.
#[derive(Default)]
struct Dem {
    gia: BoVeGia,
    luoi: BTreeMap<IdLuoi, LuoiVe>,
    ghi: BTreeMap<IdLuoi, usize>,
}

impl BoVe for Dem {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        let id = self.gia.tai_luoi(l);
        self.luoi.insert(id, l.clone());
        id
    }
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) {
        *self.ghi.entry(id).or_default() += 1;
        self.gia.ghi_dinh(id, dau, vi_tri, phap)
    }
    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh { self.gia.tai_anh(a) }
    fn bo(&mut self, id: IdLuoi) {
        self.gia.bo(id);
        self.luoi.remove(&id);
    }
    fn bo_anh(&mut self, id: IdAnh) { self.gia.bo_anh(id) }
}

/// Máy tầng bọc: `tinh` chờ tới khi `mo` = true (giả lập tầng về trễ, ví dụ GanDa còn đang tính).
struct Chan {
    may: Box<dyn MayTang>,
    mo: Arc<AtomicBool>,
}

impl MayTang for Chan {
    fn tang(&self) -> TangId { self.may.tang() }
    fn tinh(&mut self, d: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        while !self.mo.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        self.may.tinh(d, vao)
    }
}

struct Khung {
    ctx: egui::Context,
    bv: Dem,
    gio: f64,
    /// Số lưới sống lúc chưa bật Tách; `mat_ban`: đánh dấu Mat bẩn trước mỗi `khung` (như mắt sống trong `khung`).
    nen: usize,
    mat_ban: bool,
}

impl Khung {
    fn chay(&mut self, u: &mut UngDungXuong) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        if self.mat_ban {
            u.do_thi.danh_dau_tang(TangId::Mat);
        }
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
    }
    fn nhieu(&mut self, u: &mut UngDungXuong, n: usize) { (0..n).for_each(|_| self.chay(u)) }
    fn xong_roi_chay(&mut self, u: &mut UngDungXuong) {
        assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
        self.chay(u);
    }
    fn on_dinh(&mut self, u: &mut UngDungXuong) {
        self.xong_roi_chay(u);
        self.chay(u);
    }
    /// Chờ tính xong rồi chạy đủ khung để dấu nghỉ yên quá ngưỡng.
    fn yen(&mut self, u: &mut UngDungXuong) {
        self.on_dinh(u);
        self.nhieu(u, CHIA_NHO_YEN_KHUNG as usize + 2);
    }
    fn tai(&self) -> usize { self.bv.gia.so_tai_luoi }
    /// Lưới con đang vẽ (khác lưới thường cùng chỉ số).
    fn con(&self, u: &UngDungXuong) -> Vec<IdLuoi> {
        let c = u.canh.canh().vat;
        c.iter().zip(&u.canh.vat).filter(|(a, b)| a.luoi != b.luoi).map(|(a, _)| a.luoi).collect()
    }
    /// Không rò: lưới sống == lưới nguồn lúc nền + lưới con đang dùng.
    fn khong_ro(&self, u: &UngDungXuong) {
        assert_eq!(self.bv.luoi.len(), self.nen + self.con(u).len(), "lưới sống phải đúng bằng nguồn + lưới con đang dùng");
    }
}

/// Ngưỡng của các bài: cạnh nhỏ nhất cho phép, góc mặc định.
const NGUONG: NguongTach = NguongTach { canh_mm: 1.0, goc_do: 15.0 };

/// App giả; tầng GanDa đi qua cổng (mở sẵn; đóng = GanDa "còn đang tính").
fn mo() -> (UngDungXuong, Khung, Arc<AtomicBool>) {
    let mo = Arc::new(AtomicBool::new(true));
    let chan = |m: Box<dyn MayTang>| -> Box<dyn MayTang> { if m.tang() == TangId::GanDa { Box::new(Chan { may: m, mo: mo.clone() }) } else { m } };
    let (n, xem) = (NguonGhep::gia(), xuong_app::ghep::danh_muc(&NguonGhep::gia()));
    let mut u = UngDungXuong::moi_voi_may(xuong_app::ghep::tat_ca_voi(n).into_iter().map(chan).collect(), None);
    u.xem.chuyen_dong = xem.chuyen_dong; // danh mục clip như `moi_ghep`
    let mut k = Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: Dem::default(), gio: 0.0, nen: 0, mat_ban: false };
    k.on_dinh(&mut u);
    k.nen = k.bv.luoi.len();
    (u, k, mo)
}

fn dat_tach(u: &mut UngDungXuong, k: &mut Khung, n: Option<NguongTach>) {
    u.xu_ly(&[Lenh::DatTach { cu: u.du_an.tach, moi: n }]);
    k.nhieu(u, 2);
}

fn thanh(u: &mut UngDungXuong, v: f32) {
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(v) }]);
}

/// Bảng + lưới con khi bật Tách: (số tam giác, lưới con đã tải).
fn bang(u: &UngDungXuong, k: &Khung) -> ((usize, usize), Vec<LuoiVe>) {
    (u.canh.chia.so_tam(), k.con(u).iter().map(|id| k.bv.luoi[id].clone()).collect())
}

/// Đối chứng: app mới, đặt thanh `phinh` = `v` trước, tính xong rồi mới bật (không còn bảng cũ, không hoãn).
fn chuan(v: f32) -> ((usize, usize), Vec<LuoiVe>) {
    let (mut u, mut k, _) = mo();
    if v != 0.0 {
        thanh(&mut u, v);
        k.on_dinh(&mut u);
    }
    dat_tach(&mut u, &mut k, Some(NGUONG));
    bang(&u, &k)
}

/// Đổi dáng → lập lại trên hình MỚI sau khi yên. VỪA-1: Than đã về nhưng GanDa còn tính (cảnh hiện hình cũ quá
/// `CHIA_NHO_YEN_KHUNG` khung) → không lập trên hình cũ; GanDa về thì bảng == bảng của hình mới.
#[test]
fn a_doi_dang_nguon_tre_lap_tren_hinh_moi() {
    let (mut u, mut k, mo) = mo();
    dat_tach(&mut u, &mut k, Some(NGUONG));
    let (truoc, tai) = (u.canh.chia.so_tam(), k.tai());
    mo.store(false, Ordering::SeqCst);
    thanh(&mut u, 3.0);
    let het = Instant::now() + Duration::from_secs(30);
    while [TangId::Than, TangId::Da, TangId::Mat].iter().any(|t| u.do_thi.la_ban(*t)) {
        assert!(Instant::now() < het, "tầng Than/Da/Mat không về");
        k.chay(&mut u);
        std::thread::sleep(Duration::from_millis(2));
    }
    k.nhieu(&mut u, 3 * CHIA_NHO_YEN_KHUNG as usize);
    assert!(u.do_thi.la_ban(TangId::GanDa), "GanDa phải còn bị chặn");
    assert!(u.canh.chia.hoan(), "hình mới chưa lên cảnh: phải hoãn");
    assert_eq!((k.tai(), u.canh.chia.so_tam()), (tai, truoc), "chưa có hình mới: giữ bảng cũ, không lập lại");
    mo.store(true, Ordering::SeqCst);
    k.yen(&mut u);
    let (b, c) = (bang(&u, &k), chuan(3.0));
    assert_ne!(c.0, truoc, "thanh phinh=3 phải đổi số tam giác");
    assert!(b == c, "bảng phải lập trên hình mới, không phải hình lúc Than vừa về: {:?} / {:?}", b.0, c.0);
    k.khong_ro(&u);
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn b_doi_lien_tuc_khong_lap_lai() {
    let (mut u, mut k, _) = mo();
    dat_tach(&mut u, &mut k, Some(NGUONG));
    let tai = k.tai();
    for i in 0..60 {
        thanh(&mut u, 0.05 * (i + 1) as f32);
        k.chay(&mut u);
    }
    assert_eq!(k.tai(), tai, "đang đổi mỗi khung: không lập lại lần nào");
    k.yen(&mut u);
    let them = k.tai() - tai;
    assert!(them >= 1 && them <= 1 + 60 / CHIA_NHO_YEN_KHUNG as usize, "lập lại {them} lần");
    k.khong_ro(&u);
}

#[test]
fn c_phat_clip_khong_lap_lai_va_mat_ban_van_lap() {
    let (mut u, mut k, _) = mo();
    dat_tach(&mut u, &mut k, Some(NGUONG));
    let con = k.con(&u);
    assert!(!con.is_empty());
    let (tai, ghi) = (k.tai(), k.bv.ghi.get(&con[0]).copied().unwrap_or(0));
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::Phat(true)]);
    (0..120).for_each(|_| k.xong_roi_chay(&mut u));
    assert_eq!(k.tai(), tai, "chỉ phát clip: 0 lần lập lại");
    assert_eq!(k.con(&u), con, "giữ lưới con");
    let them = k.bv.ghi.get(&con[0]).copied().unwrap_or(0) - ghi;
    assert!(them >= 100, "ghi_dinh {them}/120 khung");
    k.khong_ro(&u);
    // VỪA-2: Mat bẩn MỖI khung (như Nhìn theo lúc phát clip; mắt giả không có xương mắt), tắt rồi bật lại Tách: vẫn lập.
    dat_tach(&mut u, &mut k, None);
    k.mat_ban = true;
    u.xu_ly(&[Lenh::DatTach { cu: None, moi: Some(NGUONG) }]);
    for n in 0.. {
        if !k.con(&u).is_empty() {
            break;
        }
        assert!(n < 30, "Mat bẩn mỗi khung + phát clip: sau 30 khung vẫn chưa lập bảng");
        k.xong_roi_chay(&mut u);
    }
    k.khong_ro(&u);
}

#[test]
fn d_mac_do_van_lap_lai_va_e_tat_bo_het() {
    let (mut u, mut k, _) = mo();
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    k.nen = k.bv.luoi.len();
    dat_tach(&mut u, &mut k, Some(NGUONG));
    let cu = k.con(&u);
    assert!(cu.len() >= 2, "da + áo được chia");
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: false }]);
    k.yen(&mut u);
    assert!(cu.iter().any(|id| !k.bv.luoi.contains_key(id)), "lưới con của áo đã cởi phải bị bỏ");
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.yen(&mut u);
    let moi = k.con(&u);
    assert!(moi.len() >= 2 && moi.iter().any(|id| !cu.contains(id)), "id đổi → lập lại");
    dat_tach(&mut u, &mut k, None);
    assert!(k.con(&u).is_empty() && u.canh.chia.so_tam() == (0, 0));
    assert!(moi.iter().all(|id| !k.bv.luoi.contains_key(id)), "lưới con bị bỏ hết");
    assert_eq!(k.bv.luoi.len(), u.canh.vat.len(), "tắt → chỉ còn lưới nguồn");
}

#[test]
fn g_hoan_khi_keo_roi_lap_giong_het_khong_hoan() {
    let c = chuan(0.0);
    assert!(c.0 .1 > c.0 .0);
    let (mut u, mut k, _) = mo();
    u.xu_ly(&[Lenh::BatDauKeo]);
    let tai = k.tai();
    dat_tach(&mut u, &mut k, Some(NGUONG));
    k.nhieu(&mut u, 30);
    assert!(u.lich_su.dang_keo());
    assert_eq!((k.tai(), u.canh.chia.so_tam(), k.con(&u).len()), (tai, (0, 0), 0), "đang hoãn: chưa lập, vẽ lưới gốc");
    k.khong_ro(&u);
    u.xu_ly(&[Lenh::KetThucKeo]);
    k.nhieu(&mut u, 2);
    assert_eq!(bang(&u, &k), c, "bảng lập sau hoãn == bảng không hoãn");
    k.khong_ro(&u);
}

/// Mí đang nhắm dở (trọng số chớp ĐÃ GỬI thợ, đọc qua `phu_mat_song`).
fn dang_chop(u: &UngDungXuong) -> bool {
    let mut d = DuAn::default();
    u.phu_mat_song(&mut d);
    ["eyeBlinkLeft", "eyeBlinkRight"].iter().any(|t| d.mat.get(*t).is_some_and(|v| *v != 0.0))
}

/// Chạy theo đồng hồ thật (chớp tính theo `Instant`) tới khi trạng thái chớp == `chop`; mỗi khung gọi `kiem`. Tối đa 12 s.
fn chay_toi(u: &mut UngDungXuong, k: &mut Khung, chop: bool, kiem: impl Fn(&UngDungXuong, bool)) {
    let het = Instant::now() + Duration::from_secs(12);
    loop {
        k.xong_roi_chay(u);
        let c = dang_chop(u);
        kiem(u, c);
        if c == chop { return; }
        assert!(Instant::now() < het, "không thấy chớp mắt");
        std::thread::sleep(Duration::from_millis(4));
    }
}

/// VỪA-3, chớp mắt THẬT (`mat_song.chop`). Bật Tách GIỮA một lần chớp → hoãn, vẽ lưới gốc tới khi chớp xong; rồi bảng ==
/// bảng không chớp. Lần chớp sau (dấu nghỉ không đổi): hoãn trong lúc chớp, hết hoãn khi chớp xong, 0 lần lập lại.
#[test]
fn h_chop_that_hoan_roi_nha() {
    let c = chuan(0.0);
    let (mut u, mut k, _) = mo();
    u.mat_song.chop = true;
    chay_toi(&mut u, &mut k, true, |_, _| ());
    u.xu_ly(&[Lenh::DatTach { cu: None, moi: Some(NGUONG) }]);
    let hoan = |u: &UngDungXuong, chop: bool| assert!(!chop || u.canh.chia.hoan(), "đang chớp: phải hoãn");
    chay_toi(&mut u, &mut k, false, |u, chop| {
        hoan(u, chop);
        assert!(!chop || u.canh.chia.so_tam() == (0, 0), "đang chớp: chưa được lập");
    });
    k.on_dinh(&mut u);
    assert!(dang_chop(&u) || !u.canh.chia.hoan(), "chớp xong, hình đã lên: hết hoãn");
    let b = bang(&u, &k);
    assert!(b == c, "bảng lập sau chớp == bảng không chớp: {:?} / {:?}", b.0, c.0);
    let (tai, con) = (k.tai(), k.con(&u));
    chay_toi(&mut u, &mut k, true, hoan);
    chay_toi(&mut u, &mut k, false, hoan);
    k.on_dinh(&mut u);
    assert!(dang_chop(&u) || !u.canh.chia.hoan(), "chớp xong, hình đã lên: hết hoãn");
    assert_eq!((k.tai(), k.con(&u)), (tai, con), "chớp mắt: 0 lần lập lại");
}
