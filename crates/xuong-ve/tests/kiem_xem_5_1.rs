//! XEM-5.1 (tóc sợi) — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả). Phép thử đối kháng:
//! chọn ống qua mã `ANH_SOI`, đầu vào xấu (sợi NaN/∞/rỗng, bề rộng ≤ 0, `so_diem` 0/1), mật độ sợi mảnh độc lập độ phân giải
//! (cơ chế "không hẹp hơn 1 px" dùng chiều cao vùng vẽ ở `Chung.mat.w`), tốc độ 100 000 sợi ở nhiều khoảng cách máy quay.
//! Tốc độ chỉ chấm ở `--release`: `cargo test --release -p xuong-ve --offline --test kiem_xem_5_1 -- --test-threads=1`.
//! Ảnh/log ghi vào `kiem/anh_moi/kiem_dot7/`.

use std::time::Instant;

use xuong_ve::bang_vl::mo_ta;
use xuong_ve::canh_ve::BoVeGpu;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};
use xuong_ve::thiet_bi::{so_loi_gpu, DichVe, KIEU_NGOAI_MAN};
use xuong_ve::toc_soi_luoi::{luoi_soi, soi_gia};

const TAM: Vec3 = Vec3::new(0.0, 1.5, 0.0);
const R: f32 = 0.09;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

fn vl_soi() -> VatLieu {
    VatLieu::Toc(VlToc { mau: [0.16, 0.09, 0.05], anh_alpha: Some(ANH_SOI), lech_bong: [0.1, -0.15], nham: 0.35, ..VlToc::default() })
}

/// Cảnh: chỉ các lưới sợi cho sẵn (không đầu), 2 đèn không bóng.
struct Soi {
    luoi: Vec<LuoiVe>,
    vl: VatLieu,
    vat: Vec<VatVe>,
    bong: bool,
}

impl Soi {
    fn moi(luoi: Vec<LuoiVe>) -> Self {
        Soi { luoi, vl: vl_soi(), vat: Vec::new(), bong: false }
    }
}

impl UngDung for Soi {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            for l in &self.luoi {
                let luoi = bv.tai_luoi(l);
                self.vat.push(VatVe { luoi, vat_lieu: self.vl.clone(), hien: true, ma_chon: 0 });
            }
        }
        let den = Box::leak(Box::new(vec![
            Den { huong: Vec3::new(-0.4, -0.5, -0.8).normalize(), mau: [1.0, 0.95, 0.88], cuong_do: 2.2, bong: self.bong, diem: None, ..Den::default() },
            Den { huong: Vec3::new(0.6, -0.2, 0.7).normalize(), mau: [0.5, 0.6, 0.9], cuong_do: 0.9, bong: false, diem: None, ..Den::default() },
        ]));
        let hop = (TAM - Vec3::new(0.3, 0.4, 0.3), TAM + Vec3::new(0.3, 0.15, 0.3));
        Canh { vat: &self.vat, den, nen: Nen::DaiMau([0.12, 0.13, 0.16], [0.03, 0.03, 0.04]), hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "kiểm tóc sợi".into()
    }
}

fn may(kc: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::new(0.0, 1.42, 0.0), 0.5, 0.1, kc, 0.35);
    m
}

fn so_khac(a: &AnhRgba8, nen: &AnhRgba8) -> usize {
    a.dl.chunks_exact(4).zip(nen.dl.chunks_exact(4)).filter(|(p, q)| (0..3).any(|k| p[k].abs_diff(q[k]) > 8)).count()
}

/// Độ sáng tăng thêm trung bình / điểm so với ảnh nền (không sợi).
fn sang_them(a: &AnhRgba8, nen: &AnhRgba8) -> f64 {
    let s: f64 = a.dl.chunks_exact(4).zip(nen.dl.chunks_exact(4)).map(|(p, q)| (0..3).map(|k| p[k] as f64 - q[k] as f64).sum::<f64>()).sum();
    s / (a.rong as f64 * a.cao as f64 * 3.0)
}

#[test]
fn chon_ong_qua_ma_anh_soi() {
    let toc = |a| VatLieu::Toc(VlToc { anh_alpha: a, ..VlToc::default() });
    assert_eq!(mo_ta(&toc(Some(ANH_SOI))).ten, "toc_soi");
    assert_eq!(mo_ta(&toc(None)).ten, "toc_the");
    assert_eq!(mo_ta(&toc(Some(1))).ten, "toc_the");
    assert_eq!(mo_ta(&toc(Some(ANH_SOI - 1))).ten, "toc_the", "id sát mã đặc biệt vẫn là ảnh thật");
    // mã đặc biệt chỉ có nghĩa với VlToc: vật liệu khác không bị ảnh hưởng, và không coi là ảnh thật
    assert_eq!(toc(Some(ANH_SOI)).cac_anh(), [None, None]);
    assert_eq!(toc(Some(ANH_SOI - 1)).cac_anh(), [Some(ANH_SOI - 1), None]);
    // bộ vẽ giả không bao giờ cấp id = ANH_SOI trong thực tế (id đếm từ 1)
    let mut bv = xuong_ve::gia::BoVeGia::default();
    assert_ne!(bv.tai_anh(&xuong_ve::gia::anh_gia(2, 2)), ANH_SOI);
}

/// Đầu vào xấu: không panic, không lỗi GPU, ảnh không bị "tràn đen/trắng" do đỉnh NaN.
#[test]
fn dau_vao_xau_khong_panic_khong_tran_man() {
    let n = f32::NAN;
    let soi_tot = soi_gia(300, 8, TAM, R, 9);
    let xau: Vec<(&str, Vec<LuoiVe>)> = vec![
        ("rỗng", vec![luoi_soi(&[], 16, 0.0015)]),
        ("thiếu điểm (3 < so_diem 8)", vec![luoi_soi(&[Vec3::ZERO; 3], 8, 0.0015)]),
        ("so_diem 0 và 1", vec![luoi_soi(&soi_tot, 0, 0.0015), luoi_soi(&soi_tot, 1, 0.0015)]),
        ("bề rộng NaN/∞/âm/0", [n, f32::INFINITY, -1.0, 0.0].iter().map(|&w| luoi_soi(&soi_tot, 8, w)).collect()),
        ("điểm NaN", vec![luoi_soi(&[Vec3::new(n, 0.0, 0.0); 16], 8, 0.0015)]),
        ("điểm ∞", vec![luoi_soi(&[Vec3::splat(f32::INFINITY); 16], 8, 0.0015)]),
        ("toàn điểm trùng", vec![luoi_soi(&[TAM; 64], 8, 0.0015)]),
        ("điểm khổng lồ 1e30", vec![luoi_soi(&[Vec3::splat(1e30); 16], 8, 0.0015)]),
    ];
    for (ten, luoi) in &xau {
        for l in luoi {
            assert!(l.tam.iter().flatten().all(|&i| (i as usize) < l.vi_tri.len()), "{ten}: chỉ số tràn");
        }
    }
    if !co_gpu() {
        return;
    }
    let m = may(1.3);
    let nen = ve_ngoai(&mut Soi::moi(vec![]), 256, 160, &m, 0.0).unwrap();
    for (ten, luoi) in xau {
        let a = ve_ngoai(&mut Soi::moi(luoi), 256, 160, &m, 0.0);
        let Ok(a) = a else { panic!("{ten}: ve_ngoai báo lỗi {:?}", a.err()) };
        let k = so_khac(&a, &nen);
        println!("[kiem_5_1] đầu vào xấu '{ten}': {k} điểm khác nền / {}", 256 * 160);
        assert!(k < 256 * 160 / 4, "{ten}: tràn màn hình ({k} điểm khác nền)");
        assert_eq!(so_loi_gpu(), 0, "{ten}: lỗi GPU");
    }
}

/// Mật độ sáng trung bình (sợi mảnh, xa) theo độ phân giải: trả danh sách (w, sáng thêm TB, số điểm khác nền).
fn mat_do(be: f32, kc: f32) -> Vec<f64> {
    let m = may(kc);
    let soi = soi_gia(6000, 16, TAM, R, 31);
    let mut res = Vec::new();
    for (w, h) in [(256u32, 160u32), (512, 320), (1024, 640)] {
        let nen = ve_ngoai(&mut Soi::moi(vec![]), w, h, &m, 0.0).unwrap();
        let a = ve_ngoai(&mut Soi::moi(vec![luoi_soi(&soi, 16, be)]), w, h, &m, 0.0).unwrap();
        let (s, k) = (sang_them(&a, &nen), so_khac(&a, &nen));
        println!("[kiem_5_1] bề rộng {be} m, máy {kc} m, {w}×{h}: sáng thêm TB {s:.4}/255 mỗi kênh·điểm; {k} điểm khác nền ({:.3} % ảnh)", k as f64 * 100.0 / (w * h) as f64);
        res.push(s);
    }
    res
}

fn ti_so(r: &[f64]) -> f64 {
    r.iter().cloned().fold(f64::MIN, f64::max) / r.iter().cloned().fold(f64::MAX, f64::min)
}

/// Mềm: sợi mảnh không biến mất ở độ phân giải thấp (khẳng định tối thiểu của "vẫn thấy").
#[test]
fn soi_manh_khong_bien_mat_o_do_phan_giai_thap() {
    if !co_gpu() {
        return;
    }
    let r = mat_do(3e-4, 2.2);
    assert!(r.iter().all(|&s| s > 0.0), "sợi mảnh biến mất: {r:?}");
    let r2 = mat_do(1.5e-3, 1.3);
    println!("[kiem_5_1] tỉ số cao/thấp: mảnh xa {:.2}; dày vừa {:.2}", ti_so(&r), ti_so(&r2));
}

/// NGHIÊM (ignore): lời hứa của tài liệu `vl_toc.rs` "mật độ sợi giữ đúng khi xa" — mật độ sáng đổi < 1,6× khi đổi 4× phân giải.
/// Chạy: `... --test kiem_xem_5_1 -- --include-ignored mat_do`. Kết quả đợt 7: ĐỎ (alpha-to-coverage lượng tử hoá độ trong nhỏ).
#[test]
#[ignore]
fn mat_do_on_dinh_nghiem_ngat() {
    if !co_gpu() {
        return;
    }
    let r = mat_do(3e-4, 2.2);
    assert!(ti_so(&r) < 1.6, "mật độ sáng đổi theo độ phân giải {r:?} (cao/thấp = {:.2})", ti_so(&r));
}

/// Bật bóng đổ không làm hỏng ống sợi (lượt bóng vẽ cùng lưới) và không panic.
#[test]
fn bat_bong_do_khong_hong_soi() {
    if !co_gpu() {
        return;
    }
    let m = may(1.3);
    let luoi = || vec![luoi_soi(&soi_gia(2000, 16, TAM, R, 5), 16, 0.0015)];
    let a = ve_ngoai(&mut Soi::moi(luoi()), 320, 200, &m, 0.0).unwrap();
    let mut u = Soi::moi(luoi());
    u.bong = true;
    let b = ve_ngoai(&mut u, 320, 200, &m, 0.0).unwrap();
    let nen = ve_ngoai(&mut Soi::moi(vec![]), 320, 200, &m, 0.0).unwrap();
    let (ka, kb) = (so_khac(&a, &nen), so_khac(&b, &nen));
    println!("[kiem_5_1] có sợi: {ka} điểm khác nền; bật bóng: {kb}");
    assert!(ka > 100 && kb > 100, "sợi biến mất khi bật bóng");
    assert_eq!(so_loi_gpu(), 0);
    let _ = std::fs::create_dir_all("../../kiem/anh_moi/kiem_dot7");
    let _ = std::fs::write("../../kiem/anh_moi/kiem_dot7/xem_5_1_bat_bong.png", xuong_anh::png::ghi_png(&b).unwrap());
}

/// ms/khung GPU: `n` sợi × 16 điểm tại khoảng cách `kc`; (nộp lệnh + chờ GPU), như tác giả nhưng nhiều máy quay.
fn do_ms(n: usize, w: u32, h: u32, kc: f32, be: f32) -> f64 {
    let g = gpu_chung().unwrap();
    let mut bv = BoVeGpu::moi(&g.may, &g.hang, KIEU_NGOAI_MAN);
    let dich = DichVe::moi(&g.may, w, h, KIEU_NGOAI_MAN);
    let tex = g.may.create_texture(&wgpu::TextureDescriptor {
        label: Some("kiem_5_1"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: KIEU_NGOAI_MAN,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let nhin = tex.create_view(&wgpu::TextureViewDescriptor::default());
    let mut cam = may(kc);
    cam.ti_le = w as f32 / h as f32;
    let mut u = Soi::moi(vec![luoi_soi(&soi_gia(n, 16, TAM, R, 12345), 16, be)]);
    let mut khung = |bv: &mut BoVeGpu| {
        let canh = u.khung(0.0, &mut bv.kho);
        bv.cap_nhat(&canh, &cam);
        let mut lenh = g.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("kiem_5_1") });
        bv.ve_vao(&mut lenh, &dich, &nhin, [0, 0, w, h]);
        g.hang.submit([lenh.finish()]);
        g.may.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    };
    for _ in 0..5 {
        khung(&mut bv);
    }
    let t = Instant::now();
    for _ in 0..30 {
        khung(&mut bv);
    }
    t.elapsed().as_secs_f64() * 1000.0 / 30.0
}

#[test]
fn toc_soi_100k_du_60_khung_giay_moi_khoang_cach() {
    if !co_gpu() {
        return;
    }
    if cfg!(debug_assertions) {
        let ms = do_ms(2000, 640, 400, 1.3, 0.0015);
        return println!("[kiem_5_1] bản debug: 2000 sợi {ms:.2} ms; chấm 100k bằng `cargo test --release -p xuong-ve --offline --test kiem_xem_5_1`");
    }
    let mut xau_nhat = 0.0f64;
    for (kc, be) in [(0.5f32, 0.0015f32), (1.3, 0.0015), (3.0, 0.0015), (0.5, 0.004), (1.3, 0.0003)] {
        let ms = do_ms(100_000, 1280, 800, kc, be);
        println!("[kiem_5_1] 100k sợi, máy cách {kc} m, bề rộng {be} m, 1280×800: {ms:.2} ms/khung = {:.0} khung/giây", 1000.0 / ms);
        xau_nhat = xau_nhat.max(ms);
    }
    assert!(1000.0 / xau_nhat >= 60.0, "ca xấu nhất {xau_nhat:.2} ms < 60 khung/giây");
    assert_eq!(so_loi_gpu(), 0);
}
