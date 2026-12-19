//! Ánh sáng thuần CPU (chép nguyên từ `xuong-ve/src/den.rs` + `vat_lieu.rs` + `bong.rs`, B0): `Den`, hằng, SH9,
//! `den_gpu`, `dong_goi` (nhận trời/đất thay vì `&Nen`), `ghi_moi_truong`, `den_bong`. Bố cục `AnhSang` khớp `den_kieu.wgsl`.
//! Đơn vị: `Den::cuong_do` = độ rọi; mặt trắng (albedo 1) quay thẳng về đèn hướng cường độ 1 phản xạ 1,0
//! (quy ước "albedo × E × cos", không chia π). Đèn điểm: độ rọi = cuong_do / d² (d tính bằng m, kẹp ≥ 1 cm).
//! Ánh môi trường: `ghi_moi_truong` bật độ rọi tán xạ SH9 thay ánh trời.

use glam::Vec3;

/// Đèn hướng (như mặt trời) hoặc đèn điểm (`diem`). Cảnh có ít nhất 1 đèn → vẽ kiểu mới.
#[derive(Clone, Debug, PartialEq)]
pub struct Den {
    /// Hướng ánh sáng ĐI (từ đèn tới cảnh), đơn vị.
    pub huong: Vec3,
    pub mau: [f32; 3],
    /// Độ rọi (1,0 → ô xám 18 % ra ≈ 118/255 sau tông, XEM-4.1).
    pub cuong_do: f32,
    /// true = đèn đổ bóng (bộ vẽ chỉ làm bóng cho đèn ĐẦU TIÊN có cờ này).
    pub bong: bool,
    /// Some(p) = đèn ĐIỂM đặt tại p (m), độ rọi = cuong_do / d², bỏ qua `huong`; None = đèn hướng (XEM-4.1).
    pub diem: Option<Vec3>,
}

impl Default for Den {
    /// Đèn chính chếch trên–trái–trước, trắng, có bóng.
    fn default() -> Self {
        Den { huong: Vec3::new(-0.4, -1.0, -0.6).normalize(), mau: [1.0; 3], cuong_do: 3.0, bong: true, diem: None }
    }
}

/// Số đèn tối đa gửi lên GPU; đèn thứ 9 trở đi bị bỏ (theo thứ tự trong `Canh.den`).
pub const SO_DEN_TOI_DA: usize = 8;
/// Chỗ (f32) của 9 vec4 hệ số môi trường trong `AnhSang` (sau các đèn).
pub const O_MOI: usize = 12 + SO_DEN_TOI_DA * 8;
/// Số f32 của `AnhSang`: 3 vec4 (trời, đất, số) + mỗi đèn 2 vec4 + 9 vec4 môi trường.
pub const SO_THUC: usize = O_MOI + 36;
/// Cỡ bộ đệm uniform `AnhSang` (byte).
pub const CO_ANH_SANG: u64 = SO_THUC as u64 * 4;
/// Hệ số nhân màu nền khi dùng làm ánh trời.
pub const HE_SO_TROI: f32 = 1.0;

/// Hệ số SH9 (Ramamoorthi–Hanrahan 2001) của RADIANCE ảnh `ngoai/studio_small_08/studio_small_08_1k.hdr` (Poly Haven, CC0),
/// xoay quanh y `GOC_XOAY_MOI_TRUONG` độ (vùng sáng nhất cùng phía đèn có bóng của `Den::default`), nhân hệ số để độ rọi
/// trung bình (độ sáng Rec.709) = 1. Thứ tự cơ sở trực chuẩn: 1, x, y, z, xy, yz, xz, 3y²−1, x²−z² (y lên).
/// Tính bằng `ke_hoach/cong_cu/moi_truong_sh9.py`; `tests/moi_truong.rs` đọc lại tệp và so.
pub const SH9: [[f32; 3]; 9] = [
    [3.44531, 3.53793, 3.90729],
    [0.640947, 0.611126, 0.678208],
    [0.152187, 0.167414, 0.207447],
    [0.863979, 0.941778, 1.05572],
    [1.04738, 1.04605, 1.18144],
    [1.11014, 1.16812, 1.27046],
    [0.119826, 0.0982852, 0.0834286],
    [-1.575, -1.63034, -1.82122],
    [0.106884, 0.0272845, 0.182649],
];
/// Góc xoay ảnh 360° quanh y (độ) khi tính `SH9`.
pub const GOC_XOAY_MOI_TRUONG: f64 = -44.204;
/// Hằng cơ sở × Â_l/π (quy ước không chia π: Â0/π = 1, Â1/π = 2/3, Â2/π = 1/4).
const K_SH: [f32; 9] = [
    0.282095,
    0.488603 * 2.0 / 3.0,
    0.488603 * 2.0 / 3.0,
    0.488603 * 2.0 / 3.0,
    1.092548 / 4.0,
    1.092548 / 4.0,
    1.092548 / 4.0,
    0.315392 / 4.0,
    0.546274 / 4.0,
];

/// Hệ số đa thức của độ rọi môi trường độ mạnh `k`: E(n) = Σ he_so[i] · (1, x, y, z, xy, yz, xz, 3y²−1, x²−z²)[i]
/// (như `anh_troi` trong `chung.wgsl`).
pub fn he_so_moi_truong(k: f32) -> [[f32; 3]; 9] {
    std::array::from_fn(|i| SH9[i].map(|v| v * K_SH[i] * k))
}

/// Độ rọi môi trường độ mạnh 1 (RGB, ≥ 0; trung bình trên cầu = 1) theo pháp tuyến đơn vị `n` — bản CPU của nhánh
/// môi trường trong `anh_troi`.
pub fn do_roi_moi_truong(n: Vec3) -> [f32; 3] {
    let (x, y, z) = (n.x, n.y, n.z);
    let p = [1.0, x, y, z, x * y, y * z, x * z, 3.0 * y * y - 1.0, x * x - z * z];
    let h = he_so_moi_truong(1.0);
    [0, 1, 2].map(|c| (0..9).map(|i| h[i][c] * p[i]).sum::<f32>().max(0.0))
}

/// Một đèn → (vt, mau) như `DenGpu` trong shader; None = đèn hỏng (hướng 0/NaN, vị trí NaN) → bỏ.
/// vt.w = 0: đèn hướng, vt.xyz = hướng TỚI đèn (đơn vị); vt.w = 1: đèn điểm, vt.xyz = vị trí (m).
/// mau.rgb = màu × cường độ (số âm/NaN → 0); mau.w = 1 nếu là đèn đổ bóng (đặt ở `dong_goi`).
pub fn den_gpu(d: &Den) -> Option<([f32; 4], [f32; 4])> {
    let vt = match d.diem {
        Some(p) if p.is_finite() => [p.x, p.y, p.z, 1.0],
        Some(_) => return None,
        None => {
            let h = d.huong;
            if !h.is_finite() || h.length_squared() < 1e-12 {
                return None;
            }
            let l = -h.normalize();
            [l.x, l.y, l.z, 0.0]
        }
    };
    let cd = if d.cuong_do.is_finite() { d.cuong_do.max(0.0) } else { 0.0 };
    let [r, g, b] = d.mau.map(|x| if x.is_finite() { x.max(0.0) * cd } else { 0.0 });
    Some((vt, [r, g, b, 0.0]))
}

/// Đóng gói đèn + ánh trời + phơi sáng vào `ra` (không cấp phát). Bố cục (f32):
/// [0..4) trời.rgb, phơi sáng · [4..8) đất.rgb, 0 · [8..12) số đèn, cờ môi trường, 0, 0 · rồi mỗi đèn 8 số (vt, mau)
/// · [O_MOI..) 9 vec4 hệ số môi trường (w = 0). Cờ môi trường và hệ số = 0 ở đây; bật bằng `ghi_moi_truong`.
/// Chỉ đèn hợp lệ ĐẦU TIÊN có `bong` mang cờ bóng (mau.w = 1).
/// `troi_dat` = (trời, đất) tuyến tính ĐÃ làm sạch (kết quả `xuong_ve::den::troi_dat(nen)`).
pub fn dong_goi(den: &[Den], troi_dat: ([f32; 3], [f32; 3]), phoi_sang: f32, ra: &mut [f32; SO_THUC]) {
    ra.fill(0.0);
    let (troi, dat) = troi_dat;
    ra[..3].copy_from_slice(&troi);
    ra[3] = if phoi_sang.is_finite() { phoi_sang.max(0.0) } else { 0.0 };
    ra[4..7].copy_from_slice(&dat);
    let (mut n, mut co_bong) = (0usize, false);
    for d in den {
        if n == SO_DEN_TOI_DA {
            break;
        }
        let Some((vt, mut mau)) = den_gpu(d) else { continue };
        if d.bong && !co_bong {
            mau[3] = 1.0;
            co_bong = true;
        }
        let o = 12 + n * 8;
        ra[o..o + 4].copy_from_slice(&vt);
        ra[o + 4..o + 8].copy_from_slice(&mau);
        n += 1;
    }
    ra[8] = n as f32;
}

/// Bật ánh sáng môi trường độ mạnh `k` trong gói `ra` của `dong_goi` (gọi sau nó): k > 0 hữu hạn → cờ [9] = 1 + hệ số
/// SH9 × k; khác → không đổi gì (giữ ánh trời).
pub fn ghi_moi_truong(k: f32, ra: &mut [f32; SO_THUC]) {
    if !(k.is_finite() && k > 0.0) {
        return;
    }
    ra[9] = 1.0;
    for (i, h) in he_so_moi_truong(k).iter().enumerate() {
        ra[O_MOI + 4 * i..O_MOI + 4 * i + 3].copy_from_slice(h);
    }
}


/// Hướng ĐI (đơn vị) của đèn đổ bóng nếu đó là đèn hướng; luật chọn trùng `dong_goi`.
pub fn den_bong(den: &[Den]) -> Option<Vec3> {
    let mut n = 0usize;
    for d in den {
        if n == SO_DEN_TOI_DA {
            return None;
        }
        if den_gpu(d).is_none() {
            continue;
        }
        if d.bong {
            return if d.diem.is_none() { Some(d.huong.normalize()) } else { None };
        }
        n += 1;
    }
    None
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dong_goi_den_huong_diem_va_gioi_han() {
        let huong = Den { huong: Vec3::new(0.0, -2.0, 0.0), mau: [1.0, 0.5, 0.0], cuong_do: 2.0, bong: true, diem: None };
        let diem = Den { diem: Some(Vec3::new(1.0, 2.0, 3.0)), bong: true, ..huong.clone() };
        let hong = Den { huong: Vec3::ZERO, ..huong.clone() };
        let mut ra = [9.0; SO_THUC];
        let td = ([0.1, 0.2, 0.3], [0.1, 0.2, 0.3]);
        dong_goi(&[hong, huong.clone(), diem], td, 0.5, &mut ra);
        assert_eq!(ra[..12], [0.1, 0.2, 0.3, 0.5, 0.1, 0.2, 0.3, 0.0, 2.0, 0.0, 0.0, 0.0]);
        assert_eq!(ra[12..20], [0.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0], "đèn hướng: hướng TỚI đèn, có bóng");
        assert_eq!(ra[20..28], [1.0, 2.0, 3.0, 1.0, 2.0, 1.0, 0.0, 0.0], "đèn điểm: chỉ đèn bóng đầu tiên mang cờ");
        let nhieu = vec![huong; 20];
        let td2 = ([0.35, 0.4, 0.5], [0.08, 0.08, 0.1]);
        dong_goi(&nhieu, td2, 1.0, &mut ra);
        assert_eq!(ra[8], SO_DEN_TOI_DA as f32);
        assert_eq!((ra[..3].to_vec(), ra[4..7].to_vec()), (td2.0.to_vec(), td2.1.to_vec()));
    }

    #[test]
    fn den_bong_chon_den_dau_tien() {
        let d = Den::default();
        assert_eq!(den_bong(&[d.clone()]), Some(d.huong.normalize()));
        assert_eq!(den_bong(&[Den { bong: false, ..d.clone() }]), None);
        assert_eq!(den_bong(&[Den { diem: Some(Vec3::ONE), ..d }]), None, "đèn điểm không đổ bóng hướng");
    }
}
