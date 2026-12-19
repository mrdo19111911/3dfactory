//! Xem trước phép Tách (`tach_xem_canh.rs`, hợp đồng T-5 / T-7 g–j): popup mở với ngưỡng nháp → tô cam tam giác vượt,
//! đếm; không đổi dự án / lịch sử / `canh.chia`; đóng popup → cảnh như cũ, bộ đệm được trả. Dữ liệu giả, không GPU.
use std::collections::BTreeMap;
use std::time::Duration;
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::tach::tham_so_tach;
use xuong_app::tach_xem_canh::TACH_MAU;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::NguongTach;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{AnhRgba8, BoVe, IdAnh, IdLuoi, LuoiVe, UngDung, VatLieu, Vec3};

/// `BoVeGia` + số tam giác của từng lưới còn sống.
#[derive(Default)]
struct Dem {
    gia: BoVeGia,
    tam: BTreeMap<IdLuoi, usize>,
}

impl BoVe for Dem {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        let id = self.gia.tai_luoi(l);
        self.tam.insert(id, l.tam.len());
        id
    }
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) {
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
    fn chay(&mut self, u: &mut UngDungXuong) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
    }
    fn lenh(&mut self, u: &mut UngDungXuong, l: Lenh) {
        u.xu_ly(&[l]);
        self.chay(u);
        self.chay(u);
    }
    fn nhap(&mut self, u: &mut UngDungXuong, n: Option<NguongTach>) {
        self.lenh(u, Lenh::Xem(LenhXem::TachNhap(n)));
    }
}

fn mo() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: Dem::default(), gio: 0.0 };
    assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
    k.chay(&mut u);
    k.chay(&mut u);
    assert!(!u.canh.vat.is_empty());
    (u, k)
}

fn ng(canh_mm: f32, goc_do: f32) -> NguongTach {
    NguongTach { canh_mm, goc_do }
}

fn so_vuot(u: &UngDungXuong) -> Option<usize> {
    u.xem.goc_nhin.tach.so_vuot
}

fn so_cam(u: &UngDungXuong) -> usize {
    let cam = VatLieu::Don(TACH_MAU.map(|c| c as f32 / 255.0));
    u.canh.canh().vat.iter().filter(|v| v.vat_lieu == cam).count()
}

#[test]
fn popup_dong_canh_y_nhu_cu() {
    let (mut u, mut k) = mo();
    let thuong = u.canh.vat.clone();
    let (tai, bo) = (k.bv.gia.so_tai_luoi, k.bv.gia.so_bo);
    k.chay(&mut u);
    assert_eq!(u.canh.canh().vat.to_vec(), thuong);
    assert_eq!((k.bv.gia.so_tai_luoi, k.bv.gia.so_bo), (tai, bo), "popup đóng → không đụng bộ vẽ");
    assert!(so_vuot(&u).is_none() && u.canh.xt.vat.is_empty());
}

#[test]
fn nhap_khac_ap_dem_va_to_cam_khong_doi_du_an() {
    let (mut u, mut k) = mo();
    let thuong = u.canh.vat.clone();
    let (du_an, lui, toi) = (u.du_an.clone(), u.lich_su.so_buoc_lui(), u.lich_su.so_buoc_toi());
    let chia = (u.canh.chia.bat, u.canh.chia.ts, u.canh.chia.vat.clone(), u.canh.chia.so_tam());
    k.nhap(&mut u, Some(ng(1.0, 2.0)));
    let n = so_vuot(&u).expect("đang xem trước");
    assert!(n > 0, "lưới cong phải có tam giác vượt ngưỡng nhẹ nhất");
    assert!(so_cam(&u) >= 1, "có vật màu cam");
    // tổng tam giác các lưới vẽ = tam giác gốc (chỉ tách phần, không thêm)
    let tong = |v: &[xuong_ve::kieu::VatVe]| v.iter().filter(|v| v.hien).map(|v| k.bv.tam[&v.luoi]).sum::<usize>();
    assert_eq!(tong(&u.canh.canh().vat), tong(&thuong));
    let cam: usize = u.canh.canh().vat.iter().filter(|v| v.vat_lieu == VatLieu::Don(TACH_MAU.map(|c| c as f32 / 255.0))).map(|v| k.bv.tam[&v.luoi]).sum();
    assert_eq!(cam, n, "số tam giác cam = số đếm");
    assert_eq!(u.du_an, du_an, "không đổi dự án");
    assert_eq!((u.lich_su.so_buoc_lui(), u.lich_su.so_buoc_toi()), (lui, toi), "không vào lịch sử");
    assert_eq!((u.canh.chia.bat, u.canh.chia.ts, u.canh.chia.vat.clone(), u.canh.chia.so_tam()), chia, "không đổi canh.chia");
    assert_eq!(u.canh.vat, thuong, "`vat` thường không đổi");
    // đo bằng thư viện cho cùng kết quả
    let ts = tham_so_tach(ng(1.0, 2.0));
    let mut dung = 0;
    for (t, ds) in [xuong_app::kieu::TangId::GanDa, xuong_app::kieu::TangId::Vai].iter().filter_map(|t| u.kho.get(t).map(|k| (*t, &k.luoi))) {
        for (i, l) in ds.iter().enumerate() {
            if t == xuong_app::kieu::TangId::Vai || i == 0 {
                dung += xuong_chia::so_do_tach(&l.vi_tri, &l.tam, &ts).vuot(&ts).iter().filter(|&&b| b).count();
            }
        }
    }
    assert_eq!(n, dung, "khớp so_do_tach(..).vuot(..) trên các lưới được chia");
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn dong_popup_tra_bo_dem_va_canh_nhu_truoc() {
    let (mut u, mut k) = mo();
    let thuong = u.canh.vat.clone();
    let song = k.bv.tam.len();
    k.nhap(&mut u, Some(ng(1.0, 2.0)));
    assert!(k.bv.tam.len() > song, "lưới con được tải");
    k.nhap(&mut u, None);
    assert!(so_vuot(&u).is_none());
    assert_eq!(u.canh.canh().vat.to_vec(), thuong, "cảnh trùng như trước khi mở");
    assert_eq!(k.bv.tam.len(), song, "mọi lưới con bị trả");
    assert!(u.canh.xt.vat.is_empty());
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn doi_nguong_doi_so_dem_nang_nguong_khong_tang() {
    let (mut u, mut k) = mo();
    k.nhap(&mut u, Some(ng(1.0, 2.0)));
    let nhe = so_vuot(&u).unwrap();
    k.nhap(&mut u, Some(ng(1.0, 20.0)));
    let chat = so_vuot(&u).unwrap();
    assert!(chat < nhe, "nâng ngưỡng góc: {nhe} → {chat}");
    k.nhap(&mut u, Some(ng(50.0, 2.0)));
    let dai = so_vuot(&u).unwrap();
    assert!(dai <= nhe, "nâng ngưỡng cạnh: {nhe} → {dai}");
    k.nhap(&mut u, Some(ng(1.0, 2.0)));
    assert_eq!(so_vuot(&u), Some(nhe), "quay lại ngưỡng cũ → số cũ");
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn nhap_bang_ap_khong_xem_truoc() {
    let (mut u, mut k) = mo();
    let n = ng(1.0, 2.0);
    k.lenh(&mut u, Lenh::DatTach { cu: None, moi: Some(n) });
    assert_eq!(u.du_an.tach, Some(n), "dự án đã áp ngưỡng");
    k.nhap(&mut u, Some(n));
    assert!(so_vuot(&u).is_none(), "nháp == ap → không xem trước");
    assert!(!u.canh.xt.bat() && u.canh.xt.vat.is_empty());
    assert_eq!(u.canh.canh().vat.to_vec(), u.canh.chia.vat, "cảnh là lưới đã tách");
    assert_eq!(so_cam(&u), 0);
    k.nhap(&mut u, Some(ng(1.0, 20.0)));
    assert!(so_vuot(&u).is_some(), "nháp khác ap → xem trước trên lưới gốc");
}

#[test]
fn dang_hoan_chua_do_thi_so_vuot_none_roi_co_so_khi_het_hoan() {
    let (mut u, mut k) = mo();
    u.xu_ly(&[Lenh::BatDauKeo]); // đang kéo ⇒ hoãn: lưới chưa được đo
    k.nhap(&mut u, Some(ng(1.0, 2.0)));
    k.chay(&mut u);
    assert_eq!(so_vuot(&u), None, "chưa đo xong thì không có số (không phải Some(0))");
    assert_eq!(so_cam(&u), 0);
    u.xu_ly(&[Lenh::KetThucKeo]);
    for _ in 0..20 {
        k.chay(&mut u);
    }
    assert!(so_vuot(&u).is_some_and(|n| n > 0), "hết hoãn ⇒ có số: {:?}", so_vuot(&u));
    assert!(k.bv.gia.loi.is_empty(), "{:?}", k.bv.gia.loi);
}

#[test]
fn bat_lech_phap_tuyen_van_ra_vat_cua_xem_truoc() {
    let (mut u, mut k) = mo();
    k.lenh(&mut u, Lenh::Xem(LenhXem::LechPhapTuyen(true)));
    assert!(u.canh.lpt.bat, "Lệch pháp tuyến bật");
    k.nhap(&mut u, Some(ng(1.0, 2.0)));
    assert!(u.canh.xt.bat() && !u.canh.xt.vat.is_empty());
    assert_eq!(u.canh.canh().vat.to_vec(), u.canh.xt.vat, "xem trước đứng trước Lệch pháp tuyến");
    assert!(so_cam(&u) >= 1);
    k.nhap(&mut u, None);
    assert_eq!(u.canh.canh().vat.to_vec(), u.canh.lpt.vat, "đóng popup → trả cho Lệch pháp tuyến");
}
