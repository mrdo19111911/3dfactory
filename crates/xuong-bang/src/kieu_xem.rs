//! Dữ liệu CHỈ ĐỌC của từng bảng (`Xem*`). Phần của `kieu.rs` (được `pub use` ở đó) — tách riêng chỉ để file ngắn.
//! Mọi kiểu: `Clone, Debug, PartialEq, Default`. Tên xương/thanh/món là khoá ổn định (lệnh dùng tên, không dùng chỉ số).
use crate::kieu::{AnhRgba8, CachGanDa, DuAnTomTat, NguongTach, Quat, TangId};
use crate::ngoai_hinh::{BangMau, NgoaiHinh};
use crate::tham_so::ThamSoXem;
use std::sync::Arc;

/// Bảng Thông tin: tên tệp, trạng thái, các con số của nhân vật đang xem.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemThongTin {
    pub tep: String,
    pub trang_thai: String,
    pub so_dinh: usize,
    pub so_tam: usize,
    pub so_xuong: usize,
    pub so_nut_gat: usize,
    pub so_hoat_anh: usize,
    pub xuong_moi_dinh: usize,
    pub ms_gan_da: f32,
    /// Số bước còn hoàn tác được (nút "Hoàn tác" mờ khi 0).
    pub so_buoc_lui: usize,
    /// Số bước còn làm lại được (nút "Làm lại" mờ khi 0).
    pub so_buoc_toi: usize,
}

/// Trạng thái phép Tách tam giác cho nút + popup "Tách tam giác" của dải Góc nhìn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TachXem {
    /// Ngưỡng đang áp trong dự án (`DuAn::tach`); None = chưa tách.
    pub ap: Option<NguongTach>,
    /// Số tam giác vượt cả hai ngưỡng NHÁP trên lưới gốc; None = không xem trước (popup đóng, hoặc nháp trùng `ap`).
    pub so_vuot: Option<usize>,
    /// Số tam giác (trước, sau) của các lưới đang tách; (0, 0) khi chưa tách / chưa lập xong.
    pub so_tam: (usize, usize),
    /// Có lưới dừng ở trần số tam giác (còn tam giác vượt ngưỡng chưa tách được).
    pub cham_tran: bool,
}

/// Bảng Góc nhìn: các ô bật tắt, phép Tách và gói đèn đang ở trạng thái nào.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemGocNhin {
    pub khung_day: bool,
    pub hien_xuong: bool,
    /// Chế độ Lệch pháp tuyến: None = tắt; Some = đang bật, kèm màu các bậc của thang (chú giải, xanh → đỏ).
    pub lech_phap_tuyen: Option<&'static [[u8; 3]]>,
    /// Phép Tách tam giác: ngưỡng đang áp, số tam giác sẽ tách (khi xem trước), số tam giác trước / sau.
    pub tach: TachXem,
    /// Mã gói đèn đang dùng (app mặc định `deu`).
    pub anh_sang: String,
    /// Các gói đèn (mã, tên trên hộp chọn), theo thứ tự hiện.
    pub ds_anh_sang: Vec<(String, String)>,
    /// Tham số của gói đèn đang chọn (rỗng = gói không khai).
    pub tham_so: Vec<ThamSoXem>,
}

/// Bảng Cài đặt & xuất: hai cài đặt tầng của dự án đang có (cách gắn da, mô phỏng vải). Bảng chỉ ĐỌC; đổi bằng
/// `Lenh::DatCachGanDa` / `Lenh::BatMoPhongVai`. (Cố ý KHÔNG nhét vào `XemGocNhin`: test kiểm dựng literal đủ trường.)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemCaiDat {
    pub cach_gan: CachGanDa,
    pub mo_phong_vai: bool,
}

/// Một nút gạt (shape key) của lưới đang xem.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NutGatXem {
    pub ten: String,
    /// Giá trị đang hiện trên màn hình (theo hoạt ảnh hoặc tay).
    pub gia_tri: f32,
    /// Giá trị chỉnh tay; `None` = theo hoạt ảnh.
    pub tay: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemNutGat {
    pub nut: Vec<NutGatXem>,
}

/// Một xương trên cây (danh sách cha trước con).
#[derive(Clone, Debug, PartialEq)]
pub struct XuongXem {
    pub ten: String,
    pub cha: Option<usize>,
    /// Xoay tay hiện tại (đơn vị = chưa xoay).
    pub xoay_tay: Quat,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemCayXuong {
    pub xuong: Vec<XuongXem>,
    /// Chỉ số xương đang chọn trong `xuong`.
    pub chon: Option<usize>,
}

/// Một thanh trượt (thân hoặc mặt).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThanhXem {
    pub ten: String,
    /// Nhóm (thân) hoặc vùng (mặt), để gom thành mục gập mở.
    pub nhom: String,
    pub min: f32,
    pub max: f32,
    pub mac_dinh: f32,
    pub gia_tri: f32,
}

/// Bảng tạo thân: mọi thanh thân (lệnh phát với `TangId::Than`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemTaoThan {
    pub thanh: Vec<ThanhXem>,
    /// Cỡ người (1 = gốc).
    pub co_nguoi: f32,
    /// Chiều cao lưới nghỉ ở cỡ gốc (m); 0 = chưa biết (không hiện thanh Chiều cao).
    pub cao_goc_m: f32,
    pub ngoai_hinh: NgoaiHinh,
    /// Tám bảng ô màu (phần Màu sắc, màu tóc, đồ lót). App gán bản chụp từ gói `mau/<mã>` mỗi khung (`Arc`: gán rẻ).
    pub bang_mau: Arc<BangMau>,
    /// Nhân vật đang xem là lưới tĩnh (kết quả công cụ / tệp GLB): `Some` ⇒ thay "Không có thanh nào." bằng lời giải thích.
    pub luoi_tinh: Option<LuoiTinhXem>,
}

/// Bảng Dáng người khi nguồn là lưới tĩnh (`GIAO_DIEN_THAY_NHAN_VAT.md` T-2, T-4).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LuoiTinhXem {
    /// Còn nhân vật cũ (trước lần thay) ⇒ nút "Quay lại nhân vật cũ".
    pub co_nhan_vat_cu: bool,
    /// Nút "Sinh lại xương": `None` = không hiện (đã có xương); `Some(true)` = bấm được; `Some(false)` = mờ (không có nhân vật gốc).
    pub sinh_xuong: Option<bool>,
}

/// Bảng tạo mặt (lệnh phát với `TangId::Mat`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemTaoMat {
    /// 52 núm ARKit (nhóm = "ARKit"), min 0, max 1.
    pub num: Vec<ThanhXem>,
    /// Thanh hình mặt, nhóm = vùng (mắt, mũi, miệng…).
    pub hinh: Vec<ThanhXem>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KieuTocXem {
    pub id: String,
    pub ten: String,
    pub anh_nho: Option<AnhRgba8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemChonToc {
    pub kieu: Vec<KieuTocXem>,
    pub dang_chon: Option<String>,
    /// Tham số của kiểu tóc đang đội (rỗng = gói không khai).
    pub tham_so: Vec<ThamSoXem>,
    /// Thanh "Chân tóc": tóc nâng thêm bao nhiêu mm (`DuAn::toc_nang_mm`).
    pub nang_mm: f32,
}

/// Một món đồ. `lop` là tên lớp (trong/ngoài/giày/phụ kiện…) — chuỗi để không phụ thuộc miền VAI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonDoXem {
    pub id: String,
    pub ten: String,
    pub lop: String,
    pub dang_mac: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemChonDo {
    pub mon: Vec<MonDoXem>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipXem {
    pub ten: String,
    /// Độ dài (giây).
    pub dai: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemChuyenDong {
    pub clip: Vec<ClipXem>,
    pub dang_chon: Option<String>,
    pub giay: f32,
    pub dang_phat: bool,
    pub toc_do: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemDongThoiGian {
    /// Độ dài clip đang chọn (giây); 0 = không có clip.
    pub dai: f32,
    pub giay: f32,
    pub fps: f32,
    pub dang_phat: bool,
    /// Thời điểm các khung khoá (giây).
    pub khoa: Vec<f32>,
    /// Vùng lặp (đầu, cuối) giây.
    pub lap: Option<(f32, f32)>,
}

/// Một mẫu trong thư viện. `loai` = "than" | "mat" | "toc" | "do" | "dong".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MauXem {
    pub id: String,
    pub ten: String,
    pub loai: String,
    pub anh_nho: Option<AnhRgba8>,
    pub noi_dung: DuAnTomTat,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemThuVien {
    pub mau: Vec<MauXem>,
    /// Dự án hiện tại (để bảng dựng `ApMau { cu }` đúng các phần mẫu thay).
    pub hien_tai: DuAnTomTat,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DongLoi {
    /// Tầng gây lỗi (`None` = lỗi chung: tệp, nạp…).
    pub tang: Option<TangId>,
    pub noi_dung: String,
    /// Số lần lỗi này lặp lại.
    pub lan: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemBaoLoi {
    pub loi: Vec<DongLoi>,
}

/// Dải trên + thẻ Biểu cảm: trạng thái app bằng lời thường (app điền mỗi khung).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemDeDung {
    /// Việc đang làm ("Đang mặc áo… 12 s") hoặc "Sẵn sàng".
    pub trang_thai: String,
    pub dang_tinh: bool,
    /// Lỗi mới nhất bằng lời thường (`None` = không có).
    pub loi_moi: Option<String>,
    pub chop_mat: bool,
    pub nhin_theo: bool,
    /// Thẻ Chuyển động: ô "Tóc đung đưa".
    pub toc_dung_dua: bool,
    /// Thẻ Chuyển động: ô "Áo đung đưa".
    pub ao_dung_dua: bool,
    /// Lý do chưa bật được áo đung đưa ("đang chuẩn bị…", "chưa mặc áo"…); `Some` → ô mờ (trừ khi đang bật).
    pub ao_cho: Option<String>,
}

/// Bố cục chung: dữ liệu của MỌI bảng con.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemBoCuc {
    pub de_dung: XemDeDung,
    pub thong_tin: XemThongTin,
    pub goc_nhin: XemGocNhin,
    pub cai_dat: XemCaiDat,
    pub nut_gat: XemNutGat,
    pub cay_xuong: XemCayXuong,
    pub tao_than: XemTaoThan,
    pub tao_mat: XemTaoMat,
    pub chon_toc: XemChonToc,
    pub chon_do: XemChonDo,
    /// Đồ lót mặc sẵn (khối trong thẻ Quần áo).
    pub do_lot: crate::do_lot::DoLot,
    pub chuyen_dong: XemChuyenDong,
    pub dong_thoi_gian: XemDongThoiGian,
    pub thu_vien: XemThuVien,
    pub bao_loi: XemBaoLoi,
    /// Thẻ Công cụ (plugin).
    pub cong_cu: crate::cong_cu::XemCongCu,
}
