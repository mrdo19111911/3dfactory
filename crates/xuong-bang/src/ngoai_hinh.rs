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
            mau_da: DA_MAC_DINH,
            mau_moi: None,
            mau_mat: MAT_MAC_DINH,
            mau_long_may: LONG_MAY_MAC_DINH,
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

/// Màu mặc định của nhân vật mới (RGB tuyến tính). Hằng riêng, KHÔNG tra gói bảng màu: người dùng sửa gói
/// `mau/<mã>` chỉ đổi ô trên bảng, không đổi nhân vật mặc định.
pub const DA_MAC_DINH: [f32; 3] = [0.66, 0.40, 0.29];
pub const MAT_MAC_DINH: [f32; 3] = [0.055, 0.025, 0.012];
pub const LONG_MAY_MAC_DINH: [f32; 3] = [0.035, 0.021, 0.014];
/// Màu tóc khởi đầu của ô "Tự chọn…" khi tóc đang theo màu gốc của kiểu tóc (`mau_toc = None`).
pub const TOC_MAC_DINH: [f32; 3] = [0.045, 0.026, 0.016];

/// Một ô màu của bảng: (tên, RGB tuyến tính 0..1).
pub type OMau = (String, [f32; 3]);

/// Số ô tối đa của một bảng màu.
pub const SO_O_TOI_DA: usize = 24;

/// Tám bảng ô màu (mỗi bảng 1–`SO_O_TOI_DA` ô, theo thứ tự hiện). App đọc từ gói `mau/<mã>/goi.toml` (mã = tên
/// trường); bản giả: `gia::bang_mau()`. `Default` = mọi bảng rỗng (bảng rỗng không mở được bảng chọn màu).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangMau {
    pub da: Vec<OMau>,
    pub mat: Vec<OMau>,
    /// Lông mày, lông mi (hàng "Màu tóc" của phần Màu sắc cũng dùng bảng này).
    pub may: Vec<OMau>,
    pub moi: Vec<OMau>,
    pub mong: Vec<OMau>,
    pub nguc: Vec<OMau>,
    /// Hàng ô màu tóc ở thẻ Tóc.
    pub toc: Vec<OMau>,
    pub do_lot: Vec<OMau>,
}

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
