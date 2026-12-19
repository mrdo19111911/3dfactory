//! Interface vùng môi (MAT-5.6): 15 núm mouth* tự dựng (trừ Smile/Frown dùng chung khoé — lái bằng L3 ở
//! `cong_thuc`; Dimple/Stretch thuộc MAT-5.5), hình môi dựng một lần trên lưới nghỉ, tham số mặc định.
//! Hệ glTF: mét, y lên, mặt +z, Left = +x.

use crate::kieu::{CapKhep, NutArkit, Vec3};
use xuong_mat_hinh::kieu::Ke;

/// 15 núm của MAT-5.6, theo thứ tự ARKit.
pub const NUT_MOI: [NutArkit; 15] = {
    use NutArkit::*;
    [
        MouthClose, MouthFunnel, MouthPucker, MouthLeft, MouthRight, MouthRollLower, MouthRollUpper, MouthShrugLower,
        MouthShrugUpper, MouthPressLeft, MouthPressRight, MouthLowerDownLeft, MouthLowerDownRight, MouthUpperUpLeft,
        MouthUpperUpRight,
    ]
};

/// Mốc môi (điểm 3D trên lưới nghỉ): hai khoé, giữa gờ môi trên/dưới, gờ môi trên/dưới ở giữa nửa trái/phải.
/// Rigify: khoé = đuôi `lip.T.*.001`, giữa = đầu `lip.T/B.L`, nửa = đuôi `lip.T/B.*` (xem `moi_dung::moc_tu_khop`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MocMoi {
    pub khoe: [Vec3; 2],
    pub giua_tren: Vec3,
    pub giua_duoi: Vec3,
    pub nua_tren: [Vec3; 2],
    pub nua_duoi: [Vec3; 2],
}

/// Hình môi dựng một lần trên lưới nghỉ; mọi mảng theo đỉnh dài bằng số đỉnh lưới. Chỉ số `[L, R]`.
#[derive(Clone, Debug, Default)]
pub struct HinhMoi {
    /// Đỉnh da gần mốc nhất.
    pub khoe: [u32; 2],
    pub giua_tren: u32,
    pub giua_duoi: u32,
    pub nua_tren: [u32; 2],
    pub nua_duoi: [u32; 2],
    /// Khung miệng: tâm = trung điểm hai khoé; `truc` = (ngang về trái, lên, ra trước); `rong` = khoảng hai khoé.
    pub tam: Vec3,
    pub truc: [Vec3; 3],
    pub rong: f32,
    /// Toạ độ ngang chuẩn hoá: −1 ở khoé phải, +1 ở khoé trái.
    pub u: Vec<f32>,
    /// Cao (m) so với đường miệng (parabol qua hai khoé và điểm khép giữa).
    pub s: Vec<f32>,
    /// Phần "môi trên" ∈ [0, 1] (trắc địa: gần gờ trên hơn gờ dưới), mềm ở khoé.
    pub t: Vec<f32>,
    /// Nhãn cứng: trắc địa tới gờ trên < tới gờ dưới.
    pub tren: Vec<bool>,
    /// Đỉnh thuộc tam giác da.
    pub da: Vec<bool>,
    /// Cổng vùng miệng ∈ [0, 1] theo khoảng cách 3D tới `tam`: 1 trong `vung_trong`, 0 từ `vung_ngoai` (0 ngoài da).
    /// Mọi trường của vùng môi nhân với cổng này nên đỉnh ngoài vùng (gáy, chẩm, má xa) không dời.
    pub vung: Vec<f32>,
    /// Mặt nạ vùng môi ∈ [0, 1] (elip quanh miệng trong khung miệng × cổng vùng).
    pub m: Vec<f32>,
    /// Trắc địa (m) tới đường khép (đỉnh hai môi chạm nhau); không có chỗ chạm thì |s|.
    pub d_khep: Vec<f32>,
    /// Cặp đỉnh khép trên ↔ dưới (cách nhau < `ThamSoMoi::gan_khep` ở lưới nghỉ).
    pub cap: CapKhep,
    /// Mép khép (Press, Close): đỉnh hai môi gần mặt môi kia + điểm tương ứng trên mặt đó.
    pub mep: MepKhep,
    /// Trắc địa (m) tới mép khép; ∞ khi xa hơn `ThamSoMoi::dong_lan` (dùng chung cho mọi phép lan).
    pub kc_mep: Vec<f32>,
    /// Đỉnh gương (x → −x) của từng đỉnh, None nếu không có.
    pub guong: Vec<Option<u32>>,
    /// Kề đỉnh của da.
    pub ke: Ke,
    /// Trường khép khe sẵn có ở w = 1 (`go_cai_khep`), dùng chung cho Press, Close (và cạnh lỗ Funnel).
    pub khep: Vec<Vec3>,
    /// Hệ số tự do 0..1 (0 ở chỗ hai môi cài răng lược ở lưới nghỉ) — tắt ép dọc tương đối của Press ở đó. Lưới nghỉ
    /// đã gỡ cài (2026-12-11) nên = 1 mọi đỉnh.
    pub tu_do: Vec<f32>,
    /// Tham số đã đổi ra mét theo rộng miệng của nhân vật này (`ThamSoMoi::theo_rong`); mọi trường dùng bộ này.
    pub ts: ThamSoMoi,
}

/// Mép khép: đỉnh `dinh[k]` (môi trên nếu `tren[k]`) tương ứng điểm trên tam giác `doi[k]` của môi kia với toạ độ
/// trọng tâm `bary[k]` (lấy ở lưới nghỉ). Mọi đỉnh của `doi[k]` cũng thuộc mép.
#[derive(Clone, Debug, Default)]
pub struct MepKhep {
    pub dinh: Vec<u32>,
    pub tren: Vec<bool>,
    pub doi: Vec<[u32; 3]>,
    pub bary: Vec<[f32; 3]>,
}

/// Góc cuộn tối đa (rad) của ống mép môi (`moi_cuon`): nửa vòng — môi đỏ lăn hết qua mép vào lòng miệng.
pub const CUON_TOI_DA: f32 = std::f32::consts::PI;

/// Tham số vùng môi. MỌI độ dài tính theo PHẦN RỘNG MIỆNG (`HinhMoi::rong`, khoảng hai khoé) nên vùng môi co giãn
/// đúng theo cỡ mặt; `theo_rong` đổi ra mét cho một nhân vật (lưu ở `HinhMoi::ts`). Góc tính bằng rad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMoi {
    /// Hai đỉnh khác môi cách nhau < mức này ở lưới nghỉ = đang chạm (cặp khép).
    pub gan_khep: f32,
    /// Độ mềm chia trên/dưới theo hiệu trắc địa.
    pub mem_tren: f32,
    /// Bán trục ngang/dọc elip mặt nạ (× rộng); dọc riêng phía cằm cho ShrugLower.
    pub ngang_w: f32,
    pub doc_w: f32,
    pub doc_cam_w: f32,
    /// Độ dài suy giảm theo chiều cao của Shrug (m) và độ dày nén của Press (m).
    pub suy_shrug: f32,
    pub nen_press: f32,
    /// Biên độ ở w = 1 (m): UpperUp, LowerDown, Shrug, Left/Right, Pucker (khoé thu), Press (nén), Funnel (khe giữa).
    pub len_tren: f32,
    pub xuong_duoi: f32,
    pub shrug: f32,
    pub ngang: f32,
    pub chu: f32,
    pub press: f32,
    pub pheu: f32,
    /// Nửa bề rộng lỗ phễu (theo u).
    pub pheu_u: f32,
    /// Cổng vùng miệng (m, khoảng cách 3D tới tâm miệng): đủ trong `vung_trong`, về 0 ở `vung_ngoai`.
    pub vung_trong: f32,
    pub vung_ngoai: f32,
    /// Cuộn (`moi_cuon`): góc lăn (rad, kẹp ≤ `CUON_TOI_DA`) của ống mép môi bán kính = nửa độ dày môi; độ dày đo ở
    /// độ sâu `cuon_do_day` (m) dưới mép; trượt ≤ `cuon_ep` × chiều dài lòng môi (nén tối đa đúng mức này, < 1);
    /// mặt trước kéo giãn trên đoạn `cuon_keo` × độ trượt; phần đã lăn lùi về chân môi `cuon_rut` × độ dày;
    /// trượt ≤ `cuon_vien` × cao viền môi đỏ ở giữa (|s| của mốc giữa gờ).
    pub cuon_goc: f32,
    pub cuon_do_day: f32,
    pub cuon_ep: f32,
    pub cuon_keo: f32,
    pub cuon_rut: f32,
    pub cuon_vien: f32,
    /// MouthClose: phần quãng của môi trên, bán kính lan (m) khi khép trên dáng jawOpen.
    pub dong_tren: f32,
    pub dong_lan: f32,
    /// Mép khép (Press, Close): đỉnh cách mặt môi kia < mức này (m) ở lưới nghỉ.
    pub gan_dong: f32,
}

impl Default for ThamSoMoi {
    /// Số chọn bằng bản thử (dáng gốc, rộng miệng ~56 mm) để mỗi núm qua ngưỡng `bien_do.rs` mà không thêm xuyên môi;
    /// là tỉ lệ theo rộng miệng nên không gắn với một nhân vật.
    fn default() -> Self {
        ThamSoMoi {
            gan_khep: 0.018,
            mem_tren: 0.144,
            ngang_w: 0.62,
            doc_w: 0.27,
            doc_cam_w: 0.5,
            suy_shrug: 0.215,
            nen_press: 0.108,
            len_tren: 0.09,
            xuong_duoi: 0.09,
            shrug: 0.072,
            ngang: 0.117,
            chu: 0.144,
            press: 0.018,
            pheu: 0.3,
            pheu_u: 0.12,
            vung_trong: 0.54,
            vung_ngoai: 0.715,
            cuon_goc: 3.0,
            cuon_do_day: 0.1,
            cuon_ep: 0.95,
            cuon_keo: 1.5,
            cuon_rut: 0.3,
            cuon_vien: 1.3,
            dong_tren: 0.35,
            dong_lan: 0.45,
            gan_dong: 0.0287,
        }
    }
}

impl ThamSoMoi {
    /// Đổi mọi độ dài (phần rộng miệng) ra mét với rộng miệng `rong`; tỉ số và góc giữ nguyên.
    pub fn theo_rong(&self, rong: f32) -> ThamSoMoi {
        let m = |x: f32| x * rong;
        ThamSoMoi {
            gan_khep: m(self.gan_khep),
            mem_tren: m(self.mem_tren),
            suy_shrug: m(self.suy_shrug),
            nen_press: m(self.nen_press),
            len_tren: m(self.len_tren),
            xuong_duoi: m(self.xuong_duoi),
            shrug: m(self.shrug),
            ngang: m(self.ngang),
            chu: m(self.chu),
            press: m(self.press),
            pheu: m(self.pheu),
            vung_trong: m(self.vung_trong),
            vung_ngoai: m(self.vung_ngoai),
            cuon_do_day: m(self.cuon_do_day),
            dong_lan: m(self.dong_lan),
            gan_dong: m(self.gan_dong),
            ..*self
        }
    }
}

/// Đường nối mềm 0 → 1 (đạo hàm 0 hai đầu), kẹp ngoài [0, 1].
pub fn em(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn muoi_lam_num_khong_trung() {
        let mut v: Vec<usize> = NUT_MOI.iter().map(|n| n.chi_so()).collect();
        v.dedup();
        assert_eq!(v.len(), 15);
        assert!(v.windows(2).all(|w| w[0] < w[1]), "theo thứ tự ARKit");
        assert!(NUT_MOI.iter().all(|n| n.ten().starts_with("mouth")));
        assert_eq!(em(-1.0), 0.0);
        assert_eq!(em(0.5), 0.5);
    }
}
