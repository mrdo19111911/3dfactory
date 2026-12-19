//! XEM-5.1 vòng 2 — KIỂM ĐỘC LẬP đợt 8: mật độ sợi giữ ngẫu nhiên theo BĂM (không theo thời gian/khung) có gây nhấp nháy không?
//! (1) Vẽ 2 lần cùng cảnh, cùng máy (kể cả đổi `dt`) → ảnh phải trùng từng byte. (2) Máy nhích nhẹ (góc, khoảng cách) → ghi số điểm
//! đổi / số điểm có tóc, so với mức một sợi dịch chuyển thật; ngưỡng cứng chỉ để bắt hỏng nặng (đổi quá nửa vùng tóc khi nhích 0,1°).
//! Ảnh ghi vào `kiem/anh_moi/kiem_dot8/`. Chạy: `cargo test --release -p xuong-ve --offline --test kiem_xem_5_1_nhap_nhay -- --nocapture`.
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};
use xuong_ve::toc_soi_luoi::{luoi_soi, soi_gia};

const TAM: Vec3 = Vec3::new(0.0, 1.5, 0.0);

struct Soi {
    luoi: LuoiVe,
    vat: Vec<VatVe>,
}

impl UngDung for Soi {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let vl = VatLieu::Toc(VlToc { mau: [0.16, 0.09, 0.05], anh_alpha: Some(ANH_SOI), lech_bong: [0.1, -0.15], nham: 0.35, ..VlToc::default() });
            self.vat.push(VatVe { luoi: bv.tai_luoi(&self.luoi), vat_lieu: vl, hien: true, ma_chon: 0 });
        }
        let den = Box::leak(Box::new(vec![Den { huong: Vec3::new(-0.4, -0.5, -0.8).normalize(), mau: [1.0, 0.95, 0.88], cuong_do: 2.2, bong: false, diem: None, ..Den::default() }]));
        let hop = (TAM - Vec3::new(0.3, 0.4, 0.3), TAM + Vec3::new(0.3, 0.15, 0.3));
        Canh { vat: &self.vat, den, nen: Nen::DaiMau([0.12, 0.13, 0.16], [0.03, 0.03, 0.04]), hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "nhấp nháy".into()
    }
}

fn may(huong: f32, kc: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::new(0.0, 1.42, 0.0), huong, 0.1, kc, 0.35);
    m
}

fn cung(a: &AnhRgba8, b: &AnhRgba8) -> usize {
    a.dl.chunks_exact(4).zip(b.dl.chunks_exact(4)).filter(|(p, q)| (0..3).any(|k| p[k].abs_diff(q[k]) > 8)).count()
}

/// Độ sáng thêm (so với nền) cộng theo ô 16×16; trả (tổng |Δ ô| giữa hai ảnh, tổng sáng thêm của ảnh a) trên các ô có tóc.
fn lech_o(a: &AnhRgba8, b: &AnhRgba8, nen: &AnhRgba8) -> f64 {
    let (w, h) = (a.rong as usize, a.cao as usize);
    let o = |x: &AnhRgba8, bx: usize, by: usize| -> f64 {
        let mut t = 0.0;
        for y in by * 16..((by + 1) * 16).min(h) {
            for xx in bx * 16..((bx + 1) * 16).min(w) {
                let i = (y * w + xx) * 4;
                t += (0..3).map(|k| x.dl[i + k] as f64 - nen.dl[i + k] as f64).sum::<f64>();
            }
        }
        t
    };
    let (mut d, mut s) = (0.0, 0.0);
    for by in 0..h.div_ceil(16) {
        for bx in 0..w.div_ceil(16) {
            let (u, v) = (o(a, bx, by), o(b, bx, by));
            d += (u - v).abs();
            s += u.abs();
        }
    }
    d / s.max(1.0)
}

#[test]
fn bam_ngau_nhien_khong_nhap_nhay_khi_dung_yen_va_khi_nhich_nhe() {
    if gpu_chung().is_err() {
        return println!("BỎ QUA: không có GPU");
    }
    for (so_soi, be, kc) in [(20_000usize, 0.0015f32, 1.0f32), (20_000, 0.0003, 2.2)] {
        let mk = || Soi { luoi: luoi_soi(&soi_gia(so_soi, 16, TAM, 0.09, 31), 16, be), vat: Vec::new() };
        let (w, h) = (640, 400);
        let a0 = ve_ngoai(&mut mk(), w, h, &may(0.5, kc), 0.0).unwrap();
        let a1 = ve_ngoai(&mut mk(), w, h, &may(0.5, kc), 0.0).unwrap();
        let a2 = ve_ngoai(&mut mk(), w, h, &may(0.5, kc), 1.0 / 60.0).unwrap();
        let (a3, a4) = (ve_ngoai(&mut mk(), w, h, &may(0.5, kc), 7.5).unwrap(), ve_ngoai(&mut mk(), w, h, &may(0.5, kc), 0.0).unwrap());
        println!("[kiem_5_1_nn] bề rộng {be}, máy {kc} m: đứng yên vẽ lại: {} byte khác; đổi dt 1/60: {}; dt 7,5: {}; lần 5: {}", a0.dl.iter().zip(&a1.dl).filter(|(x, y)| x != y).count(), a0.dl.iter().zip(&a2.dl).filter(|(x, y)| x != y).count(), a0.dl.iter().zip(&a3.dl).filter(|(x, y)| x != y).count(), a0.dl.iter().zip(&a4.dl).filter(|(x, y)| x != y).count());
        assert_eq!(a0.dl, a1.dl, "vẽ 2 lần cùng cảnh không trùng (nhấp nháy khi đứng yên)");
        assert_eq!(a0.dl, a2.dl, "đổi dt làm đổi ảnh");
        assert_eq!(a0.dl, a3.dl, "thời gian lớn làm đổi ảnh");
        assert_eq!(a0.dl, a4.dl);
        let nen = ve_ngoai(&mut Soi { luoi: luoi_soi(&[], 16, be), vat: Vec::new() }, w, h, &may(0.5, kc), 0.0).unwrap();
        let co_toc = cung(&a0, &nen).max(1);
        for (ten, m) in [("huong +0,05°", may(0.5 + 0.05f32.to_radians(), kc)), ("huong +0,25°", may(0.5 + 0.25f32.to_radians(), kc)), ("huong +1°", may(0.5 + 1f32.to_radians(), kc)), ("khoảng cách +1 mm", may(0.5, kc + 0.001)), ("khoảng cách +1 cm", may(0.5, kc + 0.01))] {
            let b = ve_ngoai(&mut mk(), w, h, &m, 0.0).unwrap();
            let d = cung(&a0, &b);
            let lo = lech_o(&a0, &b, &nen);
            println!("[kiem_5_1_nn]   {ten}: {d} điểm đổi / {co_toc} điểm có tóc = {:.1} %; độ sáng theo ô 16×16 đổi {:.1} %", d as f64 * 100.0 / co_toc as f64, lo * 100.0);
            if ten.starts_with("huong +0,05") || ten.starts_with("khoảng cách +1 mm") {
                assert!(lo < 0.25, "{ten}: nhích rất nhẹ mà độ sáng theo ô đổi {:.0} % — băm nhấp nháy", lo * 100.0);
            }
        }
    }
}
