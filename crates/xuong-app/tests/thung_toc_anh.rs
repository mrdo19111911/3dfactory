//! Ảnh cận đỉnh đầu (ẩn, chỉ chụp) cho điều tra đốm da: `THUNG_KIEU=id,id THUNG_KHE=1,3,5 cargo test --offline --profile thu -p xuong-app --test thung_toc_anh -- --ignored --nocapture`.
//! Mỗi kiểu × khe (mm, số khe đẩy tối thiểu sau đặt; 1 = như app) ra `<id>_<khe>mm.png`; thêm `dm` trong THUNG_KHE = tóc thô đặt thẳng lên ĐẦU MẪU (đo H2).
//! `THUNG_GOC` = "huong,nghieng" rad (mặc định 0,0.9: từ trên chếch trước). Ra `THUNG_RA2` (mặc định `_log/dot_1812g/thung_dinh`).
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_app::ngoai_hinh::NgoaiHinh;
use xuong_kieu::kieu::{phap_tuyen, TuyChonDung, Vec3};
use xuong_toc::can_dau_mau::{dat_theo_dau_mau, ma_tran_dau_mau};
use xuong_toc::nguon_toc::the_tu_nhom;
use xuong_toc::toc_the_kieu::phap_khoi;
use xuong_va_cham::kc_hop::KcHop;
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
    fn tieu_de(&self) -> String { "toc".into() }
    fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let anh = self.anh.as_ref().map(|a| bv.tai_anh(a));
            for (l, vl) in &self.luoi {
                let mut vl = vl.clone();
                if let VatLieu::Toc(t) = &mut vl { t.anh_alpha = anh }
                self.vat.push(VatVe { luoi: bv.tai_luoi(l), vat_lieu: vl, hien: true, ma_chon: 0 });
            }
        }
        Canh { vat: &self.vat, den: &self.den, moi_truong: 0.0, nen: Nen::default(), san: false, doan: &[], gizmo: None, khung_day: false, lenh_cam: None, hop: self.hop, co_nguoi: 1.0 }
    }
}

fn lv(dinh: Vec<Vec3>, tam: Vec<[u32; 3]>, uv: Option<Vec<xuong_kieu::kieu::Vec2>>, khoi: bool) -> LuoiVe {
    let mut phap = Vec::new();
    phap_tuyen(&dinh, &tam, &mut phap);
    if khoi { phap_khoi(&dinh, &mut phap) }
    LuoiVe { vi_tri: dinh, phap, uv, tam, dong: false }
}

#[test]
#[ignore = "chụp ảnh, cần dữ liệu thật + GPU"]
fn thung_toc_anh() {
    let goc = xuong_app::ghep::goc_du_an();
    let ra = std::path::PathBuf::from(std::env::var("THUNG_RA2").unwrap_or_else(|_| goc.join("xuong/_log/dot_1812g/thung_dinh").to_string_lossy().into()));
    let (b, _) = toc_tep::doc_tep(&toc_tep::duong(&goc).expect("danh mục"));
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let hop = hop_dau(&nv).unwrap();
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().unwrap().write().unwrap() = b.clone();
    let khes = std::env::var("THUNG_KHE").unwrap_or("1".into());
    let (hg, ng) = std::env::var("THUNG_GOC").ok().and_then(|s| s.split_once(',').map(|(a, c)| (a.parse::<f32>().unwrap(), c.parse::<f32>().unwrap()))).unwrap_or((0.0, 0.9));
    let n = NgoaiHinh::default();
    for id in std::env::var("THUNG_KIEU").expect("THUNG_KIEU").split(',') {
        k.dung(id, &nv).expect("dựng");
        let anh = k.anh(id);
        let vl = VatLieu::Toc(xuong_app::canh::vl_toc(anh.as_deref().map(|a| (0, a)), &n));
        let t = b.tim(id).expect("kiểu danh mục");
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
        let dm = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(t.dau_mau.as_ref().unwrap())).unwrap().nhan_vat, |_| true).luoi;
        for khe in khes.split(',') {
            let (da, toc, khung) = if khe == "dm" {
                let s = |v: &[Vec3]| v.iter().map(|p| *p * 0.1).collect::<Vec<_>>();
                let y = dm.dinh.iter().fold(f32::MIN, |a, p| a.max(p.y)) * 0.1;
                (lv(s(&dm.dinh), dm.tam.clone(), None, false), lv(s(&raw.luoi.dinh), raw.luoi.tam.clone(), Some(raw.uv.clone()), true), (Vec3::new(-0.15, y - 0.2, -0.17), Vec3::new(0.15, y + 0.04, 0.17)))
            } else {
                let m = ma_tran_dau_mau(&dm, hop, &kc).0;
                let (toc, _) = dat_theo_dau_mau(&raw.luoi, m, &kc, khe.parse::<f32>().unwrap() * 1e-3);
                let da = lv(nv.dinh.clone(), nv.tam.iter().copied().filter(|t| t.iter().all(|&i| nv.dinh[i as usize].y > hop.0.y - 0.02 && nv.dinh[i as usize].x.abs() < 0.2)).collect(), None, false);
                (da, lv(toc.dinh, toc.tam, Some(raw.uv.clone()), true), (Vec3::new(-0.17, hop.0.y - 0.16, -0.17), Vec3::new(0.17, hop.1.y + 0.05, 0.17)))
            };
            let mut c1 = Canh1 { luoi: vec![(da, VatLieu::Da(VlDa::default())), (toc, vl.clone())], anh: anh.as_ref().map(|a| a.anh.clone()), vat: vec![], den: vec![Den { bong: true, ..Den::default() }], hop: khung };
            let mut q = MayQuay::default();
            q.ti_le = 0.8;
            q.vua_khung(khung);
            q.khoang_cach *= 0.5;
            q.huong = hg;
            q.nghieng = ng;
            let im = xuong_ve::ve_ngoai(&mut c1, 900, 900, &q, 1.0 / 60.0).expect("vẽ");
            std::fs::write(ra.join(format!("{id}_{khe}mm.png")), xuong_anh::png::ghi_png(&im).unwrap()).unwrap();
        }
    }
}
