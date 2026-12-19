//! Vẽ cảnh giả 5 vật vào ảnh đích ngoài màn hình (không cửa sổ) bằng `BoVeGpu` — kiểm phần "vẽ Canh vào texture".
//! Không lấy được card đồ hoạ → in "BỎ QUA: không có GPU" và qua.

use xuong_ve::canh_ve::BoVeGpu;
use xuong_ve::chup::{ti_le_lech, AnhChup};
use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::{BoVe, LenhCam, MayQuay, UngDung};
use xuong_ve::thiet_bi::{DichVe, Gpu, KIEU_NGOAI_MAN};

const RONG: u32 = 160;
const CAO: u32 = 100;

/// Chạy `so_khung` khung của cảnh giả, vẽ khung cuối, trả (RGB, byte ghi khung cuối, byte ghi khung đầu).
fn ve(gpu: &Gpu, so_khung: u32, an: &[usize]) -> (Vec<u8>, u64, u64) {
    let mut u = UngDungGia::moi();
    let mut bv = BoVeGpu::moi(&gpu.may, &gpu.hang, KIEU_NGOAI_MAN);
    let dich = DichVe::moi(&gpu.may, RONG, CAO, KIEU_NGOAI_MAN);
    let anh = AnhChup::moi(&gpu.may, RONG, CAO, KIEU_NGOAI_MAN);
    let mut may = MayQuay::default();
    may.ti_le = RONG as f32 / CAO as f32;
    let (mut byte_dau, mut byte_cuoi) = (0, 0);
    for k in 0..so_khung {
        let canh = u.khung(1.0 / 60.0, &mut bv.kho);
        let mut canh = canh.clone();
        let vat: Vec<_> = canh.vat.iter().enumerate().map(|(i, v)| xuong_ve::kieu::VatVe { hien: !an.contains(&i), ..v.clone() }).collect();
        canh.vat = &vat;
        may.lenh(LenhCam::Truoc, canh.hop);
        bv.cap_nhat(&canh, &may);
        let mut lenh = gpu.may.create_command_encoder(&Default::default());
        bv.ve_vao(&mut lenh, &dich, &anh.nhin, [0, 0, RONG, CAO]);
        gpu.hang.submit([lenh.finish()]);
        let n = bv.kho.het_khung();
        if k == 0 {
            byte_dau = n;
        }
        byte_cuoi = n;
    }
    (anh.doc_rgb(&gpu.may, &gpu.hang).unwrap(), byte_cuoi, byte_dau)
}

#[test]
fn ve_canh_gia_ngoai_man_hinh() {
    let gpu = match Gpu::ngoai_man() {
        Ok(g) => g,
        Err(e) => return println!("BỎ QUA: không có GPU ({e})"),
    };
    let (rgb, byte_cuoi, byte_dau) = ve(&gpu, 3, &[]);
    assert_eq!(rgb.len(), (RONG * CAO * 3) as usize);
    // nền trời cũ ở góc trên trái (0.875, 0.902, 0.918) × 255
    assert!(rgb[..3].iter().zip([223u8, 230, 234]).all(|(a, b)| a.abs_diff(b) <= 1), "nền {:?}", &rgb[..3]);
    let khac_nen = rgb.chunks_exact(3).filter(|p| p.iter().zip([223u8, 230, 234]).any(|(a, b)| a.abs_diff(b) > 8)).count();
    assert!(khac_nen > (RONG * CAO / 10) as usize, "cảnh phải chiếm chỗ: {khac_nen} điểm");
    // khung sau chỉ ghi lại đỉnh của ống (25 × 17 đỉnh × 24 byte)
    assert_eq!(byte_cuoi, 25 * 17 * 24, "byte ghi khung sau");
    assert!(byte_dau > byte_cuoi);
    assert_eq!(xuong_ve::kho_luoi::byte_ghi_khung_cuoi(), byte_cuoi);
    // tất định: vẽ lại ra đúng từng byte
    assert_eq!(ve(&gpu, 3, &[]).0, rgb);
    // ẩn cầu da (vật 1) → ảnh khác rõ
    let an = ve(&gpu, 3, &[1]).0;
    assert!(ti_le_lech(&rgb, &an, 2) > 0.02, "ẩn vật phải đổi ảnh");
    // BoVe: lời gọi sai bị bỏ qua, không panic
    let mut bv = BoVeGpu::moi(&gpu.may, &gpu.hang, KIEU_NGOAI_MAN);
    bv.kho.ghi_dinh(99, 0, &[xuong_ve::kieu::Vec3::ZERO], &[xuong_ve::kieu::Vec3::Y]);
    bv.kho.bo(99);
    let a = bv.kho.tai_anh(&xuong_ve::gia::anh_gia(8, 8));
    bv.kho.bo_anh(a);
    assert_eq!(bv.kho.byte_khung(), (0, 0));
}
