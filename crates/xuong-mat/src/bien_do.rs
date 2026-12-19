//! Bảng ngưỡng biên độ / khe từng núm (đo ở w = 1, mặt gốc), ngưỡng chung, danh sách combo 20 (MAT-1.5).
//! Số chép từ `ke_hoach/04_mat.md`: đoạn "Ngưỡng biên độ chính" và các dòng MAT-5.x / MAT-6.3. Không bịa số:
//! núm kế hoạch không ghi số thì dùng `Nguong::ChuaCo`.

use crate::kieu::NutArkit;

/// Đơn vị của đại lượng đo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DonVi { Mm, Mm2, Do, PhanTram, TiSo }

/// Ngưỡng và chiều so.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nguong {
    /// Số đo ≥ ngưỡng (biên độ).
    ItNhat(f32),
    /// Số đo ≤ ngưỡng (khe, rò, giới hạn).
    NhieuNhat(f32),
    /// Số đo trong [thấp, cao].
    Khoang(f32, f32),
    /// Kế hoạch chưa ghi số cho đại lượng này.
    ChuaCo,
}

/// Một tiêu chí: đại lượng đo (mô tả ngắn), đơn vị, ngưỡng.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TieuChi { pub do_gi: &'static str, pub don_vi: DonVi, pub nguong: Nguong }

/// Một dòng của bảng: núm, tiêu chí chính, tiêu chí phụ, nguồn trong kế hoạch.
#[derive(Clone, Debug, PartialEq)]
pub struct NguongBienDo {
    pub nut: NutArkit,
    pub chinh: TieuChi,
    pub phu: Vec<TieuChi>,
    pub nguon: &'static str,
}

impl NguongBienDo {
    /// Kế hoạch đã ghi số cho tiêu chí chính chưa.
    pub fn co_nguong(&self) -> bool {
        self.chinh.nguong != Nguong::ChuaCo
    }
}

/// Rò ngoài vùng (mọi núm): đỉnh ngoài vùng dời ≤ 0,05 mm.
pub const RO_NGOAI_VUNG_MM: f32 = 0.05;
/// Đối xứng mọi cặp L/R: p95 ≤ 0,1 mm.
pub const DOI_XUNG_P95_MM: f32 = 0.1;
/// Đối xứng mọi cặp L/R: max ≤ 0,3 mm.
pub const DOI_XUNG_MAX_MM: f32 = 0.3;
/// Tự xuyên: số cặp tam giác da ngoài cắt nhau tối đa ở w ∈ {0,5; 1} và combo 20.
pub const TU_XUYEN_TOI_DA: u32 = 0;
/// MAT-6.3: cạnh giãn tối đa (lần) trong combo 20.
pub const CANH_GIAN_TOI_DA: f32 = 2.0;
/// Cạnh giãn tối đa (lần) cho ca CÓ há hàm (tổ hợp có jawOpen > 0): 5×. Quyết định người dùng 2026-12-11 (qua điều
/// phối), nguyên văn: "há hàm, thì ngưỡng là 5 lần cơ. vì thực tiễn mà". Ca không há hàm giữ `CANH_GIAN_TOI_DA`.
pub const CANH_GIAN_HA_HAM: f32 = 5.0;

/// Ngưỡng giãn cạnh của một tổ hợp núm: có jawOpen > 0 → `CANH_GIAN_HA_HAM`, không → `CANH_GIAN_TOI_DA`.
pub fn canh_gian_toi_da(nut: &[(NutArkit, f32)]) -> f32 {
    if nut.iter().any(|&(n, w)| n == NutArkit::JawOpen && w > 0.0) { CANH_GIAN_HA_HAM } else { CANH_GIAN_TOI_DA }
}
/// MAT-5.6: xuyên môi trên–dưới tối đa (mm).
pub const XUYEN_MOI_MM: f32 = 0.1;

const fn tc(do_gi: &'static str, don_vi: DonVi, nguong: Nguong) -> TieuChi {
    TieuChi { do_gi, don_vi, nguong }
}

const NC: &str = "04_mat.md: Ngưỡng biên độ chính";
const KHE_MI: TieuChi = tc("mí không xuyên nhãn cầu (khoảng cách)", DonVi::Mm, Nguong::ItNhat(0.2));

/// Tiêu chí của một núm (bên Left/Right dùng chung số).
fn tieu_chi(n: NutArkit) -> (TieuChi, Vec<TieuChi>, &'static str) {
    use DonVi::*;
    use Nguong::*;
    use NutArkit::*;
    let goc = |g: f32| tc("góc nhãn cầu", Do, Khoang(g - 0.5, g + 0.5));
    match n {
        EyeBlinkLeft | EyeBlinkRight => (tc("khe mắt", Mm, NhieuNhat(0.3)), vec![KHE_MI], NC),
        EyeLookDownLeft | EyeLookDownRight => {
            (goc(30.0), vec![tc("mí trên theo nhìn xuống (% góc)", PhanTram, ItNhat(40.0))], "MAT-5.3")
        }
        EyeLookUpLeft | EyeLookUpRight => (goc(25.0), vec![], "MAT-5.3"),
        EyeLookInLeft | EyeLookInRight | EyeLookOutLeft | EyeLookOutRight => (goc(35.0), vec![], "MAT-5.3"),
        EyeSquintLeft | EyeSquintRight => (tc("mí dưới lên", Mm, ItNhat(1.5)), vec![KHE_MI], NC),
        EyeWideLeft | EyeWideRight => (tc("mí trên lên", Mm, ItNhat(2.0)), vec![KHE_MI], NC),
        // Kế hoạch ghi "jawForward 6 mm", "jawLeft/Right 7°": hiểu là biên độ tối thiểu.
        JawForward => (tc("hàm đưa trước", Mm, ItNhat(6.0)), vec![], "MAT-5.7"),
        JawLeft | JawRight => (tc("hàm xoay ngang", Do, ItNhat(7.0)), vec![], "MAT-5.7"),
        JawOpen => (
            tc("khe răng cửa", Mm, Khoang(22.0, 30.0)),
            vec![tc("tâm quay lệch lồi cầu", Mm, NhieuNhat(3.0)), tc("góc mở hàm (giới hạn cứng)", Do, NhieuNhat(25.0))],
            "MAT-5.7",
        ),
        MouthClose => (tc("khe môi khi jawOpen = 1 + mouthClose = 1", Mm, NhieuNhat(0.5)), vec![], "MAT-6.3"),
        MouthFunnel => (tc("diện tích lỗ miệng", Mm2, ItNhat(40.0)), vec![tc("rộng/cao lỗ miệng", TiSo, NhieuNhat(1.5))], NC),
        MouthPucker => (tc("khoé thu vào", Mm, ItNhat(6.0)), vec![], NC),
        MouthLeft | MouthRight => (tc("vòng môi dời ngang", Mm, ItNhat(5.0)), vec![], NC),
        MouthSmileLeft | MouthSmileRight => (tc("khoé dời", Mm, ItNhat(6.0)), vec![], NC),
        MouthFrownLeft | MouthFrownRight => (tc("khoé xuống", Mm, ItNhat(3.0)), vec![], NC),
        MouthDimpleLeft | MouthDimpleRight => (tc("khoé lùi vào má", Mm, ItNhat(3.0)), vec![], NC),
        MouthStretchLeft | MouthStretchRight => (tc("khoé ra–xuống", Mm, ItNhat(4.0)), vec![], NC),
        MouthRollLower | MouthRollUpper => (tc("diện tích môi đỏ nhìn thẳng giảm", PhanTram, ItNhat(60.0)), vec![], NC),
        MouthShrugLower | MouthShrugUpper => (tc("môi dời lên", Mm, ItNhat(3.0)), vec![], NC),
        MouthPressLeft | MouthPressRight => {
            // Ngưỡng khe Press nới 0,1 → 0,3 mm theo quyết định người dùng ngày 2026-12-10
            // (chỉ Press Trái/Phải; Close và các núm khác giữ nguyên).
            (tc("khe hai môi", Mm, NhieuNhat(0.3)), vec![tc("môi dẹt", Mm, ItNhat(1.0))], NC)
        }
        MouthLowerDownLeft | MouthLowerDownRight => (tc("môi dưới xuống", Mm, ItNhat(4.0)), vec![], NC),
        MouthUpperUpLeft | MouthUpperUpRight => (tc("môi trên lên", Mm, ItNhat(4.0)), vec![], NC),
        BrowDownLeft | BrowDownRight | BrowInnerUp | BrowOuterUpLeft | BrowOuterUpRight => {
            (tc("mày dời", Mm, ItNhat(4.0)), vec![], NC)
        }
        CheekPuff => (tc("má phồng theo pháp tuyến", Mm, ItNhat(5.0)), vec![tc("môi mím", Mm, ChuaCo)], "MAT-5.5"),
        CheekSquintLeft | CheekSquintRight => (tc("má lên", Mm, ItNhat(1.5)), vec![], NC),
        NoseSneerLeft | NoseSneerRight => (tc("cánh mũi lên", Mm, ItNhat(2.5)), vec![], NC),
        TongueOut => (
            tc("đầu lưỡi qua môi khi jawOpen ≥ 0,3", Mm, ItNhat(15.0)),
            vec![tc("lưỡi ra khi jawOpen = 0 (tự giới hạn)", Mm, NhieuNhat(2.0))],
            "MAT-5.8",
        ),
    }
}

/// Bảng ngưỡng: đúng 52 dòng, theo thứ tự ARKit.
pub fn bang_nguong() -> Vec<NguongBienDo> {
    NutArkit::tat_ca()
        .map(|nut| {
            let (chinh, phu, nguon) = tieu_chi(nut);
            NguongBienDo { nut, chinh, phu, nguon }
        })
        .collect()
}

/// Số đo `x` có đạt tiêu chí `t` không; `ChuaCo` → None (không kết luận được).
pub fn dat_tieu_chi(t: &TieuChi, x: f32) -> Option<bool> {
    match t.nguong {
        Nguong::ItNhat(a) => Some(x >= a),
        Nguong::NhieuNhat(a) => Some(x <= a),
        Nguong::Khoang(a, b) => Some((a..=b).contains(&x)),
        Nguong::ChuaCo => None,
    }
}

/// Số đo `x` có đạt tiêu chí CHÍNH của dòng `d` không (chưa có ngưỡng → false).
pub fn dat(d: &NguongBienDo, x: f32) -> bool {
    dat_tieu_chi(&d.chinh, x) == Some(true)
}

pub use crate::bien_do_combo::{combo_20, combo_20_chi_tiet, Combo};

#[cfg(test)]
mod thu {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn du_52_dong_moi_num_mot_dong() {
        let b = bang_nguong();
        assert_eq!(b.len(), 52);
        let nut: HashSet<_> = b.iter().map(|d| d.nut).collect();
        assert_eq!(nut.len(), 52);
        assert_eq!(b.iter().filter(|d| d.co_nguong()).count(), 52, "mọi núm đều có số trong kế hoạch");
        let eb = &b[NutArkit::EyeBlinkLeft.chi_so()];
        assert!(dat(eb, 0.2) && !dat(eb, 0.5));
        let jo = &b[NutArkit::JawOpen.chi_so()];
        assert!(dat(jo, 25.0) && !dat(jo, 31.0) && !dat(jo, 21.0));
        assert!(dat(&b[NutArkit::MouthSmileLeft.chi_so()], 7.0));
        assert_eq!(dat_tieu_chi(&b[NutArkit::CheekPuff.chi_so()].phu[0], 1.0), None);
    }

    #[test]
    fn hai_ben_cung_nguong() {
        let b = bang_nguong();
        for (l, r) in crate::bang_arkit::cap_doi_xung() {
            assert_eq!(b[l.chi_so()].chinh, b[r.chi_so()].chinh, "{l:?}");
        }
    }
}
