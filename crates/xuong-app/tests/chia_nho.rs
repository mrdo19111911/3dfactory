//! Chia nhỏ tam giác ở tầng hiển thị (`chia_nho_canh.rs`): bật/tắt, lập lại khi đổi tham số, chỉ ghi đỉnh khi
//! đổi hình cùng cấu trúc, phối hợp với Lệch pháp tuyến. Dữ liệu giả (`NguonGhep::gia`: ống cánh tay 300 đỉnh),
//! ngưỡng góc nhỏ nhất để ống tròn chắc chắn có tam giác bị chia. Không cần GPU.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::kieu::{Lenh, LenhXem, NguongTach, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{AnhRgba8, BoVe, IdAnh, IdLuoi, LuoiVe, UngDung, VatVe, Vec3};

/// Ngưỡng nhỏ nhất của hai thanh: ống tròn của dữ liệu giả chắc chắn có tam giác bị tách.
const NHO: NguongTach = NguongTach { canh_mm: 1.0, goc_do: 2.0 };

/// `BoVeGia` + số tam giác của từng lưới còn sống.
#[derive(Default)]
struct Dem {
    gia: BoVeGia,
    tam: BTreeMap<IdLuoi, usize>,
    /// Số lần `ghi_dinh` theo id lưới.
    ghi: BTreeMap<IdLuoi, usize>,
}

impl BoVe for Dem {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        let id = self.gia.tai_luoi(l);
        self.tam.insert(id, l.tam.len());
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
        self.tam.remove(&id);
    }
    fn bo_anh(&mut self, id: IdAnh) {
        self.gia.bo_anh(id)
    }
}

struct Khung {
    ctx: egui::Context,
    bv: Dem,
    gio: f64,
}

impl Khung {
    fn moi() -> Self {
        Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: Dem::default(), gio: 0.0 }
    }
    fn chay(&mut self, u: &mut UngDungXuong) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
    }
    fn on_dinh(&mut self, u: &mut UngDungXuong) {
        assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
        self.chay(u);
        self.chay(u);
    }
    /// Gửi lệnh xem rồi chạy 2 khung (khung sau để dải góc nhìn thấy số mới).
    fn lenh(&mut self, u: &mut UngDungXuong, x: LenhXem) {
        u.xu_ly(&[Lenh::Xem(x)]);
        self.chay(u);
        self.chay(u);
    }
    /// Đặt (`Some`) hoặc bỏ (`None`) phép Tách của dự án rồi chạy 2 khung.
    fn tach(&mut self, u: &mut UngDungXuong, moi: Option<NguongTach>) {
        u.xu_ly(&[Lenh::DatTach { cu: u.du_an.tach, moi }]);
        self.chay(u);
        self.chay(u);
    }
    /// Tổng tam giác của các vật đang hiện.
    fn tong(&self, vat: &[VatVe]) -> usize {
        vat.iter().filter(|v| v.hien).map(|v| self.bv.tam[&v.luoi]).sum()
    }
}

fn mo() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    assert!(!u.canh.vat.is_empty());
    (u, k)
}

#[test]
fn tat_la_y_nhu_cu_khong_tai_gi() {
    let (mut u, mut k) = mo();
    assert!(!u.canh.chia.bat, "mặc định tắt");
    let thuong = u.canh.vat.clone();
    let (tai, bo) = (k.bv.gia.so_tai_luoi, k.bv.gia.so_bo);
    k.tach(&mut u, None);
    assert_eq!(u.canh.canh().vat.to_vec(), thuong);
    assert_eq!((k.bv.gia.so_tai_luoi, k.bv.gia.so_bo), (tai, bo), "tắt → bộ vẽ không nhận lưới mới");
    assert!(u.xem.goc_nhin.tach.ap.is_none() && u.xem.goc_nhin.tach.so_tam == (0, 0));
}

#[test]
fn bat_doi_nguong_tat_lai() {
    let (mut u, mut k) = mo();
    let thuong = u.canh.vat.clone();
    let song = k.bv.tam.len();
    k.tach(&mut u, Some(NHO));
    assert_eq!(u.canh.vat, thuong, "`vat` thường không đổi");
    let bat = u.canh.canh().vat.to_vec();
    assert_eq!(bat.len(), thuong.len());
    let (da_cu, da_moi) = (thuong[0].luoi, bat[0].luoi);
    assert_ne!(da_moi, da_cu, "lưới da được thay bằng lưới con");
    assert!(k.bv.tam[&da_moi] > k.bv.tam[&da_cu], "{} → {}", k.bv.tam[&da_cu], k.bv.tam[&da_moi]);
    assert_eq!(VatVe { luoi: da_cu, ..bat[0].clone() }, thuong[0], "vật liệu, hiện, mã chọn giữ nguyên");
    let x = u.xem.goc_nhin.tach;
    assert_eq!(x.ap, Some(NHO), "dải góc nhìn thấy phép Tách đang áp");
    assert_eq!(x.so_tam, (k.bv.tam[&da_cu], k.bv.tam[&da_moi]));
    assert_eq!(u.canh.chia.ts.goc_do, NHO.goc_do);
    // đổi ngưỡng lỏng hơn → lập lại: lưới con cũ bị bỏ, lưới mới ít tam giác hơn
    let n_nho = k.bv.tam[&da_moi];
    k.tach(&mut u, Some(NguongTach { canh_mm: 5.0, goc_do: 15.0 }));
    let da_2 = u.canh.canh().vat[0].luoi;
    assert!(!k.bv.tam.contains_key(&da_moi), "lưới con cũ phải bị bỏ");
    let n_long = k.bv.tam[&da_2];
    assert!(n_long < n_nho, "ngưỡng lỏng ít tam giác hơn: {n_long} < {n_nho}");
    assert!(k.bv.tam[&da_cu] <= n_long);
    k.tach(&mut u, Some(NHO));
    assert!(!k.bv.tam.contains_key(&da_2));
    // bỏ tách → bỏ hết lưới con, cảnh y như cũ
    k.tach(&mut u, None);
    assert_eq!(u.canh.canh().vat.to_vec(), thuong, "tắt → y như cũ");
    assert_eq!(k.bv.tam.len(), song, "mọi lưới con bị bỏ");
    assert!(u.canh.chia.vat.is_empty() && u.xem.goc_nhin.tach.ap.is_none());
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn bat_cung_lech_phap_tuyen_to_luoi_da_chia() {
    let (mut u, mut k) = mo();
    let truoc = k.tong(&u.canh.vat);
    k.tach(&mut u, Some(NHO));
    let sau = k.tong(&u.canh.chia.vat);
    assert!(sau > truoc);
    k.lenh(&mut u, LenhXem::LechPhapTuyen(true));
    assert_eq!(u.canh.canh().vat.to_vec(), u.canh.lpt.vat, "Lệch pháp tuyến đứng trước Chia nhỏ");
    assert_eq!(k.tong(&u.canh.lpt.vat), sau, "Lệch pháp tuyến tô đúng lưới đã chia");
    k.tach(&mut u, None);
    assert_eq!(k.tong(&u.canh.lpt.vat), truoc, "tắt Chia nhỏ → tô lưới gốc");
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn doi_hinh_cung_cau_truc_chi_ghi_dinh() {
    let (mut u, mut k) = mo();
    k.tach(&mut u, Some(NHO));
    let con = u.canh.canh().vat[0].luoi;
    let tai = k.bv.gia.so_tai_luoi;
    let ghi = k.bv.ghi.get(&con).copied().unwrap_or(0);
    let t = Instant::now();
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(1.0) }]);
    k.on_dinh(&mut u);
    assert!(t.elapsed() < Duration::from_secs(30));
    assert_eq!(u.canh.canh().vat[0].luoi, con, "cùng cấu trúc → giữ lưới con");
    assert_eq!(k.bv.gia.so_tai_luoi, tai, "không tải lưới mới");
    assert!(k.bv.ghi.get(&con).copied().unwrap_or(0) > ghi, "chính lưới con (id {con:?}) phải được ghi đỉnh: {:?}", k.bv.ghi);
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

/// Mặc áo giả (tầng Vai) + tóc giả rồi bật Chia nhỏ: (số lưới da, số lưới tóc, số lưới vai).
fn mac_ao_toc_bat(u: &mut UngDungXuong, k: &mut Khung) -> (usize, usize, usize) {
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }, Lenh::ChonToc { cu: None, moi: Some("toc_gia_vua".into()) }]);
    k.on_dinh(u);
    k.tach(u, Some(NHO));
    let n = |t| u.kho.get(&t).map_or(0, |k| k.luoi.len());
    (n(TangId::GanDa), n(TangId::Toc), n(TangId::Vai))
}

#[test]
fn chi_chia_da_va_vai_khong_chia_toc() {
    let (mut u, mut k) = mo();
    let (da, toc, vai) = mac_ao_toc_bat(&mut u, &mut k);
    assert!(da >= 1 && toc >= 1 && vai >= 1, "cần đủ da / tóc / vai: {da} {toc} {vai}");
    let (thuong, bat) = (u.canh.vat.clone(), u.canh.canh().vat.to_vec());
    assert_eq!((thuong.len(), bat.len()), (da + toc + vai, da + toc + vai));
    let doi = |i: usize| bat[i].luoi != thuong[i].luoi;
    assert!(doi(0), "da được chia");
    assert!((1..da).all(|i| !doi(i)), "lưới da khác (mắt, răng…) không chia");
    assert!((da..da + toc).all(|i| !doi(i)), "tóc không chia");
    assert!((da + toc..da + toc + vai).any(doi), "tầng Vai được chia");
}

#[test]
fn doi_id_nguon_mac_coi_bo_luoi_con_cu_va_lap_lai() {
    let (mut u, mut k) = mo();
    let (da, toc, vai) = mac_ao_toc_bat(&mut u, &mut k);
    let vai_con: Vec<_> = u.canh.canh().vat[da + toc..].iter().map(|v| v.luoi).collect();
    assert_eq!(vai_con.len(), vai);
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: false }]);
    k.on_dinh(&mut u);
    assert!(vai_con.iter().all(|id| !k.bv.tam.contains_key(id)), "lưới con của áo đã cởi phải bị bỏ");
    assert!(u.canh.canh().vat.iter().all(|v| k.bv.tam.contains_key(&v.luoi)), "không trỏ lưới đã bỏ");
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    let moi: Vec<_> = u.canh.canh().vat[da + toc..].iter().map(|v| v.luoi).collect();
    assert!(moi.iter().all(|id| k.bv.tam.contains_key(id)) && moi.iter().all(|id| !vai_con.contains(id)), "bảng lập lại trên id mới");
    assert!(u.canh.canh().vat[da + toc..].iter().zip(&u.canh.vat[da + toc..]).any(|(a, b)| a.luoi != b.luoi), "áo mới được chia lại");
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}
