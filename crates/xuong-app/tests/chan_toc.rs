//! Thanh "Chân tóc" (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_CHAN_TOC.md` C-1…C-6): 0 trùng bit, +20 dịch phần trước
//! đúng phép `xuong_toc::nang_chan` (trước dưới chân tóc lên 20 mm, đỉnh / gáy yên), hoàn tác / làm lại, lưu – mở (tệp cũ = 0), tệp xuất có tóc đã nâng, ngoài khoảng bị từ
//! chối, không khung nào trọc khi đang tính lại, kịch bản tìm được thanh theo tên truy cập.
//! Dữ liệu giả: `nhan_vat_a()` (có Head, có da) + "mũ" thử `KhoMu` (nửa cầu từ gốc xương Head phủ xuống trán và gáy,
//! để có đủ đỉnh trước / đỉnh đầu / gáy). Không cần GPU.
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::ghep::toc_vai::nang_toc;
use xuong_app::kieu::{DuAn, KetQuaTang, Lenh, LoiApp, LuoiVe, MayTang, TangId};
use xuong_app::kieu_ghep::{KhoToc, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::{NhanVat, TenVrm};
use xuong_toc::kieu::TruongKc;
use xuong_toc::nang_chan::{nang_va_day, DauNang, PV_GIU, PV_HET};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{UngDung, VatLieu};

const TOC: &str = "toc_gia_vua";

fn tam(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_chan_toc_{ten}_{}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// Một kiểu tóc thử: nửa cầu bán kính 13 cm tâm ở gốc xương Head.
struct KhoMu;

impl KhoToc for KhoMu {
    fn danh_muc(&self) -> Vec<xuong_bang::kieu::KieuTocXem> {
        vec![xuong_bang::kieu::KieuTocXem { id: TOC.into(), ten: "Mũ (thử)".into(), anh_nho: None }]
    }
    fn dung(&mut self, _id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        let h = nv.khung.vrm_xuong(TenVrm::Head).ok_or("không có Head")?;
        Ok(vec![xuong_app::gia_ghep::chom_cau(nv.khung.dau(h), 0.13, 24, 12)])
    }
}

fn nguon() -> NguonGhep {
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())), "giả: nhân vật A + mũ thử");
    n.toc = Box::new(KhoMu);
    n
}

fn cho(u: &mut UngDungXuong) {
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
}

/// App giả đã đội tóc `TOC` (không tính vào Hoàn tác).
fn app() -> UngDungXuong {
    let mut u = UngDungXuong::moi_ghep(nguon(), None);
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(TOC.into()) }]);
    cho(&mut u);
    u
}

fn luoi(u: &UngDungXuong) -> Vec<LuoiVe> {
    u.kho[&TangId::Toc].luoi.clone()
}

fn bit(l: &[LuoiVe]) -> Vec<[u32; 3]> {
    l.iter().flat_map(|x| x.vi_tri.iter().map(|p| p.to_array().map(f32::to_bits))).collect()
}

fn nang(u: &mut UngDungXuong, mm: f32) {
    u.xu_ly(&[Lenh::DatNangToc { cu: u.du_an.toc_nang_mm, moi: mm }]);
    cho(u);
}

#[test]
fn a_bang_0_trung_bit_va_tep_mac_dinh_khong_co_khoa() {
    let mut u = app();
    let goc = luoi(&u);
    assert_eq!(u.du_an.toc_nang_mm, 0.0);
    assert_eq!(u.kho[&TangId::Toc].du_lieu.toc_nang_mm, 0.0);
    // 0 → không đụng gì (lưới giữ nguyên từng bit)
    let mut l = goc.clone();
    nang_toc(&mut l, u.nhan_vat_hien_tai().unwrap(), 0.0).unwrap();
    assert_eq!(bit(&l), bit(&goc));
    // nâng rồi đặt lại 0 → đúng từng bit như chưa từng nâng
    nang(&mut u, 20.0);
    assert_ne!(bit(&luoi(&u)), bit(&goc));
    nang(&mut u, 0.0);
    assert_eq!(bit(&luoi(&u)), bit(&goc), "về 0 phải trùng bit");
    let json = xuong_app::tep::sang_json(&DuAn::default()).unwrap();
    assert!(!json.contains("toc_nang_mm"), "0 thì không ghi khoá (tệp mặc định trùng byte):\n{json}");
}

#[test]
fn b_cong_20_dich_phan_truoc_dinh_va_gay_yen() {
    let mut u = app();
    let goc = luoi(&u);
    let tho = u.kho[&TangId::Toc].du_lieu.toc_tho.as_ref().map(|t| t.0.clone());
    nang(&mut u, 20.0);
    assert_eq!(u.kho[&TangId::Toc].du_lieu.toc_nang_mm, 20.0);
    let (dau, kc) = DauNang::tu_nhan_vat(u.nhan_vat_hien_tai().unwrap()).unwrap();
    // đúng đường app: dịch rồi đẩy khỏi da ≥ 1 mm; sau đó 0 đỉnh trong thân
    let mut mong = goc.clone();
    mong.iter_mut().for_each(|l| nang_va_day(&mut l.vi_tri, &dau, &kc, 0.020));
    assert_eq!(bit(&luoi(&u)), bit(&mong));
    let trong = |l: &[LuoiVe]| l.iter().flat_map(|x| x.vi_tri.iter()).filter(|p| kc.kc(**p).0 < 0.0).count();
    println!("mũ thử: {} đỉnh trong thân trước, {} sau dịch + đẩy", trong(&goc), trong(&luoi(&u)));
    // mũ thử đặt từ xương Head nên lún sâu sẵn (cả trăm đỉnh ở m = 0); 0 đỉnh trong thân trên tóc thật: do_nang_chan.rs
    assert!(trong(&luoi(&u)) < trong(&goc) / 10, "đẩy phải kéo gần hết đỉnh lún ra khỏi thân");
    let moi = luoi(&u);
    assert_eq!(moi.len(), goc.len());
    let (mut du, mut yen, mut giua, mut sau) = (0, 0, 0, 0);
    for (a, b) in goc.iter().zip(&moi) {
        assert_eq!(a.vi_tri.len(), b.vi_tri.len());
        for p in &a.vi_tri {
            let s = dau.do_dich(*p, 0.020);
            assert!((-1e-7..=0.020 + 1e-7).contains(&s));
            du += usize::from((s - 0.020).abs() < 1e-6);
            yen += usize::from(s == 0.0);
            // P-2: vùng tác dụng thu về mép trán. Trước (phương vị ≤ PV_GIU), dưới chân tóc ít nhất 20 mm → lên đúng 20 mm;
            // giữa PV_GIU và PV_HET → 20 mm × trọng số phương vị (mượt, từ hằng công khai); ≥ PV_HET → yên.
            let pv = dau.moc.phuong_vi(*p);
            if p.y <= dau.moc.y_chan(pv) - 0.020 {
                let t = ((pv - PV_GIU) / (PV_HET - PV_GIU)).clamp(0.0, 1.0);
                let w = 1.0 - t * t * (3.0 - 2.0 * t);
                assert!((s - 0.020 * w).abs() < 1e-6, "{p:?} (phương vị {pv}°): {s}, mong {}", 0.020 * w);
                if pv <= PV_GIU {
                    assert!((s - 0.020).abs() < 1e-6, "{p:?}: {s}");
                } else if pv < PV_HET {
                    giua += 1;
                }
            }
            if pv >= PV_HET {
                sau += 1;
            }
            if pv >= PV_HET || p.y >= dau.moc.y(1.0) {
                assert_eq!(s, 0.0, "đỉnh / gáy phải yên: {p:?}");
            }
        }
        assert_eq!((&a.phap, &a.uv, &a.tam), (&b.phap, &b.uv, &b.tam), "chỉ dời vị trí");
    }
    println!("tóc giả: {du} đỉnh dịch đủ 20 mm, {yen} đỉnh yên / {}", goc.iter().map(|l| l.vi_tri.len()).sum::<usize>());
    println!("đỉnh thấp ở phương vị giữa PV_GIU–PV_HET: {giua}; đỉnh ở phương vị ≥ PV_HET: {sau}");
    assert!(giua > 0 && sau > 0, "mũ thử phải có đỉnh ở vùng chuyển tiếp và ở vùng yên");
    assert!(yen > 0 && du > 0, "phải có đỉnh đứng yên (gáy / đỉnh) và đỉnh lên đủ 20 mm (trước, thấp)");
    // lưới thô (đầu vào tìm chân tóc của tóc đung đưa) KHÔNG dịch → tập chân tóc không đổi
    let tho2 = u.kho[&TangId::Toc].du_lieu.toc_tho.as_ref().map(|t| t.0.clone());
    assert_eq!(tho, tho2);
    assert_eq!(u.kho[&TangId::Toc].du_lieu.da_luoi, app().kho[&TangId::Toc].du_lieu.da_luoi, "da (gốc Head) giữ nguyên");
}

#[test]
fn c_hoan_tac_lam_lai_va_tu_choi_ngoai_khoang() {
    let mut u = app();
    let goc = bit(&luoi(&u));
    let buoc0 = u.lich_su.so_buoc_lui();
    nang(&mut u, 20.0);
    let cao = bit(&luoi(&u));
    assert_eq!(u.lich_su.so_buoc_lui(), buoc0 + 1);
    assert!(u.hoan_tac());
    cho(&mut u);
    assert_eq!(u.du_an.toc_nang_mm, 0.0);
    assert_eq!(bit(&luoi(&u)), goc);
    assert!(u.lam_lai());
    cho(&mut u);
    assert_eq!(u.du_an.toc_nang_mm, 20.0);
    assert_eq!(bit(&luoi(&u)), cao);
    for xau in [40.5, -20.5, f32::NAN, f32::INFINITY] {
        u.xu_ly(&[Lenh::DatNangToc { cu: 20.0, moi: xau }]);
        assert_eq!(u.du_an.toc_nang_mm, 20.0, "{xau} phải bị từ chối");
    }
    for bien in [40.0, -20.0] {
        nang(&mut u, bien);
        assert_eq!(u.du_an.toc_nang_mm, bien);
    }
}

#[test]
fn d_luu_mo_giu_gia_tri_tep_cu_ra_0() {
    let p = tam("luu").join("a.json");
    let mut d = DuAn { toc: Some(TOC.into()), toc_nang_mm: 20.0, ..DuAn::default() };
    xuong_app::tep::luu(&d, &p).unwrap();
    assert_eq!(xuong_app::tep::mo(&p).unwrap().toc_nang_mm, 20.0);
    d.toc_nang_mm = 0.0;
    let cu = xuong_app::tep::sang_json(&d).unwrap(); // = tệp đời trước (không có khoá)
    assert!(!cu.contains("toc_nang_mm"));
    assert_eq!(xuong_app::tep::tu_json(&cu).unwrap().toc_nang_mm, 0.0);
}

/// Tập đỉnh (từng bit, đã sắp) của các tam giác nhóm vật liệu tóc trong GLB xuất (đọc bằng `xuong_glb`).
fn dinh_xuat(p: &std::path::Path) -> Vec<[u32; 3]> {
    let doc = xuong_glb::kieu::doc_tep(p).unwrap();
    let nv = &doc.nhan_vat;
    let la_toc = |n: &&xuong_kieu::kieu::NhomLuoi| doc.vat_lieu.get(n.vat_lieu as usize).is_some_and(|v| v.ten.starts_with("toc"));
    let nhom: Vec<_> = nv.nhom.iter().filter(la_toc).collect();
    assert!(!nhom.is_empty(), "tệp xuất phải có tóc");
    let tam = nhom.iter().flat_map(|n| nv.tam[n.tam.start as usize..n.tam.end as usize].iter().flatten());
    tap(tam.map(|&i| nv.dinh[i as usize].to_array().map(f32::to_bits)).collect())
}

fn tap(mut v: Vec<[u32; 3]>) -> Vec<[u32; 3]> {
    v.sort_unstable();
    v.dedup();
    v
}

#[test]
fn e_tep_xuat_co_toc_da_nang() {
    let mut u = app();
    u.thu_muc_xuat = Some(tam("xuat"));
    let truoc = dinh_xuat(&u.xuat_dang(DangXuat::Glb).unwrap());
    assert_eq!(truoc, tap(bit(&luoi(&u))));
    nang(&mut u, 20.0);
    let sau = dinh_xuat(&u.xuat_dang(DangXuat::Glb).unwrap());
    assert_eq!(sau, tap(bit(&luoi(&u))), "tệp xuất = đúng vị trí tóc đang xem (đã dịch)");
    assert_ne!(sau, truoc);
}

/// Tầng bọc ngủ `ms` trước khi tính (như `toc_khung_dau.rs`).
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

fn co_toc(u: &UngDungXuong) -> bool {
    u.canh.vat.iter().any(|v| v.hien && matches!(v.vat_lieu, VatLieu::Toc(_)))
}

#[test]
fn c5_keo_chan_toc_khong_khung_nao_troc() {
    let ms = Arc::new(AtomicU64::new(150));
    let boc = |m: Box<dyn MayTang>| -> Box<dyn MayTang> { if m.tang() == TangId::Toc { Box::new(Cham { may: m, ms: ms.clone() }) } else { m } };
    let mut u = UngDungXuong::moi_voi_may(xuong_app::ghep::tat_ca_voi(nguon()).into_iter().map(boc).collect(), None);
    xuong_app::ung_dung_chay::dat_toc_mo_dau(&mut u, Some(TOC.into()));
    let (ctx, mut bv, mut gio) = (xuong_bang::chay_thu::ctx_moi(), BoVeGia::default(), 0.0);
    let mut chay = |u: &mut UngDungXuong| {
        gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), gio);
        ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut bv);
        xuong_ve::do_khung::het_khung();
        std::thread::sleep(Duration::from_millis(2));
    };
    let t = Instant::now();
    while (u.dang_tinh() || !co_toc(&u)) && t.elapsed() < Duration::from_secs(20) {
        chay(&mut u);
    }
    assert!(co_toc(&u), "{:?}", u.nhat_ky.xem());
    // một lần kéo: nhiều giá trị liên tiếp, tầng Toc chậm hơn khung
    u.xu_ly(&[Lenh::BatDauKeo]);
    let mut troc = 0;
    for mm in 1..=12 {
        u.xu_ly(&[Lenh::DatNangToc { cu: u.du_an.toc_nang_mm, moi: mm as f32 * 2.0 }]);
        (0..3).for_each(|_| { chay(&mut u); troc += usize::from(!co_toc(&u)); });
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    let t = Instant::now();
    while u.dang_tinh() && t.elapsed() < Duration::from_secs(20) {
        chay(&mut u);
        troc += usize::from(!co_toc(&u));
    }
    assert_eq!(troc, 0, "{troc} khung đầu trọc khi kéo Chân tóc");
    assert_eq!(u.du_an.toc_nang_mm, 24.0);
    assert_eq!(u.lich_su.so_buoc_lui(), 1, "một lần kéo = một bước hoàn tác");
}

#[test]
fn kich_ban_tim_va_keo_thanh_chan_toc() {
    let mut u = app();
    let goc = tam("kb");
    let loi = xuong_app::kich_ban::chay_van_ban(&mut u, "cho_xong 20\nthe Tóc\nkeo Chân tóc 20\ncho_xong 20\n", &goc);
    assert_eq!(loi, 0, "kịch bản phải tìm được thanh \"Chân tóc\"");
    assert_eq!(u.du_an.toc_nang_mm, 20.0);
}
