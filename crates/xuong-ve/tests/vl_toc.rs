//! XEM-5.2 tóc thẻ: chụp `ve_ngoai` 2 lần trùng 0 %, xoay 360° (36 ảnh, ảnh kề lệch ≤ 3 %), không phụ thuộc thứ tự
//! vẽ, ảnh alpha có tác dụng, thiếu ảnh không panic. Dữ liệu thử sinh bằng code: 72 dải thẻ quanh một quả cầu,
//! đối xứng quay 36 bậc (10°) → mọi khác biệt giữa hai ảnh kề khi xoay máy 10° là nhấp nháy/thứ tự, không phải hình.
//! Ảnh ứng viên: `xuong/kiem/anh_moi/xem_5/toc.png` (KHÔNG ghi vào `kiem/anh_chuan`).

use std::f32::consts::{PI, TAU};
use std::path::PathBuf;

mod so_chuan;
use so_chuan::so_chuan;

use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

/// Ảnh alpha 64×128 (tuyến tính): 8 lọn sợi theo u, thon dần về ngọn (v = 1).
fn anh_alpha() -> AnhRgba8 {
    let (w, h) = (64u32, 128u32);
    let mut dl = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let lon = ((u * 8.0).fract() - 0.5).abs() * 2.0;
            let rong = 0.85 * (1.0 - v * v) + 0.05;
            let a = ((rong - lon) * 6.0).clamp(0.0, 1.0);
            dl.extend_from_slice(&[255, 255, 255, (a * 255.0).round() as u8]);
        }
    }
    AnhRgba8 { rong: w, cao: h, dl, srgb: false }
}

/// Một thẻ: dải 6 đoạn treo từ vòng trên (bán kính r0, y = 0,1) xoè ra dưới (r1, y = −0,16), góc `phi`.
fn the(phi: f32, r0: f32, r1: f32) -> LuoiVe {
    let (s, c) = phi.sin_cos();
    let (ra, tt) = (Vec3::new(s, 0.0, c), Vec3::new(c, 0.0, -s));
    let (mut vi_tri, mut phap, mut uv, mut tam) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..=6u32 {
        let v = i as f32 / 6.0;
        let tam_dai = ra * (r0 + (r1 - r0) * v) + Vec3::Y * (0.1 - 0.26 * v);
        let n = (ra + Vec3::Y * (r1 - r0) / 0.26).normalize();
        for k in 0..2 {
            vi_tri.push(tam_dai + tt * (k as f32 - 0.5) * 0.03);
            phap.push(n);
            uv.push(Vec2::new(k as f32, v));
        }
        if i < 6 {
            let a = i * 2;
            tam.push([a, a + 2, a + 1]);
            tam.push([a + 1, a + 2, a + 3]);
        }
    }
    LuoiVe { vi_tri, phap, uv: Some(uv), tam, dong: false }
}

/// Cầu (đầu giả) bán kính r, 72 cung (đối xứng 10°).
fn cau(r: f32) -> LuoiVe {
    let (vong, cung) = (24u32, 72u32);
    let (mut vi_tri, mut phap, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=vong {
        let th = PI * i as f32 / vong as f32;
        for j in 0..cung {
            let ph = TAU * j as f32 / cung as f32;
            let n = Vec3::new(th.sin() * ph.sin(), th.cos(), th.sin() * ph.cos());
            vi_tri.push(n * r);
            phap.push(n);
        }
    }
    for i in 0..vong {
        for j in 0..cung {
            let (a, b) = (i * cung + j, i * cung + (j + 1) % cung);
            tam.push([a, a + cung, b]);
            tam.push([b, a + cung, b + cung]);
        }
    }
    LuoiVe { vi_tri, phap, uv: None, tam, dong: false }
}

/// Cảnh tóc thẻ. `anh`: None = không ảnh alpha, Some(None) = ảnh thật, Some(Some(id)) = id cố định (id lạ).
struct Toc {
    vat: Vec<VatVe>,
    den: Vec<Den>,
    anh: Option<Option<IdAnh>>,
    dao_thu_tu: bool,
}

fn toc(anh: Option<Option<IdAnh>>, dao_thu_tu: bool) -> Toc {
    let den = vec![
        Den { huong: Vec3::NEG_Y, mau: [1.0, 0.97, 0.92], cuong_do: 2.5, bong: false, diem: None, ..Den::default() },
        Den { huong: Vec3::NEG_Y, mau: [0.6, 0.7, 1.0], cuong_do: 0.08, bong: false, diem: Some(Vec3::new(0.0, 0.45, 0.0)), ..Den::default() },
    ];
    Toc { vat: Vec::new(), den, anh, dao_thu_tu }
}

impl UngDung for Toc {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let id_anh = match self.anh {
                None => None,
                Some(None) => Some(bv.tai_anh(&anh_alpha())),
                Some(Some(id)) => Some(id),
            };
            let vl = VatLieu::Toc(VlToc { mau: [0.12, 0.07, 0.04], anh_alpha: id_anh, lech_bong: [0.08, -0.12], nham: 0.35, ..VlToc::default() });
            for k in 0..72 {
                let (phi, r0, r1) = if k < 36 { (k as f32 * 10.0, 0.082, 0.1) } else { (k as f32 * 10.0 + 5.0, 0.09, 0.118) };
                let id = bv.tai_luoi(&the(phi.to_radians(), r0, r1));
                self.vat.push(VatVe { luoi: id, vat_lieu: vl.clone(), hien: true, ma_chon: 0 });
            }
            let id = bv.tai_luoi(&cau(0.08));
            self.vat.push(VatVe { luoi: id, vat_lieu: VatLieu::Don([0.6, 0.45, 0.38]), hien: true, ma_chon: 0 });
            if self.dao_thu_tu {
                self.vat.reverse();
            }
        }
        let hop = (Vec3::new(-0.12, -0.17, -0.12), Vec3::new(0.12, 0.11, 0.12));
        Canh { vat: &self.vat, den: &self.den, nen: Nen::DaiMau([0.35, 0.4, 0.5], [0.08, 0.08, 0.1]), hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "tóc thẻ thử".into()
    }
}

fn may(huong_do: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::new(0.0, -0.02, 0.0), huong_do.to_radians(), 0.35, 0.62, 0.2);
    m
}

fn lech(a: &AnhRgba8, b: &AnhRgba8, kenh: u8) -> f64 {
    xuong_anh::so::so_anh(a, b, kenh).unwrap().ti_le_lech
}

#[test]
fn toc_the_tat_dinh_va_ghi_anh() {
    if !co_gpu() {
        return;
    }
    let m = may(30.0);
    let a = ve_ngoai(&mut toc(Some(None), false), 512, 512, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut toc(Some(None), false), 512, 512, &m, 0.0).unwrap();
    println!("[toc] 2 lần chụp 512²: lệch {:.4} % điểm", lech(&a, &b, 0) * 100.0);
    assert_eq!(lech(&a, &b, 0), 0.0, "hai lần vẽ phải trùng từng byte");
    // ảnh alpha có tác dụng: khác hẳn thẻ đặc
    let dac = ve_ngoai(&mut toc(None, false), 512, 512, &m, 0.0).unwrap();
    let k = lech(&a, &dac, 8);
    println!("[toc] có ảnh alpha vs thẻ đặc: lệch {:.2} % điểm (> 8/255)", k * 100.0);
    assert!(k > 0.02, "ảnh alpha phải đổi ảnh");
    // không phụ thuộc thứ tự vật trong cảnh
    let dao = ve_ngoai(&mut toc(Some(None), true), 512, 512, &m, 0.0).unwrap();
    let (d0, d8) = (lech(&a, &dao, 0), lech(&a, &dao, 8));
    println!("[toc] đảo thứ tự 73 vật: lệch {:.4} % (>0), {:.4} % (>8/255)", d0 * 100.0, d8 * 100.0);
    assert!(d8 < 0.001, "thứ tự vẽ không được đổi ảnh");
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_5");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("toc.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    so_chuan(&a, "xem_5_2_toc.png");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn toc_the_xoay_360_khong_nhap_nhay() {
    if !co_gpu() {
        return;
    }
    // bộ vẽ riêng: `ve_ngoai` chung có thể dọn lưới của ứng dụng này khi test khác chạy xen giữa các khung
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut u = toc(Some(None), false);
    let anh: Vec<AnhRgba8> = (0..36).map(|k| nm.ve(&mut u, 256, 256, &may(k as f32 * 10.0), 0.0).unwrap()).collect();
    let mut lon = [0.0f64; 3];
    for k in 0..36 {
        let (a, b) = (&anh[k], &anh[(k + 1) % 36]);
        for (i, kenh) in [0u8, 2, 8].into_iter().enumerate() {
            lon[i] = lon[i].max(lech(a, b, kenh));
        }
    }
    println!("[toc] xoay 360°, 36 ảnh 256²: ảnh kề lệch lớn nhất {:.3} % (>0), {:.3} % (>2/255), {:.3} % (>8/255)", lon[0] * 100.0, lon[1] * 100.0, lon[2] * 100.0);
    assert!(lon[0] <= 0.03, "ảnh kề lệch {:.3} % > 3 %", lon[0] * 100.0);
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn toc_the_thieu_anh_khong_panic() {
    if !co_gpu() {
        return;
    }
    let m = may(0.0);
    let a = ve_ngoai(&mut toc(Some(Some(987_654)), false), 128, 128, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut toc(None, false), 128, 128, &m, 0.0).unwrap();
    println!("[toc] id ảnh lạ vs không ảnh: lệch {:.4} %", lech(&a, &b, 0) * 100.0);
    assert_eq!(lech(&a, &b, 0), 0.0, "id ảnh lạ = thẻ đặc mặc định");
    assert_eq!(so_loi_gpu(), 0);
}
