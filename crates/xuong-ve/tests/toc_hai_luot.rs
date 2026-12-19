//! G-12 vẽ mép hai lượt (tóc DANH MỤC, `VlToc::hai_luot`): (b) đường cũ trùng từng byte với mốc vẽ TRƯỚC khi tách
//! hàm tô (`#[ignore]`, mốc ở `_log/dot_1812i/vien2_cai/truoc/`); (c) bài GPU của hai lượt.
//! Cảnh thẻ: 72 dải quanh một quả cầu, đối xứng 10° (chép từ `vl_toc.rs`).

use std::f32::consts::{PI, TAU};
use std::path::PathBuf;

mod kiem_chung;
use kiem_chung::{anh_phang, co_gpu, may_cho, so_khac_nen, tam, ve1, Dong};
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

/// Ảnh alpha 64×128: 8 lọn sợi theo u, thon dần về ngọn (như `vl_toc.rs`).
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

/// Một thẻ: dải 6 đoạn từ vòng trên (r0, y = 0,1) xoè xuống (r1, y = −0,16), góc `phi`.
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

/// Cầu bán kính r, 72 cung.
fn cau72(r: f32) -> LuoiVe {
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

/// Cảnh thẻ: `vl` (ảnh alpha gắn ở khung đầu), `dao` = đảo thứ tự vật, `nen`.
struct Toc {
    vat: Vec<VatVe>,
    den: Vec<Den>,
    vl: VlToc,
    dao: bool,
    nen: Nen,
}

fn toc(vl: VlToc, dao: bool) -> Toc {
    let den = vec![
        Den { huong: Vec3::NEG_Y, mau: [1.0, 0.97, 0.92], cuong_do: 2.5, bong: false, diem: None, ..Den::default() },
        Den { huong: Vec3::NEG_Y, mau: [0.6, 0.7, 1.0], cuong_do: 0.08, bong: false, diem: Some(Vec3::new(0.0, 0.45, 0.0)), ..Den::default() },
    ];
    Toc { vat: Vec::new(), den, vl, dao, nen: Nen::DaiMau([0.35, 0.4, 0.5], [0.08, 0.08, 0.1]) }
}

/// VlToc của cảnh `vl_toc.rs` (ảnh alpha thật).
fn vl_the() -> VlToc {
    VlToc { mau: [0.12, 0.07, 0.04], lech_bong: [0.08, -0.12], nham: 0.35, ..VlToc::default() }
}

impl UngDung for Toc {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let vl = VatLieu::Toc(VlToc { anh_alpha: Some(bv.tai_anh(&anh_alpha())), ..self.vl.clone() });
            for k in 0..72 {
                let (phi, r0, r1) = if k < 36 { (k as f32 * 10.0, 0.082, 0.1) } else { (k as f32 * 10.0 + 5.0, 0.09, 0.118) };
                let id = bv.tai_luoi(&the(phi.to_radians(), r0, r1));
                self.vat.push(VatVe { luoi: id, vat_lieu: vl.clone(), hien: true, ma_chon: 0 });
            }
            let id = bv.tai_luoi(&cau72(0.08));
            self.vat.push(VatVe { luoi: id, vat_lieu: VatLieu::Don([0.6, 0.45, 0.38]), hien: true, ma_chon: 0 });
            if self.dao {
                self.vat.reverse();
            }
        }
        let hop = (Vec3::new(-0.12, -0.17, -0.12), Vec3::new(0.12, 0.11, 0.12));
        Canh { vat: &self.vat, den: &self.den, nen: self.nen.clone(), hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "tóc hai lượt thử".into()
    }
}

fn may(huong_do: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::new(0.0, -0.02, 0.0), huong_do.to_radians(), 0.35, 0.62, 0.2);
    m
}

fn ve(u: &mut Toc, co: u32, huong_do: f32) -> AnhRgba8 {
    NgoaiMan::moi(gpu_chung().unwrap()).ve(u, co, co, &may(huong_do), 0.0).unwrap()
}

fn lech(a: &AnhRgba8, b: &AnhRgba8, kenh: u8) -> f64 {
    xuong_anh::so::so_anh(a, b, kenh).unwrap().ti_le_lech
}

/// Tấm vuông một thẻ (`kiem_chung::Dong`) với ảnh phẳng `a` (None = không ảnh), nền đen, 160².
fn tam_phang(vl: VlToc, a: Option<AnhRgba8>) -> AnhRgba8 {
    let hop = (Vec3::splat(-0.12), Vec3::splat(0.12));
    let mut d = Dong::moi(tam(0.1, true), hop, move |ids| VatLieu::Toc(VlToc { anh_alpha: ids.first().copied().flatten(), ..vl.clone() }));
    d.den = vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
    d.anh = a.into_iter().collect();
    ve1(d, 160, 160, &may_cho(hop, 160, 160))
}

/// So với mốc `truoc/<ten>.png` (thiếu mốc ⇒ ghi mốc); ghi bản mới ở `sau/`. Trả số byte khác.
fn so_moc(ten: &str, a: &AnhRgba8) -> usize {
    let goc = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../_log/dot_1812i/vien2_cai");
    let png = xuong_anh::png::ghi_png(a).unwrap();
    let p = goc.join("truoc").join(format!("{ten}.png"));
    if !p.exists() {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, &png).unwrap();
        println!("[moc] GHI MỐC {ten}");
        return 0;
    }
    std::fs::create_dir_all(goc.join("sau")).unwrap();
    std::fs::write(goc.join("sau").join(format!("{ten}.png")), &png).unwrap();
    let m = xuong_anh::png::doc_png(&std::fs::read(&p).unwrap()).unwrap();
    assert_eq!((a.rong, a.cao), (m.rong, m.cao), "{ten}: khác cỡ");
    let khac = a.dl.iter().zip(&m.dl).filter(|(x, y)| x != y).count();
    println!("[moc] {ten}: {khac} byte khác mốc ({}×{})", a.rong, a.cao);
    khac
}

/// (b) Đường cũ (`hai_luot = false`) trùng từng byte với ảnh vẽ trước khi tách hàm tô. Dùng mốc trên đĩa ⇒ ignore.
#[test]
#[ignore = "so với mốc cục bộ _log/dot_1812i/vien2_cai/truoc"]
fn duong_cu_trung_moc() {
    if !co_gpu() {
        return;
    }
    let mut tong = 0;
    tong += so_moc("the_512_30", &ve(&mut toc(vl_the(), false), 512, 30.0));
    tong += so_moc("the_dao_512_30", &ve(&mut toc(vl_the(), true), 512, 30.0));
    for k in [0u32, 9, 18, 27] {
        tong += so_moc(&format!("the_256_{k}"), &ve(&mut toc(vl_the(), false), 256, k as f32 * 10.0));
    }
    let nua: AnhRgba8 = AnhRgba8 { rong: 64, cao: 64, dl: (0..64 * 64).flat_map(|i| [255, 255, 255, if i % 64 < 32 { 255 } else { 0 }]).collect(), srgb: false };
    tong += so_moc("tam_nua_160", &tam_phang(VlToc::default(), Some(nua)));
    tong += so_moc("tam_le_3x5_160", &tam_phang(VlToc::default(), Some(AnhRgba8 { rong: 3, cao: 5, dl: (0..15).flat_map(|i| [0, 0, 0, i * 17]).collect(), srgb: false })));
    tong += so_moc("tam_dac_160", &tam_phang(VlToc::default(), None));
    tong += so_moc("tam_a128_160", &tam_phang(VlToc::default(), Some(anh_phang(8, [255, 255, 255, 128], false))));
    assert_eq!(tong, 0, "đường cũ phải trùng từng byte với mốc");
    assert_eq!(so_loi_gpu(), 0);
}

fn vl_hai() -> VlToc {
    VlToc { hai_luot: true, ..vl_the() }
}

/// (c) Hai lượt: vẽ hai lần trùng byte; đảo thứ tự vật: độ phủ trùng, màu lệch > 8/255 ≤ 0,5 % điểm.
#[test]
fn hai_luot_tat_dinh_va_dao_thu_tu() {
    if !co_gpu() {
        return;
    }
    let a = ve(&mut toc(vl_hai(), false), 512, 30.0);
    let b = ve(&mut toc(vl_hai(), false), 512, 30.0);
    assert_eq!(lech(&a, &b, 0), 0.0, "hai lần vẽ phải trùng từng byte");
    let cu = ve(&mut toc(vl_the(), false), 512, 30.0);
    println!("[hai_luot] so đường cũ A2C: lệch {:.2} % điểm (> 8/255)", lech(&a, &cu, 8) * 100.0);
    assert!(lech(&a, &cu, 8) > 0.0, "hai lượt phải khác đường cũ");
    let dao = ve(&mut toc(vl_hai(), true), 512, 30.0);
    let (d0, d8) = (lech(&a, &dao, 0), lech(&a, &dao, 8));
    println!("[hai_luot] đảo thứ tự 73 vật, màu: lệch {:.4} % (>0), {:.4} % (>8/255)", d0 * 100.0, d8 * 100.0);
    assert!(d8 <= 0.005, "màu lệch > 8/255 ở {:.3} % > 0,5 %", d8 * 100.0);
    // độ phủ: tóc ĐEN (màu 0, không đèn ⇒ tô = 0) trên nền trắng phẳng ⇒ điểm ảnh = nền·Π(1 − f), không phụ thuộc thứ tự
    let phu = |dao: bool| {
        let mut u = toc(VlToc { mau: [0.0; 3], ..vl_hai() }, dao);
        (u.den, u.nen) = (Vec::new(), Nen::Phang([1.0; 3]));
        ve(&mut u, 512, 30.0)
    };
    let (p0, p1) = (phu(false), phu(true));
    let (k0, k2) = (lech(&p0, &p1, 0), lech(&p0, &p1, 2));
    let phu_tb = |a: &AnhRgba8| a.dl.chunks_exact(4).map(|p| 255.0 - p[0] as f64).sum::<f64>();
    println!("[hai_luot] đảo thứ tự, độ phủ (tóc đen / nền trắng): lệch {:.4} % (>0), {:.4} % (>2/255); tổng phủ {:.0} / {:.0}", k0 * 100.0, k2 * 100.0, phu_tb(&p0), phu_tb(&p1));
    assert!(k2 == 0.0, "độ phủ phải trùng (chỉ cho sai số làm tròn 8 bit ≤ 2/255), lệch {:.4} %", k2 * 100.0);
    assert_eq!(so_loi_gpu(), 0);
}

/// (c) Xoay 360° (36 ảnh 256²): ảnh kề lệch ≤ 3 % (như đường cũ).
#[test]
fn hai_luot_xoay_360_khong_nhap_nhay() {
    if !co_gpu() {
        return;
    }
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut u = toc(vl_hai(), false);
    let anh: Vec<AnhRgba8> = (0..36).map(|k| nm.ve(&mut u, 256, 256, &may(k as f32 * 10.0), 0.0).unwrap()).collect();
    let mut lon = [0.0f64; 3];
    for k in 0..36 {
        for (i, kenh) in [0u8, 2, 8].into_iter().enumerate() {
            lon[i] = lon[i].max(lech(&anh[k], &anh[(k + 1) % 36], kenh));
        }
    }
    println!("[hai_luot] xoay 360°: ảnh kề lệch lớn nhất {:.3} % (>0), {:.3} % (>2/255), {:.3} % (>8/255)", lon[0] * 100.0, lon[1] * 100.0, lon[2] * 100.0);
    assert!(lon[0] <= 0.03, "ảnh kề lệch {:.3} % > 3 %", lon[0] * 100.0);
    assert_eq!(so_loi_gpu(), 0);
}

/// (c) Alpha phẳng: 255 ⇒ thẻ đặc (trùng đường cũ); 0 ⇒ biến mất; 0,25 ⇒ trộn nửa (độ phủ ≈ 0,5).
#[test]
fn hai_luot_alpha_phang() {
    if !co_gpu() {
        return;
    }
    let hai = VlToc { hai_luot: true, ..VlToc::default() };
    let a255 = tam_phang(hai.clone(), Some(anh_phang(8, [0, 0, 0, 255], false)));
    let cu255 = tam_phang(VlToc::default(), Some(anh_phang(8, [0, 0, 0, 255], false)));
    println!("[hai_luot] alpha 255 so đường cũ: lệch {:.4} % (>0)", lech(&a255, &cu255, 0) * 100.0);
    assert_eq!(lech(&a255, &cu255, 2), 0.0, "alpha 255 phải là thẻ đặc như đường cũ");
    assert!(so_khac_nen(&a255, 8) > 3000);
    let a0 = tam_phang(hai.clone(), Some(anh_phang(8, [255, 255, 255, 0], false)));
    assert_eq!(so_khac_nen(&a0, 3), 0, "alpha 0 phải biến mất");
    let a25 = tam_phang(hai, Some(anh_phang(8, [255, 255, 255, 64], false)));
    // nền đen ⇒ điểm ảnh = f · màu thẻ đặc; f mong đợi = alpha_mep(64/255)
    let tong = |a: &AnhRgba8| a.dl.chunks_exact(4).map(|p| p[..3].iter().map(|&x| x as f64).sum::<f64>()).sum::<f64>();
    let ti = tong(&a25) / tong(&a255);
    let mong = xuong_ve::toc_the::alpha_mep(64.0 / 255.0) as f64;
    println!("[hai_luot] alpha 0,25: độ phủ {ti:.4} (mong đợi {mong:.4}); điểm khác nền {} / {}", so_khac_nen(&a25, 3), so_khac_nen(&a255, 3));
    assert!((ti - mong).abs() <= 0.02, "alpha 0,25 phải trộn nửa, được {ti:.4}");
    assert_eq!(so_loi_gpu(), 0);
}
