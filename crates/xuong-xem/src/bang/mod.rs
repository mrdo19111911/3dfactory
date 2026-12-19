//! Bảng điều khiển egui: một dải bên trái, mỗi mục gập mở nằm ở một file con.
//!   muc_chung — thông tin, góc nhìn, chuyển động     muc_hinh — nút gạt
//!   muc_xuong — cây xương + xoay tay                  tay — ap_tay, ke_thua
//!   doan — đoạn thẳng vẽ bộ xương                  phong — nạp phông chữ có dấu từ máy
use crate::kieu::{LenhCam, NhanVat};

mod doan;
mod muc_chung;
mod muc_hinh;
mod muc_xuong;
mod phong;
mod tay;

pub use doan::doan_xuong;
pub use phong::{bo_phong, cai_phong_chu};
pub use tay::ap_tay;

/// Trạng thái do người dùng chỉnh trên bảng.
#[derive(Clone, Debug)]
pub struct TrangThai {
    pub phat: bool,
    pub giay: f32,
    pub toc_do: f32,
    /// Hoạt ảnh đang chọn (None = đứng ở tư thế nghỉ).
    pub hoat_anh: Option<usize>,
    /// Giá trị nút gạt chỉnh tay; `None` ở ô nào thì ô đó theo hoạt ảnh.
    pub hinh_tay: Vec<Option<f32>>,
    pub xuong_chon: Option<usize>,
    /// Góc xoay thêm bằng tay cho từng xương (độ, quanh trục x, y, z cục bộ), nhân SAU tư thế hoạt ảnh.
    pub xoay_tay: Vec<[f32; 3]>,
    pub hien_xuong: bool,
    pub khung_day: bool,
    /// Chữ lọc của mục Xương.
    pub loc_ten: String,
    /// Lệnh máy quay phát ra trong khung hình này (ứng dụng lấy rồi đặt lại None).
    pub lenh_cam: Option<LenhCam>,
    /// (THÊM) Chữ lọc của mục Nút gạt.
    pub loc_hinh: String,
    /// (THÊM) Xương đang gập trên cây (con cháu của nó bị ẩn).
    pub xuong_gap: Vec<bool>,
}

/// Số liệu chỉ để hiển thị.
#[derive(Clone, Debug, Default)]
pub struct ThongTin {
    pub tep: String,
    pub trang_thai: String,
    pub ms_gan_da: f32,
    pub xuong_moi_dinh: usize,
    /// (THÊM, không bắt buộc) Giá trị nút gạt đang hiện trên màn hình (`TuThe::hinh` của khung vừa rồi).
    /// Có thì thanh trượt của nút gạt "theo hoạt ảnh" chạy theo; để rỗng thì chúng đứng ở 0.
    pub hinh_hien: Vec<f32>,
}

impl TrangThai {
    /// Trạng thái mặc định cho một nhân vật vừa nạp.
    pub fn moi(nv: &NhanVat) -> Self {
        TrangThai {
            phat: true,
            giay: 0.0,
            toc_do: 1.0,
            hoat_anh: if nv.hoat_anh.is_empty() { None } else { Some(0) },
            hinh_tay: vec![None; nv.hinh.len()],
            xuong_chon: None,
            xoay_tay: vec![[0.0; 3]; nv.xuong.len()],
            hien_xuong: false,
            khung_day: false,
            loc_ten: String::new(),
            lenh_cam: None,
            loc_hinh: String::new(),
            xuong_gap: vec![false; nv.xuong.len()],
        }
    }

    /// Ép mọi mảng và chỉ số cho khớp với `nv`, để phần vẽ không bao giờ truy cập ngoài mảng.
    pub fn khop(&mut self, nv: &NhanVat) {
        self.hinh_tay.resize(nv.hinh.len(), None);
        self.xoay_tay.resize(nv.xuong.len(), [0.0; 3]);
        self.xuong_gap.resize(nv.xuong.len(), false);
        if self.xuong_chon.is_some_and(|i| i >= nv.xuong.len()) {
            self.xuong_chon = None;
        }
        if self.hoat_anh.is_some_and(|i| i >= nv.hoat_anh.len()) {
            self.hoat_anh = None;
            self.giay = 0.0;
        }
    }
}

/// So tên với chữ lọc, không phân biệt hoa thường; `loc_thuong` phải là chữ thường. Lọc rỗng thì nhận hết.
pub(crate) fn khop_loc(ten: &str, loc_thuong: &str) -> bool {
    loc_thuong.is_empty() || ten.to_lowercase().contains(loc_thuong)
}

/// Vẽ bảng điều khiển và ghi thay đổi vào `tt`. Tự lấy Ui gốc của `ctx`, nên KHÔNG gọi được từ bên trong
/// `Context::run_ui` / `root_ui` (egui sẽ panic) — ở đó hãy dùng `ve_bang_trong` với Ui đang có.
pub fn ve_bang(ctx: &egui::Context, nv: &NhanVat, tt: &mut TrangThai, tin: &ThongTin) {
    ctx.root_ui(|ui| ve_bang_trong(ui, nv, tt, tin));
}

/// Như `ve_bang` nhưng gắn dải bên trái vào một Ui có sẵn (Ui gốc của khung hình).
pub fn ve_bang_trong(ui: &mut egui::Ui, nv: &NhanVat, tt: &mut TrangThai, tin: &ThongTin) {
    tt.khop(nv);
    egui::Panel::left("bang_dieu_khien").default_size(300.0).size_range(220.0..=520.0).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("bang_cuon").auto_shrink([false, false]).show(ui, |ui| {
            muc_chung::thong_tin(ui, nv, tin);
            muc_chung::goc_nhin(ui, tt);
            muc_chung::chuyen_dong(ui, nv, tt);
            if !nv.hinh.is_empty() {
                muc_hinh::nut_gat(ui, nv, tt, tin);
            }
            if !nv.xuong.is_empty() {
                muc_xuong::xuong(ui, nv, tt);
            }
        });
    });
}
