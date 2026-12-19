//! Bảng mã lỗi của bộ kiểm VRM 1.0 (XUAT-4.1). Mỗi mã thuộc đúng một nhóm quy tắc.
//! Mã chuỗi ổn định: đổi tên biến thể được, nhưng KHÔNG đổi chuỗi `ma()` (bản JSON dùng nó).

use crate::kieu::{Muc, Nhom};

/// Mọi mã lỗi của 5 nhóm: glTF lõi (GLTF_), humanoid (HUM_), meta (META_), biểu cảm (BC_), lò xo (LX_).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MaLoi {
    // --- glTF lõi + vỏ GLB (XUAT-4.1 tách GLB; XUAT-4.2 quy tắc) ---
    GltfMagic, GltfDoDai, GltfChunk, GltfJson, GltfPhienBan, GltfChiSo,
    GltfViewNgoaiBuffer, GltfAccessorNgoaiBuffer, GltfLechCan, GltfJointVuot,
    GltfTongTrongSo, GltfNutVong, GltfNutNhieuCha, GltfThoiGian,
    // --- humanoid (XUAT-4.3) ---
    HumThieuHumanoid, HumThieuXuong, HumTenLa, HumNodeKhongCo, HumTrungNode,
    HumSaiPhanCap, HumKhongTuTheT, HumSaiHuong,
    // --- meta (XUAT-4.4) ---
    MetaThieuVrm, MetaPhienBan, MetaThieuTruong, MetaEnumSai, MetaKieuSai, MetaAnhDaiDien,
    // --- biểu cảm (XUAT-4.4) ---
    BcTenLa, BcBindNode, BcBindTarget, BcWeight, BcGhiDe, BcVatLieu,
    // --- lò xo (XUAT-4.5) ---
    LxPhienBan, LxJointKhongPhaiNode, LxHitRadiusAm, LxThamSo, LxColliderGroupSai,
    LxColliderSai, LxColliderNode, LxHinhDang, LxNodeHaiChuoi, LxCenter,
}

/// Danh sách đầy đủ để duyệt / kiểm trùng chuỗi mã.
pub const TAT_CA: &[MaLoi] = &[
    MaLoi::GltfMagic, MaLoi::GltfDoDai, MaLoi::GltfChunk, MaLoi::GltfJson, MaLoi::GltfPhienBan,
    MaLoi::GltfChiSo, MaLoi::GltfViewNgoaiBuffer, MaLoi::GltfAccessorNgoaiBuffer, MaLoi::GltfLechCan,
    MaLoi::GltfJointVuot, MaLoi::GltfTongTrongSo, MaLoi::GltfNutVong, MaLoi::GltfNutNhieuCha,
    MaLoi::GltfThoiGian,
    MaLoi::HumThieuHumanoid, MaLoi::HumThieuXuong, MaLoi::HumTenLa, MaLoi::HumNodeKhongCo,
    MaLoi::HumTrungNode, MaLoi::HumSaiPhanCap, MaLoi::HumKhongTuTheT, MaLoi::HumSaiHuong,
    MaLoi::MetaThieuVrm, MaLoi::MetaPhienBan, MaLoi::MetaThieuTruong, MaLoi::MetaEnumSai,
    MaLoi::MetaKieuSai, MaLoi::MetaAnhDaiDien,
    MaLoi::BcTenLa, MaLoi::BcBindNode, MaLoi::BcBindTarget, MaLoi::BcWeight, MaLoi::BcGhiDe,
    MaLoi::BcVatLieu,
    MaLoi::LxPhienBan, MaLoi::LxJointKhongPhaiNode, MaLoi::LxHitRadiusAm, MaLoi::LxThamSo,
    MaLoi::LxColliderGroupSai, MaLoi::LxColliderSai, MaLoi::LxColliderNode, MaLoi::LxHinhDang,
    MaLoi::LxNodeHaiChuoi, MaLoi::LxCenter,
];

impl MaLoi {
    /// (mã chuỗi, mô tả tiếng Việt). Một bảng duy nhất để `ma()` và `mo_ta()` không lệch nhau.
    fn bang(self) -> (&'static str, &'static str) {
        use MaLoi::*;
        match self {
            GltfMagic => ("GLTF_MAGIC", "4 byte đầu không phải 'glTF' hoặc version GLB khác 2"),
            GltfDoDai => ("GLTF_DO_DAI", "độ dài trong header khác độ dài tệp / tệp quá ngắn"),
            GltfChunk => ("GLTF_CHUNK", "chunk JSON/BIN sai loại, sai độ dài hoặc không căn 4 byte"),
            GltfJson => ("GLTF_JSON", "chunk JSON không phải UTF-8 / JSON hợp lệ"),
            GltfPhienBan => ("GLTF_PHIEN_BAN", "asset.version khác \"2.0\""),
            GltfChiSo => ("GLTF_CHI_SO", "chỉ số trỏ tới phần tử không tồn tại"),
            GltfViewNgoaiBuffer => ("GLTF_VIEW_NGOAI_BUFFER", "bufferView vượt ra ngoài buffer"),
            GltfAccessorNgoaiBuffer => ("GLTF_ACCESSOR_NGOAI_BUFFER", "accessor vượt ra ngoài bufferView/buffer"),
            GltfLechCan => ("GLTF_LECH_CAN", "accessor/byteStride không căn theo cỡ thành phần"),
            GltfJointVuot => ("GLTF_JOINT_VUOT", "JOINTS_n có chỉ số ≥ số joints của skin"),
            GltfTongTrongSo => ("GLTF_TONG_TRONG_SO", "tổng WEIGHTS của một đỉnh lệch 1 quá 2e-3"),
            GltfNutVong => ("GLTF_NUT_VONG", "cây nút có vòng"),
            GltfNutNhieuCha => ("GLTF_NUT_NHIEU_CHA", "một nút là con của nhiều nút cha"),
            GltfThoiGian => ("GLTF_THOI_GIAN", "input thời gian của sampler hoạt ảnh không tăng ngặt"),
            HumThieuHumanoid => ("HUM_THIEU_HUMANOID", "VRMC_vrm thiếu humanoid.humanBones"),
            HumThieuXuong => ("HUM_THIEU_XUONG", "thiếu xương humanoid bắt buộc"),
            HumTenLa => ("HUM_TEN_LA", "tên xương humanoid không có trong đặc tả"),
            HumNodeKhongCo => ("HUM_NODE_KHONG_CO", "humanBones.*.node không phải nút có thật"),
            HumTrungNode => ("HUM_TRUNG_NODE", "hai xương humanoid trỏ cùng một nút"),
            HumSaiPhanCap => ("HUM_SAI_PHAN_CAP", "quan hệ cha–con giữa các xương humanoid sai bảng đặc tả"),
            HumKhongTuTheT => ("HUM_KHONG_TU_THE_T", "tư thế nghỉ không phải tư thế T"),
            HumSaiHuong => ("HUM_SAI_HUONG", "nhân vật không nhìn về +Z (trái ở +X)"),
            MetaThieuVrm => ("META_THIEU_VRM", "thiếu extensions.VRMC_vrm hoặc không khai trong extensionsUsed"),
            MetaPhienBan => ("META_PHIEN_BAN", "VRMC_vrm.specVersion khác \"1.0\""),
            MetaThieuTruong => ("META_THIEU_TRUONG", "meta thiếu trường bắt buộc (name, authors, licenseUrl)"),
            MetaEnumSai => ("META_ENUM_SAI", "trường enum của meta có giá trị ngoài danh sách"),
            MetaKieuSai => ("META_KIEU_SAI", "trường meta sai kiểu JSON"),
            MetaAnhDaiDien => ("META_ANH_DAI_DIEN", "meta.thumbnailImage không phải ảnh có thật"),
            BcTenLa => ("BC_TEN_LA", "khoá trong expressions.preset không phải tên preset của đặc tả"),
            BcBindNode => ("BC_BIND_NODE", "morphTargetBinds.node không phải nút có mesh"),
            BcBindTarget => ("BC_BIND_TARGET", "morphTargetBinds.index ≥ số morph target của mesh"),
            BcWeight => ("BC_WEIGHT", "morphTargetBinds.weight ngoài [0, 1]"),
            BcGhiDe => ("BC_GHI_DE", "overrideBlink/LookAt/Mouth không thuộc none|block|blend"),
            BcVatLieu => ("BC_VAT_LIEU", "materialColorBinds/textureTransformBinds trỏ vật liệu không có hoặc type sai"),
            LxPhienBan => ("LX_PHIEN_BAN", "VRMC_springBone.specVersion khác \"1.0\""),
            LxJointKhongPhaiNode => ("LX_JOINT_KHONG_PHAI_NODE", "springs[].joints[].node không phải nút có thật"),
            LxHitRadiusAm => ("LX_HIT_RADIUS_AM", "hitRadius < 0"),
            LxThamSo => ("LX_THAM_SO", "stiffness/gravityPower < 0 hoặc dragForce ngoài [0, 1]"),
            LxColliderGroupSai => ("LX_COLLIDER_GROUP_SAI", "springs[].colliderGroups trỏ nhóm không có"),
            LxColliderSai => ("LX_COLLIDER_SAI", "colliderGroups[].colliders trỏ collider không có"),
            LxColliderNode => ("LX_COLLIDER_NODE", "colliders[].node không phải nút có thật"),
            LxHinhDang => ("LX_HINH_DANG", "shape không có đúng một sphere/capsule hoặc radius < 0"),
            LxNodeHaiChuoi => ("LX_NODE_HAI_CHUOI", "một nút nằm trong hai chuỗi lò xo"),
            LxCenter => ("LX_CENTER", "springs[].center không phải nút có thật"),
        }
    }

    /// Mã chuỗi ổn định, dạng "GLTF_…/HUM_…/META_…/BC_…/LX_…".
    pub fn ma(self) -> &'static str { self.bang().0 }

    /// Mô tả tiếng Việt ngắn.
    pub fn mo_ta(self) -> &'static str { self.bang().1 }

    /// Nhóm quy tắc sở hữu mã (suy từ tiền tố).
    pub fn nhom(self) -> Nhom {
        let m = self.ma();
        if m.starts_with("GLTF_") { Nhom::Gltf }
        else if m.starts_with("HUM_") { Nhom::Humanoid }
        else if m.starts_with("META_") { Nhom::Meta }
        else if m.starts_with("BC_") { Nhom::BieuCam }
        else { Nhom::LoXo }
    }

    /// Mức mặc định. Hiện mọi mã là `Loi` (kể cả tư thế T / hướng +Z — đặc tả VRM 1.0 yêu cầu, cần đối chiếu
    /// lại câu chữ "must/should"). Quy tắc nào muốn hạ xuống `CanhBao` thì tự đặt `muc` khi tạo `LoiVrm`.
    pub fn muc(self) -> Muc {
        Muc::Loi
    }
}
