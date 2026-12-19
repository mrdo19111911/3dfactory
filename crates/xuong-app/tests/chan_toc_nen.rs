//! P-4 phía app (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TOC_PHONG.md` P-4): mức nền chân tóc theo kiểu.
//! (a) kho giả (mức nền mặc định 0) ⇒ lưới tầng Tóc trùng từng bit với trước; (b) kho có bảng ⇒ lưới = `nang_toc(nền +
//! thanh)`, `toc_nang_mm` = tổng; kho thật đọc bảng qua kênh danh mục; (c) mục sai bị bỏ riêng; (d) thiếu tệp ⇒ rỗng.
//! Dữ liệu giả: `nhan_vat_a()` + mũ nửa cầu như `tests/chan_toc.rs`. Không cần dữ liệu thật, không GPU.
use std::sync::Arc;
use xuong_app::ghep::chan_toc;
use xuong_app::ghep::toc_vai::{nang_toc, TangToc};
use xuong_app::kieu::{DuAn, KetQuaTang, LuoiVe, MayTang};
use xuong_app::kieu_ghep::{DuLieuTang, KhoToc};
use xuong_kieu::kieu::{NhanVat, TenVrm};

const TOC: &str = "mu_thu";

/// Mũ nửa cầu 13 cm ở gốc xương Head; `nen` = mức nền (None = mặc định của trait).
struct KhoMu(Option<f32>);

impl KhoToc for KhoMu {
    fn danh_muc(&self) -> Vec<xuong_bang::kieu::KieuTocXem> {
        Vec::new()
    }
    fn dung(&mut self, _id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        let h = nv.khung.vrm_xuong(TenVrm::Head).ok_or("không có Head")?;
        Ok(vec![xuong_app::gia_ghep::chom_cau(nv.khung.dau(h), 0.13, 24, 12)])
    }
    fn nang_mac_dinh_mm(&self, id: &str) -> f32 {
        match self.0 {
            Some(v) if id == TOC => v,
            _ => 0.0,
        }
    }
}

fn bit(l: &[LuoiVe]) -> Vec<[u32; 3]> {
    l.iter().flat_map(|x| x.vi_tri.iter().map(|p| p.to_array().map(f32::to_bits))).collect()
}

/// Chạy tầng Tóc với thanh `thanh` mm: (lưới, toc_nang_mm).
fn tinh(kho: KhoMu, nv: &Arc<NhanVat>, thanh: f32) -> (Vec<LuoiVe>, f32) {
    let mut t = TangToc { kho: Box::new(kho) };
    let du_an = DuAn { toc: Some(TOC.into()), toc_nang_mm: thanh, ..Default::default() };
    let xuong = KetQuaTang { du_lieu: DuLieuTang { nhan_vat: Some(nv.clone()), ..Default::default() }, ..Default::default() };
    let kq = t.tinh(&du_an, &[&KetQuaTang::default(), &xuong]).unwrap();
    (kq.luoi, kq.du_lieu.toc_nang_mm)
}

/// Lưới mong đợi: `dung` rồi `nang_toc(mm)`.
fn mong(nv: &NhanVat, mm: f32) -> Vec<LuoiVe> {
    let mut l = KhoMu(None).dung(TOC, nv).unwrap();
    nang_toc(&mut l, nv, mm).unwrap();
    l
}

fn tam(ten: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_chan_toc_nen_{ten}_{}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn a_kho_gia_trung_bit() {
    let nv = Arc::new(xuong_vrm::gia::nhan_vat_a());
    for thanh in [0.0, 12.0, -8.0] {
        let (l, mm) = tinh(KhoMu(None), &nv, thanh);
        assert_eq!(bit(&l), bit(&mong(&nv, thanh)), "thanh {thanh}");
        assert_eq!(mm, thanh);
    }
    let (l0, _) = tinh(KhoMu(None), &nv, 0.0);
    assert_eq!(bit(&l0), bit(&KhoMu(None).dung(TOC, &nv).unwrap()), "mức 0: không đụng lưới");
    assert_eq!(xuong_app::gia_ghep::KhoTocGia.nang_mac_dinh_mm("toc_gia_vua"), 0.0);
}

#[test]
fn b_kho_co_bang_nen_cong_thanh() {
    let nv = Arc::new(xuong_vrm::gia::nhan_vat_a());
    for (nen, thanh) in [(8.0, 0.0), (8.0, 12.0), (-11.8, 5.0)] {
        let (l, mm) = tinh(KhoMu(Some(nen)), &nv, thanh);
        assert_eq!(mm, nen + thanh);
        assert_eq!(bit(&l), bit(&mong(&nv, nen + thanh)), "nền {nen} thanh {thanh}");
        assert_ne!(bit(&l), bit(&mong(&nv, thanh)), "nền phải có tác dụng");
    }
    // kho thật: bảng đi cùng danh mục qua kênh `KhoToc::tep`
    let mut kho = xuong_app::ghep::toc_that::KhoTocThat::moi(tam("kho"));
    assert_eq!(kho.nang_mac_dinh_mm("mh_a"), 0.0);
    kho.tep().unwrap().write().unwrap().chan_toc.insert("mh_a".into(), 25.7);
    assert_eq!((kho.nang_mac_dinh_mm("mh_a"), kho.nang_mac_dinh_mm("mh_b")), (25.7, 0.0));
    kho.dat_dinh_mat(Arc::from(vec![1u32, 2, 3]));
}

#[test]
fn c_muc_sai_bo_rieng() {
    let (b, loi) = chan_toc::doc("dich_mm = 50.0\n[muc]\nmh_a = 25.7\nmh_b = nan\nmh_c = 81.0\nmh_d = -60\nmh_e = -60.5\nmh_f = inf\nmh_g = 80\n");
    let mut k: Vec<_> = b.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    k.sort_by(|a, b| a.0.cmp(b.0));
    assert_eq!(k, [("mh_a", 25.7), ("mh_d", -60.0), ("mh_g", 80.0)]);
    assert_eq!(loi.len(), 4, "{loi:?}");
    assert!(loi.iter().all(|e| !e.contains('\n')), "{loi:?}");
    for id in ["mh_b", "mh_c", "mh_e", "mh_f"] {
        assert!(loi.iter().any(|e| e.contains(id)), "{id}: {loi:?}");
    }
    // tệp thật trong thư mục tạm, đúng đường cạnh danh mục
    let d = tam("c");
    let dm = d.join("danh_muc.toml");
    assert_eq!(chan_toc::duong(&dm), d.join("chan_toc.toml"));
    std::fs::write(chan_toc::duong(&dm), "dich_mm = 50.0\n[muc]\nmh_a = 1.5\nmh_b = 100\n").unwrap();
    let (b, loi) = chan_toc::doc_tep(&chan_toc::duong(&dm));
    assert_eq!((b.get("mh_a").copied(), b.len(), loi.len()), (Some(1.5), 1, 1), "{loi:?}");
    assert!(loi[0].contains("chan_toc.toml") && loi[0].contains("mh_b"), "{loi:?}");
    // tệp hỏng ⇒ rỗng + lỗi
    std::fs::write(chan_toc::duong(&dm), "[muc\n").unwrap();
    let (b, loi) = chan_toc::doc_tep(&chan_toc::duong(&dm));
    assert!(b.is_empty() && loi.len() == 1, "{loi:?}");
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn d_thieu_tep_bang_rong() {
    let d = tam("d");
    let (b, loi) = chan_toc::doc_tep(&d.join("khong_co").join("chan_toc.toml"));
    assert!(b.is_empty() && loi.is_empty());
    assert!(chan_toc::doc("").0.is_empty());
    std::fs::remove_dir_all(&d).ok();
}
