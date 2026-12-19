//! Interface công khai của `xuong-glb` — ĐỌC và GHI GLB 2.0 cho cả app.
//!
//! Dữ liệu ở hệ glTF (mét, y lên, mặt +z) nên crate này KHÔNG đổi trục.
//! - Ghi: [`BoDem`] gom mảng → bufferView (căn 4 byte) + accessor; [`BoDem::dong_goi`] ra byte GLB.
//! - Tách: [`tach`] GLB → [`GlbTho`] (JSON + BIN); [`GlbTho::dong_goi`] ghép lại.
//! - Đọc: [`doc`] / [`doc_tep`] → [`KetQuaDoc`] (NhanVat, hoạt ảnh, vật liệu, ảnh).
use std::path::Path;

pub use crate::loi::LoiGlb;
pub use serde_json::Value;
pub use xuong_kieu::kieu::{Anh, BoKhung, CheDoAlpha, Da, HoatAnh, MoTaVatLieu, NhanVat, Vec2, Vec3};

/// Số thành phần mỗi phần tử (trường `type` của accessor).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KieuPhan {
    Scalar,
    Vec2,
    Vec3,
    Vec4,
    Mat4,
}

/// Đích của bufferView (trường `target`): đỉnh = 34962 (ARRAY_BUFFER), chỉ số = 34963 (ELEMENT_ARRAY_BUFFER).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dich {
    Dinh,
    ChiSo,
}

/// Bộ gom dữ liệu nhị phân: mỗi lần `them_*` thêm MỘT bufferView (byteOffset chia hết cho 4) và (trừ ảnh)
/// MỘT accessor. Chỉ số trả về là chỉ số accessor (hoặc bufferView với ảnh), dùng thẳng trong JSON glTF.
#[derive(Clone, Debug, Default)]
pub struct BoDem {
    pub(crate) bin: Vec<u8>,
    pub(crate) views: Vec<Value>,
    pub(crate) acc: Vec<Value>,
}

impl BoDem {
    pub fn moi() -> Self {
        BoDem::default()
    }

    /// Thêm mảng f32 phẳng (dài = số phần tử × số thành phần). componentType 5126.
    /// Err khi: mảng rỗng (glTF cấm count 0), độ dài không chia hết số thành phần, NaN/inf.
    /// `min_max`: ghi min/max chính xác từng thành phần (bắt buộc với POSITION).
    /// `Dich::Dinh` cần cỡ phần tử chia hết cho 4 (luật căn của glTF); `Dich::ChiSo` cần SCALAR u8/u16/u32.
    /// Các `them_*` khác cùng luật này.
    pub fn them_f32(&mut self, du: &[f32], kieu: KieuPhan, dich: Option<Dich>, min_max: bool) -> Result<u32, LoiGlb> {
        crate::dem::them_f32(self, du, kieu, dich, min_max)
    }
    /// Thêm mảng u8 (5121), ví dụ JOINTS_0 khi < 256 xương.
    pub fn them_u8(&mut self, du: &[u8], kieu: KieuPhan, dich: Option<Dich>, min_max: bool) -> Result<u32, LoiGlb> {
        crate::dem::them_u8(self, du, kieu, dich, min_max)
    }
    /// Thêm mảng u16 (5123): chỉ số tam giác, JOINTS khi ≥ 256 xương.
    pub fn them_u16(&mut self, du: &[u16], kieu: KieuPhan, dich: Option<Dich>, min_max: bool) -> Result<u32, LoiGlb> {
        crate::dem::them_u16(self, du, kieu, dich, min_max)
    }
    /// Thêm mảng u32 (5125): chỉ số tam giác khi ≥ 65536 đỉnh, chỉ số thưa.
    pub fn them_u32(&mut self, du: &[u32], kieu: KieuPhan, dich: Option<Dich>, min_max: bool) -> Result<u32, LoiGlb> {
        crate::dem::them_u32(self, du, kieu, dich, min_max)
    }
    /// Thêm mảng i16 (5122, kiểu thành phần thứ 5): dữ liệu lượng tử hoá có dấu (pháp tuyến/tiếp tuyến nén).
    pub fn them_i16(&mut self, du: &[i16], kieu: KieuPhan, dich: Option<Dich>, min_max: bool) -> Result<u32, LoiGlb> {
        crate::dem::them_i16(self, du, kieu, dich, min_max)
    }
    /// Accessor THƯA VEC3 f32 (nút gạt): `so_phan_tu` phần tử, mặc định 0, ô `chi_so[k]` = `gia_tri[k]`.
    /// `chi_so` tăng dần ngặt, < `so_phan_tu`, cùng độ dài `gia_tri`; NaN/inf → Err.
    /// `min_max`: min/max tính trên mảng ĐẶC (kể cả các ô 0) — glTF bắt buộc cho POSITION của nút gạt.
    pub fn them_thua(&mut self, so_phan_tu: u32, chi_so: &[u32], gia_tri: &[Vec3], min_max: bool) -> Result<u32, LoiGlb> {
        crate::thua::them_thua(self, so_phan_tu, chi_so, gia_tri, min_max)
    }
    /// Thêm byte ảnh đã mã hoá (`mime` = "image/png" | "image/jpeg", phải khớp chữ ký đầu file).
    /// Trả chỉ số bufferView (người gọi tự ghi `images: [{bufferView, mimeType}]` vào JSON).
    pub fn them_anh(&mut self, byte: &[u8], mime: &str) -> Result<u32, LoiGlb> {
        crate::dem::them_anh(self, byte, mime)
    }
    /// Số accessor / bufferView đã thêm; cỡ BIN hiện tại (byte, bội 4).
    pub fn so_accessor(&self) -> usize {
        self.acc.len()
    }
    pub fn so_view(&self) -> usize {
        self.views.len()
    }
    pub fn co_bin(&self) -> usize {
        self.bin.len()
    }
    /// Đặt trước chỗ cho thêm `them` byte BIN (ước cỡ cả GLB + phần đầu/JSON): BIN không phải cấp phát lại khi lớn
    /// dần, và `dong_goi` dựng GLB ngay trên vùng nhớ này. Không đổi nội dung.
    pub fn du_tru(&mut self, them: usize) {
        self.bin.reserve(them);
    }
    /// Điền `accessors`/`bufferViews`/`buffers` vào `json` (đè nếu đã có, như Python) rồi ghi GLB.
    /// `json` phải là object. BIN rỗng → không ghi chunk BIN và không thêm các khoá trên.
    pub fn dong_goi(self, json: Value) -> Result<Vec<u8>, LoiGlb> {
        crate::dong_goi::dong_goi_bo_dem(self, json)
    }
}

/// GLB đã tách: JSON đã parse và chunk BIN (rỗng nếu file không có chunk BIN; giữ cả byte đệm 0 ở cuối).
#[derive(Clone, Debug, PartialEq)]
pub struct GlbTho {
    pub json: Value,
    pub bin: Vec<u8>,
}

impl GlbTho {
    /// Ghép lại thành GLB nguyên trạng (không sửa JSON): JSON đệm ' ', BIN đệm 0, căn 4.
    pub fn dong_goi(&self) -> Result<Vec<u8>, LoiGlb> {
        crate::dong_goi::ghi_glb(&self.json, &self.bin)
    }
}

/// Tách GLB: kiểm magic "glTF", phiên bản 2, độ dài header = cỡ thật, độ dài chunk căn 4 và nằm trong file,
/// chunk đầu là JSON (UTF-8 parse được), chunk thứ hai (nếu có) là BIN; chunk lạ phía sau bị bỏ qua.
pub fn tach(byte: &[u8]) -> Result<GlbTho, LoiGlb> {
    crate::tach::tach(byte)
}

/// Ghép GLB từ byte JSON thô (giữ nguyên thứ tự khoá/định dạng số) + BIN: tiện để đóng gói lại trùng byte.
pub fn dong_goi_byte(json: &[u8], bin: &[u8]) -> Result<Vec<u8>, LoiGlb> {
    crate::dong_goi::dong_goi_byte(json, bin)
}

/// = `dong_goi_byte(json, &byte[bin])` (trùng từng byte) nhưng dùng lại vùng nhớ của `byte`: chỉ dời BIN một lần
/// thay vì chép sang tệp mới. `bin` vượt `byte` → `DauVaoSai`.
pub fn dong_goi_lai(byte: Vec<u8>, json: &[u8], bin: std::ops::Range<usize>) -> Result<Vec<u8>, LoiGlb> {
    crate::dong_goi::dong_goi_lai(byte, json, bin)
}

/// Đọc accessor thưa VEC3 f32 số `accessor` của `glb` ra mảng đặc (ô không ghi = giá trị nền hoặc 0).
pub fn thua_thanh_dac(glb: &GlbTho, accessor: u32) -> Result<Vec<Vec3>, LoiGlb> {
    crate::thua::thua_thanh_dac(glb, accessor)
}

/// Kết quả đọc một GLB.
#[derive(Clone, Debug, Default)]
pub struct KetQuaDoc {
    pub nhan_vat: NhanVat,
    pub hoat_anh: Vec<HoatAnh>,
    pub vat_lieu: Vec<MoTaVatLieu>,
    pub anh: Vec<Anh>,
    /// Điều bị bỏ qua/sửa tạm khi đọc (skin thứ hai, joint ngoài skin, kênh lạ…), tiếng Việt.
    pub canh_bao: Vec<String>,
}

/// Đọc GLB (byte) → [`KetQuaDoc`]. Yêu cầu khi cài đặt (XUAT-8.1/8.2):
/// - Mọi bộ JOINTS_n/WEIGHTS_n với n BẤT KỲ, gộp thành `Da` CSR không giới hạn số xương mỗi đỉnh (bỏ ô w = 0,
///   chuẩn hoá Σw = 1); khung xương từ skin, xếp CHA TRƯỚC CON.
/// - Nút gạt (morph target) dạng THƯA và ĐẶC đều đọc ra `Hinh` thưa (chỉ giữ đỉnh có delta ≠ 0);
///   tên lấy từ `extras.targetNames`.
/// - Hoạt ảnh → `HoatAnh` (lấy mẫu đều, giá trị TRS tuyệt đối cục bộ, kênh weights → `hinh`).
/// - Nhiều primitive → gộp đỉnh/tam vào một `NhanVat`, mỗi primitive một `NhomLuoi` trong `NhanVat::nhom`;
///   UV0, vật liệu PBR và ảnh nhúng → `uv`, `vat_lieu`, `anh`.
pub fn doc(byte: &[u8]) -> Result<KetQuaDoc, LoiGlb> {
    crate::doc::doc(byte)
}

/// Như [`doc`] nhưng đọc từ tệp; `NhanVat::ten` = tên tệp không đuôi.
pub fn doc_tep(duong: &Path) -> Result<KetQuaDoc, LoiGlb> {
    crate::doc::doc_tep(duong)
}

/// Một primitive TRIANGLES của GLB, đã đưa về hệ thế giới (XUAT-8.2; miền VẢI dựng `Manh` từ đây, không đọc lại file).
#[derive(Clone, Debug, Default)]
pub struct ManhDoc {
    /// `"<tên nút>|<tên vật liệu>"`; nút/vật liệu không tên → rỗng. Nếu tên nút ĐÃ chứa `|` (kho `quan_ao/` đặt tên nút
    /// dạng `đối_tượng|vật_liệu`, chính là khoá `manh` của `_ket_qua.json`) thì giữ nguyên tên nút.
    pub ten: String,
    /// Chỉ số nút / mesh / primitive trong glTF (để truy nguyên).
    pub nut: u32,
    pub luoi: u32,
    pub primitive: u32,
    /// Đỉnh đã nhân ma trận thế giới của nút (lưới có skin: theo glTF bỏ qua biến đổi nút, giữ nguyên).
    pub dinh: Vec<Vec3>,
    /// Chỉ số CỤC BỘ của mảnh; không gộp, không bỏ tam giác (kể cả suy biến). Định thức nút < 0 → đã đảo quấn.
    pub tam: Vec<[u32; 3]>,
    /// TEXCOORD_0 mỗi đỉnh, hệ glTF (v xuống); rỗng = không có.
    pub uv: Vec<Vec2>,
    /// Chỉ số vào `BoDoc::vat_lieu` (= `materials[]` glTF); None = vật liệu mặc định.
    pub vat_lieu: Option<u32>,
    /// Da CSR của mảnh nếu primitive có skin; chỉ số xương trỏ vào `BoDoc::khung` (skin đầu tiên).
    pub da: Option<Da>,
}

/// GLB đọc theo từng mảnh (không gộp): đủ để dựng `BoDo` của `xuong-vai`.
#[derive(Clone, Debug, Default)]
pub struct BoDoc {
    /// Thứ tự: duyệt scene ổn định (cha trước con, theo thứ tự mảng), primitive theo thứ tự trong mesh.
    pub manh: Vec<ManhDoc>,
    pub vat_lieu: Vec<MoTaVatLieu>,
    pub anh: Vec<Anh>,
    /// Khung xương skin đầu tiên (rỗng nếu file không skin).
    pub khung: BoKhung,
    pub canh_bao: Vec<String>,
}

/// Đọc GLB (byte) thành các mảnh + vật liệu + ảnh. Cùng byte → cùng kết quả từng bit.
pub fn doc_bo(byte: &[u8]) -> Result<BoDoc, LoiGlb> {
    crate::doc::doc_bo(byte)
}

/// Chỉ danh sách mảnh (tiện cho kiểm số mảnh/tam giác).
pub fn doc_manh(byte: &[u8]) -> Result<Vec<ManhDoc>, LoiGlb> {
    crate::doc::doc_bo(byte).map(|b| b.manh)
}

/// Như [`doc_bo`] nhưng từ tệp; lỗi nêu đường dẫn.
pub fn doc_bo_tep(duong: &Path) -> Result<BoDoc, LoiGlb> {
    let byte = std::fs::read(duong).map_err(|e| LoiGlb::Doc(format!("không mở được {}: {e}", duong.display())))?;
    crate::doc::doc_bo(&byte).map_err(|e| LoiGlb::Doc(format!("{}: {e}", duong.display())))
}
