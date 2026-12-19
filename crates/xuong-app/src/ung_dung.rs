//! Ứng dụng: giữ dự án + lịch sử + đồ thị tầng + thợ nền + bảng; cài `xuong_ve::kieu::UngDung` (GD-7.1/7.2 phần vỏ).
//!
//! Mỗi khung (`giao_dien` rồi `khung`, cả hai KHÔNG BAO GIỜ chờ luồng nền):
//! 1. `giao_dien`: đồng bộ dữ liệu xem từ dự án (`ung_dung_xem.rs`), phím tắt (Ctrl+Z hoàn tác, Ctrl+Y /
//!    Ctrl+Shift+Z làm lại, Ctrl+S lưu), vẽ bố cục (`xuong_bang::bo_cuc`) → `Lenh` → `xu_ly` (`ung_dung_lenh.rs`):
//!    lệnh xem xử lý tại chỗ, lệnh sửa dự án vào `lich_su` + đánh dấu tầng bẩn → gửi thợ nền.
//! 2. `khung`: tiến giờ khi đang phát (`ung_dung_phat.rs`) → nhận kết quả thợ (không chặn) → `canh.rs` tải/ghi
//!    lưới → tự lưu + log trễ theo đồng hồ → trả `Canh`.
//! Lỗi/panic của tầng → `NhatKy` → bảng lỗi. Tầng thật cắm qua `MayTang` (`moi_voi_may`); `gia` dùng tầng giả.
use crate::canh::DuLieuCanh;
use crate::chon::KeoGizmo;
use crate::kieu::{DuAn, KetQuaTang, LoiApp, MayTang, TangId, XemBoCuc};
use crate::loi::NhatKy;
use crate::thu_vien::Mau;
use crate::thu_vien_anh::KhoAnhNho;
use crate::tre::DoTre;
use crate::tu_luu::TuLuu;
use crate::{lich_su::LichSu, tang::DoThiTang, tho::Tho};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use xuong_bang::bo_cuc::BangBoCuc;
use xuong_ve::kieu::LenhCam;

pub use crate::ung_dung_chay::{chay, chay_voi, doi_so, dung_app, dung_app_tai, duong_log, goc_mac_dinh, DoiSo, CACH_DUNG};
pub use crate::ung_dung_lenh::tang_doi;

pub struct UngDungXuong {
    pub du_an: DuAn,
    pub lich_su: LichSu,
    pub do_thi: DoThiTang,
    pub tho: Tho,
    pub bang: BangBoCuc,
    /// Danh mục + giá trị cho các bảng (danh mục thanh/tóc/đồ/clip do miền nạp; giá trị đồng bộ từ `du_an`).
    pub xem: XemBoCuc,
    pub canh: DuLieuCanh,
    /// Tệp GLB đang xem (chế độ `xuong-app a.glb`; đọc GLB chờ GD-7.2 + xuong-glb).
    pub tep: Option<PathBuf>,
    pub nhat_ky: NhatKy,
    /// Tự lưu (None = tắt).
    pub tu_luu: Option<TuLuu>,
    /// Tệp dự án đang mở / vừa lưu (Ctrl+S ghi vào đây).
    pub duong_du_an: Option<PathBuf>,
    /// Kết quả mới nhất từng tầng đã nhận từ thợ.
    pub kho: BTreeMap<TangId, KetQuaTang>,
    /// Đang phát hoạt ảnh (`Lenh::Phat`; không nằm trong dự án).
    pub dang_phat: bool,
    pub toc_do: f32,
    /// Xương đang chọn (`LenhXem::ChonXuong`).
    pub chon_xuong: Option<String>,
    /// Vùng 3D của bố cục ở khung vừa rồi (điểm egui).
    pub vung_3d: egui::Rect,
    pub so_khung: u64,
    /// Kết quả đã nhận nhưng chưa đưa lên cảnh (đưa ở `khung`, nơi có `BoVe`).
    pub(crate) cho_ve: BTreeMap<TangId, KetQuaTang>,
    /// Tầng tóc/áo đang hiện kết quả giữa chừng (`Tho::lay_giua`): kết quả của lượt cuối chưa về.
    pub(crate) giua: BTreeSet<TangId>,
    /// Tầng đang lỗi (và các tầng sau nó): không chờ chúng tới khi dự án đổi lại.
    pub(crate) bi_loi: BTreeSet<TangId>,
    /// Thế hệ đồ thị đã gửi thợ gần nhất.
    pub(crate) da_gui: Option<u64>,
    /// Lệnh máy quay chờ khung sau (một lần).
    pub(crate) lenh_cam_cho: Option<LenhCam>,
    pub(crate) tu_vua: crate::may_tu_vua::TuVua,
    /// Số lần MỞ / TẠO MỚI dự án (tăng ở `mo` và `doi_nguon`); tự vừa khung (D38) thấy đổi thì bỏ cờ "tự chỉnh".
    pub(crate) so_lan_mo: u64,
    /// Thẻ của bố cục ở khung trước: đổi thẻ → đặt máy quay một lần (Biểu cảm → cận mặt, Tóc → cận đầu, còn lại → toàn thân).
    pub(crate) the_cu: xuong_bang::bo_cuc::The,
    /// Chọn xương + kéo gizmo bằng chuột (GD-7.2).
    pub keo_gizmo: KeoGizmo,
    /// Đo trễ lệnh → hình (GD-2.3).
    pub tre: DoTre,
    /// "Rảnh mới gửi" thợ nền (xem `ung_dung_gui.rs`); tắt = gửi mọi thế hệ ngay (thợ tự huỷ).
    pub gui_khi_ranh: bool,
    /// Thư viện mẫu đã quét (`ung_dung_thu_vien.rs`), thư mục gốc, ảnh nhỏ đã giải mã.
    pub thu_vien: Vec<Mau>,
    pub goc_thu_vien: Option<PathBuf>,
    pub kho_anh_nho: KhoAnhNho,
    /// Con trỏ đang trên bảng egui (ngoài vùng 3D) ở khung vừa rồi → nhấn chuột không chọn xương.
    pub(crate) chuot_tren_bang: bool,
    /// Tầng có máy tính (`MayTang`) — để biết lượt gửi thợ khi nào về đủ.
    pub(crate) co_may: [bool; 9],
    /// Lượt đang tính ở thợ: (thế hệ, tầng chờ kết quả).
    pub(crate) dang_bay: Option<(u64, [bool; 9])>,
    /// Thư mục Ctrl+S dùng khi dự án chưa có tệp (None = `~/.xuong/du_an/`, xem `ung_dung_luu.rs`).
    pub thu_muc_du_an: Option<PathBuf>,
    /// Tệp log nhận dòng tóm tắt trễ định kỳ (`buoc_log_tre`; None = không ghi).
    pub log_tre: Option<PathBuf>,
    /// (lúc ghi log trễ gần nhất, tổng mẫu lúc đó).
    pub(crate) tre_da_ghi: (Option<Instant>, u64),
    /// Điểm ảnh / điểm egui ở khung vừa rồi (đổi vùng 3D sang px cho máy quay dự phòng).
    pub(crate) diem_anh: f32,
    /// Tên thanh thân KHÔNG đổi khung xương (GD-7.1: chỉ làm bẩn Than, không làm bẩn Xuong/Dong).
    pub thanh_khong_doi_xuong: BTreeSet<String>,
    /// Thư mục nút "Xuất GLB/VRM" dùng khi dự án chưa có tệp (None = `~/.xuong/xuat/`, xem `ung_dung_xuat.rs`).
    pub thu_muc_xuat: Option<PathBuf>,
    /// Thông báo kết quả xuất gần nhất (đường dẫn đã ghi); hiện ở dòng trạng thái của bảng Thông tin. Lỗi xuất ở bảng lỗi.
    pub thong_bao_xuat: Option<String>,
    /// Xuất chạy nền (`ung_dung_xuat_nen.rs`); mặc định tắt (đồng bộ), app thật bật ở `dung_app_tai`.
    pub xuat_nen: crate::ung_dung_xuat_nen::XuatNen,
    /// Công cụ (plugin) cho thẻ Công cụ (`cong_cu.rs`); chỉ `dung_app` nạp plugin, test để rỗng.
    pub cong_cu: crate::cong_cu::CongCu,
    /// Mở tệp nền: hộp thoại + nạp nguồn (`ung_dung_mo.rs`).
    pub mo_nen: crate::ung_dung_mo::MoNen,
    /// Chớp mắt / nhìn theo (`ung_dung_mat_song.rs`; trạng thái app, không vào dự án).
    pub mat_song: crate::ung_dung_mat_song::MatSong,
    /// Tóc đung đưa khi chuyển động (`ung_dung_toc_song.rs`; trạng thái app).
    pub toc_song: crate::ung_dung_toc_song::TocSongApp,
    /// Áo đung đưa (`ung_dung_ao_song.rs`; trạng thái app, mặc định tắt).
    pub ao_song: crate::ung_dung_ao_song::AoSongApp,
    /// Lúc gửi thợ lượt gần nhất (trạng thái "Đang … N s").
    pub(crate) luc_gui: Option<Instant>,
    /// Được mở hộp thoại hệ điều hành (Mở…/Xuất…); test giữ false, app thật bật ở `dung_app_tai`.
    pub hoi_duong: bool,
    /// Đã đặt cỡ chữ của app (`dat_co_chu`, một lần).
    pub(crate) da_dat_chu: bool,
    /// Kho gói dữ liệu nạp nóng (`goi/`); thư mục đĩa đặt bằng `dat_goc_goi`.
    pub goi: crate::goi::Goi,
    /// Hỏi rồi mới thay nhân vật bằng kết quả công cụ + ngăn nhân vật cũ (`thay_nhan_vat`).
    pub thay: crate::thay_nhan_vat::ThayNhanVat,
}

impl UngDungXuong {
    /// App với các tầng thật (`ghep`) trên nguồn GIẢ `NguonGhep::gia()` (nguồn NGUON thật: `moi_tu_nguon`).
    pub fn moi(tep: Option<PathBuf>) -> Self {
        Self::moi_ghep(crate::kieu_ghep::NguonGhep::gia(), tep)
    }

    /// App với bộ tầng tuỳ ý (tầng thật hoặc giả). Gửi ngay việc tính mọi tầng cho thợ nền.
    pub fn moi_voi_may(may: Vec<Box<dyn MayTang>>, tep: Option<PathBuf>) -> Self {
        let mut co_may = [false; 9];
        may.iter().for_each(|m| co_may[m.tang() as usize] = true);
        let mut u = UngDungXuong {
            du_an: DuAn::default(),
            lich_su: LichSu::moi(),
            do_thi: DoThiTang::moi(),
            tho: Tho::moi(may),
            bang: BangBoCuc::default(),
            xem: XemBoCuc::default(),
            canh: DuLieuCanh::default(),
            tep,
            nhat_ky: NhatKy::moi(None),
            tu_luu: None,
            duong_du_an: None,
            kho: BTreeMap::new(),
            dang_phat: false,
            toc_do: 1.0,
            chon_xuong: None,
            vung_3d: egui::Rect::NOTHING,
            so_khung: 0,
            cho_ve: BTreeMap::new(),
            giua: BTreeSet::new(),
            bi_loi: BTreeSet::new(),
            da_gui: None,
            lenh_cam_cho: None,
            tu_vua: Default::default(),
            so_lan_mo: 0,
            the_cu: xuong_bang::bo_cuc::The::Tao,
            keo_gizmo: KeoGizmo::default(),
            tre: DoTre::moi(),
            gui_khi_ranh: true,
            thu_vien: Vec::new(),
            goc_thu_vien: None,
            kho_anh_nho: KhoAnhNho::default(),
            chuot_tren_bang: false,
            co_may,
            dang_bay: None,
            thu_muc_du_an: None,
            log_tre: None,
            tre_da_ghi: (None, 0),
            diem_anh: 1.0,
            thanh_khong_doi_xuong: BTreeSet::new(),
            thu_muc_xuat: None,
            thong_bao_xuat: None,
            xuat_nen: Default::default(),
            cong_cu: Default::default(),
            mo_nen: Default::default(),
            mat_song: Default::default(),
            toc_song: Default::default(),
            ao_song: Default::default(),
            luc_gui: None,
            hoi_duong: false,
            da_dat_chu: false,
            goi: crate::goi::Goi::nhung(),
            thay: Default::default(),
        };
        u.dat_goc_goi(None); // chỉ gói nhúng: danh sách đèn + đèn `deu`
        if let Some(p) = &u.tep {
            u.nhat_ky.ghi(&LoiApp::ChuaCo("GD-7.2: đọc GLB cần xuong-glb"));
            u.nhat_ky.ghi(&LoiApp::Tep { duong: p.display().to_string(), noi_dung: "chưa mở được GLB".into() });
        }
        u.gui_tho();
        u.tre = DoTre::moi(); // lượt tính đầu không phải lệnh người dùng: không đo
        u
    }

    /// App dựng hoàn toàn bằng tầng giả (`gia::bo_tang_gia(ms)`) + danh mục giả của bảng.
    pub fn gia(ms: u64) -> Self {
        let may = crate::gia::bo_tang_gia(ms).into_iter().map(|t| Box::new(t) as Box<dyn MayTang>).collect();
        let mut u = Self::moi_voi_may(may, None);
        u.xem = XemBoCuc { goc_nhin: std::mem::take(&mut u.xem.goc_nhin), ..xuong_bang::gia::bo_cuc() }; // đèn theo kho gói
        u
    }

    /// Còn tầng đang chờ tính (trừ `Ve` và tầng đang lỗi).
    pub fn dang_tinh(&self) -> bool {
        self.do_thi.ban().into_iter().any(|t| t != TangId::Ve && !self.bi_loi.contains(&t))
    }

    /// CHỈ cho test/chụp (UI không gọi): chờ thợ nền tính xong mọi tầng bẩn, tối đa `han`. true = đã xong.
    pub fn cho_tinh_xong(&mut self, han: Duration) -> bool {
        let het = Instant::now() + han;
        loop {
            self.nhan_ket_qua();
            self.gui_tho(); // phần còn chờ "rảnh mới gửi"
            if !self.dang_tinh() {
                return true;
            }
            if Instant::now() >= het {
                return false;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
