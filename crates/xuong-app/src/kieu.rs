//! Interface công khai của `xuong-app` (GD-1.0): dự án (`DuAn`), kết quả một tầng (`KetQuaTang`), lỗi (`LoiApp`),
//! trait một tầng tính được (`MayTang`). Lệnh + tầng + kiểu xem dùng lại từ `xuong-bang::kieu`.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub use crate::cai_dat::CaiDatTang;
pub use crate::ngoai_hinh::NgoaiHinh;
pub use xuong_bang::kieu::DoLot;
pub use xuong_bang::kieu::{CachGanDa, DuAnTomTat, GocNhin, Lenh, LenhXem, NguongTach, TangId, XemBoCuc};
pub use xuong_kieu::kieu::Quat;
pub use xuong_ve::kieu::{Doan, LuoiVe};

/// Phiên bản định dạng dự án hiện tại (GD-4.2 nâng tệp cũ lên bản này).
pub const PHIEN_BAN_DU_AN: u32 = 1;

/// Toàn bộ THAM SỐ của một nhân vật — KHÔNG chứa lưới (lưới tính lại từ tham số qua các tầng).
/// So bằng nhau được (`PartialEq`) để test hoàn tác. Lưu ra `.xuong.json` bằng serde (GD-4.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DuAn {
    pub phien_ban: u32,
    /// Thanh thân: tên → giá trị (thanh không có = mặc định của thanh).
    pub than: BTreeMap<String, f32>,
    /// Núm ARKit + thanh hình mặt: tên → giá trị.
    pub mat: BTreeMap<String, f32>,
    /// Id kiểu tóc (`None` = không tóc).
    pub toc: Option<String>,
    /// Id các món đồ đang mặc. (File miền gọi là `do`; `do` là từ khoá Rust nên đổi tên.)
    pub do_mac: BTreeSet<String>,
    /// Clip chuyển động đang chọn (`None` = tư thế nghỉ).
    pub clip: Option<String>,
    pub giay: f32,
    /// Xoay tay thêm cho từng xương (theo tên), quaternion (x, y, z, w).
    pub xoay_tay: BTreeMap<String, Quat>,
    /// Nút gạt chỉnh tay: tên → giá trị.
    pub nut_gat_tay: BTreeMap<String, f32>,
    /// Máy quay đã lưu: [tâm x, y, z, góc ngang, góc dọc, khoảng cách].
    pub may_quay: Option<[f32; 6]>,
    /// Cài đặt theo tầng (cách gắn da, mô phỏng vải). Tệp cũ không có = mặc định.
    #[serde(default)]
    pub cai_dat: CaiDatTang,
    /// Cỡ người: phóng đều cả người lúc xem và lúc xuất (1 = gốc). Tệp cũ không có = 1.
    #[serde(default = "mot")]
    pub co_nguoi: f32,
    /// Màu và mức đậm nhạt các phần. Tệp cũ không có = mặc định.
    #[serde(default, with = "crate::ngoai_hinh::NgoaiHinhTep")]
    pub ngoai_hinh: NgoaiHinh,
    /// Đồ lót mặc sẵn (bật + màu vải). Tệp cũ không có = bật, màu mặc định.
    #[serde(default, with = "crate::do_lot_tep::DoLotTep")]
    pub do_lot: DoLot,
    /// Giá trị chỉnh tham số gói: khoá "<loai>/<ma_goi>/<khoa>" (loai = "toc" | "anh_sang") → số. Rỗng thì không ghi ra tệp.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tham_so: BTreeMap<String, f32>,
    /// Phép Tách tam giác của dự án (hai ngưỡng đã bấm "Tách"); None = chưa tách, khi đó KHÔNG ghi khoá `tach` ra tệp.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "crate::tach_tep")]
    pub tach: Option<NguongTach>,
    /// Thanh "Chân tóc": tịnh tiến cả tóc bao nhiêu mm dọc trục lên của xương đầu (C-1). 0 thì KHÔNG ghi khoá ra tệp;
    /// tệp cũ không có = 0.
    #[serde(default, skip_serializing_if = "la_khong")]
    pub toc_nang_mm: f32,
    /// Mức "Chân tóc" đã nhớ của các kiểu tóc KHÁC kiểu đang đội (id kiểu → mm, khác 0). Kiểu đang đội giữ mức ở
    /// `toc_nang_mm`. Rỗng thì KHÔNG ghi khoá ra tệp; tệp cũ không có = rỗng (xem `toc_theo_kieu`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub toc_nang_nho: BTreeMap<String, f32>,
}

fn mot() -> f32 {
    1.0
}

fn la_khong(v: &f32) -> bool {
    *v == 0.0
}

impl Default for DuAn {
    fn default() -> Self {
        DuAn {
            phien_ban: PHIEN_BAN_DU_AN,
            than: BTreeMap::new(),
            mat: BTreeMap::new(),
            toc: None,
            do_mac: BTreeSet::new(),
            clip: None,
            giay: 0.0,
            xoay_tay: BTreeMap::new(),
            nut_gat_tay: BTreeMap::new(),
            may_quay: None,
            cai_dat: CaiDatTang::default(),
            co_nguoi: 1.0,
            ngoai_hinh: NgoaiHinh::default(),
            do_lot: DoLot::default(),
            tham_so: BTreeMap::new(),
            tach: None,
            toc_nang_mm: 0.0,
            toc_nang_nho: BTreeMap::new(),
        }
    }
}

/// Kết quả MỘT tầng. Tối giản ở GD-1.0 (lưới để vẽ + đoạn xương + ghi chú); GD-7.x sẽ thêm ô riêng của từng
/// tầng (NhanVat, BoKhung, Da, TuThe…) — chỉ thêm ô, không đổi ô có sẵn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaTang {
    pub tang: Option<TangId>,
    /// Thế hệ dự án lúc tính (tăng mỗi lần dự án đổi); kết quả thế hệ cũ bị bỏ (GD-2.2).
    pub the_he: u64,
    /// Lưới để vẽ.
    pub luoi: Vec<LuoiVe>,
    /// Đoạn thẳng vẽ đè (xương…).
    pub doan: Vec<Doan>,
    pub ghi_chu: Vec<String>,
    /// Tên xương của từng đoạn trong `doan` (cùng thứ tự; GD-7.2 chọn xương bằng chuột). Rỗng/thiếu = đoạn không
    /// chọn được.
    pub ten_doan: Vec<String>,
    /// Dữ liệu riêng của tầng thật (GD-7.x: nhân vật, bộ gắn da, tư thế…); tầng giả để trống.
    pub du_lieu: crate::kieu_ghep::DuLieuTang,
}

/// Lỗi của app. Hiện bằng tiếng Việt trên bảng lỗi.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiApp {
    /// Phần chưa làm (thân giả); mang mã mục sẽ làm.
    ChuaCo(&'static str),
    /// Lỗi đọc/ghi tệp.
    Tep { duong: String, noi_dung: String },
    /// Tệp đọc được nhưng sai định dạng / thiếu khoá / phiên bản lạ.
    DinhDang(String),
    /// Tầng tính trả lỗi.
    Tang { tang: TangId, noi_dung: String },
    /// Tầng panic (bắt bằng catch_unwind, GD-6.1).
    Panic { tang: TangId, noi_dung: String },
    /// Bị huỷ vì đã có thế hệ mới hơn.
    Huy,
}

impl fmt::Display for LoiApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiApp::ChuaCo(muc) => write!(f, "chưa có (mục {muc})"),
            LoiApp::Tep { duong, noi_dung } => write!(f, "lỗi tệp {duong}: {noi_dung}"),
            LoiApp::DinhDang(s) => write!(f, "sai định dạng: {s}"),
            LoiApp::Tang { tang, noi_dung } => write!(f, "tầng {tang:?} lỗi: {noi_dung}"),
            LoiApp::Panic { tang, noi_dung } => write!(f, "tầng {tang:?} bị sập (panic): {noi_dung}"),
            LoiApp::Huy => write!(f, "đã huỷ vì có thay đổi mới hơn"),
        }
    }
}

impl std::error::Error for LoiApp {}

/// Một tầng tính được. `vao` = kết quả các tầng nó phụ thuộc (theo thứ tự trong `tang::truoc(tang)`).
/// `Send` để chạy ở luồng nền (GD-2.2).
pub trait MayTang: Send {
    fn tang(&self) -> TangId;
    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp>;
}
