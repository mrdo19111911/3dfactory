//! Kiểm độc lập đợt 7, mục 4: tìm nguyên nhân 4 ảnh chuẩn bóng/nền lệch 2,8–3,5 % (so `kiem/anh_chuan/xem/`).
//! Chạy: `cargo test -p xuong-ve --offline --test kiem_dot7_anh -- --nocapture --test-threads=1`.
//! Không ghi/sửa ảnh chuẩn; ảnh hiệu + bảng lệch theo ô ghi vào `kiem/anh_moi/kiem_dot7/`; bản `_v2` ghi vào
//! `kiem/anh_moi/cho_duyet/` (bỏ qua nếu đã có — không ghi đè).
#![allow(dead_code)]

use std::path::PathBuf;

use xuong_ve::gia::{luoi_gia, UngDungGia};
use xuong_ve::kieu::*;
use xuong_ve::nen::{NEN_KIEM_CU, NEN_MOI};
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};

fn goc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn may_nghieng(n: f32) -> MayQuay {
    let mut m = MayQuay::default();
    m.nghieng = n;
    m
}

/// Cảnh giả với nền/đèn/sàn tuỳ chọn; `that` = dùng vật liệu thật của `luoi_gia` thay vì `Don` đã ghim.
struct Gia {
    trong: UngDungGia,
    den: Vec<Den>,
    nen: Nen,
    san: bool,
    that: bool,
    vat: Vec<VatVe>,
}

impl UngDung for Gia {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let c = self.trong.khung(dt, bv);
        if self.that && self.vat.is_empty() {
            // vật liệu THẬT của `luoi_gia` (UngDungGia nay ghim `Don` qua `vl_kiem_cu`)
            self.vat = c.vat.iter().zip(luoi_gia()).map(|(v, (_, vl))| VatVe { vat_lieu: vl, ..v.clone() }).collect();
        }
        let vat: &[VatVe] = if self.that { &self.vat } else { c.vat };
        Canh { vat, den: &self.den, nen: self.nen.clone(), san: self.san, ..c }
    }
    fn tieu_de(&self) -> String {
        "kiểm đợt 7".into()
    }
}

fn gia(bong: bool, nen: Nen, san: bool) -> Gia {
    Gia { trong: UngDungGia::moi(), den: vec![Den { bong, ..Den::default() }], nen, san, that: false, vat: Vec::new() }
}

fn doc_chuan(ten: &str) -> AnhRgba8 {
    let p = goc().join("kiem/anh_chuan/xem").join(ten);
    xuong_anh::png::doc_png(&std::fs::read(p).unwrap()).unwrap()
}

fn ti_le(a: &AnhRgba8, b: &AnhRgba8) -> f64 {
    xuong_anh::so::so_anh(a, b, 8).unwrap().ti_le_lech * 100.0
}

/// Bảng lệch theo lưới 8 × 5 ô (số điểm lệch > 8/255 trong từng ô) — in ra để biết lệch nằm vùng nào.
fn luoi_lech(a: &AnhRgba8, b: &AnhRgba8) -> String {
    let (gx, gy) = (8usize, 5usize);
    let mut dem = vec![0u32; gx * gy];
    for y in 0..a.cao as usize {
        for x in 0..a.rong as usize {
            let i = (y * a.rong as usize + x) * 4;
            if (0..3).any(|k| (a.dl[i + k] as i32 - b.dl[i + k] as i32).abs() > 8) {
                dem[(y * gy / a.cao as usize) * gx + x * gx / a.rong as usize] += 1;
            }
        }
    }
    let o = (a.rong as usize / gx) * (a.cao as usize / gy);
    let mut s = String::new();
    for r in 0..gy {
        for c in 0..gx {
            s += &format!("{:5.1}% ", dem[r * gx + c] as f64 * 100.0 / o as f64);
        }
        s += "\n";
    }
    s
}

/// Ảnh hiệu khuếch đại ×8 (đen = trùng).
fn anh_hieu(a: &AnhRgba8, b: &AnhRgba8) -> AnhRgba8 {
    let mut dl = vec![255u8; a.dl.len()];
    for i in (0..a.dl.len()).step_by(4) {
        for k in 0..3 {
            dl[i + k] = ((a.dl[i + k] as i32 - b.dl[i + k] as i32).unsigned_abs() * 8).min(255) as u8;
        }
    }
    AnhRgba8 { rong: a.rong, cao: a.cao, srgb: a.srgb, dl }
}

fn ghi(thu_muc: &str, ten: &str, a: &AnhRgba8, ghi_de: bool) {
    let d = goc().join(thu_muc);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(ten);
    if ghi_de || !p.exists() {
        std::fs::write(p, xuong_anh::png::ghi_png(a).unwrap()).unwrap();
    }
}

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

/// Bốn ảnh hiện tại (đúng cách vẽ của test tác giả) + bản `_v2` + ảnh hiệu + bảng lệch.
#[test]
fn bon_anh_hien_tai_va_hieu() {
    if !co_gpu() {
        return;
    }
    let (w, h) = (640, 400);
    let ca = [
        ("xem_4_2_bong", ve_ngoai(&mut gia(true, NEN_MOI, true), w, h, &may_nghieng(0.45), 0.0).unwrap()),
        ("xem_4_2_bong_tren", ve_ngoai(&mut gia(true, NEN_MOI, true), w, h, &may_nghieng(1.45), 0.0).unwrap()),
        ("xem_4_3_nen", ve_ngoai(&mut gia(true, NEN_MOI, true), w, h, &may_nghieng(0.35), 1.0 / 60.0).unwrap()),
        ("xem_4_3_nen_khong_bong", ve_ngoai(&mut gia(false, NEN_MOI, true), w, h, &may_nghieng(0.35), 1.0 / 60.0).unwrap()),
    ];
    for (ten, a) in &ca {
        let chuan = doc_chuan(&format!("{ten}.png"));
        println!("[dot7] {ten}: lệch {:.3} %\n{}", ti_le(a, &chuan), luoi_lech(a, &chuan));
        ghi("kiem/anh_moi/cho_duyet", &format!("{ten}_v2.png"), a, false);
        ghi("kiem/anh_moi/kiem_dot7", &format!("hieu_{ten}.png"), &anh_hieu(a, &chuan), true);
    }
}

/// Tắt/bật từng yếu tố qua API công khai rồi so lại ảnh chuẩn `xem_4_2_bong.png` (máy nghiêng 0,45).
#[test]
fn tat_bat_tung_yeu_to() {
    if !co_gpu() {
        return;
    }
    let (w, h) = (640, 400);
    let chuan = doc_chuan("xem_4_2_bong.png");
    let may = may_nghieng(0.45);
    let v = |ten: &str, mut u: Gia| {
        let a = ve_ngoai(&mut u, w, h, &may, 0.0).unwrap();
        println!("[dot7] {ten}: lệch {:.3} %", ti_le(&a, &chuan));
        ghi("kiem/anh_moi/kiem_dot7", &format!("bien_the_{}.png", ten.replace(' ', "_")), &a, true);
        a
    };
    v("hien tai NEN_MOI san", gia(true, NEN_MOI, true));
    v("nen cu TroiCu san", gia(true, NEN_KIEM_CU, true));
    v("NEN_MOI tren 0.35", gia(true, Nen::DaiMau([0.35, 0.4, 0.5], [0.08, 0.08, 0.1]), true));
    v("NEN_MOI khong san", gia(true, NEN_MOI, false));
    v("nen phang 0.1 san", gia(true, Nen::Phang([0.1; 3]), true));
    // đèn: bóng tắt, vật liệu thật
    v("khong bong", gia(false, NEN_MOI, true));
    // vật liệu thật (Da/Toc/Vai/Mat) thay cho Don ghim
    let mut that = gia(true, NEN_MOI, true);
    that.that = true;
    v("vat lieu THAT", that);
}

/// Cả 4 ảnh với vật liệu thật: nếu lệch về ~0 thì nguyên nhân = cảnh giả bị ghim `Don` (`vl_kiem_cu`).
#[test]
fn bon_anh_voi_vat_lieu_that() {
    if !co_gpu() {
        return;
    }
    let (w, h) = (640, 400);
    let mk = |bong| {
        let mut g = gia(bong, NEN_MOI, true);
        g.that = true;
        g
    };
    let ca = [
        ("xem_4_2_bong", ve_ngoai(&mut mk(true), w, h, &may_nghieng(0.45), 0.0).unwrap()),
        ("xem_4_2_bong_tren", ve_ngoai(&mut mk(true), w, h, &may_nghieng(1.45), 0.0).unwrap()),
        ("xem_4_3_nen", ve_ngoai(&mut mk(true), w, h, &may_nghieng(0.35), 1.0 / 60.0).unwrap()),
        ("xem_4_3_nen_khong_bong", ve_ngoai(&mut mk(false), w, h, &may_nghieng(0.35), 1.0 / 60.0).unwrap()),
    ];
    for (ten, a) in &ca {
        let chuan = doc_chuan(&format!("{ten}.png"));
        println!("[dot7] VAT LIEU THAT {ten}: lệch {:.3} % (ngưỡng 0: {:.3} %)\n{}", ti_le(a, &chuan), xuong_anh::so::so_anh(a, &chuan, 0).unwrap().ti_le_lech * 100.0, luoi_lech(a, &chuan));
        ghi("kiem/anh_moi/kiem_dot7", &format!("that_{ten}.png"), a, true);
        ghi("kiem/anh_moi/kiem_dot7", &format!("that_hieu_{ten}.png"), &anh_hieu(a, &chuan), true);
    }
}
