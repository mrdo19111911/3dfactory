//! XEM-5.4 mắt: chụp `ve_ngoai` 2 lần trùng 0 %; mống lệch theo góc nhìn 30°: tâm con ngươi dời ≥ 2 px ở 512²
//! (so cùng góc nhìn với `sau_mong` = 0, tức không khúc xạ); nhìn thẳng thì gần như không dời; thiếu ảnh không panic.
//! Dữ liệu thử sinh bằng code: cầu mắt bán kính 12 mm nhìn về +z, uv chiếu đẳng cự quanh trục +z.
//! Ảnh ứng viên: `xuong/kiem/anh_moi/xem_5/mat.png` (KHÔNG ghi vào `kiem/anh_chuan`).

use std::f32::consts::{PI, TAU};
use std::path::PathBuf;

mod so_chuan;
use so_chuan::so_chuan;

use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::gpu_chung;
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::vl_mat::R_MONG;

const R: f32 = 0.012;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

/// Cầu mắt: cực trước ở +z; uv = 0,5 + ρ(θ)·(cos φ, −sin φ), ρ = R_MONG·θ/35° (mống phủ 35° quanh trục), ρ ≤ 0,5.
fn cau_mat() -> LuoiVe {
    let (vong, cung) = (64u32, 96u32);
    let (mut vi_tri, mut phap, mut uv, mut tam) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..=vong {
        let th = PI * i as f32 / vong as f32;
        let rho = (R_MONG * th / 35f32.to_radians()).min(0.5);
        for j in 0..=cung {
            let ph = TAU * j as f32 / cung as f32;
            let n = Vec3::new(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos());
            vi_tri.push(n * R);
            phap.push(n);
            uv.push(Vec2::new(0.5 + rho * ph.cos(), 0.5 - rho * ph.sin()));
        }
    }
    let c = cung + 1;
    for i in 0..vong {
        for j in 0..cung {
            let a = i * c + j;
            tam.push([a, a + c, a + 1]);
            tam.push([a + 1, a + c, a + c + 1]);
        }
    }
    LuoiVe { vi_tri, phap, uv: Some(uv), tam, dong: false }
}

struct Mat {
    vat: Vec<VatVe>,
    den: Vec<Den>,
    vl: VlMat,
}

fn mat(sau_mong: f32, mong: Option<IdAnh>) -> Mat {
    let den = vec![Den { huong: Vec3::new(0.5, -0.6, -1.0).normalize(), mau: [1.0, 0.97, 0.92], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
    Mat { vat: Vec::new(), den, vl: VlMat { mong, chiet_suat: 1.376, sau_mong, ..VlMat::default() } }
}

impl UngDung for Mat {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let id = bv.tai_luoi(&cau_mat());
            self.vat.push(VatVe { luoi: id, vat_lieu: VatLieu::Mat(self.vl.clone()), hien: true, ma_chon: 0 });
        }
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.3, 0.3, 0.32]), hop: (Vec3::splat(-R), Vec3::splat(R)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "mắt thử".into()
    }
}

fn may(huong_do: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::ZERO, huong_do.to_radians(), 0.0, 0.055, R);
    m
}

/// Tâm (px) và số điểm của vùng con ngươi: điểm có kênh lớn nhất < 30/255.
fn tam_nguoi(a: &AnhRgba8) -> (f64, f64, usize) {
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0usize);
    for (i, p) in a.dl.chunks_exact(4).enumerate() {
        if p[0].max(p[1]).max(p[2]) < 30 {
            sx += (i as u32 % a.rong) as f64;
            sy += (i as u32 / a.rong) as f64;
            n += 1;
        }
    }
    let k = n.max(1) as f64;
    (sx / k, sy / k, n)
}

fn lech(a: &AnhRgba8, b: &AnhRgba8) -> f64 {
    xuong_anh::so::so_anh(a, b, 0).unwrap().ti_le_lech
}

#[test]
fn mat_tat_dinh_va_ghi_anh() {
    if !co_gpu() {
        return;
    }
    let m = may(20.0);
    let a = ve_ngoai(&mut mat(0.002, None), 512, 512, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut mat(0.002, None), 512, 512, &m, 0.0).unwrap();
    println!("[mat] 2 lần chụp 512²: lệch {:.4} % điểm", lech(&a, &b) * 100.0);
    assert_eq!(lech(&a, &b), 0.0, "hai lần vẽ phải trùng từng byte");
    // đốm sáng: có điểm gần trắng
    let trang = a.dl.chunks_exact(4).filter(|p| p[0].min(p[1]).min(p[2]) > 240).count();
    println!("[mat] đốm sáng: {trang} điểm > 240/255");
    assert!(trang > 0, "phải có đốm sáng");
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_5");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("mat.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    so_chuan(&a, "xem_5_4_mat.png");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn mat_mong_doi_theo_goc_nhin() {
    if !co_gpu() {
        return;
    }
    let mut doi = [0.0f64; 2];
    for (k, goc) in [0.0f32, 30.0].into_iter().enumerate() {
        let m = may(goc);
        let co = tam_nguoi(&ve_ngoai(&mut mat(0.002, None), 512, 512, &m, 0.0).unwrap());
        let khong = tam_nguoi(&ve_ngoai(&mut mat(0.0, None), 512, 512, &m, 0.0).unwrap());
        doi[k] = ((co.0 - khong.0).powi(2) + (co.1 - khong.1).powi(2)).sqrt();
        println!("[mat] góc {goc}°: tâm con ngươi có khúc xạ ({:.2}, {:.2}) {} điểm, không khúc xạ ({:.2}, {:.2}) {} điểm → dời {:.2} px", co.0, co.1, co.2, khong.0, khong.1, khong.2, doi[k]);
        assert!(co.2 > 500 && khong.2 > 500, "không thấy con ngươi");
    }
    assert!(doi[1] >= 2.0, "nhìn 30°: mống chỉ dời {:.2} px (< 2)", doi[1]);
    assert!(doi[0] < 0.5, "nhìn thẳng: mống dời {:.2} px (phải ≈ 0)", doi[0]);
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn mat_thieu_anh_khong_panic() {
    if !co_gpu() {
        return;
    }
    let m = may(0.0);
    let a = ve_ngoai(&mut mat(0.002, Some(765_432)), 128, 128, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut mat(0.002, None), 128, 128, &m, 0.0).unwrap();
    println!("[mat] id ảnh lạ vs không ảnh: lệch {:.4} %", lech(&a, &b) * 100.0);
    assert_eq!(lech(&a, &b), 0.0, "id ảnh lạ = mắt thủ tục mặc định");
    assert_eq!(so_loi_gpu(), 0);
}
