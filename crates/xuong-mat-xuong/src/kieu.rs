//! Interface công khai của bộ xương mặt mức phim (83 xương rigify + lớp thêm, đích 170 ± 20 xương).

pub use xuong_mat::kieu::{Da, KhopDinh, KhopRigify, LoiMat, NhomTrongSo, Vec3, XuongMat, KHONG_CHA};
pub use xuong_mat_hinh::kieu::Ke;

/// Số xương mặt rigify giữ nguyên tên và vị trí.
pub const SO_XUONG_RIGIFY: usize = 83;
/// Số ảnh hưởng tối đa mỗi đỉnh sau khi cắt (mức phim).
pub const SO_ANH_HUONG_TOI_DA: usize = 8;

/// Đường trên bề mặt (bờ mí, nếp mí, viền môi, rãnh mũi–má, cung mày): chuỗi đỉnh liền cạnh.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuongMat {
    pub ten: String,
    pub dinh: Vec<u32>,
    /// true = vòng kín (viền môi).
    pub kin: bool,
}

/// Đặc tả một đường trên da: tên + chuỗi tên mốc đường phải đi qua theo thứ tự (`kin` = khép vòng).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DacTaDuong {
    pub ten: String,
    pub moc: Vec<String>,
    pub kin: bool,
}

/// Đường đã làm mượt nằm TRÊN da (MAT-4.2). Mỗi điểm là tổ hợp trọng tâm 3 đỉnh của một tam giác (lệch 0)
/// nên đi theo dáng và luôn trên mặt tam giác; điểm cách nhau ≈ `duong_muot::BUOC_DUONG` theo cung.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuongBeMat {
    pub ten: String,
    pub diem: Vec<KhopDinh>,
    pub kin: bool,
    /// (tên mốc, chỉ số trong `diem`) — điểm ghim đúng tại đỉnh mốc.
    pub moc: Vec<(String, usize)>,
    /// Chuỗi đỉnh theo cạnh trước khi làm mượt (trắc địa lùi theo trường khoảng cách).
    pub tho: DuongMat,
}

/// Cách rải xương trên một đường (MAT-4.3): cách đều theo độ dài cung thật; đường hở được tinh chỉnh cho dây 3D đều
/// hơn (lệch cung ≤ `rai_day::LECH_CUNG_TOI_DA`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachRai {
    /// Đường hở, chỉ điểm trong: s_k = L·(k+1)/(n+1) (hai đầu đường dùng chung với đường khác, vd khoé mắt).
    Trong,
    /// Đường hở, gồm hai đầu: s_k = L·k/(n−1).
    CaHaiDau,
    /// Vòng kín, lệch nửa bước khỏi mốc đầu: s_k = L·(k+½)/n.
    Vong,
}

/// Xương mới đi theo hàm (`jaw`) hay theo đầu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChaLop {
    Dau,
    Ham,
    /// Ham nếu đầu xương thấp hơn (y nhỏ hơn) trung bình hai mốc khoé miệng của đường, không thì đầu.
    DuoiKhoe,
}

/// Một dòng bảng lớp xương thêm: xương tên `<vung>.<hang>.<L|R>.<số 2 chữ số>`, `so_xuong` mỗi đường, đặt trên
/// đường `duong` (tên gốc trong `bang_duong`; `hai_ben` = có `.L` và `.R`).
#[derive(Clone, Debug, PartialEq)]
pub struct DongLop {
    pub vung: &'static str,
    pub hang: &'static str,
    pub so_xuong: u16,
    pub duong: &'static str,
    pub hai_ben: bool,
    pub cach: CachRai,
    pub cha: ChaLop,
}

/// Chỗ của đầu một xương lớp mới trên đường: đoạn `doan` (điểm doan → doan + 1, vòng kín quay về 0), tỉ lệ `t`.
#[derive(Clone, Debug, PartialEq)]
pub struct TrenDuong {
    pub duong: String,
    pub doan: usize,
    pub t: f32,
}

/// Bộ xương mức phim (MAT-4.3): `xuong[..so_rigify]` = rigify (giữ nguyên), sau đó lớp mới; `tren_duong[k]` ứng
/// với `xuong[so_rigify + k]`. Đầu/đuôi xương mới là điểm trên da (tổ hợp 3 đỉnh) nên đi theo dáng.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoXuongPhim {
    pub xuong: Vec<XuongMat>,
    pub so_rigify: usize,
    pub tren_duong: Vec<TrenDuong>,
}

/// Bộ xương mặt hoàn chỉnh: xương (cha trong cùng danh sách) + da CSR (chỉ số = vị trí trong `xuong`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoXuongMat {
    pub xuong: Vec<XuongMat>,
    pub da: Da,
}

/// Báo cáo khi cắt còn ≤ k ảnh hưởng: phần trọng số bị bỏ (trước chuẩn hoá).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BaoCaoCat {
    pub mat_trung_binh: f32,
    pub mat_lon_nhat: f32,
    pub so_dinh_bi_cat: usize,
}

/// Tham số trọng số da mặt (MAT-4.4). Mặc định: `ThamSoTrongSo::default()` (giải thích từng số ở `trong_so_mat`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoTrongSo {
    /// σ Gauss trắc địa chia trọng số giữa các xương mặt (rigify + lớp mới) quanh đỉnh (m).
    pub sigma: f32,
    /// σ của độ phủ c = exp(−d²/2σ²), d = trắc địa tới đầu xương mặt gần nhất (m); cắt ở 3σ.
    pub sigma_phu: f32,
    /// Phần trọng số mặt giao cho Gauss trắc địa nơi phủ đủ (c = 1); phần còn lại giữ trọng số rigify.
    pub ty_le_lop: f32,
    /// Số ảnh hưởng tối đa sau khi cắt.
    pub k: usize,
    /// Mục tiêu phần mất khi cắt k mỗi đỉnh: vượt thì nâng phần lớp Gauss (bù phân tán) tới vừa đủ.
    pub mat_muc_tieu: f32,
    /// Luật B1: đỉnh cao hơn (y_môi_dưới − `duoi_moi`) không có trọng số cổ (m).
    pub duoi_moi: f32,
    /// Bề dày dải chuyển tiếp (theo y) dưới mép mặt nạ (m).
    pub dai_chuyen: f32,
}

/// Đầu vào dựng trọng số da mặt. Chỉ số đỉnh chung cho mọi mảng (lưới toàn thân).
pub struct VaoTrongSo<'a> {
    /// Lưới nghỉ (đã kéo dáng).
    pub dinh: &'a [Vec3],
    /// Kề đỉnh CHỈ trên da (Gauss không lan sang răng/lưỡi/mắt; đỉnh không cạnh da không nhận Gauss).
    pub ke_da: &'a Ke,
    /// 83 rigify + lớp mới (MAT-4.3).
    pub bo: &'a BoXuongPhim,
    /// Nhóm trọng số đầu (93 nhóm rigify, không gộp vào `head`).
    pub nhom: &'a NhomTrongSo,
    /// Da thân (miền DA): chỉ số xương thân, tên ở `ten_than` (phải có `head`; `neck` nếu có).
    pub da_than: &'a Da,
    pub ten_than: &'a [String],
    /// Độ cao mép dưới môi dưới (m), vd `mat_na::y_moi_duoi`.
    pub y_moi_duoi: f32,
    /// Mảnh lưới của từng đỉnh (vd theo vật liệu; độ dài = số đỉnh): mảnh răng là vật cứng (`rang_cung`).
    pub manh: &'a [u32],
}

/// Báo cáo trọng số da mặt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BaoCaoTrongSo {
    /// Cắt ≤ k trên mọi đỉnh (`mat_trung_binh` tính trên các đỉnh có hàng).
    pub cat: BaoCaoCat,
    /// Mất trung bình chỉ trên vùng đầu (đỉnh có head/cổ/xương mặt trước cắt).
    pub mat_trung_binh_dau: f32,
    pub so_dinh_dau: usize,
    /// Mép trên dải chuyển tiếp (= y_môi_dưới − duoi_moi; trên đó mọi đỉnh m = 1) và mép dưới (dưới đó m = 0;
    /// quanh cằm mép hạ tới đáy cằm, `mat_na::he_cam`, nên y_duoi có thể thấp hơn y_tren − dai_chuyen).
    pub y_tren: f32,
    pub y_duoi: f32,
    /// Số đỉnh có hàng nhiều hơn k ảnh hưởng TRƯỚC cắt.
    pub so_dinh_qua_k: usize,
    /// Số đỉnh phải nâng phần Gauss vì rigify phân tán quá k xương (bù phân tán).
    pub so_dinh_bu: usize,
    /// Số đỉnh lưới răng chỉ nghe một xương răng (vật cứng, `rang_cung`).
    pub so_dinh_cung: usize,
}

/// Trọng số da toàn thân sau khi MẶT ghi đè vùng mặt. Chỉ số xương: `< so_than` = xương thân (theo `ten_than`),
/// `so_than + b` = xương mặt `bo.xuong[b]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DaMat {
    /// Đã cắt ≤ k, tổng mỗi hàng = 1.
    pub da: Da,
    /// Trước cắt (để đo mất mát).
    pub truoc_cat: Da,
    pub so_than: usize,
    /// Mặt nạ mỗi đỉnh: 1 = chỉ head + xương mặt; 0 = da thân giữ cổ; giữa = dải chuyển tiếp.
    pub mat_na: Vec<f32>,
    pub bao: BaoCaoTrongSo,
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn hang_so() {
        assert_eq!(SO_XUONG_RIGIFY, 83);
        assert_eq!(BaoCaoCat::default().so_dinh_bi_cat, 0);
        assert!(!DuongMat::default().kin);
    }
}
