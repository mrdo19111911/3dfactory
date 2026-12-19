//! Bước 5: ảnh ẩn trước / sau (mặc "bo_cong_so"; chỉ đầu + cổ + bờ vai). Ra `<OM_ANH>/<id>_<truoc|sau>_<tren|ben>.png`.
use std::path::Path;
use xuong_app::ghep::vai_that::KhoVaiThat;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::{KhoToc, KhoVai};
use xuong_app::ngoai_hinh::NgoaiHinh;
use xuong_kieu::kieu::{phap_tuyen, TenVrm, Vec2, Vec3};
use xuong_toc::do_can::day_va_do;
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_toc::toc_the_kieu::phap_khoi;
use xuong_ve::kieu::*;

use super::chung::{lech, Chung};
use super::nan::{nan_theo_dau, ThamSoNan};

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

fn lv(dinh: Vec<Vec3>, tam: Vec<[u32; 3]>, uv: Option<Vec<Vec2>>, khoi: bool) -> LuoiVe {
    let mut phap = Vec::new();
    phap_tuyen(&dinh, &tam, &mut phap);
    if khoi { phap_khoi(&dinh, &mut phap) }
    LuoiVe { vi_tri: dinh, phap, uv, tam, dong: false }
}

/// Bỏ tam giác dưới `y` hoặc ngoài |x| = 0,2 m (tay), như `chup_toc.rs`.
fn cat(mut l: LuoiVe, y: f32) -> LuoiVe {
    let d = &l.vi_tri;
    l.tam = l.tam.iter().copied().filter(|t| t.iter().all(|&i| d[i as usize].y > y && d[i as usize].x.abs() < 0.2)).collect();
    l
}

pub fn chay(c: &Chung, ts: &ThamSoNan, ids: &[&str], ra: &Path) {
    std::fs::create_dir_all(ra).unwrap();
    let nv = &c.nv;
    let y_cat = nv.khung.vrm_xuong(TenVrm::LeftShoulder).map_or(c.hop.0.y - 0.14, |i| nv.khung.dau(i).y - 0.02);
    let da = cat(lv(nv.dinh.clone(), nv.tam.clone(), None, false), y_cat);
    let mut vai = KhoVaiThat::moi(c.goc.clone());
    let ao = match vai.mac("bo_cong_so", nv, &nv.dinh, false) {
        Ok(l) => Some(cat(l, y_cat)),
        Err(e) => { println!("KHÔNG mặc được bo_cong_so: {e}"); None }
    };
    let mut k = KhoTocThat::moi(c.goc.clone());
    *k.tep().unwrap().write().unwrap() = c.b.clone();
    let n = NgoaiHinh::default();
    let tl = lech(c, ts).0;
    for id in ids {
        k.dung(id, nv).expect("dựng");
        let anh = k.anh(id);
        let vl = VatLieu::Toc(xuong_app::canh::vl_toc(anh.as_deref().map(|a| (0, a)), &n));
        let t = c.b.tim(id).expect("kiểu danh mục");
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
        let g = ap_ma_tran(&raw.luoi, c.m);
        let mut p0 = g.dinh.clone();
        day_va_do(&mut p0, &c.kc, 1e-3);
        let mut p1 = g.dinh.clone();
        nan_theo_dau(&mut p1, &tl, &c.kc, ts);
        day_va_do(&mut p1, &c.kc, 1e-3);
        let khung = (Vec3::new(-0.17, c.hop.0.y - 0.16, -0.17), Vec3::new(0.17, c.hop.1.y + 0.05, 0.17));
        for (ten_ts, p) in [("truoc", p0), ("sau", p1)] {
            let toc = lv(p, g.tam.clone(), Some(raw.uv.clone()), true);
            for (ten_g, huong, nghieng, xa) in [("tren", 0.0f32, 0.9f32, 0.5f32), ("ben", 90f32.to_radians(), 0.15, 0.62)] {
                let mut luoi = vec![(da.clone(), VatLieu::Da(VlDa::default()))];
                if let Some(a) = &ao { luoi.push((a.clone(), VatLieu::Vai(VlVai::default()))) }
                luoi.push((toc.clone(), vl.clone()));
                let mut c1 = Canh1 { luoi, anh: anh.as_ref().map(|a| a.anh.clone()), vat: vec![], den: vec![Den { bong: true, ..Den::default() }], hop: khung };
                let mut q = MayQuay::default();
                q.ti_le = 0.8;
                q.vua_khung(khung);
                q.khoang_cach *= xa;
                q.huong = huong;
                q.nghieng = nghieng;
                let im = xuong_ve::ve_ngoai(&mut c1, 720, 720, &q, 1.0 / 60.0).expect("vẽ");
                std::fs::write(ra.join(format!("{id}_{ten_ts}_{ten_g}.png")), xuong_anh::png::ghi_png(&im).unwrap()).unwrap();
            }
        }
        println!("ảnh {id} xong");
    }
}

/// D6 (xuyen_tam): như `chay` nhưng nhiều biến thể tuỳ ý: `bien` = (tên, hàm từ lưới sau ma trận `g` ra lưới cuối). Góc: trước + bên.
pub fn chay_ds(c: &Chung, ids: &[&str], ra: &Path, bien: &[(&str, &dyn Fn(&[Vec3]) -> Vec<Vec3>)]) {
    std::fs::create_dir_all(ra).unwrap();
    let nv = &c.nv;
    let y_cat = nv.khung.vrm_xuong(TenVrm::LeftShoulder).map_or(c.hop.0.y - 0.14, |i| nv.khung.dau(i).y - 0.02);
    let da = cat(lv(nv.dinh.clone(), nv.tam.clone(), None, false), y_cat);
    let mut vai = KhoVaiThat::moi(c.goc.clone());
    let ao = vai.mac("bo_cong_so", nv, &nv.dinh, false).map(|l| cat(l, y_cat)).map_err(|e| println!("KHÔNG mặc được bo_cong_so: {e}")).ok();
    let mut k = KhoTocThat::moi(c.goc.clone());
    *k.tep().unwrap().write().unwrap() = c.b.clone();
    let n = NgoaiHinh::default();
    let khung = (Vec3::new(-0.17, c.hop.0.y - 0.16, -0.17), Vec3::new(0.17, c.hop.1.y + 0.05, 0.17));
    for id in ids {
        k.dung(id, nv).expect("dựng");
        let anh = k.anh(id);
        let vl = VatLieu::Toc(xuong_app::canh::vl_toc(anh.as_deref().map(|a| (0, a)), &n));
        let t = c.b.tim(id).expect("kiểu danh mục");
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
        let g = ap_ma_tran(&raw.luoi, c.m);
        for (ten_bt, f) in bien {
            let toc = lv(f(&g.dinh), g.tam.clone(), Some(raw.uv.clone()), true);
            let goc_tren = std::env::var("OM_GOC_TREN").is_ok();
            let ds_goc: &[(&str, f32, f32)] = if goc_tren { &[("truoc", 0.0, 0.12), ("ben", 1.5708, 0.12), ("tren", 0.0, 1.25)] } else { &[("truoc", 0.0, 0.12), ("ben", 1.5708, 0.12)] };
            for &(ten_g, huong, nghieng) in ds_goc {
                let mut luoi = vec![(da.clone(), VatLieu::Da(VlDa::default()))];
                if let Some(a) = &ao { luoi.push((a.clone(), VatLieu::Vai(VlVai::default()))) }
                luoi.push((toc.clone(), vl.clone()));
                let mut c1 = Canh1 { luoi, anh: anh.as_ref().map(|a| a.anh.clone()), vat: vec![], den: vec![Den { bong: true, ..Den::default() }], hop: khung };
                let mut q = MayQuay::default();
                q.ti_le = 0.8;
                q.vua_khung(khung);
                q.khoang_cach *= 0.62;
                q.huong = huong;
                q.nghieng = nghieng;
                let im = xuong_ve::ve_ngoai(&mut c1, 560, 560, &q, 1.0 / 60.0).expect("vẽ");
                std::fs::write(ra.join(format!("{id}_{ten_bt}_{ten_g}.png")), xuong_anh::png::ghi_png(&im).unwrap()).unwrap();
            }
        }
        println!("ảnh {id} xong");
    }
}
