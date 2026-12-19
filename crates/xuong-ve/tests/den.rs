//! XEM-4.1: đèn nhiều nguồn + ánh trời 2 bán cầu + ACES + sRGB. Không có GPU → in "BỎ QUA" và qua.
//! Ảnh ứng viên ảnh chuẩn: `xuong/kiem/anh_moi/xem_4_1/den_3.png` (KHÔNG ghi vào `kiem/anh_chuan`).

mod ghi_cho_duyet;
mod so_chuan;
use std::path::PathBuf;

use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::*;
use xuong_ve::nen::NEN_APP;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::tong_mau::{ra_8bit, PHOI_SANG_MAC_DINH};

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

/// Một tấm vuông 4 × 4 m ở z = 0 quay về +z (về máy quay mặc định), albedo xám, một đèn chiếu thẳng.
struct OXam {
    luoi: Vec<VatVe>,
    den: Vec<Den>,
    xam: f32,
    cuong_do: f32,
}

impl OXam {
    fn moi(xam: f32, cuong_do: f32) -> Self {
        OXam { luoi: Vec::new(), den: Vec::new(), xam, cuong_do }
    }
}

impl UngDung for OXam {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.luoi.is_empty() {
            let p = [(-2.0, -1.0), (2.0, -1.0), (2.0, 3.0), (-2.0, 3.0)].map(|(x, y)| Vec3::new(x, y, 0.0));
            let l = LuoiVe { vi_tri: p.to_vec(), phap: vec![Vec3::Z; 4], uv: None, tam: vec![[0, 1, 2], [0, 2, 3]], dong: false };
            let id = bv.tai_luoi(&l);
            self.luoi.push(VatVe { luoi: id, vat_lieu: VatLieu::Don([self.xam; 3]), hien: true, ma_chon: 1 });
            self.den.push(Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: self.cuong_do, bong: false, diem: None, ..Den::default() });
        }
        Canh { vat: &self.luoi, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "ô xám".into()
    }
}

fn diem_giua(a: &AnhRgba8) -> [u8; 3] {
    let i = ((a.cao / 2 * a.rong + a.rong / 2) * 4) as usize;
    [a.dl[i], a.dl[i + 1], a.dl[i + 2]]
}

#[test]
fn o_xam_18_duoi_den_1_ra_118() {
    if !co_gpu() {
        return;
    }
    let may = MayQuay::default();
    let a = ve_ngoai(&mut OXam::moi(0.18, 1.0), 64, 64, &may, 0.0).unwrap();
    let g = diem_giua(&a);
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.dat_phoi_sang(1.0);
    let g1 = diem_giua(&nm.ve(&mut OXam::moi(0.18, 1.0), 64, 64, &may, 0.0).unwrap());
    println!("[den] ô xám 18 %, đèn 1,0: phơi sáng mặc định {PHOI_SANG_MAC_DINH} → {g:?} (CPU {:?}); phơi sáng 1,0 → {g1:?} (CPU {:?})", ra_8bit([0.18; 3], PHOI_SANG_MAC_DINH), ra_8bit([0.18; 3], 1.0));
    assert_eq!(g, ra_8bit([0.18; 3], PHOI_SANG_MAC_DINH), "GPU phải trùng công thức CPU");
    assert_eq!(g1, ra_8bit([0.18; 3], 1.0), "GPU phải trùng công thức CPU (phơi sáng 1,0)");
    for k in g {
        assert!((k as i32 - 118).abs() <= 3, "ô xám ra {g:?}, cần 118 ± 3");
    }
    // ánh sáng cộng tuyến tính: 2 lần cường độ sáng hơn, không bão hoà ở 255
    let g2 = diem_giua(&ve_ngoai(&mut OXam::moi(0.18, 2.0), 64, 64, &may, 0.0).unwrap());
    assert!(g2[0] > g[0] && g2[0] < 255, "đèn 2,0 ra {g2:?}");
    assert_eq!(so_loi_gpu(), 0);
}

/// Độ rọi cực lớn (≥ ~1e19 từng làm ACES ra NaN → điểm ĐEN) phải ra trắng, +∞ cũng vậy.
#[test]
fn do_roi_cuc_lon_ra_trang_khong_den() {
    if !co_gpu() {
        return;
    }
    let may = MayQuay::default();
    for cd in [1e19f32, 1e25, 1e30, f32::MAX] {
        let g = diem_giua(&ve_ngoai(&mut OXam::moi(0.5, cd), 32, 32, &may, 0.0).unwrap());
        println!("[den] đèn {cd:e} → {g:?}");
        assert_eq!(g, [255; 3], "đèn {cd:e} phải ra trắng");
    }
    assert_eq!(so_loi_gpu(), 0);
}

/// Cảnh giả với 3 đèn: 1 đèn hướng (bóng) + 2 đèn điểm màu.
struct Gia3Den {
    trong: UngDungGia,
    den: Vec<Den>,
}

impl UngDung for Gia3Den {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let c = self.trong.khung(dt, bv);
        // nền/sàn MỚI của ứng dụng (cảnh giả tự ghim `NEN_KIEM_CU`): sàn nhận đèn → thấy 3 đèn màu
        Canh { den: &self.den, nen: NEN_APP, san: true, ..c }
    }
    fn tieu_de(&self) -> String {
        "cảnh giả 3 đèn".into()
    }
}

fn gia_3_den() -> Gia3Den {
    let den = vec![
        Den { huong: Vec3::new(-0.4, -1.0, -0.6).normalize(), mau: [1.0, 0.97, 0.92], cuong_do: 2.0, bong: true, diem: None, ..Den::default() },
        Den { huong: Vec3::NEG_Y, mau: [1.0, 0.45, 0.2], cuong_do: 0.4, bong: false, diem: Some(Vec3::new(0.8, 0.9, 0.6)), ..Den::default() },
        Den { huong: Vec3::NEG_Y, mau: [0.25, 0.45, 1.0], cuong_do: 0.3, bong: false, diem: Some(Vec3::new(-0.9, 0.5, 0.7)), ..Den::default() },
    ];
    Gia3Den { trong: UngDungGia::moi(), den }
}

#[test]
fn canh_gia_3_den_tat_dinh_va_ghi_anh() {
    if !co_gpu() {
        return;
    }
    let may = MayQuay::default();
    let a = ve_ngoai(&mut gia_3_den(), 640, 400, &may, 1.0 / 60.0).unwrap();
    let b = ve_ngoai(&mut gia_3_den(), 640, 400, &may, 1.0 / 60.0).unwrap();
    let so = xuong_anh::so::so_anh(&a, &b, 0).unwrap();
    println!("[den] cảnh giả 3 đèn, 2 lần: lệch {:.4} % điểm", so.ti_le_lech * 100.0);
    assert_eq!(so.so_diem_lech, 0, "hai lần vẽ phải trùng từng byte");
    // kiểu mới khác kiểu cũ (cảnh không đèn)
    let mut khong_den = gia_3_den();
    khong_den.den.clear();
    let cu = ve_ngoai(&mut khong_den, 640, 400, &may, 1.0 / 60.0).unwrap();
    assert!(xuong_anh::so::so_anh(&a, &cu, 2).unwrap().so_diem_lech > 1000, "đèn mới phải đổi ảnh");
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_4_1");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("den_3.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    assert_eq!(so_loi_gpu(), 0);
}

/// Bản `_v3` của cảnh 3 đèn (để duyệt ảnh): đèn chính chỉ còn là ánh nền yếu, hai đèn điểm màu đậm (cam, lam) làm chủ
/// → sàn không cháy trắng, thấy rõ ba vùng màu. Cảnh `gia_3_den` cũ giữ nguyên (ảnh `den_3.png` không đổi).
fn gia_3_den_v3() -> Gia3Den {
    let den = vec![
        Den { huong: Vec3::new(-0.4, -1.0, -0.6).normalize(), mau: [1.0, 0.97, 0.92], cuong_do: 0.18, bong: true, diem: None, ..Den::default() },
        Den { huong: Vec3::NEG_Y, mau: [1.0, 0.15, 0.02], cuong_do: 0.45, bong: false, diem: Some(Vec3::new(0.9, 0.45, 0.5)), ..Den::default() },
        Den { huong: Vec3::NEG_Y, mau: [0.02, 0.2, 1.0], cuong_do: 0.4, bong: false, diem: Some(Vec3::new(-0.9, 0.45, 0.5)), ..Den::default() },
    ];
    Gia3Den { trong: UngDungGia::moi(), den }
}

#[test]
fn canh_gia_3_den_v3_san_khong_chay_va_ghi_anh() {
    if !co_gpu() {
        return;
    }
    let may = MayQuay::default();
    let a = ve_ngoai(&mut gia_3_den_v3(), 640, 400, &may, 1.0 / 60.0).unwrap();
    let b = ve_ngoai(&mut gia_3_den_v3(), 640, 400, &may, 1.0 / 60.0).unwrap();
    assert_eq!(xuong_anh::so::so_anh(&a, &b, 0).unwrap().so_diem_lech, 0, "hai lần vẽ phải trùng từng byte");
    let chay = a.dl.chunks_exact(4).filter(|p| p[0] >= 250 && p[1] >= 250 && p[2] >= 250).count();
    let ti_le = chay as f64 / (640.0 * 400.0);
    println!("[den] cảnh 3 đèn v3: {:.3} % điểm cháy trắng (mọi kênh ≥ 250)", ti_le * 100.0);
    assert!(ti_le < 0.01, "sàn cháy trắng {:.3} %", ti_le * 100.0);
    ghi_cho_duyet::ghi_cho_duyet("xem_4_1_den_3_v3.png", &a);
    so_chuan::so_chuan(&a, "xem_4_1_den_3.png");
    assert_eq!(so_loi_gpu(), 0);
}
