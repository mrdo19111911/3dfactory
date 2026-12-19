//! Cỡ người lúc xem: cảnh giữ cỡ gốc + `Canh::co_nguoi = k` phải cho ảnh như cảnh đã nhân k mọi đỉnh (cùng máy quay,
//! có sàn kẻ ô và bóng đổ). Không có GPU → in "BỎ QUA" và qua.
use xuong_ve::gia::luoi_gia;
use xuong_ve::kieu::*;
use xuong_ve::nen::NEN_APP;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};

/// Cảnh 5 vật giả: đỉnh nhân `nhan`, cỡ người `co`.
struct CanhGia {
    nhan: f32,
    co: f32,
    vat: Vec<VatVe>,
    den: Vec<Den>,
    hop: (Vec3, Vec3),
}

impl UngDung for CanhGia {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            self.hop = (Vec3::INFINITY, Vec3::NEG_INFINITY);
            for (mut l, vat_lieu) in luoi_gia() {
                for p in &mut l.vi_tri {
                    *p *= self.nhan;
                    self.hop = (self.hop.0.min(*p), self.hop.1.max(*p));
                }
                self.vat.push(VatVe { luoi: bv.tai_luoi(&l), vat_lieu, hien: true, ma_chon: 1 });
            }
        }
        Canh { vat: &self.vat, den: &self.den, nen: NEN_APP, san: true, hop: self.hop, co_nguoi: self.co, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "cỡ người".into()
    }
}

fn anh(nhan: f32, co: f32) -> xuong_kieu::kieu::AnhRgba8 {
    let mut may = MayQuay::default();
    (may.nghieng, may.huong) = (0.35, 0.4);
    let mut c = CanhGia { nhan, co, vat: vec![], den: vec![Den::default()], hop: Default::default() };
    ve_ngoai(&mut c, 640, 400, &may, 0.0).unwrap()
}

#[test]
fn co_nguoi_cho_anh_nhu_phong_moi_dinh() {
    if gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_err() {
        return;
    }
    let so = |a: &xuong_kieu::kieu::AnhRgba8, b: &xuong_kieu::kieu::AnhRgba8, kenh| xuong_anh::so::so_anh(a, b, kenh).unwrap();
    let goc = anh(1.0, 0.0);
    assert_eq!(so(&goc, &anh(1.0, 1.0), 0).so_diem_lech, 0, "k = 1 trùng từng điểm với cảnh không đặt k");
    for k in [0.92, 1.1] {
        let (that, qua_may) = (anh(k, 0.0), anh(1.0, k));
        let (s, khac) = (so(&that, &qua_may, 8), so(&goc, &qua_may, 8));
        println!("[cỡ người] k = {k}: lệch {:.3} % điểm, PSNR {:.1} dB (so ảnh k = 1: {:.1} % điểm)", s.ti_le_lech * 100.0, s.psnr_db, khac.ti_le_lech * 100.0);
        assert!(khac.ti_le_lech > 0.02, "k = {k} phải đổi ảnh");
        assert!(s.ti_le_lech < 0.02 && s.psnr_db > 35.0, "k = {k}: {s:?}");
    }
}
