//! XEM-3.3: vật liệu da (ảnh màu + ảnh pháp tuyến + GGX + tán xạ dưới da theo độ cong + bọc sáng).
//! Dữ liệu thử sinh bằng code: cầu da bán kính 0,1 m (cỡ đầu), đèn bên (+x), nền đen. Không nạp model thật.
//! Không có GPU → in "BỎ QUA" và qua. Ảnh ứng viên: `xuong/kiem/anh_moi/xem_3_3/da.png` (KHÔNG ghi `kiem/anh_chuan`).

use std::f32::consts::{PI, TAU};
use std::path::PathBuf;

mod so_chuan;
use so_chuan::so_chuan;

use xuong_ve::chon::tia;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};
use xuong_ve::thiet_bi::so_loi_gpu;

const R: f32 = 0.1;
const RONG: u32 = 480;
const CAO: u32 = 360;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

/// Ảnh dùng cho một khe: không có, có thật, hay id không tồn tại trong kho.
#[derive(Clone, Copy, PartialEq)]
enum Khe {
    Khong,
    Co,
    Thieu,
}

#[derive(Clone)]
struct Cfg {
    vl: VlDa,
    mau: Khe,
    phap: Khe,
    uv: bool,
}

impl Cfg {
    fn da(vl: VlDa) -> Self {
        Cfg { vl, mau: Khe::Khong, phap: Khe::Khong, uv: true }
    }
}

struct CauDa {
    cfg: Cfg,
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

/// Cầu tâm gốc, 128 × 96 ô, pháp tuyến đơn vị, uv (u quanh, v từ cực trên).
fn luoi_cau(uv: bool) -> LuoiVe {
    let (nu, nv) = (128u32, 96u32);
    let (mut vi_tri, mut phap, mut t) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let ((st, ct), (sp, cp)) = ((TAU * u).sin_cos(), (PI * v).sin_cos());
            let d = Vec3::new(sp * st, cp, sp * ct);
            vi_tri.push(d * R);
            phap.push(d);
            t.push(Vec2::new(u, v));
        }
    }
    let mut tam = Vec::new();
    for j in 0..nv {
        for i in 0..nu {
            let a = j * (nu + 1) + i;
            let (b, c, d) = (a + 1, a + nu + 2, a + nu + 1);
            if j > 0 {
                tam.push([a, d, b]);
            }
            if j + 1 < nv {
                tam.push([b, d, c]);
            }
        }
    }
    LuoiVe { vi_tri, phap, uv: uv.then_some(t), tam, dong: false }
}

/// Ảnh màu giả 64×64 sRGB: hai tông da xen ô 8 px.
fn anh_mau() -> AnhRgba8 {
    let mut dl = Vec::new();
    for y in 0..64u32 {
        for x in 0..64u32 {
            let c = if (x / 8 + y / 8) % 2 == 0 { [235, 190, 165, 255] } else { [180, 120, 100, 255] };
            dl.extend_from_slice(&c);
        }
    }
    AnhRgba8 { rong: 64, cao: 64, dl, srgb: true }
}

/// Ảnh pháp tuyến giả 64×64 tuyến tính: gợn sin (lỗ chân lông phóng to) theo u và v.
fn anh_phap() -> AnhRgba8 {
    let mut dl = Vec::new();
    for y in 0..64u32 {
        for x in 0..64u32 {
            let (fx, fy) = (TAU * 4.0 * x as f32 / 64.0, TAU * 4.0 * y as f32 / 64.0);
            let n = Vec3::new(-0.6 * fx.cos(), -0.6 * fy.cos(), 1.0).normalize();
            let b = |k: f32| ((k * 0.5 + 0.5) * 255.0).round() as u8;
            dl.extend_from_slice(&[b(n.x), b(n.y), b(n.z), 255]);
        }
    }
    AnhRgba8 { rong: 64, cao: 64, dl, srgb: false }
}

impl UngDung for CauDa {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let luoi = bv.tai_luoi(&luoi_cau(self.cfg.uv));
            let mut khe = |k: Khe, a: fn() -> AnhRgba8| match k {
                Khe::Khong => None,
                Khe::Co => Some(bv.tai_anh(&a())),
                Khe::Thieu => Some(987_654),
            };
            let vl = VlDa { mau: khe(self.cfg.mau, anh_mau), phap: khe(self.cfg.phap, anh_phap), ..self.cfg.vl.clone() };
            self.vat.push(VatVe { luoi, vat_lieu: VatLieu::Da(vl), hien: true, ma_chon: 1 });
            self.den.push(Den { huong: -Vec3::X, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() });
        }
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-R), Vec3::splat(R)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "cầu da".into()
    }
}

fn may() -> MayQuay {
    let mut m = MayQuay::default();
    m.ti_le = RONG as f32 / CAO as f32;
    m.vua_khung((Vec3::splat(-R), Vec3::splat(R)));
    m
}

fn ve(cfg: &Cfg) -> AnhRgba8 {
    ve_ngoai(&mut CauDa { cfg: cfg.clone(), vat: Vec::new(), den: Vec::new() }, RONG, CAO, &may(), 0.0).unwrap()
}

fn lech(a: &AnhRgba8, b: &AnhRgba8, kenh: u8) -> (u64, f64) {
    let s = xuong_anh::so::so_anh(a, b, kenh).unwrap();
    (s.so_diem_lech, s.ti_le_lech * 100.0)
}

/// N·L Lambert (đèn +x) của điểm cầu ở mỗi điểm ảnh; None = trượt cầu.
fn ndl_diem(m: &MayQuay, x: u32, y: u32) -> Option<f32> {
    let t = tia(m, Vec2::new(x as f32 + 0.5, y as f32 + 0.5), [0, 0, RONG, CAO]);
    let b = t.goc.dot(t.huong);
    let c = t.goc.length_squared() - R * R;
    let h = b * b - c;
    (h >= 0.0).then(|| (t.goc + t.huong * (-b - h.sqrt())).normalize().x)
}

/// Tỉ lệ điểm vùng chuyển (N·L ∈ [−0,1; 0,1]) có R > G > B.
fn ti_le_rgb_giam(a: &AnhRgba8) -> (usize, f64) {
    let m = may();
    let (mut tong, mut dung) = (0usize, 0usize);
    for y in 0..CAO {
        for x in 0..RONG {
            if ndl_diem(&m, x, y).is_none_or(|n| n.abs() > 0.1) {
                continue;
            }
            let i = ((y * RONG + x) * 4) as usize;
            let (r, g, b) = (a.dl[i], a.dl[i + 1], a.dl[i + 2]);
            tong += 1;
            dung += (r > g && g > b) as usize;
        }
    }
    (tong, dung as f64 * 100.0 / tong.max(1) as f64)
}

#[test]
fn cau_da_den_ben_tat_dinh_vung_chuyen_va_tat_tan_xa() {
    if !co_gpu() {
        return;
    }
    let cfg = Cfg::da(VlDa { ban_kinh_tan_xa: 0.01, ..VlDa::default() });
    let a = ve(&cfg);
    let (n0, _) = lech(&a, &ve(&cfg), 0);
    println!("[vl_da] 2 lần vẽ: {n0} điểm lệch");
    assert_eq!(n0, 0, "hai lần vẽ phải trùng từng byte");
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_3_3");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("da.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    so_chuan(&a, "xem_3_3_da.png");

    let (tong, pt) = ti_le_rgb_giam(&a);
    println!("[vl_da] vùng chuyển (|N·L| ≤ 0,1): {tong} điểm, R > G > B ở {pt:.2} %");
    assert!(tong > 500 && pt >= 90.0);
    // albedo xám: màu vùng chuyển đến từ tán xạ chứ không phải từ albedo
    let xam = Cfg::da(VlDa { mau_goc: [0.6; 3], ban_kinh_tan_xa: 0.01, ..VlDa::default() });
    let (tx, px) = ti_le_rgb_giam(&ve(&xam));
    println!("[vl_da] albedo xám: {tx} điểm, R > G > B ở {px:.2} %");
    assert!(px >= 90.0);

    let tat = ve(&Cfg::da(VlDa { ban_kinh_tan_xa: 0.0, ..cfg.vl.clone() }));
    std::fs::write(d.join("da_tat_tan_xa.png"), xuong_anh::png::ghi_png(&tat).unwrap()).unwrap();
    let (n, p) = lech(&a, &tat, 8);
    println!("[vl_da] tắt tán xạ: {n} điểm lệch > 8/255 = {p:.2} % ảnh");
    assert!(p >= 5.0, "tắt tán xạ phải đổi ≥ 5 % ảnh, được {p:.2} %");
    let (_, pt_tat) = ti_le_rgb_giam(&ve(&Cfg::da(VlDa { mau_goc: [0.6; 3], ban_kinh_tan_xa: 0.0, ..VlDa::default() })));
    println!("[vl_da] albedo xám, tắt tán xạ: R > G > B ở {pt_tat:.2} % (đối chứng)");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn anh_mau_anh_phap_va_anh_thieu() {
    if !co_gpu() {
        return;
    }
    let goc = Cfg::da(VlDa { ban_kinh_tan_xa: 0.01, ..VlDa::default() });
    let khong = ve(&goc);
    // id ảnh không có trong kho → y như không có ảnh (mặc định), không panic, không màu lạ
    let thieu = ve(&Cfg { mau: Khe::Thieu, phap: Khe::Thieu, ..goc.clone() });
    assert_eq!(lech(&khong, &thieu, 0).0, 0, "ảnh thiếu phải ra như không ảnh");
    // ảnh màu, ảnh pháp đều đổi ảnh
    let mau = ve(&Cfg { mau: Khe::Co, ..goc.clone() });
    let phap = ve(&Cfg { phap: Khe::Co, ..goc.clone() });
    let (nm, pm) = lech(&khong, &mau, 8);
    let (np, pp) = lech(&khong, &phap, 8);
    println!("[vl_da] ảnh màu đổi {nm} điểm ({pm:.2} %), ảnh pháp đổi {np} điểm ({pp:.2} %)");
    assert!(pm > 5.0 && pp > 2.0);
    let ca_hai = ve(&Cfg { mau: Khe::Co, phap: Khe::Co, ..goc.clone() });
    assert_eq!(lech(&ca_hai, &ve(&Cfg { mau: Khe::Co, phap: Khe::Co, ..goc.clone() }), 0).0, 0);
    // lưới không uv + ảnh pháp: khung tiếp tuyến suy biến → giữ pháp tuyến đỉnh (không NaN)
    let khong_uv = Cfg { uv: false, ..goc.clone() };
    let (n, _) = lech(&ve(&khong_uv), &ve(&Cfg { phap: Khe::Co, ..khong_uv.clone() }), 0);
    assert_eq!(n, 0, "không uv: ảnh pháp không được làm đổi ảnh");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn bang_cpu_khop_tinh_truc_tiep() {
    use xuong_ve::vl_da::bang::{tinh_d, tra};
    for &(ndl, a) in &[(0.3f32, 0.0f32), (-0.05, 0.1), (0.5, 0.4), (0.9, 1.5)] {
        let (b, t) = (tra(ndl, a), tinh_d(ndl, a));
        assert!((b - t).abs() < 0.01, "D({ndl}, {a}): bảng {b} vs tính {t}");
    }
}
