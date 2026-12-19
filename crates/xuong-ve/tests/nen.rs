//! XEM-4.3: nền dải màu / màu đặc qua tông ACES + sRGB, sàn đỡ bóng, bóng tiếp xúc mềm (kiểu mới = cảnh có đèn).
//! Không có GPU → phần GPU in "BỎ QUA" và qua. Ảnh ứng viên: `xuong/kiem/anh_moi/xem_4_2/nen.png`
//! (KHÔNG ghi vào `kiem/anh_chuan`).

use std::path::PathBuf;

mod so_chuan;
use so_chuan::so_chuan;

use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::*;
use xuong_ve::nen::NEN_MOI;
use xuong_ve::nen::{hang_nen, NUA_SAN};
use xuong_ve::tiep_xuc::{khung_tiep_xuc, CO_TIEP, O_TOI_THIEU};
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::tong_mau::{ra_8bit, PHOI_SANG_MAC_DINH};

/// Máy quay mặc định, đổi góc ngẩng (rad).
fn may_nghieng(n: f32) -> MayQuay {
    let mut m = MayQuay::default();
    m.nghieng = n;
    m
}

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

#[test]
fn hang_nen_va_khung_tiep_xuc() {
    let hop = (Vec3::new(-0.62, -0.02, -0.53), Vec3::new(0.55, 1.02, 0.34));
    let h = hang_nen(&Nen::Phang([0.2, -1.0, f32::NAN]), hop, None);
    assert_eq!(h[..8], [0.2, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.0], "Phang: trên = dưới, số hỏng → 0");
    assert_eq!(h[11], NUA_SAN);
    assert!((h[8] - 0.0).abs() < 1e-6 && (h[9] + 0.02).abs() < 1e-6 && (h[10] + 0.1).abs() < 1e-6, "tâm sàn như lưới sàn cũ: {:?}", &h[8..11]);
    assert_eq!(h[13], 0.0, "không ảnh tiếp xúc → tắt");
    let (m, o) = khung_tiep_xuc(hop).unwrap();
    let h = hang_nen(&Nen::DaiMau([1.0; 3], [0.0; 3]), hop, Some(&m));
    assert_eq!((h[0], h[4], h[12], h[13]), (1.0, 0.0, CO_TIEP as f32, 1.0));
    assert_eq!(h[16..32], m.to_cols_array());
    // ảnh độ che: phủ hộp (+ lề), ô ≥ 2,5 cm, chiếu thẳng đứng (y không đổi vị trí ảnh), tâm bám ô
    assert!(o >= O_TOI_THIEU);
    for (x, y, z) in [(-0.62, 0.0, 0.34), (0.55, 1.0, -0.53), (0.0, 0.5, 0.0)] {
        let q = m.project_point3(Vec3::new(x, y, z));
        assert!(q.x.abs() < 1.0 && q.y.abs() < 1.0 && q.z == 0.5, "điểm hộp ngoài ảnh độ che: {q}");
        assert_eq!(m.project_point3(Vec3::new(x, y + 3.0, z)).truncate(), q.truncate());
    }
    let tam = m.project_point3(Vec3::ZERO) * (CO_TIEP as f32 * 0.5);
    assert!((tam.x - tam.x.round()).abs() < 1e-3 && (tam.y - tam.y.round()).abs() < 1e-3, "tâm không bám ô: {tam}");
    assert!(khung_tiep_xuc((Vec3::NAN, Vec3::ONE)).is_none());
}

/// Cảnh không vật, một đèn: chỉ có nền (+ sàn nếu bật).
struct Rong {
    den: Vec<Den>,
    nen: Nen,
    san: bool,
}

impl UngDung for Rong {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, _bv: &mut dyn BoVe) -> Canh<'_> {
        Canh { den: &self.den, nen: self.nen.clone(), san: self.san, hop: (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.5, 0.5)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "nền rỗng".into()
    }
}

fn rong(nen: Nen, san: bool) -> Rong {
    Rong { den: vec![Den::default()], nen, san }
}

/// Nền dải đúng công thức CPU: hàng py có t = 1 − (py + 0,5)/cao, màu = ra_man(mix(dưới, trên, t)).
fn so_nen_cpu(a: &AnhRgba8, tren: [f32; 3], duoi: [f32; 3]) -> usize {
    let mut lech = 0;
    for y in 0..a.cao {
        let t = 1.0 - (y as f32 + 0.5) / a.cao as f32;
        let mong = ra_8bit([0, 1, 2].map(|k| duoi[k] + (tren[k] - duoi[k]) * t), PHOI_SANG_MAC_DINH);
        for x in 0..a.rong {
            let i = ((y * a.rong + x) * 4) as usize;
            if (0..3).any(|k| (a.dl[i + k] as i32 - mong[k] as i32).abs() > 1) {
                lech += 1;
            }
        }
    }
    lech
}

#[test]
fn nen_qua_tong_aces_srgb_va_tat_san_khong_con_diem_san() {
    if !co_gpu() {
        return;
    }
    let may = may_nghieng(0.5);
    // giá trị của `NEN_MOI` (khác `NEN_KIEM_CU` → đi đường nền mới)
    let (tren, duoi) = ([0.36, 0.4, 0.5], [0.08, 0.08, 0.1]);
    let tat = ve_ngoai(&mut rong(Nen::DaiMau(tren, duoi), false), 320, 200, &may, 0.0).unwrap();
    let lech = so_nen_cpu(&tat, tren, duoi);
    println!("[nen] dải màu, tắt sàn: {lech} điểm lệch công thức CPU ACES + sRGB (> 1/255)");
    assert_eq!(lech, 0, "tắt sàn: mọi điểm phải là nền (0 điểm màu sàn)");
    let phang = ve_ngoai(&mut rong(Nen::Phang([0.18; 3]), false), 64, 64, &may, 0.0).unwrap();
    assert_eq!(so_nen_cpu(&phang, [0.18; 3], [0.18; 3]), 0, "nền đặc 18 % phải ra {:?}", ra_8bit([0.18; 3], PHOI_SANG_MAC_DINH));
    let bat = ve_ngoai(&mut rong(Nen::DaiMau(tren, duoi), true), 320, 200, &may, 0.0).unwrap();
    let so_san = so_nen_cpu(&bat, tren, duoi);
    println!("[nen] bật sàn: {so_san} điểm sàn");
    assert!(so_san > 320 * 200 / 10, "bật sàn mà chỉ {so_san} điểm khác nền");
    assert_eq!(so_loi_gpu(), 0);
}

/// Cảnh giả với nền/sàn/đèn tuỳ chọn.
struct Gia {
    trong: UngDungGia,
    den: Vec<Den>,
    san: bool,
}

impl UngDung for Gia {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let c = self.trong.khung(dt, bv);
        // nền/sàn MỚI (cảnh giả tự ghim `NEN_KIEM_CU` cho ảnh chuẩn cũ)
        Canh { den: &self.den, nen: NEN_MOI, san: self.san, ..c }
    }
    fn tieu_de(&self) -> String {
        "cảnh giả · nền".into()
    }
}

fn gia(bong: bool, san: bool) -> Gia {
    Gia { trong: UngDungGia::moi_vat_lieu_that(), den: vec![Den { bong, ..Den::default() }], san }
}

fn sang_tai(a: &AnhRgba8, cam: &MayQuay, p: Vec3) -> f32 {
    let q = cam.nhin_chieu().project_point3(p);
    let (x, y) = (((q.x * 0.5 + 0.5) * a.rong as f32) as u32, ((0.5 - q.y * 0.5) * a.cao as f32) as u32);
    let i = ((y * a.rong + x) * 4) as usize;
    (a.dl[i] as f32 + a.dl[i + 1] as f32 + a.dl[i + 2] as f32) / 3.0
}

fn thu_muc_anh() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_4_2")
}

const HOP_TAM: (Vec3, Vec3) = (Vec3::new(-0.15, 0.0, -0.15), Vec3::new(0.15, 0.03, 0.15));

/// Tấm vuông 30 cm nằm ngang cao 3 cm trên sàn (y = 0).
struct TamThap {
    vat: Vec<VatVe>,
    den: Vec<Den>,
    san: bool,
}

impl UngDung for TamThap {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let p = [(-0.15, -0.15), (0.15, -0.15), (0.15, 0.15), (-0.15, 0.15)].map(|(x, z)| Vec3::new(x, 0.03, z));
            let l = LuoiVe { vi_tri: p.to_vec(), phap: vec![Vec3::Y; 4], uv: None, tam: vec![[0, 2, 1], [0, 3, 2]], dong: false };
            self.vat.push(VatVe { luoi: bv.tai_luoi(&l), vat_lieu: VatLieu::Don([0.6; 3]), hien: true, ma_chon: 1 });
        }
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.2; 3]), san: self.san, hop: HOP_TAM, lenh_cam: Some(LenhCam::VuaKhung), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "tấm thấp".into()
    }
}

#[test]
fn bong_tiep_xuc_va_anh_nen_tat_dinh() {
    if !co_gpu() {
        return;
    }
    let (w, h) = (640, 400);
    // tấm 30 × 30 cm cao 3 cm trên sàn, nhìn gần thẳng xuống, đèn KHÔNG bóng: sàn sát mép tấm tối hơn chỉ do bóng tiếp xúc
    let may = may_nghieng(1.45);
    let mut cam = may.clone();
    cam.ti_le = w as f32 / h as f32;
    cam.lenh(LenhCam::VuaKhung, HOP_TAM);
    let anh = ve_ngoai(&mut TamThap { vat: Vec::new(), den: vec![Den { bong: false, ..Den::default() }], san: true }, w, h, &may, 0.0).unwrap();
    let (sat, xa) = (Vec3::new(0.17, 0.0, 0.05), Vec3::new(0.33, 0.0, 0.05));
    let (s_sat, s_xa) = (sang_tai(&anh, &cam, sat), sang_tai(&anh, &cam, xa));
    println!("[nen] bóng tiếp xúc: sàn cách mép tấm 2 cm {s_sat:.1}, cách 18 cm {s_xa:.1} → tối hơn {:.1} %", (1.0 - s_sat / s_xa) * 100.0);
    assert!(s_sat < 0.95 * s_xa, "không thấy bóng tiếp xúc");
    let tat_san = ve_ngoai(&mut TamThap { vat: Vec::new(), den: vec![Den { bong: false, ..Den::default() }], san: false }, w, h, &may, 0.0).unwrap();
    assert!(xuong_anh::so::so_anh(&anh, &tat_san, 2).unwrap().so_diem_lech > 10_000, "tắt sàn phải đổi ảnh");
    std::fs::create_dir_all(thu_muc_anh()).unwrap();
    std::fs::write(thu_muc_anh().join("nen_tiep_xuc.png"), xuong_anh::png::ghi_png(&anh).unwrap()).unwrap();
    so_chuan(&anh, "xem_4_3_tiep_xuc.png");
    // ảnh nền ứng viên: cảnh giả nhìn chếch, bóng + sàn; hai lần trùng từng byte
    let truoc = may_nghieng(0.35);
    let x = ve_ngoai(&mut gia(true, true), w, h, &truoc, 1.0 / 60.0).unwrap();
    let y = ve_ngoai(&mut gia(true, true), w, h, &truoc, 1.0 / 60.0).unwrap();
    assert_eq!(xuong_anh::so::so_anh(&x, &y, 0).unwrap().so_diem_lech, 0, "hai lần vẽ phải trùng từng byte");
    std::fs::write(thu_muc_anh().join("nen.png"), xuong_anh::png::ghi_png(&x).unwrap()).unwrap();
    let khong_bong = ve_ngoai(&mut gia(false, true), w, h, &truoc, 1.0 / 60.0).unwrap();
    std::fs::write(thu_muc_anh().join("nen_khong_bong.png"), xuong_anh::png::ghi_png(&khong_bong).unwrap()).unwrap();
    so_chuan(&x, "xem_4_3_nen.png");
    so_chuan(&khong_bong, "xem_4_3_nen_khong_bong.png");
    assert_eq!(so_loi_gpu(), 0);
}
