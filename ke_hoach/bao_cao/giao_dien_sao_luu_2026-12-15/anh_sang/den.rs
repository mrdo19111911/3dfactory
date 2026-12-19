//! Hằng ánh sáng kiểu mới (XEM-4.1): nhiều `Den` (hướng + điểm, tối đa `SO_DEN_TOI_DA`) + ánh trời hai bán cầu
//! + phơi sáng, đóng gói thành bộ đệm uniform `AnhSang` (nhóm 0, gắn 1 — xem `chung.wgsl`). Hàm thuần, test không GPU.
//!
//! KIỂU CŨ / KIỂU MỚI: `Canh.den` RỖNG → đường vẽ cũ nguyên văn (2 đèn gắn máy quay + trời, gamma 2,2, không tông màu;
//! 4 ảnh chuẩn XEM-1.1 trùng từng byte). `Canh.den` CÓ ĐÈN → kiểu mới: mỗi vật vẽ bằng ống của vật liệu
//! (`bang_vl`), sáng tính tuyến tính, tông ACES + sRGB (`tong_mau`).
//!
//! Đơn vị: `Den::cuong_do` = độ rọi; mặt trắng (albedo 1) quay thẳng về đèn hướng cường độ 1 phản xạ 1,0
//! (quy ước "albedo × E × cos", không chia π). Đèn điểm: độ rọi = cuong_do / d² (d tính bằng m, kẹp ≥ 1 cm).
//! Ánh trời: bán cầu trên = màu `trên` của `Nen::DaiMau`, bán cầu dưới = màu `dưới` (`Nen::Phang(c)`: cả hai = c; `Nen::TroiCu`: `TROI_CU`),
//! nhân `HE_SO_TROI`; vật nhận albedo × mix(đất, trời, n.y·0,5 + 0,5).

use crate::kieu::{Canh, Den, Nen};

/// Số đèn tối đa gửi lên GPU; đèn thứ 9 trở đi bị bỏ (theo thứ tự trong `Canh.den`).
pub const SO_DEN_TOI_DA: usize = 8;
/// Số f32 của `AnhSang`: 3 vec4 (trời, đất, số) + mỗi đèn 2 vec4.
pub const SO_THUC: usize = 12 + SO_DEN_TOI_DA * 8;
/// Cỡ bộ đệm uniform `AnhSang` (byte).
pub const CO_ANH_SANG: u64 = SO_THUC as u64 * 4;
/// Hệ số nhân màu nền khi dùng làm ánh trời.
pub const HE_SO_TROI: f32 = 1.0;

/// Cảnh có dùng kiểu mới không (có ít nhất một đèn).
pub fn kieu_moi(canh: &Canh) -> bool {
    !canh.den.is_empty()
}

/// (trời, đất) tuyến tính của ánh trời hai bán cầu, suy từ nền.
pub fn troi_dat(nen: &Nen) -> ([f32; 3], [f32; 3]) {
    let (tren, duoi) = nen.tren_duoi();
    let sach = |c: [f32; 3]| c.map(|x| if x.is_finite() { x.max(0.0) * HE_SO_TROI } else { 0.0 });
    (sach(tren), sach(duoi))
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
/// [0..4) trời.rgb, phơi sáng · [4..8) đất.rgb, 0 · [8..12) số đèn, 0, 0, 0 · rồi mỗi đèn 8 số (vt, mau).
/// Chỉ đèn hợp lệ ĐẦU TIÊN có `bong` mang cờ bóng (mau.w = 1).
pub fn dong_goi(den: &[Den], nen: &Nen, phoi_sang: f32, ra: &mut [f32; SO_THUC]) {
    ra.fill(0.0);
    let (troi, dat) = troi_dat(nen);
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

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::Vec3;

    #[test]
    fn dong_goi_den_huong_diem_va_gioi_han() {
        let huong = Den { huong: Vec3::new(0.0, -2.0, 0.0), mau: [1.0, 0.5, 0.0], cuong_do: 2.0, bong: true, diem: None };
        let diem = Den { diem: Some(Vec3::new(1.0, 2.0, 3.0)), bong: true, ..huong.clone() };
        let hong = Den { huong: Vec3::ZERO, ..huong.clone() };
        let mut ra = [9.0; SO_THUC];
        dong_goi(&[hong, huong.clone(), diem], &Nen::Phang([0.1, 0.2, 0.3]), 0.5, &mut ra);
        assert_eq!(ra[..12], [0.1, 0.2, 0.3, 0.5, 0.1, 0.2, 0.3, 0.0, 2.0, 0.0, 0.0, 0.0]);
        assert_eq!(ra[12..20], [0.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0], "đèn hướng: hướng TỚI đèn, có bóng");
        assert_eq!(ra[20..28], [1.0, 2.0, 3.0, 1.0, 2.0, 1.0, 0.0, 0.0], "đèn điểm: chỉ đèn bóng đầu tiên mang cờ");
        let nhieu = vec![huong; 20];
        dong_goi(&nhieu, &Nen::default(), 1.0, &mut ra);
        assert_eq!(ra[8], SO_DEN_TOI_DA as f32);
        let (t, d) = troi_dat(&Nen::default());
        assert_eq!((ra[..3].to_vec(), ra[4..7].to_vec()), (t.to_vec(), d.to_vec()));
        assert_eq!((t, d), crate::vat_lieu::TROI_CU, "TroiCu: ánh trời giữ giá trị cũ");
    }
}
