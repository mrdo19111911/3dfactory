//! XEM-5.3 vải: chụp `ve_ngoai` 2 lần trùng 0 %; mặt trong (mặt sau tấm vải) pháp tuyến lật đúng — không đen:
//! ≥ 99 % điểm sáng > 10/255; ảnh pháp + sheen có tác dụng; thiếu ảnh không panic.
//! Dữ liệu thử sinh bằng code: tấm vải 1 × 1 m gợn sóng, ảnh màu ô vải + ảnh pháp vân dệt.
//! Ảnh ứng viên: `xuong/kiem/anh_moi/xem_5/vai.png` (KHÔNG ghi vào `kiem/anh_chuan`).

mod ghi_cho_duyet;
mod so_chuan;
use std::path::PathBuf;
use std::f32::consts::{PI, TAU};

use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::gpu_chung;
use xuong_ve::thiet_bi::so_loi_gpu;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

/// Ảnh 64×64: (màu sRGB ô kẻ, pháp tuyến vân dệt tuyến tính).
fn anh_vai() -> (AnhRgba8, AnhRgba8) {
    let n = 64u32;
    let (mut mau, mut phap) = (Vec::new(), Vec::new());
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
            let o = ((u * 4.0) as u32 + (v * 4.0) as u32) % 2;
            mau.extend_from_slice(if o == 0 { &[170, 60, 70, 255] } else { &[200, 190, 170, 255] });
            // vải dệt trơn 4 × 4 ô: ô chẵn sợi dọc nổi lên (cao độ h = sin(π·fu), sợi chạy dọc theo v), ô lẻ sợi
            // ngang nổi (h = sin(π·fv)); độ dốc k = 0,3 → pháp = (−∂h/∂fu, −∂h/∂fv, 1) chuẩn hoá. Ảnh ra là lưới đan
            // ô rõ ràng (sợi ngang/dọc xen kẽ), không giống vằn chéo của lỗi lấy mẫu/moiré.
            let (fu, fv) = ((u * 4.0).fract(), (v * 4.0).fract());
            let (ci, cj) = ((u * 4.0) as u32, (v * 4.0) as u32);
            let k = 0.3 * PI;
            let p = if (ci + cj) % 2 == 0 { Vec3::new(-k * (PI * fu).cos(), 0.0, 1.0) } else { Vec3::new(0.0, -k * (PI * fv).cos(), 1.0) }.normalize();
            let b = |x: f32| ((x * 0.5 + 0.5) * 255.0).round() as u8;
            phap.extend_from_slice(&[b(p.x), b(p.y), b(p.z), 255]);
        }
    }
    (AnhRgba8 { rong: n, cao: n, dl: mau, srgb: true }, AnhRgba8 { rong: n, cao: n, dl: phap, srgb: false })
}

/// Tấm vải x, y ∈ [−0,5; 0,5] + (0, 1, 0), gợn z = 0,06·sin(3πx)·cos(2πy); pháp tuyến mặt trước về +z.
fn tam_vai() -> LuoiVe {
    let m = 48u32;
    let (mut vi_tri, mut phap, mut uv, mut tam) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for j in 0..=m {
        for i in 0..=m {
            let (x, y) = (i as f32 / m as f32 - 0.5, j as f32 / m as f32 - 0.5);
            let z = 0.06 * (3.0 * PI * x).sin() * (TAU * y).cos();
            let dzx = 0.06 * 3.0 * PI * (3.0 * PI * x).cos() * (TAU * y).cos();
            let dzy = -0.06 * TAU * (3.0 * PI * x).sin() * (TAU * y).sin();
            vi_tri.push(Vec3::new(x, y + 1.0, z));
            phap.push(Vec3::new(-dzx, -dzy, 1.0).normalize());
            uv.push(Vec2::new((x + 0.5) * 3.0, (0.5 - y) * 3.0));
        }
    }
    for j in 0..m {
        for i in 0..m {
            let a = j * (m + 1) + i;
            tam.push([a, a + 1, a + m + 2]);
            tam.push([a, a + m + 2, a + m + 1]);
        }
    }
    LuoiVe { vi_tri, phap, uv: Some(uv), tam, dong: false }
}

/// Cảnh vải. `co_anh`: tải ảnh màu + pháp; `bong_mo` = sheen; `den_sau`: đèn chiếu từ phía −z (mặt trong).
struct Vai {
    vat: Vec<VatVe>,
    den: Vec<Den>,
    co_anh: bool,
    id_la: bool,
    bong_mo: f32,
}

fn vai(co_anh: bool, bong_mo: f32, den_sau: bool) -> Vai {
    let huong = if den_sau { Vec3::new(0.2, -0.3, 1.0) } else { Vec3::new(-0.4, -0.6, -1.0) };
    let den = vec![Den { huong: huong.normalize(), mau: [1.0, 0.97, 0.92], cuong_do: 2.5, bong: false, diem: None, ..Den::default() }];
    Vai { vat: Vec::new(), den, co_anh, id_la: false, bong_mo }
}

impl UngDung for Vai {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let (mau, phap) = if self.co_anh {
                let (m, p) = anh_vai();
                (Some(bv.tai_anh(&m)), Some(bv.tai_anh(&p)))
            } else if self.id_la {
                (Some(876_543), Some(876_544))
            } else {
                (None, None)
            };
            let vl = VatLieu::Vai(VlVai { mau, mau_goc: [0.9, 0.9, 1.0], phap, bong_mo: self.bong_mo });
            let id = bv.tai_luoi(&tam_vai());
            self.vat.push(VatVe { luoi: id, vat_lieu: vl, hien: true, ma_chon: 0 });
        }
        let hop = (Vec3::new(-0.5, 0.5, -0.06), Vec3::new(0.5, 1.5, 0.06));
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "vải thử".into()
    }
}

fn may(huong: f32, nghieng: f32, kc: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::new(0.0, 1.0, 0.0), huong, nghieng, kc, 0.75);
    m
}

fn lech(a: &AnhRgba8, b: &AnhRgba8, kenh: u8) -> f64 {
    xuong_anh::so::so_anh(a, b, kenh).unwrap().ti_le_lech
}

#[test]
fn vai_tat_dinh_va_ghi_anh() {
    if !co_gpu() {
        return;
    }
    let m = may(0.6, 0.35, 2.0);
    let a = ve_ngoai(&mut vai(true, 0.6, false), 512, 512, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut vai(true, 0.6, false), 512, 512, &m, 0.0).unwrap();
    println!("[vai] 2 lần chụp 512²: lệch {:.4} % điểm", lech(&a, &b, 0) * 100.0);
    assert_eq!(lech(&a, &b, 0), 0.0, "hai lần vẽ phải trùng từng byte");
    let khong_sheen = ve_ngoai(&mut vai(true, 0.0, false), 512, 512, &m, 0.0).unwrap();
    let khong_anh = ve_ngoai(&mut vai(false, 0.6, false), 512, 512, &m, 0.0).unwrap();
    let (ks, ka) = (lech(&a, &khong_sheen, 2), lech(&a, &khong_anh, 8));
    println!("[vai] sheen 0,6 vs 0: lệch {:.2} % (>2/255); có ảnh vs không ảnh: {:.2} % (>8/255)", ks * 100.0, ka * 100.0);
    assert!(ks > 0.05 && ka > 0.2, "sheen và ảnh phải đổi ảnh");
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_5");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("vai.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    // bản duyệt `_v3` (hoạ tiết dệt rõ ràng, tên mới — không ghi đè `_v2`)
    ghi_cho_duyet::ghi_cho_duyet("xem_5_3_vai_v3.png", &a);
    so_chuan::so_chuan(&a, "xem_5_3_vai.png");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn vai_mat_trong_khong_den() {
    if !co_gpu() {
        return;
    }
    // máy ở −z nhìn mặt SAU tấm vải, đèn chiếu từ phía máy; nền đen + ánh trời 0 → chỗ pháp tuyến sai sẽ đen
    let m = may(PI, 0.0, 1.0);
    for (ten, co_anh) in [("có ảnh", true), ("không ảnh", false)] {
        let a = ve_ngoai(&mut vai(co_anh, 0.5, true), 512, 512, &m, 0.0).unwrap();
        let sang = a.dl.chunks_exact(4).filter(|p| (p[0] as u32 + p[1] as u32 + p[2] as u32) > 30).count();
        let ti_le = sang as f64 / (512.0 * 512.0);
        println!("[vai] mặt trong ({ten}): {:.3} % điểm sáng > 10/255 (trung bình RGB)", ti_le * 100.0);
        assert!(ti_le >= 0.99, "mặt trong bị đen: chỉ {:.3} % điểm sáng", ti_le * 100.0);
    }
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn vai_thieu_anh_khong_panic() {
    if !co_gpu() {
        return;
    }
    let m = may(0.0, 0.0, 2.0);
    let mut la = vai(false, 0.5, false);
    la.id_la = true;
    let a = ve_ngoai(&mut la, 128, 128, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut vai(false, 0.5, false), 128, 128, &m, 0.0).unwrap();
    println!("[vai] id ảnh lạ vs không ảnh: lệch {:.4} %", lech(&a, &b, 0) * 100.0);
    assert_eq!(lech(&a, &b, 0), 0.0, "id ảnh lạ = mặc định");
    assert_eq!(so_loi_gpu(), 0);
}
