//! Kiểu THUẦN DỮ LIỆU của VRM 1.0 (VRMC_vrm: meta, expressions, lookAt; VRMC_springBone qua kiểu lõi).
//! Đặt ở `xuong-xuat` để `xuong-vrm` (phụ thuộc xuong-xuat) dùng mà không vòng. Re-export qua `kieu`.
//! `ChuoiLoXo`, `BoVaCham`, `TenVrm` lấy từ lõi, không định nghĩa lại.

use xuong_kieu::kieu::{BoVaCham, ChuoiLoXo, Vec3};

/// Dấu giữ chỗ cho giá trị CHỜ NGƯỜI DÙNG quyết (tên, tác giả, giấy phép — 07 mục 8, CAU_HOI.md).
pub const GIU_CHO: &str = "CHO_NGUOI_DUNG";

/// URL giấy phép VRM Public License 1.0 — giữ chỗ, chờ người dùng xác nhận dùng giấy phép nào.
pub const URL_GIAY_PHEP_VRM: &str = "https://vrm.dev/licenses/1.0/";

/// `avatarPermission`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuyenAvatar {
    /// "onlyAuthor"
    #[default]
    ChiTacGia,
    /// "onlySeparatelyLicensedPerson"
    NguoiCoGiayPhepRieng,
    /// "everyone"
    MoiNguoi,
}

/// `commercialUsage`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SuDungThuongMai {
    /// "personalNonProfit"
    #[default]
    CaNhanPhiLoiNhuan,
    /// "personalProfit"
    CaNhanLoiNhuan,
    /// "corporation"
    DoanhNghiep,
}

/// `creditNotation`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GhiCong {
    /// "required"
    #[default]
    BatBuoc,
    /// "unnecessary"
    KhongCan,
}

/// `modification`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuyenSua {
    /// "prohibited"
    #[default]
    Cam,
    /// "allowModification"
    ChoSua,
    /// "allowModificationRedistribution"
    ChoSuaVaPhanPhoi,
}

/// `overrideBlink` / `overrideLookAt` / `overrideMouth` của một expression.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheDoChan {
    /// "none"
    #[default]
    KhongCo,
    /// "block"
    Chan,
    /// "blend"
    Tron,
}

/// `lookAt.type`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KieuNhin {
    /// "bone" (khi có leftEye/rightEye)
    #[default]
    Xuong,
    /// "expression"
    BieuCam,
}

macro_rules! ten_dac_ta {
    ($kieu:ident { $($bien:ident => $ten:literal),* $(,)? }) => {
        impl $kieu {
            /// Chuỗi đúng chính tả đặc tả VRM 1.0.
            pub fn ten(self) -> &'static str {
                match self { $($kieu::$bien => $ten),* }
            }
        }
    };
}
ten_dac_ta!(QuyenAvatar { ChiTacGia => "onlyAuthor", NguoiCoGiayPhepRieng => "onlySeparatelyLicensedPerson", MoiNguoi => "everyone" });
ten_dac_ta!(SuDungThuongMai { CaNhanPhiLoiNhuan => "personalNonProfit", CaNhanLoiNhuan => "personalProfit", DoanhNghiep => "corporation" });
ten_dac_ta!(GhiCong { BatBuoc => "required", KhongCan => "unnecessary" });
ten_dac_ta!(QuyenSua { Cam => "prohibited", ChoSua => "allowModification", ChoSuaVaPhanPhoi => "allowModificationRedistribution" });
ten_dac_ta!(CheDoChan { KhongCo => "none", Chan => "block", Tron => "blend" });
ten_dac_ta!(KieuNhin { Xuong => "bone", BieuCam => "expression" });

/// `VRMC_vrm.meta` (VRM 1.0). Chuỗi tuỳ chọn: None = không ghi trường.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaVrm {
    pub name: String,
    pub version: Option<String>,
    /// Bắt buộc ≥ 1 tác giả.
    pub authors: Vec<String>,
    pub license_url: String,
    pub avatar_permission: QuyenAvatar,
    pub commercial_usage: SuDungThuongMai,
    pub credit_notation: GhiCong,
    pub allow_redistribution: bool,
    pub modification: QuyenSua,
    pub allow_excessively_violent_usage: bool,
    pub allow_excessively_sexual_usage: bool,
    pub allow_political_or_religious_usage: bool,
    pub allow_antisocial_or_hate_usage: bool,
    pub copyright_information: Option<String>,
    pub contact_information: Option<String>,
    pub references: Vec<String>,
    pub third_party_licenses: Option<String>,
    pub other_license_url: Option<String>,
}

impl Default for MetaVrm {
    /// Bảo thủ nhất: chỉ tác giả, phi thương mại, ghi công, cấm phân phối/sửa/dùng nhạy cảm; tên/tác giả/giấy phép chờ người dùng.
    fn default() -> Self {
        MetaVrm {
            name: format!("{GIU_CHO}: tên mô hình"),
            version: None,
            authors: vec![format!("{GIU_CHO}: tác giả")],
            license_url: URL_GIAY_PHEP_VRM.to_string(),
            avatar_permission: QuyenAvatar::ChiTacGia,
            commercial_usage: SuDungThuongMai::CaNhanPhiLoiNhuan,
            credit_notation: GhiCong::BatBuoc,
            allow_redistribution: false,
            modification: QuyenSua::Cam,
            allow_excessively_violent_usage: false,
            allow_excessively_sexual_usage: false,
            allow_political_or_religious_usage: false,
            allow_antisocial_or_hate_usage: false,
            copyright_information: None,
            contact_information: None,
            references: Vec::new(),
            third_party_licenses: None,
            other_license_url: None,
        }
    }
}

impl MetaVrm {
    /// true nếu tên/tác giả còn giá trị giữ chỗ (bộ "vrm" nên cảnh báo).
    pub fn con_giu_cho(&self) -> bool {
        self.name.contains(GIU_CHO) || self.authors.iter().any(|a| a.contains(GIU_CHO))
    }
}

/// Một expression VRM 1.0 (preset hoặc custom), bind bằng nút gạt theo TÊN.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BieuCamVrm {
    /// Tên preset ("happy", "aa", "blink"…) hoặc tên custom (ARKit "jawOpen"…).
    pub ten: String,
    /// true = thuộc `expressions.preset`, false = `expressions.custom`.
    pub preset: bool,
    /// (tên nút gạt trong lưới, trọng số 0..1) → morphTargetBinds.
    pub hinh: Vec<(String, f32)>,
    /// `isBinary`.
    pub la_nhi_phan: bool,
    pub chan_chop: CheDoChan,
    pub chan_nhin: CheDoChan,
    pub chan_mieng: CheDoChan,
}

/// Một `rangeMap` của lookAt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DaiNhin {
    pub vao_toi_da: f32, // `inputMaxValue` (độ)
    /// `outputScale` (độ với kiểu xương, 0..1 với kiểu biểu cảm).
    pub ti_le_ra: f32,
}

/// `VRMC_vrm.lookAt`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NhinVrm {
    /// `offsetFromHeadBone` (mét, hệ glTF).
    pub lech_dau: Vec3,
    pub kieu: KieuNhin,
    pub ngang_trong: DaiNhin,
    pub ngang_ngoai: DaiNhin,
    pub doc_xuong: DaiNhin,
    pub doc_len: DaiNhin,
}

/// `firstPerson.meshAnnotations[].type`. Cùng khuôn với kiểu tạm `KieuNguoiDau` của `xuong-vrm`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KieuNguoiDau {
    /// "auto"
    #[default]
    TuDong,
    /// "both"
    CaHai,
    /// "thirdPersonOnly"
    ChiNguoiThuBa,
    /// "firstPersonOnly"
    ChiNguoiThuNhat,
}
ten_dac_ta!(KieuNguoiDau { TuDong => "auto", CaHai => "both", ChiNguoiThuBa => "thirdPersonOnly", ChiNguoiThuNhat => "firstPersonOnly" });

/// Một `firstPerson.meshAnnotations[]`: chỉ số nút lưới glTF + cách hiện ở góc nhìn thứ nhất.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChuThichNguoiDau {
    pub nut_luoi: u32,
    pub kieu: KieuNguoiDau,
}

/// Phần thêm cho bộ "vrm": meta, biểu cảm, lò xo + va chạm (VRMC_springBone 1.0), nhìn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThemVrm {
    pub meta: MetaVrm,
    pub bieu_cam: Vec<BieuCamVrm>,
    pub lo_xo: Vec<ChuoiLoXo>,
    pub va_cham: BoVaCham,
    pub nhin: Option<NhinVrm>,
    /// `firstPerson.meshAnnotations`; rỗng = không ghi `firstPerson`. CHƯA nối: `xuong-vrm` còn dùng kiểu tạm riêng.
    pub nguoi_dau: Vec<ChuThichNguoiDau>,
}
