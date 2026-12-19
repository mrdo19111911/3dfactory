//! Kiểu dữ liệu NGOẠI HÌNH (màu + mức đậm nhạt từng phần của người) cho bảng và `Lenh::DatNgoaiHinh`.
//! Mọi màu là RGB TUYẾN TÍNH 0..1. App lo phần ghi tệp (serde) và đổi ra vật liệu (`xuong-app/src/ngoai_hinh.rs`).

/// Mức đậm nhạt từng phần, 0..1: 0 = màu bản cũ, 0,5 = màu chuẩn (hoặc màu đã chọn), 1 = đậm nhất.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MucMau {
    pub da: f32,
    pub moi: f32,
    pub mat: f32,
    /// Răng, lợi, lưỡi, khoang miệng.
    pub mieng: f32,
    pub mong: f32,
    /// Lông mày và lông mi (0 = ẩn).
    pub may: f32,
    pub toc: f32,
    /// Quầng ngực. KHÁC các mức khác: 0 = tắt hẳn (giữ hình bản cũ, không tô quầng), 0,5 = màu chuẩn, 1 = đậm nhất.
    pub nguc: f32,
}

impl MucMau {
    /// Mọi phần cùng mức `v`, riêng `nguc` luôn 0 (tắt) — ai muốn bật quầng ngực thì đặt riêng.
    pub fn deu(v: f32) -> Self {
        MucMau { da: v, moi: v, mat: v, mieng: v, mong: v, may: v, toc: v, nguc: 0.0 }
    }
}

impl Default for MucMau {
    fn default() -> Self {
        MucMau::deu(0.5)
    }
}

/// Ngoại hình của nhân vật. Đổi các trường này chỉ đổi vật liệu, không tính lại thân, áo, tóc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NgoaiHinh {
    pub mau_da: [f32; 3],
    /// None = theo màu da.
    pub mau_moi: Option<[f32; 3]>,
    pub mau_mat: [f32; 3],
    pub mau_long_may: [f32; 3],
    pub long_mi: bool,
    /// None = theo màu da.
    pub mau_mong: Option<[f32; 3]>,
    /// None = màu gốc của kiểu tóc.
    pub mau_toc: Option<[f32; 3]>,
    /// None = theo màu da (`nguc_theo_da`).
    pub mau_nguc: Option<[f32; 3]>,
    /// Lông vùng kín (mặc định tắt); màu theo `mau_long_may`.
    pub long_mu: bool,
    pub muc: MucMau,
}

impl Default for NgoaiHinh {
    fn default() -> Self {
        NgoaiHinh {
            mau_da: DA_SAN[1].1,
            mau_moi: None,
            mau_mat: MAT_SAN[0].1,
            mau_long_may: MAY_SAN[1].1,
            long_mi: true,
            mau_mong: None,
            mau_toc: None,
            mau_nguc: None,
            long_mu: false,
            muc: MucMau::default(),
        }
    }
}

impl NgoaiHinh {
    /// Mọi số hữu hạn và nằm trong 0..1.
    pub fn hop_le(&self) -> bool {
        let m = self.muc;
        let muc = [m.da, m.moi, m.mat, m.mieng, m.mong, m.may, m.toc, m.nguc];
        let mau = [Some(self.mau_da), self.mau_moi, Some(self.mau_mat), Some(self.mau_long_may), self.mau_mong, self.mau_toc, self.mau_nguc];
        mau.iter().flatten().flatten().chain(&muc).all(|v| (0.0..=1.0).contains(v))
    }
}

/// Một ô màu sẵn: (tên, màu).
pub type MauSan = (&'static str, [f32; 3]);

pub const DA_SAN: [MauSan; 6] = [
    ("Rất sáng", [0.78, 0.53, 0.42]),
    ("Sáng", [0.66, 0.40, 0.29]),
    ("Vừa", [0.52, 0.29, 0.19]),
    ("Bánh mật", [0.35, 0.18, 0.105]),
    ("Nâu", [0.18, 0.085, 0.048]),
    ("Nâu đậm", [0.085, 0.039, 0.024]),
];
pub const MAT_SAN: [MauSan; 5] = [
    ("Nâu đậm", [0.055, 0.025, 0.012]),
    ("Nâu hạt dẻ", [0.125, 0.056, 0.022]),
    ("Xanh dương", [0.085, 0.165, 0.28]),
    ("Xanh lá", [0.10, 0.15, 0.066]),
    ("Xám", [0.19, 0.22, 0.24]),
];
pub const MAY_SAN: [MauSan; 4] =
    [("Đen", [0.012, 0.010, 0.009]), ("Nâu đen", [0.035, 0.021, 0.014]), ("Nâu", [0.10, 0.055, 0.03]), ("Vàng sẫm", [0.24, 0.15, 0.07])];
pub const MOI_SAN: [MauSan; 4] =
    [("Hồng nhạt", [0.60, 0.24, 0.23]), ("Hồng đào", [0.62, 0.17, 0.14]), ("Đỏ", [0.48, 0.035, 0.04]), ("Nâu đất", [0.30, 0.10, 0.075])];
pub const MONG_SAN: [MauSan; 4] =
    [("Hồng", [0.70, 0.30, 0.32]), ("Đỏ", [0.45, 0.02, 0.03]), ("Trắng", [0.80, 0.77, 0.74]), ("Đen", [0.02, 0.02, 0.022])];

pub const NGUC_SAN: [MauSan; 4] =
    [("Hồng nhạt", [0.52, 0.26, 0.22]), ("Hồng nâu", [0.40, 0.17, 0.13]), ("Nâu", [0.26, 0.11, 0.075]), ("Nâu đậm", [0.13, 0.055, 0.04])];

/// Màu quầng ngực tự nhiên đi theo màu da: ngả hồng nâu (đỏ giữ nhiều, lục và lam giảm), đậm hơn da một chút.
pub fn nguc_theo_da(da: [f32; 3]) -> [f32; 3] {
    [da[0] * 0.72, da[1] * 0.52, da[2] * 0.50]
}

/// Màu môi tự nhiên đi theo màu da.
pub fn moi_theo_da(da: [f32; 3]) -> [f32; 3] {
    [da[0] * 0.80, da[1] * 0.45, da[2] * 0.55]
}

/// Màu móng tự nhiên đi theo màu da (hồng và sáng hơn da một chút).
pub fn mong_theo_da(da: [f32; 3]) -> [f32; 3] {
    let dich = [0.80, 0.50, 0.45];
    std::array::from_fn(|k| da[k] * 0.7 + dich[k] * 0.3)
}
