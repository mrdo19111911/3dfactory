//! Interface GHÉP MIỀN (GD-7.1, 7.3–7.6): dữ liệu riêng mỗi tầng truyền qua `KetQuaTang::du_lieu`, nguồn của từng
//! miền (`NguonGhep`) (cài đặt tầng: xem dưới).
//!
//! Trait thật đã có (dùng thẳng): `MayHinhNguoi` (lõi; NGUON cài `xuong_nguon::kieu::MayHinh`), `GanDa` (lõi; DA cài
//! `GanLbs/GanDqs/GanCor`), `BoSinhDongTac` (DONG), `BoXuat` (XUAT). Trait ĐỊNH Ở ĐÂY vì miền chưa xuất interface
//! cho app: `KhoToc` (TOC chưa có danh mục kiểu tóc + lưới tóc theo id), `KhoVai` (VAI có `KhoDo` nhưng VAI-3.5
//! còn trượt, chưa có hàm "mặc lên thân → lưới"), `KhoClip` (danh mục clip theo tên). Bản giả: `gia_ghep.rs`.
//!
//! Cài đặt tầng (cách gắn da, mô phỏng vải) KHÔNG nằm ở đây: `DuAn::cai_dat` (`cai_dat.rs`) + `Lenh::DatCachGanDa` /
//! `Lenh::BatMoPhongVai`.
use crate::ghep::mat_mi::PhanMat;
use crate::kieu::{CachGanDa, DuAn, LuoiVe};
use std::fmt;
use std::sync::Arc;
use xuong_bang::kieu::{ClipXem, KieuTocXem, MonDoXem};
use xuong_vai::kieu::BoDo;
use xuong_kieu::kieu::{ChuyenDong, Da, GanDa, Mat4, MayHinhNguoi, NhanVat, TuThe, TuyChonDung, Vec3};

pub use xuong_da::kieu::CachGan;

/// Cách gắn da của dự án (đổi từ `CachGanDa` của bảng sang `CachGan` của DA).
pub fn cach_gan_cua(d: &DuAn) -> CachGan {
    sang_cach_gan(d.cai_dat.cach_gan)
}

/// `CachGanDa` (bảng) → `CachGan` (DA).
pub fn sang_cach_gan(c: CachGanDa) -> CachGan {
    match c {
        CachGanDa::Lbs => CachGan::Lbs,
        CachGanDa::Dqs => CachGan::Dqs,
        CachGanDa::Cor => CachGan::Cor,
    }
}

/// Mô phỏng vải có bật không.
pub fn mo_phong_cua(d: &DuAn) -> bool {
    d.cai_dat.mo_phong_vai
}

/// Bộ gắn da ĐÃ chuẩn bị (tầng Da), dùng chung (chỉ đọc) với tầng GanDa.
#[derive(Clone)]
pub struct GanDaChung {
    pub cach: CachGan,
    pub bo: Arc<dyn GanDa + Send + Sync>,
}

impl PartialEq for GanDaChung {
    fn eq(&self, o: &Self) -> bool {
        self.cach == o.cach && Arc::ptr_eq(&self.bo, &o.bo)
    }
}

impl fmt::Debug for GanDaChung {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GanDaChung({:?})", self.cach)
    }
}

/// Dữ liệu riêng của từng tầng (ô nào tầng nào ghi — ghi ở cột phải). `Arc` để chép kết quả qua kênh/kho rẻ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuLieuTang {
    /// Than: lưới nghỉ sau thanh thân (hệ glTF, m).
    pub dinh_nghi: Option<Arc<Vec<Vec3>>>,
    /// Xuong: nhân vật đủ khung + da + nút gạt (`MayHinhNguoi::dung_nhan_vat`). Da chuyển tiếp nguyên Arc.
    pub nhan_vat: Option<Arc<NhanVat>>,
    /// Da: bộ gắn da đã `chuan_bi`.
    pub gan_da: Option<GanDaChung>,
    /// Mat: trọng số nút gạt theo TÊN (núm ARKit + thanh hình mặt + nút gạt chỉnh tay), đã sắp theo tên.
    pub hinh_ten: Option<Arc<Vec<(String, f32)>>>,
    /// Dong: tư thế (TRS cục bộ + nút gạt theo clip) đã cộng xoay tay.
    pub tu_the: Option<Arc<TuThe>>,
    /// Dong: ma trận da của `tu_the` (`dong_hoc::ma_tran_da`).
    pub ma_tran_da: Option<Arc<Vec<Mat4>>>,
    /// Dong: chuyển động của clip đang chọn (cho nút xuất).
    pub chuyen_dong: Option<Arc<ChuyenDong>>,
    /// GanDa: đỉnh thân đã gắn da (để đo/xuất).
    pub dinh_gan: Option<Arc<Vec<Vec3>>>,
    /// GanDa: cách chia bộ phận đã dùng (lưới i = `BO_PHAN[i]`); `None` = một lưới thân.
    pub phan_mat: Option<Arc<PhanMat>>,
    /// Toc/Vai: da (theo khung thân) của từng lưới, cùng chỉ số với `KetQuaTang::luoi` (`None` = lưới không có da).
    /// Dùng để tạo dáng theo Dong (`ung_dung_theo.rs`) và xuất kèm (`ghep/xuat_gop.rs`).
    pub da_luoi: Option<Arc<Vec<Option<Da>>>>,
    /// Toc: (lưới tóc THÔ của kiểu đang chọn, nhân vật đã dùng) để app dựng tóc đung đưa (`ung_dung_toc_song.rs`).
    /// Kho không cấp lưới thô (kho giả) → `None` → tóc cứng theo Head.
    pub toc_tho: Option<(Arc<xuong_toc::kieu::LuoiToc>, Arc<NhanVat>)>,
    /// Vai: (bộ đồ ĐÃ mặc nghỉ mỗi lưới — cùng chỉ số `luoi`, `None` = kho không cấp —, thân nghỉ, nhân vật) để app
    /// dựng áo đung đưa (`ung_dung_ao_song.rs`). Kho giả → `None`.
    pub ao_bo: Option<(Arc<Vec<Option<Arc<BoDo>>>>, Arc<Vec<Vec3>>, Arc<NhanVat>)>,
}

/// Kho kiểu tóc (TOC). TẦNG GIẢ cho tới khi TOC xuất danh mục + lưới theo id.
pub trait KhoToc: Send {
    fn danh_muc(&self) -> Vec<KieuTocXem>;
    /// Lưới tóc kiểu `id` đặt lên nhân vật `nv` (tư thế nghỉ). id lạ → Err.
    fn dung(&mut self, id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String>;
    /// Lưới tóc thô (chưa căn) của kiểu `id` sau `dung`, nếu kho có (để dựng tóc đung đưa). Mặc định không.
    fn tho(&self, _id: &str) -> Option<Arc<xuong_toc::kieu::LuoiToc>> {
        None
    }
}

/// Kho quần áo (VAI). TẦNG GIẢ cho tới khi VAI có "mặc món lên thân → lưới" (VAI-3.5).
pub trait KhoVai: Send {
    fn danh_muc(&self) -> Vec<MonDoXem>;
    /// Lưới món `id` mặc lên thân `dinh_than` (cùng tam giác với `nv`); `mo_phong` = bật bước mô phỏng.
    fn mac(&mut self, id: &str, nv: &NhanVat, dinh_than: &[Vec3], mo_phong: bool) -> Result<LuoiVe, String>;
    /// Da (theo khung thân) của lưới `mac(id, ..)` gần nhất, nếu kho có sẵn (miền cấp). `None` → app tự chuyển.
    fn da(&self, _id: &str) -> Option<Da> {
        None
    }
    /// Bộ đồ đã mặc nghỉ (`mac_nghi_co_da`, thứ tự mảnh = thứ tự đỉnh lưới) của `mac(id, ..)` gần nhất. Mặc định không.
    fn bo_da_mac(&self, _id: &str) -> Option<Arc<BoDo>> {
        None
    }
}

/// Kho clip chuyển động theo tên. Tầng Dong tự lấy mẫu bằng `xuong_kieu::lay_mau_nghi` (DONG lấy mẫu chuẩn).
pub trait KhoClip: Send {
    fn danh_muc(&self) -> Vec<ClipXem>;
    /// Chuyển động của clip `ten` trên khung của `nv` (kho được giữ bộ nhớ đệm). Thiếu xương / tên lạ → Err.
    fn chuyen_dong(&mut self, ten: &str, nv: &NhanVat) -> Result<Arc<ChuyenDong>, String>;
}

/// Mọi nguồn miền cho một app. `ghep::danh_muc` đọc danh mục, `ghep::tat_ca_voi` dựng các tầng.
pub struct NguonGhep {
    /// Mô tả nguồn (hiện trên bảng thông tin).
    pub mo_ta: String,
    pub may_nguoi: Box<dyn MayHinhNguoi + Send>,
    pub tuy_chon: TuyChonDung,
    pub toc: Box<dyn KhoToc>,
    pub vai: Box<dyn KhoVai>,
    pub clip: Box<dyn KhoClip>,
    /// Chia bộ phận + lông mi, lông mày của nhân vật nguồn (`None` = thân vẽ một lưới).
    pub phan_mat: Option<Arc<PhanMat>>,
}
