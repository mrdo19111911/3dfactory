//! XEM-5.1 tóc SỢI (tuỳ chọn): dải quay mặt về máy, Kajiya-Kay 2 vệt, alpha-to-coverage.
//! TẦNG GIẢ: chưa có nguồn tóc sợi từ miền TOC → sợi sinh bằng `toc_soi_luoi::soi_gia` (rủ từ một đầu cầu).
//! Đo: 100 000 sợi × 16 điểm ở 1280×800: ms/khung = nộp lệnh vẽ + chờ GPU xong (`BoVeGpu` trực tiếp, không đọc ảnh
//! về CPU). Nên chạy `--release` và `--test-threads=1` (các test khác tranh GPU làm nhiễu số đo). Ngưỡng: ≥ 60 khung/giây.
//! Ảnh ứng viên: `kiem/anh_moi/cho_duyet/xem_5_1_toc_soi_v3.png` (CHƯA có ảnh chuẩn `toc_soi.png` để so ≤ 1 %).

mod ghi_cho_duyet;
mod so_chuan;
use std::f32::consts::{PI, TAU};
use std::time::Instant;

use xuong_ve::kieu::*;
use xuong_ve::canh_ve::BoVeGpu;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};
use xuong_ve::thiet_bi::{so_loi_gpu, DichVe, KIEU_NGOAI_MAN};
use xuong_ve::toc_soi_luoi::{luoi_soi, soi_gia};

const TAM: Vec3 = Vec3::new(0.0, 1.5, 0.0);
const R: f32 = 0.09;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

fn cau(r: f32) -> LuoiVe {
    let (vong, cung) = (24u32, 48u32);
    let (mut vi_tri, mut phap, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=vong {
        let th = PI * i as f32 / vong as f32;
        for j in 0..=cung {
            let ph = TAU * j as f32 / cung as f32;
            let n = Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
            vi_tri.push(TAM + n * r);
            phap.push(n);
        }
    }
    for i in 0..vong {
        for j in 0..cung {
            let a = i * (cung + 1) + j;
            tam.push([a, a + cung + 1, a + 1]);
            tam.push([a + 1, a + cung + 1, a + cung + 2]);
        }
    }
    LuoiVe { vi_tri, phap, uv: None, tam, dong: false }
}

/// Đầu giả + tóc sợi. `n` sợi; `dao`: đảo thứ tự sợi; `lech`: dời hai vệt sáng.
struct Toc {
    vat: Vec<VatVe>,
    den: Vec<Den>,
    n: usize,
    be_rong: f32,
    dao: bool,
    lech: [f32; 2],
}

fn toc(n: usize, be_rong: f32) -> Toc {
    let den = vec![
        Den { huong: Vec3::new(-0.4, -0.5, -0.8).normalize(), mau: [1.0, 0.95, 0.88], cuong_do: 1.3, bong: false, diem: None, ..Den::default() },
        Den { huong: Vec3::new(0.6, -0.2, 0.7).normalize(), mau: [0.5, 0.6, 0.9], cuong_do: 0.5, bong: false, diem: None, ..Den::default() },
    ];
    Toc { vat: Vec::new(), den, n, be_rong, dao: false, lech: [0.1, -0.15] }
}

impl UngDung for Toc {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let mut diem = soi_gia(self.n, 16, TAM, R, 12345);
            if self.dao {
                let soi: Vec<Vec<Vec3>> = diem.chunks(16).rev().map(|c| c.to_vec()).collect();
                diem = soi.concat();
            }
            let dau = bv.tai_luoi(&cau(R));
            let soi = bv.tai_luoi(&luoi_soi(&diem, 16, self.be_rong));
            self.vat.push(VatVe { luoi: dau, vat_lieu: VatLieu::Don([0.55, 0.38, 0.3]), hien: true, ma_chon: 0 });
            let vl = VlToc { mau: [0.04, 0.02, 0.009], anh_alpha: Some(ANH_SOI), lech_bong: self.lech, nham: 0.35, ..VlToc::default() };
            self.vat.push(VatVe { luoi: soi, vat_lieu: VatLieu::Toc(vl), hien: true, ma_chon: 0 });
        }
        let hop = (TAM - Vec3::new(0.3, 0.4, 0.3), TAM + Vec3::new(0.3, 0.15, 0.3));
        Canh { vat: &self.vat, den: &self.den, nen: Nen::DaiMau([0.12, 0.13, 0.16], [0.03, 0.03, 0.04]), hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "tóc sợi thử".into()
    }
}

fn may() -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::new(0.0, 1.42, 0.0), 0.5, 0.1, 1.3, 0.35);
    m
}

fn lech(a: &AnhRgba8, b: &AnhRgba8, kenh: u8) -> f64 {
    xuong_anh::so::so_anh(a, b, kenh).unwrap().ti_le_lech
}

/// Số điểm khác màu nền (nền của ảnh không có tóc) — "có sợi".
fn so_diem_khac(a: &AnhRgba8, nen: &AnhRgba8) -> usize {
    a.dl.chunks_exact(4).zip(nen.dl.chunks_exact(4)).filter(|(p, q)| (0..3).any(|k| p[k].abs_diff(q[k]) > 8)).count()
}

/// ms/khung GPU thuần: vẽ `n` sợi bằng `BoVeGpu` thẳng (KHÔNG đọc ảnh về CPU), mỗi khung nộp lệnh rồi chờ GPU xong.
fn do_ms(n: usize, w: u32, h: u32) -> f64 {
    let g = gpu_chung().unwrap();
    let mut bv = BoVeGpu::moi(&g.may, &g.hang, KIEU_NGOAI_MAN);
    let dich = DichVe::moi(&g.may, w, h, KIEU_NGOAI_MAN);
    let dich_anh = g.may.create_texture(&wgpu::TextureDescriptor {
        label: Some("toc_soi_dich"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: KIEU_NGOAI_MAN,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let nhin = dich_anh.create_view(&wgpu::TextureViewDescriptor::default());
    let mut cam = may();
    cam.ti_le = w as f32 / h as f32;
    let mut u = toc(n, 0.0015);
    let mut khung = |bv: &mut BoVeGpu| {
        let canh = u.khung(0.0, &mut bv.kho);
        bv.cap_nhat(&canh, &cam);
        let mut lenh = g.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("do_toc_soi") });
        bv.ve_vao(&mut lenh, &dich, &nhin, [0, 0, w, h]);
        g.hang.submit([lenh.finish()]);
        g.may.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    };
    for _ in 0..5 {
        khung(&mut bv); // khung đầu tải lưới + dựng ống
    }
    let so_khung = 40;
    let t = Instant::now();
    for _ in 0..so_khung {
        khung(&mut bv);
    }
    t.elapsed().as_secs_f64() * 1000.0 / so_khung as f64
}

#[test]
fn soi_100k_chay_tren_60_khung_giay_va_ghi_anh() {
    if !co_gpu() {
        return;
    }
    let (w, h) = (1280, 800);
    println!("[toc_soi] card: {}", gpu_chung().unwrap().ten);
    for n in [0usize, 10_000, 30_000] {
        println!("[toc_soi] (tham khảo) {n} sợi: {:.2} ms/khung GPU", do_ms(n, w, h));
    }
    let ms = do_ms(100_000, w, h);
    println!("[toc_soi] 100 000 sợi × 16 điểm (3,2 triệu đỉnh, 3 triệu tam giác), {w}×{h}, MSAA 4: {ms:.2} ms/khung (nộp lệnh + chờ GPU, không đọc ảnh) = {:.1} khung/giây (ngưỡng ≥ 60)", 1000.0 / ms);
    // ảnh ứng viên + tính tất định (qua ve_ngoai, có đọc ảnh)
    let m = may();
    let mut u = toc(30_000, 0.0012);
    let a = ve_ngoai(&mut u, w, h, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut u, w, h, &m, 0.0).unwrap();
    println!("[toc_soi] 2 khung cùng cảnh: lệch {:.4} % điểm", lech(&a, &b, 0) * 100.0);
    assert_eq!(lech(&a, &b, 0), 0.0, "vẽ lặp phải trùng từng byte");
    ghi_cho_duyet::ghi_cho_duyet("xem_5_1_toc_soi_v3.png", &a);
    so_chuan::so_chuan(&a, "xem_5_1_toc_soi.png");
    assert!(1000.0 / ms >= 60.0, "chỉ {:.1} khung/giây < 60", 1000.0 / ms);
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn soi_manh_hon_diem_anh_van_thay_va_thu_tu_khong_doi_anh() {
    if !co_gpu() {
        return;
    }
    let m = may();
    let nen = ve_ngoai(&mut toc(0, 0.0015), 512, 320, &m, 0.0).unwrap();
    // sợi rất mảnh (0,2 mm) vẫn thành ít nhất một số điểm (dải ≥ 1 điểm ảnh, bù bằng độ trong)
    let manh = ve_ngoai(&mut toc(4000, 2e-4), 512, 320, &m, 0.0).unwrap();
    let day = ve_ngoai(&mut toc(4000, 0.0015), 512, 320, &m, 0.0).unwrap();
    let (sm, sd) = (so_diem_khac(&manh, &nen), so_diem_khac(&day, &nen));
    println!("[toc_soi] 4000 sợi, điểm khác nền: mảnh 0,2 mm {sm}, dày 1,5 mm {sd} (đầu giả có sẵn trong nền? nền = chỉ đầu)");
    assert!(sm > 0 && sd > sm, "sợi mảnh phải còn thấy được và ít đậm hơn sợi dày");
    // không phụ thuộc thứ tự vẽ: đảo thứ tự 4000 sợi
    let mut dao = toc(4000, 0.0015);
    dao.dao = true;
    let d = ve_ngoai(&mut dao, 512, 320, &m, 0.0).unwrap();
    let (l0, l8) = (lech(&day, &d, 0), lech(&day, &d, 8));
    println!("[toc_soi] đảo thứ tự sợi: lệch {:.4} % (>0), {:.4} % (>8/255)", l0 * 100.0, l8 * 100.0);
    assert!(l8 < 0.001, "thứ tự vẽ không được đổi ảnh");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn soi_hai_vet_sang_doi_theo_lech_bong() {
    if !co_gpu() {
        return;
    }
    let m = may();
    let a = ve_ngoai(&mut toc(6000, 0.0015), 512, 320, &m, 0.0).unwrap();
    let mut u = toc(6000, 0.0015);
    u.lech = [0.6, -0.5];
    let b = ve_ngoai(&mut u, 512, 320, &m, 0.0).unwrap();
    let l = lech(&a, &b, 6);
    println!("[toc_soi] dời vệt sáng (0,1/−0,15 → 0,6/−0,5): lệch {:.2} % điểm (>6/255)", l * 100.0);
    assert!(l > 0.002, "vệt sáng phải đổi theo lech_bong");
    assert_eq!(so_loi_gpu(), 0);
}
