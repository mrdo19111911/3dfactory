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
//! ÁNH SÁNG MÔI TRƯỜNG (đợt 6): `Canh.moi_truong = k > 0` (app đặt TƯỜNG MINH, không suy từ nền) → thay ánh trời bằng
//! độ rọi tán xạ SH9 của ảnh 360° phòng chụp (`SH9` × k, `ghi_moi_truong`): vật nhận albedo × E_sh(n). k = 0 (mặc định,
//! mọi cảnh thử) giữ ánh trời. k > 0 mà không đèn → vẫn kiểu mới: chỉ ánh môi trường, không bóng.
//!
//! B0: phần thuần CPU (`Den`, hằng, SH9, `den_gpu`, `dong_goi`, `ghi_moi_truong`, `den_bong`) ở crate `xuong-anh-sang`;
//! ở đây chỉ còn phần cần `Canh`/`Nen` + `pub use` để mọi đường `xuong_ve::den::…` cũ vẫn dùng được.

use crate::kieu::{Canh, Den, Nen};

pub use xuong_anh_sang::{
    den_bong, den_gpu, do_roi_moi_truong, ghi_moi_truong, he_so_moi_truong, CO_ANH_SANG, GOC_XOAY_MOI_TRUONG, HE_SO_TROI, O_MOI, SH9, SO_DEN_TOI_DA,
    SO_THUC,
};

/// Cảnh có dùng kiểu mới không (có ít nhất một đèn, hoặc bật ánh sáng môi trường).
pub fn kieu_moi(canh: &Canh) -> bool {
    !canh.den.is_empty() || canh.moi_truong > 0.0
}

/// (trời, đất) tuyến tính của ánh trời hai bán cầu, suy từ nền.
pub fn troi_dat(nen: &Nen) -> ([f32; 3], [f32; 3]) {
    let (tren, duoi) = nen.tren_duoi();
    let sach = |c: [f32; 3]| c.map(|x| if x.is_finite() { x.max(0.0) * HE_SO_TROI } else { 0.0 });
    (sach(tren), sach(duoi))
}

/// Đóng gói đèn + ánh trời (suy từ `nen`) + phơi sáng vào `ra` — bọc `xuong_anh_sang::dong_goi` (bố cục xem ở đó).
pub fn dong_goi(den: &[Den], nen: &Nen, phoi_sang: f32, ra: &mut [f32; SO_THUC]) {
    xuong_anh_sang::dong_goi(den, troi_dat(nen), phoi_sang, ra)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dong_goi_lay_troi_dat_tu_nen() {
        let mut ra = [9.0; SO_THUC];
        dong_goi(&[Den::default()], &Nen::default(), 1.0, &mut ra);
        let (t, d) = troi_dat(&Nen::default());
        assert_eq!((ra[..3].to_vec(), ra[4..7].to_vec()), (t.to_vec(), d.to_vec()));
        assert_eq!((t, d), crate::vat_lieu::TROI_CU, "TroiCu: ánh trời giữ giá trị cũ");
        dong_goi(&[], &Nen::Phang([0.1, 0.2, 0.3]), 0.5, &mut ra);
        assert_eq!(ra[..8], [0.1, 0.2, 0.3, 0.5, 0.1, 0.2, 0.3, 0.0]);
    }
}
