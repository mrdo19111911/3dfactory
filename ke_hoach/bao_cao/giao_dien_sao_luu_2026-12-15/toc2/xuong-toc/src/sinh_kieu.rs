//! Tóc sinh bằng code: bảng tham số mỗi kiểu + hàm chung `sinh` (một bộ sinh cho mọi kiểu, không nhánh riêng theo tên).
//!
//! Luồng: `sinh_dau` (mốc đầu, đường chân tóc, rải gốc) → `sinh_soi` (đường cong mỗi lọn) → `sinh_the` (thẻ, mũ chân
//! tóc, búi) → `TocThe`. Ảnh sợi dùng chung cho mọi kiểu: `sinh_anh::anh_soi`. Hệ glTF, mét; độ dài ghi theo `cao` =
//! cằm → đỉnh đầu nên đổi cỡ đầu vẫn đúng kiểu. Tất định: cùng đầu + cùng bảng → cùng lưới từng bit.

use crate::kieu::{TruongKc, Vec3};
use crate::toc_the_kieu::TocThe;

/// Tham số một kiểu tóc. Độ cao `y` tính từ cằm (0) tới đỉnh đầu (1), âm = dưới cằm; độ dài khác theo mét.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KieuSinh {
    pub id: &'static str,
    pub ten: &'static str,
    /// Số lọn (thẻ) rải trên da đầu và số đoạn dọc mỗi thẻ.
    pub so_lon: u32,
    pub so_doan: u32,
    /// Độ cao ngọn tóc và độ lệch ngẫu nhiên ±.
    pub y_ngon: f32,
    pub lech_ngon: f32,
    /// Bề rộng thẻ (m) ở thân lọn.
    pub rong: f32,
    /// Vị trí đường ngôi theo x (m); None = không rẽ, chải ra sau.
    pub ngoi: Option<f32>,
    /// Độ phồng của lớp ngoài cùng so với da đầu (m).
    pub phong: f32,
    /// Sóng: biên độ (m), bước sóng (m), bắt đầu từ tỉ lệ dài này.
    pub song: [f32; 3],
    /// Ngọn cụp vào cổ 0..1.
    pub cup: f32,
    /// Nửa góc mái trước (độ); 0 = không mái. Mái dừng ở độ cao `y_mai`.
    pub mai: f32,
    pub y_mai: f32,
    /// Búi: hướng từ tâm đầu (độ cao góc tính bằng độ, về phía sau) và bán kính búi (m); bán kính 0 = không búi.
    pub bui: [f32; 2],
    /// Màu tự nhiên của kiểu (tuyến tính) khi chọn "màu gốc".
    pub mau: [f32; 3],
}

const NAU_DEN: [f32; 3] = [0.045, 0.026, 0.016];
const NEN: KieuSinh = KieuSinh {
    id: "",
    ten: "",
    so_lon: 400,
    so_doan: 14,
    y_ngon: 0.0,
    lech_ngon: 0.04,
    rong: 0.021,
    ngoi: Some(0.0),
    phong: 0.012,
    song: [0.0, 0.1, 0.3],
    cup: 0.0,
    mai: 0.0,
    y_mai: 0.6,
    bui: [0.0, 0.0],
    mau: NAU_DEN,
};

/// Các kiểu có sẵn. Thêm kiểu = thêm một dòng bảng.
pub const KIEU_SINH: [KieuSinh; 5] = [
    KieuSinh { id: "sinh_ngang_cam", ten: "Ngắn ngang cằm", y_ngon: -0.04, lech_ngon: 0.03, phong: 0.014, cup: 0.8, ngoi: Some(0.018), ..NEN },
    KieuSinh { id: "sinh_mai_ngang", ten: "Ngang vai, mái trước", y_ngon: -0.28, lech_ngon: 0.05, phong: 0.013, cup: 0.35, mai: 40.0, y_mai: 0.6, mau: [0.07, 0.035, 0.018], ..NEN },
    KieuSinh { id: "sinh_dai_thang", ten: "Dài thẳng, rẽ ngôi", y_ngon: -1.35, lech_ngon: 0.1, so_doan: 20, phong: 0.010, ..NEN },
    KieuSinh { id: "sinh_dai_song", ten: "Dài gợn sóng", y_ngon: -1.1, lech_ngon: 0.14, so_lon: 320, so_doan: 28, rong: 0.025, phong: 0.018, song: [0.013, 0.15, 0.15], ngoi: Some(-0.018), mau: [0.11, 0.05, 0.022], ..NEN },
    KieuSinh { id: "sinh_bui_cao", ten: "Búi cao", ngoi: None, phong: 0.007, bui: [62.0, 0.036], so_doan: 12, ..NEN },
];

/// Kiểu theo id.
pub fn kieu(id: &str) -> Option<&'static KieuSinh> {
    KIEU_SINH.iter().find(|k| k.id == id)
}

/// Dựng tóc kiểu `k` ngay trên đầu có hộp bao `hop_dau` (đỉnh Head ≥ 0,5) và trường khoảng cách `da` của CẢ thân.
pub fn sinh<D: TruongKc + Sync>(k: &KieuSinh, hop_dau: (Vec3, Vec3), da: &D) -> TocThe {
    let dau = crate::sinh_dau::MocDau::moi(hop_dau, da);
    let mut the = crate::sinh_the::ThoThe::default();
    the.mu(&dau, da);
    let lon = crate::sinh_soi::moc_toc(k, &dau, da);
    // tóc búi: ngọn tơ của ảnh nằm ở chân tóc (tóc con), phần dày gom về búi
    lon.iter().for_each(|l| the.the(l, k.bui[1] > 0.0));
    if k.bui[1] > 0.0 {
        the.bui(dau.goc_bui(k, da), k.bui[1]);
    }
    the.xong()
}

/// Số giả ngẫu nhiên tất định (splitmix64) trong [0, 1).
#[derive(Clone, Copy, Debug)]
pub struct Ngau(pub u64);

impl Ngau {
    pub fn so(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Đều trong [−1, 1).
    pub fn hai(&mut self) -> f32 {
        self.so() * 2.0 - 1.0
    }
}
