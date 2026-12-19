//! Kiểu dữ liệu chung của cửa sổ xem. Hệ trục như glTF: mét, y lên, mặt quay về +z.
//! Mọi module khác chỉ nói chuyện với nhau qua các kiểu ở đây.
//!
//! Kiểu TRÙNG NGHĨA với lõi lấy thẳng từ `xuong-kieu` (KIEN_TRUC §6) và `pub use` lại để đường dẫn cũ
//! `xuong_xem::kieu::{Trs, Da, Hinh, KenhXuong, HoatAnh, TuThe}` vẫn dùng được.
//! `Xuong`, `NhanVat` GIỮ RIÊNG: lõi cất tư thế nghỉ dạng ma trận thế giới (`Mat4`, cột Y = đầu→đuôi) trong
//! `BoKhung`, còn xem cất TRS cục bộ y nguyên nút glTF + `nghich_gan` từng xương và kèm `hoat_anh` —
//! đổi sang lõi phải tách ma trận ngược lại thành TRS (lệch số, mất dữ liệu nút glTF có trượt).

use glam::{Mat4, Vec3};

pub use xuong_kieu::kieu::{Da, Hinh, HoatAnh, KenhXuong, Trs, TuThe};

/// Một xương. Danh sách xương luôn xếp CHA TRƯỚC CON (cha < chỉ số của chính nó).
#[derive(Clone, Debug)]
pub struct Xuong {
    pub ten: String,
    pub cha: Option<usize>,
    /// Tư thế nghỉ cục bộ.
    pub nghi: Trs,
    /// Nghịch đảo ma trận thế giới lúc gắn da (inverseBindMatrix của glTF).
    pub nghich_gan: Mat4,
}

/// Mọi thứ đọc được từ một file.
#[derive(Clone, Debug, Default)]
pub struct NhanVat {
    pub ten: String,
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub xuong: Vec<Xuong>,
    /// None = lưới không có xương. Da CSR không giới hạn số xương mỗi đỉnh (không cắt k).
    pub da: Option<Da>,
    pub hinh: Vec<Hinh>,
    pub hoat_anh: Vec<HoatAnh>,
}

impl NhanVat {
    pub fn tu_the_nghi(&self) -> TuThe {
        TuThe { cuc_bo: self.xuong.iter().map(|x| x.nghi).collect(), hinh: vec![0.0; self.hinh.len()] }
    }
}

/// Lưới sau khi gắn da, sẵn sàng để vẽ.
#[derive(Clone, Debug, Default)]
pub struct LuoiRa {
    pub dinh: Vec<Vec3>,
    pub phap: Vec<Vec3>,
}

/// Lệnh đặt máy quay do bảng điều khiển phát ra (không ở lõi — KIEN_TRUC §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LenhCam {
    Truoc,
    Ben,
    Sau,
    VuaKhung,
    /// Chính diện, đầu chiếm ~70 % khung (`MayQuay::can_mat`).
    CanMat,
}

/// Một đoạn thẳng vẽ đè lên cảnh (xương, trục…): đầu, cuối, màu RGB 0..1.
pub type Doan = (Vec3, Vec3, [f32; 3]);

/// Thứ ứng dụng đưa cho bộ vẽ mỗi khung hình.
pub struct KhungHinh<'a> {
    pub dinh: &'a [Vec3],
    pub phap: &'a [Vec3],
    pub tam: &'a [[u32; 3]],
    /// Tăng mỗi khi `tam` hoặc số đỉnh đổi (nạp file mới) → bộ vẽ dựng lại bộ đệm chỉ số.
    pub the_he: u64,
    pub doan: &'a [Doan],
    pub khung_day: bool,
    /// Hộp bao (nhỏ nhất, lớn nhất) của lưới ở tư thế nghỉ, để đặt máy quay và sàn.
    pub hop: (Vec3, Vec3),
    pub lenh_cam: Option<LenhCam>,
}

/// Ứng dụng nhìn từ phía bộ vẽ (`ve::chay`). Bộ vẽ gọi `giao_dien` rồi `khung` mỗi khung hình.
pub trait UngDung {
    /// Vẽ bảng điều khiển egui. Trả true nếu con trỏ đang ở trên bảng (bộ vẽ sẽ không xoay máy quay).
    fn giao_dien(&mut self, ctx: &egui::Context);
    /// Tiến thời gian `dt` giây và trả lưới cần vẽ.
    fn khung(&mut self, dt: f32) -> KhungHinh<'_>;
    fn tieu_de(&self) -> String;
}
