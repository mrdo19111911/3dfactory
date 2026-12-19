//! Bản Rust ĐÚNG TỪNG TRƯỜNG của `newcharmorph/kieu.py` (NhanVat → `NcmNhanVat`, BoXuong → `BoXuongNguon`).
//!
//! Hệ trục PYTHON (mét, z lên, mặt −y, +x = trái nhân vật) — chưa đổi trục; đổi ở `doi_truc` khi ra kiểu lõi.
//! Ánh xạ kiểu numpy → Rust: con trỏ CSR int64 → `usize`; chỉ số đỉnh/thanh/xương int32 (≥ 0) → `u32`;
//! chỉ số có thể là −1 (cha, khop_dau, khop_duoi) → `i32` giữ nguyên −1; float32 (N,3) → `Vec<[f32; 3]>`;
//! float64 (J,3) → `Vec<DVec3>`; float64 (K,) → `Vec<f64>`; int8 → `i8`; bool (L,M) → `Vec<Vec<bool>>`.

use glam::DVec3;

/// Mã `loai` của morph (trùng `kieu.py`): w = v.
pub const DON: i8 = 0;
/// w = max(v, 0).
pub const DUONG: i8 = 1;
/// w = max(−v, 0).
pub const AM: i8 = 2;
/// w = max(Σ dau_j·v_j, 0)·2/2^d.
pub const TO_HOP: i8 = 3;
/// w = 0 (morph không gắn thanh nào).
pub const TAT: i8 = -1;
/// Giá trị `BangThanh.nguon` của thanh gốc CharMorph.
pub const NGUON_CHARMORPH: &str = "charmorph";

/// M morph thưa, CSR theo morph: morph m dời đỉnh `chi_so[a..b]` một đoạn `delta[a..b]` khi w_m = 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KhoMorph {
    /// M tên; morph riêng kiểu thân có tiền tố "KieuA|KieuB/".
    pub ten: Vec<String>,
    pub n_dinh: usize,
    /// (M+1,)
    pub con_tro: Vec<usize>,
    /// (nnz,), tăng dần trong từng morph (có thể lặp — xem `_may_numpy_hinh.dung_morph`).
    pub chi_so: Vec<u32>,
    /// (nnz,) float32, mét.
    pub delta: Vec<[f32; 3]>,
}

impl KhoMorph {
    pub fn so_morph(&self) -> usize {
        self.ten.len()
    }
}

/// K thanh trượt và cách M morph lấy trọng số từ chúng (CSR theo morph: các trục của morph m).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangThanh {
    /// K tên thanh.
    pub ten: Vec<String>,
    pub nho_nhat: Vec<f64>,
    pub lon_nhat: Vec<f64>,
    pub mac_dinh: Vec<f64>,
    /// K: "charmorph" | "doan_xuong" | "chu_vi" | "mat" | ...
    pub nguon: Vec<String>,
    /// (M,): DON / DUONG / AM / TO_HOP / TAT.
    pub loai: Vec<i8>,
    /// (M+1,)
    pub tr_con_tro: Vec<usize>,
    /// (nnz,): chỉ số thanh trục.
    pub tr_thanh: Vec<u32>,
    /// (nnz,): dấu ±1 (chỉ TO_HOP dùng; loại khác = 1).
    pub tr_dau: Vec<f64>,
}

impl BangThanh {
    pub fn so_thanh(&self) -> usize {
        self.ten.len()
    }
}

/// Thanh meta (CSR theo meta): meta e cộng vào thanh `thanh[a..b]` lượng c1·u nếu u ≥ 0, −c0·u nếu u < 0
/// (u = giá trị meta kẹp [−1, 1]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangMeta {
    /// E tên meta.
    pub ten: Vec<String>,
    /// (E+1,)
    pub con_tro: Vec<usize>,
    pub thanh: Vec<u32>,
    pub c0: Vec<f64>,
    pub c1: Vec<f64>,
}

/// Bộ xương nguồn (`BoXuong` của `kieu.py`): cây + khớp theo đỉnh + trọng số da.
/// `cha[b]` có thể KHÔNG < b (newcharmorph không hứa) — `khung_luat::thu_tu_cha_truoc` sắp lại; gốc: −1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoXuongNguon {
    /// B tên xương (kiểu rigify: "upper_arm.L", "spine.001", "goc"…).
    pub ten: Vec<String>,
    /// (B,), −1 = gốc.
    pub cha: Vec<i32>,
    /// (B,): khớp ở đầu xương (tâm xoay); −1 = gốc toạ độ.
    pub khop_dau: Vec<i32>,
    /// (B,): khớp ở đuôi xương; −1 = không có.
    pub khop_duoi: Vec<i32>,
    /// J tên khớp.
    pub khop_ten: Vec<String>,
    /// (J+1,): khớp j = Σ k_trong_so·đỉnh[k_chi_so] + k_lech[j].
    pub k_con_tro: Vec<usize>,
    pub k_chi_so: Vec<u32>,
    pub k_trong_so: Vec<f64>,
    /// (J,) mét, hệ Python.
    pub k_lech: Vec<DVec3>,
    /// Da CSR theo đỉnh (N+1,), mỗi hàng tổng = 1.
    pub d_con_tro: Vec<usize>,
    pub d_xuong: Vec<u32>,
    pub d_trong_so: Vec<f64>,
}

impl BoXuongNguon {
    pub fn so_xuong(&self) -> usize {
        self.ten.len()
    }
    pub fn n_dinh(&self) -> usize {
        self.d_con_tro.len().saturating_sub(1)
    }
    pub fn so_khop(&self) -> usize {
        self.khop_ten.len()
    }
}

/// Mô hình sinh lưới newcharmorph (`NhanVat` của `kieu.py`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NcmNhanVat {
    pub ten: String,
    /// (T, 3).
    pub tam: Vec<[u32; 3]>,
    /// L tên kiểu thân.
    pub kieu_ten: Vec<String>,
    /// (L, N, 3) float32: toạ độ tuyệt đối từng kiểu thân (hệ Python).
    pub nen: Vec<Vec<[f32; 3]>>,
    /// Chỉ số trong `kieu_ten`.
    pub kieu_mac_dinh: usize,
    /// (L, M): morph m có dùng cho kiểu l không.
    pub bat: Vec<Vec<bool>>,
    pub kho: KhoMorph,
    pub thanh: BangThanh,
    pub meta: BangMeta,
    pub xuong: Option<BoXuongNguon>,
    pub canh_bao: Vec<String>,
}

impl NcmNhanVat {
    pub fn n_dinh(&self) -> usize {
        self.kho.n_dinh
    }
}
