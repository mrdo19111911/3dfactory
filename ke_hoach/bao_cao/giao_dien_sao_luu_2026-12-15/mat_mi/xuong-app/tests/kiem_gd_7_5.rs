//! GD-7.5 tóc + vải — TẦNG GIẢ (`KhoTocGia`, `KhoVaiGia`) — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả).
//! Chấm: đổi tóc chỉ bẩn Toc/Ve, trễ ≤ 100 ms (`--release`); id lạ → lỗi ghi nhận, app vẫn chạy, chọn lại được; dồn dập thì huỷ thế hệ cũ;
//! bật/tắt mô phỏng = 1 lệnh bẩn {Vai, Ve}; tệp có món lạ (không xoá được từ UI) không được làm hỏng cả tầng Vai;
//! ghi số đo phần CHỜ MIỀN KHÁC (tóc/áo không theo tư thế). Không chấm "0 xuyên thân" ở tư thế gập (cần VAI-3.5 tạo dáng).
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use xuong_app::gia_ghep::{KhoTocGia, CLIP_GIA};
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::{mo_phong_cua, KhoToc, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::KieuTocXem;
use xuong_kieu::kieu::NhanVat;
use xuong_va_cham::kc_luoi::KcLuoi;

fn app() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    (u, k)
}

fn toc(id: Option<&str>) -> Lenh {
    Lenh::ChonToc { cu: None, moi: id.map(String::from) }
}

fn mac(id: &str, mac: bool) -> Lenh {
    Lenh::MacDo { id: id.into(), mac }
}

fn mo_phong(v: bool) -> Lenh {
    Lenh::BatMoPhongVai(v)
}

#[test]
fn doi_toc_ban_dung_tap_tre_va_hoan_tac() {
    let (mut u, mut k) = app();
    let (xuong0, than0) = (u.kho[&TangId::Xuong].the_he, u.kho[&TangId::Than].the_he);
    u.xu_ly(&[toc(Some("toc_gia_dai"))]);
    assert_eq!(tap(&u), BTreeSet::from([TangId::Toc, TangId::Ve]));
    k.on_dinh(&mut u);
    assert_eq!(u.canh.vat.len(), 2);
    let mut ms = Vec::new();
    for i in 0..60 {
        ms.push(k.tre_lenh(&mut u, &[toc(Some(["toc_gia_ngan", "toc_gia_vua", "toc_gia_dai"][i % 3]))], TangId::Toc));
    }
    println!("[kiem_7_5] đổi tóc → cảnh p50 {:.2} p95 {:.2} max {:.2} ms ({})", phan_vi(&ms, 0.5), phan_vi(&ms, 0.95), phan_vi(&ms, 1.0), if cfg!(debug_assertions) { "debug" } else { "tối ưu" });
    assert!(phan_vi(&ms, 0.95) <= 100.0);
    assert_eq!((u.kho[&TangId::Xuong].the_he, u.kho[&TangId::Than].the_he), (xuong0, than0), "đổi tóc làm tính lại Than/Xuong");
    // hoàn tác về trước tóc đầu tiên: 61 bước → không tóc
    while u.hoan_tac() {}
    k.on_dinh(&mut u);
    assert_eq!(u.du_an, DuAn::default());
    assert_eq!(u.canh.vat.len(), 1, "hoàn tác hết phải bỏ tóc");
}

#[test]
fn id_toc_la_loi_ro_app_van_chay_va_chon_lai_duoc() {
    let (mut u, mut k) = app();
    u.xu_ly(&[toc(Some("toc_gia_vua"))]);
    k.on_dinh(&mut u);
    u.xu_ly(&[toc(Some("khong_co_kieu_toc_nay"))]);
    let ok = u.cho_tinh_xong(HAN);
    k.chay(&mut u);
    println!("[kiem_7_5] id tóc lạ: xong={ok}, vật trên cảnh {}, lỗi {:?}", u.canh.vat.len(), u.nhat_ky.xem().loi.len());
    assert!(u.nhat_ky.so_loi() >= 1, "id lạ mà không ghi lỗi");
    u.xu_ly(&[toc(Some("toc_gia_ngan"))]);
    assert!(cho(&mut u, &mut k));
    assert!(u.do_thi.ban().iter().all(|t| *t == TangId::Ve), "chọn lại tóc đúng mà tầng vẫn bẩn: {:?}", u.do_thi.ban());
    assert_eq!(u.canh.vat.len(), 2);
    u.xu_ly(&[toc(None)]);
    assert!(cho(&mut u, &mut k));
    assert_eq!(u.canh.vat.len(), 1);
}

/// KhoToc chậm + đếm: 300 lệnh đổi tóc dồn dập → thợ bỏ thế hệ cũ, kết quả cuối đúng.
struct TocCham {
    trong: KhoTocGia,
    dem: Arc<AtomicUsize>,
}

impl KhoToc for TocCham {
    fn danh_muc(&self) -> Vec<KieuTocXem> {
        self.trong.danh_muc()
    }
    fn dung(&mut self, id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        self.dem.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(4));
        self.trong.dung(id, nv)
    }
}

#[test]
fn don_dap_300_lenh_doi_toc_huy_the_he() {
    let dem = Arc::new(AtomicUsize::new(0));
    let mut n = NguonGhep::gia();
    n.toc = Box::new(TocCham { trong: KhoTocGia, dem: dem.clone() });
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let ids = ["toc_gia_ngan", "toc_gia_vua", "toc_gia_dai"];
    for i in 0..300 {
        u.xu_ly(&[toc(Some(ids[i % 3]))]);
        if i % 4 == 0 {
            k.chay(&mut u);
        }
    }
    let cuoi = ids[299 % 3];
    assert!(cho(&mut u, &mut k));
    let lan = dem.load(Ordering::SeqCst);
    println!("[kiem_7_5] 300 lệnh đổi tóc dồn dập: dựng tóc {lan} lần");
    assert!(lan < 200, "dựng tóc {lan}/300 lần — không huỷ thế hệ cũ");
    let mut ref_ = KhoTocGia;
    let nv = u.kho[&TangId::Xuong].du_lieu.nhan_vat.clone().unwrap();
    let mong = ref_.dung(cuoi, &nv).unwrap();
    assert_eq!(u.kho[&TangId::Toc].luoi, mong, "tóc hiện ra không phải của lệnh cuối ({cuoi})");
}

#[test]
fn mo_phong_mot_lenh_tap_ban_va_gia_tri_la() {
    let (mut u, mut k) = app();
    u.xu_ly(&[mac("tay_ao_gia", true)]);
    k.on_dinh(&mut u);
    let (than0, xuong0, toc0) = (u.kho[&TangId::Than].the_he, u.kho[&TangId::Xuong].the_he, u.kho[&TangId::Toc].the_he);
    let buoc = u.lich_su.so_buoc_lui();
    u.xu_ly(&[mo_phong(true)]);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc + 1);
    assert_eq!(tap(&u), BTreeSet::from([TangId::Vai, TangId::Ve]));
    k.on_dinh(&mut u);
    assert!(mo_phong_cua(&u.du_an));
    assert_eq!((u.kho[&TangId::Than].the_he, u.kho[&TangId::Xuong].the_he, u.kho[&TangId::Toc].the_he), (than0, xuong0, toc0), "mô phỏng làm tính lại tầng khác");
    // đặt trùng giá trị: không thêm bước, không bẩn
    let buoc = u.lich_su.so_buoc_lui();
    u.xu_ly(&[mo_phong(true)]);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc, "đặt trùng vẫn thêm bước");
    assert!(tap(&u).is_empty(), "đặt trùng làm bẩn {:?}", tap(&u));
    for (v, mong) in [(false, false), (true, true), (false, false)] {
        u.xu_ly(&[mo_phong(v)]);
        assert_eq!(mo_phong_cua(&u.du_an), mong, "giá trị {v:?}");
    }
    // tên thanh `@vai.mo_phong` không còn nghĩa đặc biệt
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Vai, ten: "@vai.mo_phong".into(), cu: None, moi: Some(1.0) }]);
    assert!(!mo_phong_cua(&u.du_an), "tên @ bật được mô phỏng");
    while u.hoan_tac() {}
    k.on_dinh(&mut u);
    assert_eq!(u.du_an, DuAn::default());
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Tệp/mẫu chứa MÓN LẠ (không có trong kho — ví dụ kho đổi sau khi lưu). UI chỉ liệt kê món có trong kho nên người dùng KHÔNG gỡ được món lạ.
/// Mong đợi: bỏ món lạ + báo, món tốt vẫn hiện.
#[test]
fn mon_la_trong_tep_khong_duoc_lam_mat_ca_ao() {
    let (mut u, mut k) = app();
    let mut d = DuAn::default();
    d.do_mac = ["tay_ao_gia", "mon_khong_con_trong_kho"].map(String::from).into();
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../kiem/anh_moi/kiem_dot7/gd_7_5_mon_la_{}.xuong.json", std::process::id()));
    xuong_app::tep::luu(&d, &p).unwrap();
    u.mo(&p).unwrap();
    let ok = u.cho_tinh_xong(HAN);
    k.chay(&mut u);
    let so_ao = u.kho.get(&TangId::Vai).map_or(0, |v| v.luoi.len());
    println!("[kiem_7_5] mở tệp có 1 món tốt + 1 món lạ: xong={ok}, lưới vải hiện {so_ao}, lỗi {}", u.nhat_ky.so_loi());
    assert!(u.nhat_ky.so_loi() >= 1, "món lạ mà không báo");
    assert_eq!(so_ao, 1, "món tốt 'tay_ao_gia' phải vẫn hiện (hiện {so_ao}); món lạ không gỡ được từ UI");
}

/// Ghi số đo phần CHỜ MIỀN KHÁC: tóc/áo tầng giả KHÔNG theo tư thế (đồ thị: Toc, Vai không đọc Dong) → khi gập khuỷu áo ở nguyên chỗ.
#[test]
fn ghi_so_do_ao_khong_theo_tu_the_cho_vai_3_5() {
    let (mut u, mut k) = app();
    u.xu_ly(&[mac("tay_ao_gia", true)]);
    k.on_dinh(&mut u);
    let ao_nghi = vi_tri(&u, TangId::Vai);
    let xuyen = |u: &UngDungXuong| {
        let than = &u.kho[&TangId::GanDa].luoi[0];
        let kc = KcLuoi::moi(&than.vi_tri, &than.tam);
        let ao: Vec<_> = u.kho[&TangId::Vai].luoi.iter().flat_map(|l| l.vi_tri.iter().copied()).collect();
        let s = xuong_vai::do_xuyen::thu_do_xuyen(&ao, &kc, &[]).expect("đo xuyên");
        (s.so_dinh_xuyen, s.xuyen_max_mm, ao.len())
    };
    let (x0, mm0, n) = xuyen(&u);
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::DatGiay(0.5)]);
    k.on_dinh(&mut u);
    let (x1, mm1, _) = xuyen(&u);
    let dich = lech(&ao_nghi, &vi_tri(&u, TangId::Vai));
    println!("[kiem_7_5] áo {n} đỉnh: tư thế nghỉ xuyên {x0} ({mm0:.2} mm); khuỷu 90° xuyên {x1} ({mm1:.2} mm); áo dời theo tư thế {dich:.4} m (tầng giả = 0)");
    assert_eq!(x0, 0, "tư thế nghỉ phải 0 đỉnh xuyên");
}
