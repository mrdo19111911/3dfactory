//! MỐC B0 (trước khi dời mã đèn): băm bit khối số gửi GPU của 3 gói đèn nhúng. Sau khi dời, hằng số KHÔNG được đổi
//! (chỉ được sửa chỗ gọi hàm cho khớp chữ ký). In số mới: `XUONG_IN_MOC=1 cargo test ... -- --nocapture`.
use xuong_app::anh_sang::AnhSangCanh;
use xuong_app::goi::anh_sang::{doc, MAC_DINH};
use xuong_ve::bong::den_bong;
use xuong_ve::den::{dong_goi, ghi_moi_truong, SO_THUC};
use xuong_ve::nen::NEN_APP;
use xuong_ve::tong_mau::PHOI_SANG_MAC_DINH;

/// FNV-1a 64 bit trên bit của từng f32.
fn fnv(x: &[f32]) -> u64 {
    x.iter().flat_map(|f| f.to_bits().to_le_bytes()).fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// (mã, băm sau dong_goi, băm sau ghi_moi_truong, bit den_bong, số đèn, bit môi trường).
type Moc = (&'static str, u64, u64, Option<[u32; 3]>, usize, u32);
const MOC: [Moc; 3] = [
    ("deu", 0xbe6d1b6c80af6d32, 0xabd00eff70a9cb2d, None, 0, 0x3f800000),
    ("mot_den", 0x12b6ac04c6122528, 0x6af51610c5f514e8, Some([3198557535, 3209667766, 3204000783]), 1, 0x3f2aaaab),
    ("hai_den", 0x7ca3fc9889daf996, 0x564810818c89e521, Some([3198557535, 3209667766, 3204000783]), 2, 0x3f200000),
];

#[test]
fn khoi_den_trung_moc() {
    let in_ra = std::env::var("XUONG_IN_MOC").is_ok();
    for (ma, h1, h2, bong, so_den, moi) in MOC {
        let nd = MAC_DINH.iter().find(|(m, _)| *m == ma).unwrap().1;
        let a = AnhSangCanh::tu_goi(&doc(ma, nd).unwrap());
        let mut ra = [0f32; SO_THUC];
        dong_goi(&a.den, &NEN_APP, PHOI_SANG_MAC_DINH, &mut ra);
        let g1 = fnv(&ra);
        ghi_moi_truong(a.moi_truong, &mut ra);
        let g2 = fnv(&ra);
        let b = den_bong(&a.den).map(|v| v.to_array().map(f32::to_bits));
        if in_ra {
            println!("    (\"{ma}\", 0x{g1:016x}, 0x{g2:016x}, {b:?}, {}, 0x{:08x}),", a.den.len(), a.moi_truong.to_bits());
            continue;
        }
        assert_eq!((g1, g2, b, a.den.len(), a.moi_truong.to_bits()), (h1, h2, bong, so_den, moi), "gói {ma}");
    }
}
