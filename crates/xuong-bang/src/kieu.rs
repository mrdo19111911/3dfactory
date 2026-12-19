//! Interface công khai của `xuong-bang` (GD-1.0): lệnh bảng phát ra, trait `Bang`, và dữ liệu CHỈ ĐỌC (`Xem*`)
//! của từng bảng. Bảng không sửa trạng thái nào: chỉ đọc `Xem*` và đẩy `Lenh` vào `ra`.
//! Kiểu `Xem*` của từng bảng nằm ở `kieu_xem.rs` (chỉ để file ngắn), được `pub use` lại ở đây.
use std::collections::{BTreeMap, BTreeSet};

pub use crate::kieu_xem::*;
pub use crate::ngoai_hinh::NgoaiHinh;
pub use crate::do_lot::DoLot;
pub use crate::tham_so::{KieuThamSoXem, ThamSoXem};
pub use crate::cong_cu::{CongCuXem, KetQuaCongCuXem, TheThayXem, XemCongCu};
pub use xuong_kieu::kieu::{AnhRgba8, Quat};

/// Tầng tính của app (KIEN_TRUC #35: đặt ở đây vì `Lenh::DatThanh` dùng; `xuong-app` `pub use` lại).
/// Thứ tự khai báo = thứ tự tính: Than → Xuong → Da → {Mat, Toc, Vai} → Dong → GanDa → Ve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TangId {
    Than,
    Xuong,
    Da,
    Mat,
    Toc,
    Vai,
    Dong,
    GanDa,
    Ve,
}

impl TangId {
    /// Mọi tầng theo thứ tự tính.
    pub const TAT_CA: [TangId; 9] = [
        TangId::Than,
        TangId::Xuong,
        TangId::Da,
        TangId::Mat,
        TangId::Toc,
        TangId::Vai,
        TangId::Dong,
        TangId::GanDa,
        TangId::Ve,
    ];
}

/// Phần dự án mà một mẫu thư viện thay (KIEN_TRUC #35). `None` = mẫu không đụng phần đó.
/// Cùng kiểu với các ô của `xuong_app::DuAn` để `ApMau { cu, moi }` đảo được chính xác.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuAnTomTat {
    pub than: Option<BTreeMap<String, f32>>,
    pub mat: Option<BTreeMap<String, f32>>,
    /// `Some(None)` = mẫu đặt "không tóc".
    pub toc: Option<Option<String>>,
    pub do_mac: Option<BTreeSet<String>>,
    pub clip: Option<Option<String>>,
}

/// Góc đặt sẵn của máy quay (app đổi sang `xuong_ve::LenhCam`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GocNhin {
    Truoc,
    Ben,
    Sau,
    VuaKhung,
    /// Cận mặt / cận đầu + tóc (tự đặt khi đổi thẻ Biểu cảm / Tóc).
    CanMat,
    CanDau,
}

/// Cách gắn da (cài đặt tầng Da). Cùng ba cách với `xuong_da::kieu::CachGan` (app đổi qua lại; bảng không phụ thuộc DA).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CachGanDa {
    /// Trộn tuyến tính ma trận (chuẩn glTF).
    #[default]
    Lbs,
    /// Trộn quaternion kép.
    Dqs,
    /// Tâm xoay tối ưu.
    Cor,
}

/// Định dạng tệp xuất (nút "Xuất GLB…" / "Xuất VRM…").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DangXuat {
    Glb,
    Vrm,
}

impl DangXuat {
    /// Đuôi tệp (không dấu chấm).
    pub fn duoi(self) -> &'static str {
        match self {
            DangXuat::Glb => "glb",
            DangXuat::Vrm => "vrm",
        }
    }
}

/// Hai ngưỡng của phép Tách tam giác (hợp đồng `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TACH.md`): tam giác bị tách khi
/// cạnh dài nhất > `canh_mm` VÀ góc lệch pháp tuyến với tam giác kề > `goc_do`; tách đệ quy tới khi không còn tam giác vượt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NguongTach {
    pub canh_mm: f32,
    pub goc_do: f32,
}

/// Ngưỡng cạnh của phép Tách, mm: (min, max, mặc định).
pub const TACH_CANH_MM: (f32, f32, f32) = (1.0, 50.0, 5.0);
/// Ngưỡng góc lệch của phép Tách, độ: (min, max, mặc định).
pub const TACH_GOC_DO: (f32, f32, f32) = (2.0, 45.0, 15.0);
/// Khoảng thanh "Chân tóc" (mm, bước 1): dương = cả tóc lên cao, âm = xuống thấp (`DuAn::toc_nang_mm`).
pub const TOC_NANG_KHOANG: std::ops::RangeInclusive<f32> = -20.0..=40.0;

impl Default for NguongTach {
    fn default() -> Self {
        NguongTach { canh_mm: TACH_CANH_MM.2, goc_do: TACH_GOC_DO.2 }
    }
}

impl NguongTach {
    /// Hai số hữu hạn và nằm trong khoảng cho phép (NaN / vô cực / ngoài khoảng = không hợp lệ).
    pub fn hop_le(&self) -> bool {
        (TACH_CANH_MM.0..=TACH_CANH_MM.1).contains(&self.canh_mm) && (TACH_GOC_DO.0..=TACH_GOC_DO.1).contains(&self.goc_do)
    }
}

/// Lệnh chỉ đổi cách XEM: không vào lịch sử hoàn tác, không làm tầng nào bẩn (trừ `Ve`).
#[derive(Clone, Debug, PartialEq)]
pub enum LenhXem {
    Goc(GocNhin),
    KhungDay(bool),
    HienXuong(bool),
    /// Chế độ xem Lệch pháp tuyến (tô tam giác theo độ lệch pháp tuyến với tam giác kề).
    LechPhapTuyen(bool),
    /// Popup "Tách tam giác" đang mở với hai ngưỡng NHÁP này (app tô màu tam giác vượt ngưỡng + đếm); `None` =
    /// popup đóng. Trạng thái app, không vào dự án/hoàn tác. Tách thật là `Lenh::DatTach`.
    TachNhap(Option<NguongTach>),
    /// Đổi chế độ ánh sáng của khung nhìn sang gói đèn mã này (`goi/anh_sang/<mã>`; trạng thái app, không vào
    /// dự án/hoàn tác).
    AnhSang(String),
    /// Chọn xương theo tên (`None` = bỏ chọn).
    ChonXuong(Option<String>),
    /// Tốc độ phát (1.0 = thường).
    TocDo(f32),
    /// Xoá danh sách lỗi trên bảng báo lỗi.
    XoaLoi,
    /// Xuất nhân vật hiện tại ra tệp mới (app chọn đường dẫn, không ghi đè; kết quả hiện ở thông tin/báo lỗi).
    Xuat(DangXuat),
    /// Nút "Mở…": app mở hộp chọn tệp (.xuong.json / .npz / .glb / .vrm).
    MoTep,
    /// Nút "Lưu": như Ctrl+S.
    Luu,
    /// Nút "Hoàn tác": như Ctrl+Z (hết bước thì không làm gì).
    HoanTac,
    /// Nút "Làm lại": như Ctrl+Shift+Z / Ctrl+Y (hết bước thì không làm gì).
    LamLai,
    /// Bật/tắt chớp mắt tự động (trạng thái app, không vào dự án/hoàn tác).
    ChopMat(bool),
    /// Bật/tắt mắt nhìn theo máy quay (trạng thái app, không vào dự án/hoàn tác).
    NhinTheo(bool),
    /// Bật/tắt tóc đung đưa (vật lý theo khung) khi chuyển động; tắt = tóc cứng theo đầu (trạng thái app).
    TocDungDua(bool),
    /// Bật/tắt áo đung đưa (mô phỏng mảnh rộng theo khung); tắt = áo theo da thân (LBS) (trạng thái app).
    AoDungDua(bool),
    /// Chạy một công cụ (plugin) trên nhân vật đang xem; `dung` = "plugin.lenh", `tham_so` = (tên, giá trị đã gõ).
    ChayCongCu { dung: String, tham_so: Vec<(String, String)> },
    /// Huỷ công cụ đang chạy.
    HuyCongCu,
    /// Thẻ kết quả công cụ: thay nhân vật đang xem bằng kết quả (`sinh_xuong` = chép xương từ nhân vật trước khi chạy).
    ThayNhanVat { sinh_xuong: bool },
    /// Thẻ kết quả công cụ: bỏ thẻ, giữ nhân vật đang xem (tệp kết quả vẫn còn trên đĩa).
    GiuNhanVat,
    /// Trả lại nhân vật trước lần thay gần nhất (như Hoàn tác khi lịch sử nhân vật mới đã về đầu).
    QuayLaiNhanVatCu,
    /// Bảng Dáng người: chép xương cho lưới tĩnh đang xem từ nhân vật trước khi chạy công cụ.
    SinhLaiXuong,
}

/// Lệnh bảng phát ra. Mọi lệnh sửa dự án mang cả giá trị CŨ để app đảo được (hoàn tác).
#[derive(Clone, Debug, PartialEq)]
pub enum Lenh {
    /// Đặt một thanh trượt; `tang` = `Than` (thanh thân) hoặc `Mat` (núm mặt / thanh hình mặt).
    /// `None` = khoá vắng mặt (thanh ở mặc định): `moi: None` XOÁ khoá. `Some(NaN/vô cực)` bị app TỪ CHỐI.
    DatThanh { tang: TangId, ten: String, cu: Option<f32>, moi: Option<f32> },
    ChonToc { cu: Option<String>, moi: Option<String> },
    MacDo { id: String, mac: bool },
    ChonClip { cu: Option<String>, moi: Option<String> },
    DatGiay(f32),
    Phat(bool),
    /// Xoay tay một xương. `None` = không chỉnh tay (về tư thế hoạt ảnh): `moi: None` XOÁ khoá.
    /// `Some(q)` có thành phần NaN/vô cực bị app TỪ CHỐI.
    XoayXuong { xuong: String, cu: Option<Quat>, moi: Option<Quat> },
    /// `None` = nút gạt theo hoạt ảnh (không chỉnh tay).
    DatNutGat { ten: String, cu: Option<f32>, moi: Option<f32> },
    ApMau { cu: Box<DuAnTomTat>, moi: Box<DuAnTomTat> },
    /// Đặt cách gắn da (cài đặt tầng Da: bẩn Da → Vai, GanDa, Ve). Đặt đúng giá trị đang có = không đổi gì.
    DatCachGanDa(CachGanDa),
    /// Bật/tắt mô phỏng vải (cài đặt tầng Vai: bẩn Vai → Ve). Đặt đúng giá trị đang có = không đổi gì.
    BatMoPhongVai(bool),
    /// Cỡ người (phóng đều cả người, 1 = gốc). NaN/vô cực/ngoài khoảng bị app TỪ CHỐI.
    DatCoNguoi { cu: f32, moi: f32 },
    /// Đặt màu và mức đậm nhạt các phần (chỉ đổi vật liệu, không bẩn tầng nào). Số ngoài 0..1 bị app TỪ CHỐI.
    DatNgoaiHinh(NgoaiHinh),
    /// Bật/tắt và đổi màu đồ lót mặc sẵn (bẩn tầng Vai). Màu ngoài 0..1 bị app TỪ CHỐI.
    DatDoLot(DoLot),
    /// Đặt một tham số gói (khoá đầy đủ "<loai>/<ma_goi>/<khoa>" trong `DuAn.tham_so`); quy ước như `DatThanh`:
    /// `moi: None` XOÁ khoá (về mặc định của gói), `Some(NaN/vô cực)` bị app TỪ CHỐI.
    DatThamSo { khoa: String, cu: Option<f32>, moi: Option<f32> },
    /// Đặt (`moi: Some`) hoặc bỏ (`moi: None`) phép Tách tam giác của dự án (`DuAn::tach`; không bẩn tầng nào, tách ở
    /// tầng hiển thị + lúc xuất). Ngưỡng không `hop_le()` bị app TỪ CHỐI; trùng giá trị đang có = không đổi gì.
    DatTach { cu: Option<NguongTach>, moi: Option<NguongTach> },
    /// Nâng / hạ cả tóc (mm, dọc trục lên của xương đầu; bẩn tầng Toc). Ngoài `TOC_NANG_KHOANG` / NaN bị app TỪ CHỐI.
    DatNangToc { cu: f32, moi: f32 },
    Xem(LenhXem),
    /// Mọi lệnh giữa `BatDauKeo` và `KetThucKeo` gộp thành MỘT bước hoàn tác.
    BatDauKeo,
    KetThucKeo,
}

/// Một bảng egui. `ve` chỉ đọc `xem` và đẩy lệnh vào `ra`; trạng thái riêng của bảng (chữ lọc, nhóm đang mở…)
/// nằm trong chính struct bảng.
pub trait Bang {
    type Xem;
    /// Tên máy (không dấu, duy nhất) — dùng cho `examples/bang.rs` và id egui.
    fn ten(&self) -> &'static str;
    fn ve(&mut self, ui: &mut egui::Ui, xem: &Self::Xem, ra: &mut Vec<Lenh>);
}
