//! Chụp ẩn từng kiểu tóc trên đầu Antonia (không cửa sổ): `cargo test --release --offline -p xuong-app --test chup_toc -- --ignored`.
//! Biến môi trường: `TOC_RA` = thư mục ra, `TOC_KIEU` = lọc id (chứa một trong các chuỗi cách nhau dấu phẩy; gồm cả kiểu của
//! danh mục tóc tệp `toc_tep::duong`), `TOC_MAU` = "r,g,b" tuyến tính, `TOC_MUC` = mức đậm nhạt 0..1.
//! `TOC_NANG_MM` = mức thanh "Chân tóc" (mm, vắng: 0).
//! `TOC_GOC` = góc chụp cách nhau dấu phẩy trong truoc,cheo,ben,sau,tren (vắng: cả 5).
//! Chỉ vẽ đầu + cổ + bờ vai: bỏ tam giác dưới ngang xương đòn (đầu xương LeftShoulder − 2 cm) và ngoài |x| = 0,2 m (tay).
use std::path::{Path, PathBuf};
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_app::ngoai_hinh::NgoaiHinh;
use xuong_kieu::kieu::{NhanVat, TenVrm, TuyChonDung, Vec3};
use xuong_ve::kieu::*;

struct Canh1 {
    luoi: Vec<(LuoiVe, VatLieu)>,
    anh: Option<AnhRgba8>,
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
            let anh = self.anh.as_ref().map(|a| bv.tai_anh(a));
            for (l, vl) in &self.luoi {
                let mut vl = vl.clone();
                if let VatLieu::Toc(t) = &mut vl {
                    t.anh_alpha = anh;
                }
                self.vat.push(VatVe { luoi: bv.tai_luoi(l), vat_lieu: vl, hien: true, ma_chon: 0 });
            }
        }
        Canh { vat: &self.vat, den: &self.den, moi_truong: 0.0, nen: Nen::default(), san: false, doan: &[], gizmo: None, khung_day: false, lenh_cam: None, hop: self.hop, co_nguoi: 1.0 }
    }
}

fn bien(t: &str) -> Option<String> {
    std::env::var(t).ok()
}

fn than_tren(nv: &NhanVat, y: f32) -> LuoiVe {
    let mut phap = Vec::new();
    xuong_kieu::kieu::phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    // tay chữ T nằm ngang tầm vai: bỏ cả phần ngoài bờ vai (|x| > 0,2 m) để ảnh bên không bị tay che
    let tam = nv.tam.iter().copied().filter(|t| t.iter().all(|&i| nv.dinh[i as usize].y > y && nv.dinh[i as usize].x.abs() < 0.2)).collect();
    LuoiVe { vi_tri: nv.dinh.clone(), phap, uv: None, tam, dong: false }
}

#[test]
#[ignore = "chụp ảnh, cần dữ liệu thật + GPU"]
fn chup_tung_kieu() {
    let g = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let ra = PathBuf::from(bien("TOC_RA").expect("TOC_RA"));
    std::fs::create_dir_all(&ra).unwrap();
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let hop = hop_dau(&nv).unwrap();
    let mut k = KhoTocThat::moi(g.clone());
    let mut n = NgoaiHinh::default();
    n.mau_toc = bien("TOC_MAU").map(|s| s.split(',').map(|x| x.parse().unwrap()).collect::<Vec<f32>>().try_into().unwrap());
    n.muc.toc = bien("TOC_MUC").map_or(n.muc.toc, |s| s.parse().unwrap());
    // danh mục tóc tệp: đưa cho kho (kho không tự đọc); bảng của kho = 2 cũ → danh mục → gói (mã `an` cũng chụp được qua TOC_KIEU)
    let dm = xuong_app::ghep::toc_tep::duong(&g).map(|p| xuong_app::ghep::toc_tep::doc_tep(&p).0).unwrap_or_default();
    *k.tep().expect("kho thật có kênh danh mục").write().unwrap() = dm;
    let ids = k.danh_muc().into_iter().map(|m| m.id);
    let cat = nv.khung.vrm_xuong(TenVrm::LeftShoulder).map_or(hop.0.y - 0.14, |i| nv.khung.dau(i).y - 0.02);
    println!("cắt thân ở y = {cat:.3} m (hộp đầu y {:.3}…{:.3})", hop.0.y, hop.1.y);
    let goc_chup = bien("TOC_GOC");
    for id in ids.filter(|id| bien("TOC_KIEU").is_none_or(|b| b.split(',').any(|x| id.contains(x)))) {
        let t0 = std::time::Instant::now();
        let mut l = k.dung(&id, &nv).expect("dựng tóc").remove(0);
        if let Some(mm) = bien("TOC_NANG_MM") {
            // thanh "Chân tóc" (mm) qua đúng đường app dùng (`nang_va_day`)
            xuong_app::ghep::toc_vai::nang_toc(std::slice::from_mut(&mut l), &nv, mm.parse().unwrap()).expect("nâng chân tóc");
        }
        println!("{}: {:?}, {} đỉnh, {} tam giác", id, t0.elapsed(), l.vi_tri.len(), l.tam.len());
        let a = k.anh(&id);
        let vl = VatLieu::Toc(xuong_app::canh::vl_toc(a.as_deref().map(|a| (0, a)), &n));
        let da = than_tren(&nv, cat);
        let day = l.vi_tri.iter().fold(hop.0.y - 0.16, |a, p| a.min(p.y)).max(hop.0.y - 0.5);
        let khung = (Vec3::new(-0.17, day, -0.17), Vec3::new(0.17, hop.1.y + 0.05, 0.17));
        let cac_goc = [("truoc", 0.0f32), ("cheo", 40.0), ("ben", 90.0), ("sau", 180.0), ("tren", 20.0)];
        for (ten, goc_do) in cac_goc.into_iter().filter(|(t, _)| goc_chup.as_ref().is_none_or(|g| g.split(',').any(|x| x == *t))) {
            let mut c1 = Canh1 { luoi: vec![(da.clone(), VatLieu::Da(VlDa::default())), (l.clone(), vl.clone())], anh: a.as_ref().map(|a| a.anh.clone()), vat: vec![], den: vec![Den { bong: true, ..Den::default() }], hop: khung };
            let mut q = MayQuay::default();
            q.ti_le = 0.8;
            q.vua_khung(khung);
            q.khoang_cach *= 0.62;
            q.huong = goc_do.to_radians();
            if ten == "tren" {
                q.nghieng = 0.9;
            }
            let anh = xuong_ve::ve_ngoai(&mut c1, 720, 900, &q, 1.0 / 60.0).expect("vẽ");
            std::fs::write(ra.join(format!("{id}_{ten}.png")), xuong_anh::png::ghi_png(&anh).unwrap()).unwrap();
        }
    }
}
