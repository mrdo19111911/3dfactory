//! G-6: bảng làm sắc alpha + chọn theo cờ. Giá trị mong đợi tính tay: a'·255 = 8·byte − 586,5, kẹp 0..255, tròn nửa lên.
use std::borrow::Cow;
use xuong_app::lam_sac::{bang_tra, chon, lam_sac};
use xuong_kieu::vat_lieu::AnhRgba8;

fn anh(dl: Vec<u8>, r: u32, c: u32) -> AnhRgba8 {
    AnhRgba8 { rong: r, cao: c, dl, srgb: true }
}

#[test]
fn bang_tra_dung() {
    let b = bang_tra();
    // 0 → −586,5 → 0; 0,29·255≈74 → 5,5 → 6; 0,35·255≈89 → 125,5 → 126; 0,41·255≈105 → 253,5 → 254; 255 → kẹp 255
    for (vao, ra) in [(0usize, 0u8), (74, 6), (89, 126), (105, 254), (255, 255)] {
        assert_eq!(b[vao], ra, "alpha {vao}");
    }
    assert!(b.windows(2).all(|w| w[0] <= w[1]), "đơn điệu");
}

#[test]
fn rgb_giu_va_anh_vao_khong_doi() {
    let dl: Vec<u8> = (0..4 * 16).map(|i| (i * 37 % 256) as u8).collect();
    let g = anh(dl.clone(), 4, 4);
    let ra = lam_sac(&g);
    assert_eq!(g.dl, dl, "ảnh vào không bị sửa");
    let b = bang_tra();
    for (p, q) in dl.chunks_exact(4).zip(ra.dl.chunks_exact(4)) {
        assert_eq!(p[..3], q[..3]);
        assert_eq!(q[3], b[p[3] as usize]);
    }
    assert_eq!((ra.rong, ra.cao, ra.srgb), (4, 4, true));
}

#[test]
fn co_tat_tra_anh_goc() {
    let g = anh(vec![1, 2, 3, 100, 9, 8, 7, 200], 2, 1);
    match chon(&g, false) {
        Cow::Borrowed(r) => assert!(std::ptr::eq(r, &g)),
        Cow::Owned(_) => panic!("cờ tắt không được sao chép"),
    }
    let bat = chon(&g, true);
    assert!(matches!(bat, Cow::Owned(_)));
    assert_eq!(bat.dl, lam_sac(&g).dl);
    assert_eq!(g.dl[3], 100);
}

#[test]
fn thoi_gian_2048() {
    let g = anh((0..2048 * 2048 * 4).map(|i| (i % 251) as u8).collect(), 2048, 2048);
    let t = std::time::Instant::now();
    let r = lam_sac(&g);
    println!("làm sắc 2048²: {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
    assert_eq!(r.dl.len(), g.dl.len());
}

// ---- G-6 (b): ảnh vào tệp XUẤT không đổi khi cờ `lam_sac` bật, trên đường mã thật (`DuLieuCanh::cap_nhat` → `kem_toc`) ----

use std::sync::Arc;
use xuong_app::canh::DuLieuCanh;
use xuong_app::ghep::xuat_gop::kem_toc;
use xuong_app::kieu::{KetQuaTang, NgoaiHinh, TangId};
use xuong_toc::toc_the_kieu::AnhToc;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{BoVe, IdAnh, IdLuoi, LuoiVe, Vec3};

/// `BoVeGia` + bản sao các ảnh được tải lên "GPU".
#[derive(Default)]
struct GhiAnh {
    gia: BoVeGia,
    da_tai: Vec<AnhRgba8>,
}

impl BoVe for GhiAnh {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        self.gia.tai_luoi(l)
    }
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) {
        self.gia.ghi_dinh(id, dau, vi_tri, phap)
    }
    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh {
        self.da_tai.push(a.clone());
        self.gia.tai_anh(a)
    }
    fn bo(&mut self, id: IdLuoi) {
        self.gia.bo(id)
    }
    fn bo_anh(&mut self, id: IdAnh) {
        self.gia.bo_anh(id)
    }
}

/// PNG nhét vào `ghi_chu["anh_toc"]` của nhân vật khi xuất kèm tóc.
fn png_xuat(anh: &AnhToc) -> String {
    let mut nv = xuong_vrm::gia::nhan_vat_a();
    kem_toc(&mut nv, anh, &NgoaiHinh::default(), None).expect("kem_toc");
    nv.ghi_chu.get("anh_toc").cloned().expect("có ảnh tóc trong tệp xuất")
}

#[test]
fn anh_xuat_khong_doi_khi_bat_lam_sac() {
    // alpha trải qua dải bị làm sắc (0,29…0,41) và ngoài dải ⇒ `lam_sac` chắc chắn đổi dữ liệu GPU
    let dl: Vec<u8> = (0..8 * 8).flat_map(|i| [200u8, (i * 3) as u8, 40, 60 + (i as u8 * 2) % 80]).collect();
    let anh = AnhToc { anh: anh(dl.clone(), 8, 8), trung_binh: [0.5, 0.4, 0.3], mau_goc: [0.5, 0.4, 0.3], lam_sac: true };
    let tat = AnhToc { lam_sac: false, ..anh.clone() };
    let truoc = png_xuat(&anh);
    assert_eq!(truoc, png_xuat(&tat), "cờ không được ảnh hưởng tệp xuất");

    // G-12 (thay G-6 ở khâu vẽ): đường thật lên máy vẽ `DuLieuCanh::cap_nhat` → `dat_anh_toc` → `lam_sac::anh_len_gpu`
    let arc = Arc::new(anh);
    let mut kq = KetQuaTang { tang: Some(TangId::Toc), the_he: 1, ..Default::default() };
    kq.luoi.push(LuoiVe { vi_tri: vec![Vec3::ZERO, Vec3::X, Vec3::Y], phap: vec![Vec3::Z; 3], uv: None, tam: vec![[0, 1, 2]], dong: false });
    kq.du_lieu.toc_anh = Some(arc.clone());
    let (mut canh, mut bv) = (DuLieuCanh::default(), GhiAnh::default());
    assert!(canh.cap_nhat(&[&kq], &mut bv));
    assert_eq!(bv.da_tai.len(), 1, "ảnh tóc lên máy vẽ đúng một lần");
    assert_eq!((bv.da_tai[0].rong, bv.da_tai[0].cao), (8, 8));
    assert_eq!(bv.da_tai[0].dl, dl, "lên máy vẽ ảnh GỐC (không làm sắc; kiểu danh mục vẽ hai lượt)");
    // ... còn `AnhToc.anh` (nguồn của đường xuất) vẫn đúng từng byte, và tệp xuất không đổi
    assert_eq!(arc.anh.dl, dl, "làm sắc chỉ làm trên bản tạm");
    assert_eq!(png_xuat(&arc), truoc, "tệp xuất sau khi đã vẽ trùng byte với trước");
}

// ---- G-12 (a): `anh_len_gpu` trả ảnh gốc (không sao chép) + đúng một dòng nhật ký cho kiểu danh mục; `vl_toc` theo cờ ----

use xuong_app::lam_sac::anh_len_gpu;

fn anh_toc(r: u32, c: u32, lam_sac: bool) -> AnhToc {
    AnhToc { anh: anh(vec![7; (r * c * 4) as usize], r, c), trung_binh: [0.5; 3], mau_goc: [0.5, 0.4, 0.3], lam_sac }
}

/// Số dòng nhật ký (tệp đang ghi) chứa `chuoi`; None = nhật ký tắt.
fn dem_dong(chuoi: &str) -> Option<usize> {
    Some(std::fs::read_to_string(xuong_nhat_ky::duong()?).ok()?.lines().filter(|d| d.contains(chuoi)).count())
}

#[test]
fn anh_len_gpu_anh_goc_va_mot_dong_nhat_ky() {
    let bat = xuong_nhat_ky::mo(&std::env::temp_dir().join("xuong_lam_sac_g12")).is_some();
    // cỡ ảnh riêng của bài này ⇒ đếm dòng không lẫn với bài khác chạy song song
    let (dm, cu) = (anh_toc(3, 7, true), anh_toc(5, 9, false));
    let dong = "vẽ mép hai lượt: ảnh gốc 3×7 lên GPU (không làm sắc), ngưỡng đặc 0,50, mép trộn a/0,50";
    let (t0, k0) = (dem_dong(dong), dem_dong("ảnh gốc 5×9"));
    for a in [&dm, &cu] {
        match anh_len_gpu(a) {
            Cow::Borrowed(r) => assert!(std::ptr::eq(r, &a.anh), "phải là chính ảnh gốc"),
            Cow::Owned(_) => panic!("không được sao chép / làm sắc"),
        }
    }
    if bat {
        assert_eq!(dem_dong(dong).unwrap() - t0.unwrap(), 1, "kiểu danh mục: đúng một dòng");
        assert_eq!(dem_dong("ảnh gốc 5×9"), k0, "kiểu khác: không nhật ký");
    }
}

#[test]
fn vl_toc_bat_hai_luot_theo_co() {
    use xuong_app::canh::vl_toc;
    let n = NgoaiHinh::default();
    let (dm, cu) = (anh_toc(4, 4, true), anh_toc(4, 4, false));
    assert!(vl_toc(Some((3, &dm)), &n).hai_luot);
    assert!(!vl_toc(Some((3, &cu)), &n).hai_luot);
    assert!(!vl_toc(None, &n).hai_luot);
    assert_eq!(xuong_ve::kieu::VlToc { hai_luot: false, ..vl_toc(Some((3, &dm)), &n) }, vl_toc(Some((3, &cu)), &n), "cờ chỉ đổi hai_luot");
}

/// G-6 (c), dữ liệu thật + GPU ẩn: "chỉ số lấm tấm" = số điểm ảnh lệch > 40 so với trung bình 4 láng giềng, trong vùng khác
/// nền (> 10), ảnh chụp TRƯỚC 720×900 của đầu Antonia + tóc. Đúng định nghĩa `metr` ở
/// `_log/dot_1812g/luoi_trong/so_4kieu.py` (cột "speckle px"), dựng ảnh đúng như `luoi_trong_thu.rs::chup_luoi_trong` (góc `truoc`).
/// Cờ tắt = ảnh gốc `AnhToc.anh`; bật = `lam_sac::chon(.., true)` (đúng hàm `canh.rs::dat_anh_toc` đẩy lên máy vẽ).
mod lam_tam {
    use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
    use xuong_app::kieu_ghep::KhoToc;
    use xuong_app::lam_sac::chon;
    use xuong_app::ngoai_hinh::NgoaiHinh;
    use xuong_kieu::kieu::{NhanVat, TenVrm, TuyChonDung, Vec3};
    use xuong_ve::kieu::{AnhRgba8, BoVe, Canh, Den, LuoiVe, MayQuay, Nen, UngDung, VatLieu, VatVe, VlDa};

    struct Canh1 {
        luoi: Vec<(LuoiVe, VatLieu)>,
        anh: AnhRgba8,
        vat: Vec<VatVe>,
        den: Vec<Den>,
        hop: (Vec3, Vec3),
    }

    impl UngDung for Canh1 {
        fn giao_dien(&mut self, _: &egui::Context) {}
        fn tieu_de(&self) -> String {
            "toc".into()
        }
        fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
            if self.vat.is_empty() {
                let anh = bv.tai_anh(&self.anh);
                for (l, vl) in &self.luoi {
                    let mut vl = vl.clone();
                    if let VatLieu::Toc(t) = &mut vl {
                        t.anh_alpha = Some(anh);
                    }
                    self.vat.push(VatVe { luoi: bv.tai_luoi(l), vat_lieu: vl, hien: true, ma_chon: 0 });
                }
            }
            Canh { vat: &self.vat, den: &self.den, moi_truong: 0.0, nen: Nen::default(), san: false, doan: &[], gizmo: None, khung_day: false, lenh_cam: None, hop: self.hop, co_nguoi: 1.0 }
        }
    }

    /// Đầu + cổ + bờ vai (bỏ tam giác dưới `y` và ngoài |x| = 0,2 m), như `than_tren` của `luoi_trong_thu.rs`.
    fn than_tren(nv: &NhanVat, y: f32) -> LuoiVe {
        let mut phap = Vec::new();
        xuong_kieu::kieu::phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
        let tam = nv.tam.iter().copied().filter(|t| t.iter().all(|&i| nv.dinh[i as usize].y > y && nv.dinh[i as usize].x.abs() < 0.2)).collect();
        LuoiVe { vi_tri: nv.dinh.clone(), phap, uv: None, tam, dong: false }
    }

    /// Số điểm ảnh lấm tấm (định nghĩa `metr` của `so_4kieu.py`; RGB, bỏ viền 1 điểm).
    fn lam_tam(a: &AnhRgba8) -> usize {
        let (w, h) = (a.rong as usize, a.cao as usize);
        let px = |x: usize, y: usize| -> [f32; 3] { std::array::from_fn(|c| a.dl[(y * w + x) * 4 + c] as f32) };
        let bg = px(2, 2);
        let mut n = 0;
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let p = px(x, y);
                if (0..3).map(|c| (p[c] - bg[c]).abs()).fold(0.0, f32::max) <= 10.0 {
                    continue;
                }
                let (l, r, t, d) = (px(x - 1, y), px(x + 1, y), px(x, y - 1), px(x, y + 1));
                if (0..3).map(|c| (p[c] - (l[c] + r[c] + t[c] + d[c]) / 4.0).abs()).fold(0.0, f32::max) > 40.0 {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    #[ignore = "dữ liệu thật (danh mục tóc, Antonia) + vẽ GPU ẩn; chạy: cargo test --offline --profile thu -p xuong-app --test lam_sac -- --ignored --nocapture lam_tam"]
    fn lam_sac_giam_mot_nua_lam_tam() {
        let g = xuong_app::ghep::goc_du_an();
        let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).expect("nạp Antonia");
        let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
        let hop = hop_dau(&nv).unwrap();
        let mut k = KhoTocThat::moi(g.clone());
        let n = NgoaiHinh::default();
        let dm = xuong_app::ghep::toc_tep::duong(&g).map(|p| xuong_app::ghep::toc_tep::doc_tep(&p).0).unwrap_or_default();
        *k.tep().expect("kho thật có kênh danh mục").write().unwrap() = dm;
        let cat = nv.khung.vrm_xuong(TenVrm::LeftShoulder).map_or(hop.0.y - 0.14, |i| nv.khung.dau(i).y - 0.02);
        let mut truot = Vec::new();
        for id in ["mh_elvs_katherine_hair", "mh_culturalibre_hair_01"] {
            let l = k.dung(id, &nv).unwrap_or_else(|e| panic!("{id}: {e:?}")).remove(0);
            let a = k.anh(id).unwrap_or_else(|| panic!("{id}: không có ảnh sợi"));
            assert!(a.lam_sac, "{id}: kiểu danh mục phải bật lam_sac");
            let vl = VatLieu::Toc(xuong_app::canh::vl_toc(Some((0, &a)), &n));
            let day = l.vi_tri.iter().fold(hop.0.y - 0.16, |m, p| m.min(p.y)).max(hop.0.y - 0.5);
            let khung = (Vec3::new(-0.17, day, -0.17), Vec3::new(0.17, hop.1.y + 0.05, 0.17));
            let so = |bat: bool| {
                let mut c1 = Canh1 { luoi: vec![(than_tren(&nv, cat), VatLieu::Da(VlDa::default())), (l.clone(), vl.clone())], anh: chon(&a.anh, bat).into_owned(), vat: vec![], den: vec![Den { bong: true, ..Den::default() }], hop: khung };
                let mut q = MayQuay::default();
                q.ti_le = 0.8;
                q.vua_khung(khung);
                q.khoang_cach *= 0.62;
                q.huong = 0.0;
                lam_tam(&xuong_ve::ve_ngoai(&mut c1, 720, 900, &q, 1.0 / 60.0).expect("vẽ"))
            };
            let (tat, bat) = (so(false), so(true));
            println!("LAM_TAM {id}: tắt {tat} → bật {bat} ({:.1} %)", 100.0 * bat as f32 / tat.max(1) as f32);
            if bat * 2 > tat {
                truot.push(id);
            }
        }
        assert!(truot.is_empty(), "không giảm ≥ một nửa: {truot:?}");
    }
}
