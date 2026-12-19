//! Chia nhỏ tự lập lại bảng khi HÌNH NGHỈ đổi (X-7, `chia_nho_canh.rs` + `chia_nho_dau.rs`): đổi dáng → lập lại sau
//! `CHIA_NHO_YEN_KHUNG` khung yên; đổi liên tục / phát clip → không lập lại; hoãn khi đang kéo (`hoan`) → bảng lập
//! sau giống hệt bảng lập khi không hoãn. Dữ liệu giả (`NguonGhep::gia`). Không cần GPU.
use std::collections::BTreeMap;
use std::time::Duration;
use xuong_app::chia_nho_canh::CHIA_NHO_YEN_KHUNG;
use xuong_app::chia_nho_dau::dau_nghi;
use xuong_app::gia_ghep::CLIP_GIA;
use xuong_app::kieu::{DuAn, Lenh, LenhXem, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::CHIA_NHO_GOC;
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
    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh {
        self.gia.tai_anh(a)
    }
    fn bo(&mut self, id: IdLuoi) {
        self.gia.bo(id);
        self.luoi.remove(&id);
    }
    fn bo_anh(&mut self, id: IdAnh) {
        self.gia.bo_anh(id)
    }
}

struct Khung {
    ctx: egui::Context,
    bv: Dem,
    gio: f64,
    /// Số lưới sống lúc chưa bật Chia nhỏ.
    nen: usize,
}

impl Khung {
    fn chay(&mut self, u: &mut UngDungXuong) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
    }
    fn nhieu(&mut self, u: &mut UngDungXuong, n: usize) {
        (0..n).for_each(|_| self.chay(u));
    }
    fn on_dinh(&mut self, u: &mut UngDungXuong) {
        assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
        self.nhieu(u, 2);
    }
    /// Chờ tính xong rồi chạy đủ khung để dấu nghỉ yên quá ngưỡng.
    fn yen(&mut self, u: &mut UngDungXuong) {
        self.on_dinh(u);
        self.nhieu(u, CHIA_NHO_YEN_KHUNG as usize + 2);
    }
    fn lenh(&mut self, u: &mut UngDungXuong, x: LenhXem) {
        u.xu_ly(&[Lenh::Xem(x)]);
        self.nhieu(u, 2);
    }
    fn tai(&self) -> usize {
        self.bv.gia.so_tai_luoi
    }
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

fn mo() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: Dem::default(), gio: 0.0, nen: 0 };
    k.on_dinh(&mut u);
    assert!(!u.canh.vat.is_empty());
    k.nen = k.bv.luoi.len();
    (u, k)
}

fn bat(u: &mut UngDungXuong, k: &mut Khung) {
    k.lenh(u, LenhXem::ChiaNhoGoc(CHIA_NHO_GOC.0));
    k.lenh(u, LenhXem::ChiaNho(true));
}

fn thanh(u: &mut UngDungXuong, v: f32) {
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(v) }]);
}

/// Ngưỡng 15°: số tam giác sau chia phụ thuộc hình ống (ở 2° mọi tam giác đều bị chia nên không phân biệt được).
const GOC_A: f32 = 15.0;

#[test]
fn a_doi_dang_nhieu_lap_lai_sau_yen() {
    let (mut u, mut k) = mo();
    k.lenh(&mut u, LenhXem::ChiaNhoGoc(GOC_A));
    k.lenh(&mut u, LenhXem::ChiaNho(true));
    let (truoc, tai) = (u.canh.chia.so_tam(), k.tai());
    thanh(&mut u, 3.0);
    k.yen(&mut u);
    let sau = u.canh.chia.so_tam();
    // đối chứng: hình mới, bật lúc nào cũng được (không còn bảng cũ)
    let (mut u2, mut k2) = mo();
    thanh(&mut u2, 3.0);
    k2.on_dinh(&mut u2);
    k2.lenh(&mut u2, LenhXem::ChiaNhoGoc(GOC_A));
    k2.lenh(&mut u2, LenhXem::ChiaNho(true));
    assert_ne!(sau, truoc, "thanh phinh=3 phải đổi số tam giác");
    assert_eq!(sau, u2.canh.chia.so_tam(), "bảng phải lập trên hình mới");
    assert_eq!(bang(&u, &k), bang(&u2, &k2));
    assert!(k.tai() > tai, "phải tải lưới con mới");
    k.khong_ro(&u);
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn b_doi_lien_tuc_khong_lap_lai() {
    let (mut u, mut k) = mo();
    bat(&mut u, &mut k);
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
fn c_phat_clip_khong_lap_lai_van_ghi_dinh() {
    let (mut u, mut k) = mo();
    bat(&mut u, &mut k);
    let con = k.con(&u);
    assert!(!con.is_empty());
    let (tai, ghi) = (k.tai(), k.bv.ghi.get(&con[0]).copied().unwrap_or(0));
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::Phat(true)]);
    for _ in 0..120 {
        assert!(u.cho_tinh_xong(Duration::from_secs(30)));
        k.chay(&mut u);
    }
    assert_eq!(k.tai(), tai, "chỉ phát clip: 0 lần lập lại");
    assert_eq!(k.con(&u), con, "giữ lưới con");
    let them = k.bv.ghi.get(&con[0]).copied().unwrap_or(0) - ghi;
    assert!(them >= 100, "ghi_dinh {them}/120 khung");
    k.khong_ro(&u);
}

#[test]
fn d_mac_do_van_lap_lai_va_e_tat_bo_het() {
    let (mut u, mut k) = mo();
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    k.nen = k.bv.luoi.len();
    bat(&mut u, &mut k);
    let cu = k.con(&u);
    assert!(cu.len() >= 2, "da + áo được chia");
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: false }]);
    k.yen(&mut u);
    assert!(cu.iter().any(|id| !k.bv.luoi.contains_key(id)), "lưới con của áo đã cởi phải bị bỏ");
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.yen(&mut u);
    let moi = k.con(&u);
    assert!(moi.len() >= 2 && moi.iter().any(|id| !cu.contains(id)), "id đổi → lập lại");
    k.lenh(&mut u, LenhXem::ChiaNho(false));
    assert!(k.con(&u).is_empty() && u.canh.chia.so_tam() == (0, 0));
    assert!(moi.iter().all(|id| !k.bv.luoi.contains_key(id)), "lưới con bị bỏ hết");
    assert_eq!(k.bv.luoi.len(), u.canh.vat.len(), "tắt → chỉ còn lưới nguồn");
}

/// Bảng + lưới con của da khi bật Chia nhỏ: (số tam giác, lưới con đã tải).
fn bang(u: &UngDungXuong, k: &Khung) -> ((usize, usize), Vec<LuoiVe>) {
    (u.canh.chia.so_tam(), k.con(u).iter().map(|id| k.bv.luoi[id].clone()).collect())
}

#[test]
fn g_hoan_khi_bat_roi_lap_giong_het_khong_hoan() {
    let (mut u0, mut k0) = mo();
    bat(&mut u0, &mut k0);
    let chuan = bang(&u0, &k0);
    assert!(chuan.0 .1 > chuan.0 .0);
    let (mut u, mut k) = mo();
    k.lenh(&mut u, LenhXem::ChiaNhoGoc(CHIA_NHO_GOC.0));
    u.xu_ly(&[Lenh::BatDauKeo]);
    let tai = k.tai();
    k.lenh(&mut u, LenhXem::ChiaNho(true));
    k.nhieu(&mut u, 30);
    assert!(u.lich_su.dang_keo());
    assert_eq!((k.tai(), u.canh.chia.so_tam(), k.con(&u).len()), (tai, (0, 0), 0), "đang hoãn: chưa lập, vẽ lưới gốc");
    k.khong_ro(&u);
    u.xu_ly(&[Lenh::KetThucKeo]);
    k.nhieu(&mut u, 2);
    assert_eq!(bang(&u, &k), chuan, "bảng lập sau hoãn == bảng không hoãn");
    k.khong_ro(&u);
}

#[test]
fn h_chop_mat_muoi_lan_khong_lap_lai() {
    let (mut u, mut k) = mo();
    bat(&mut u, &mut k);
    let (tai, con) = (k.tai(), k.con(&u));
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::Phat(true)]); // vị trí đổi suốt
    for _ in 0..10 {
        u.xu_ly(&[Lenh::BatDauKeo]); // `hoan` bật (nghi không đổi)
        k.nhieu(&mut u, 5);
        u.xu_ly(&[Lenh::KetThucKeo]);
        k.nhieu(&mut u, 20); // dài hơn CHIA_NHO_YEN_KHUNG
    }
    assert_eq!(k.tai(), tai, "hoãn bật tắt, nghỉ không đổi: 0 lần lập lại");
    assert_eq!(k.con(&u), con);
}

#[test]
fn i_dau_nghi() {
    let goc = DuAn::default();
    let d = |f: &dyn Fn(&mut DuAn)| {
        let mut x = goc.clone();
        f(&mut x);
        dau_nghi(&x)
    };
    let n0 = dau_nghi(&goc);
    assert_eq!(n0, dau_nghi(&goc.clone()));
    assert_ne!(d(&|x| _ = x.than.insert("phinh".into(), 1.0)), n0);
    assert_ne!(d(&|x| _ = x.than.insert("phinh".into(), 1.0)), d(&|x| _ = x.than.insert("phinh".into(), 1.5)));
    assert_ne!(d(&|x| _ = x.than.insert("a".into(), 1.0)), d(&|x| _ = x.mat.insert("a".into(), 1.0)), "hai map không trộn");
    assert_ne!(d(&|x| _ = x.nut_gat_tay.insert("a".into(), 1.0)), n0);
    assert_ne!(d(&|x| _ = x.mat.insert("jawOpen".into(), 0.5)), n0);
    assert_eq!(d(&|x| x.clip = Some("c".into())), n0);
    assert_eq!(d(&|x| x.giay = 1.5), n0);
    assert_eq!(d(&|x| x.toc = Some("toc".into())), n0);
    assert_eq!(d(&|x| _ = x.do_mac.insert("ao".into())), n0);
    assert_eq!(d(&|x| x.co_nguoi = 1.2), n0);
    assert_eq!(d(&|x| x.may_quay = Some([0.0; 6])), n0);
    assert_eq!(d(&|x| _ = x.tham_so.insert("toc/a/b".into(), 2.0)), n0);
    assert_eq!(d(&|x| x.ngoai_hinh = Default::default()), n0);
}
