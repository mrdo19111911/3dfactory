//! BẢN THAM CHIẾU: chép nguyên từ cat_k.rs + cat_k/mau.rs + cat_k/qp.rs TRƯỚC khi tối ưu (chỉ thay chia_chay bằng vòng tuần tự). Chỉ dùng cho test.
#![allow(dead_code, unused_imports)]
#[path = "cu/mau.rs"]
mod mau;
#[path = "cu/qp.rs"]
mod qp;


use glam::DVec3;
use xuong_kieu::kieu::{BoKhung, Da};

/// Số xương/đỉnh mặc định khi cắt (đã chốt). Đo trên Antonia + phụ (174 xương), lệch LBS lớn nhất trên 17 tư thế
/// chuẩn: k=4 2,588 mm (không đạt đích 1 mm), k=5 0,833 mm, k=6 0,179 mm (w bỏ lớn nhất 3,94 %). Ba tư thế ngoài
/// bộ 17 của `thu_cheo`: k=4 tới 2,78 mm, k=5 0,70 mm, k=6 0,20 mm; bộ thử chéo rộng hơn (điều phối đo): k=5 vẫn tới
/// 1,74 mm, k=6 ≤ 0,10 mm → chọn 6.
pub const K_MAC_DINH: usize = 6;
/// Trần số tập con C(m, k) duyệt mỗi hàng (nơi duy nhất đặt số này; dùng ở `mot_hang`). Vượt → chỉ cho giữ trong m'
/// xương nặng nhất, m' lớn nhất có C(m', k) ≤ trần (Q vẫn tính đủ hàng). Mục đích: chặn thời gian cắt của hàng có
/// quá nhiều xương (vd C(20, 6) = 38 760 tập). Đổi số này có thể đổi kết quả cắt — phải đo lại nền
/// (`xuong-do-da/tests/nen_cat.rs` khoá trùng bit với Python; bản Python giữ cùng trần ở
/// `vang_py/_sinh_da_do_nen_cat.py::TO_HOP_TOI_DA`, phải đổi cả hai).
pub const TO_HOP_TOI_DA: usize = 5000;
/// Trọng số khớp ≤ ngưỡng này coi như 0 (bỏ khỏi hàng).
const NHO: f64 = 1e-7;

/// Tham số luật (mặc định = luật chốt; chỉ để thử độ nhạy).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinh {
    /// Số mẫu tư thế ngẫu nhiên.
    pub so_mau: usize,
    /// Biên độ xoay (rad).
    pub goc: f64,
    /// Biên độ dời của xương phụ sửa khớp (tỉ lệ dài của nó).
    pub doi: f64,
    /// Bán kính dò quanh điểm ước (tỉ lệ cỡ khung).
    pub ban_kinh_do: f64,
    /// Độ lệch phần xoay f giữa các xương phụ cùng xương dẫn (f = f_họ ± lech_f).
    pub lech_f: f64,
    /// Xác suất mỗi nguồn (xương chính/xoắn) xoay trong một mẫu.
    pub ti_le_hoat: f64,
    /// true: cực tiểu sai lệch LỚN NHẤT trên các mẫu; false: trung bình bậc hai.
    pub minimax: bool,
    /// Hạt giống.
    pub hat: u64,
}

impl Default for CauHinh {
    fn default() -> Self {
        CauHinh { so_mau: 256, goc: 60f64.to_radians(), doi: 0.15, ban_kinh_do: 0.05, lech_f: 0.1, ti_le_hoat: 0.5, minimax: true, hat: 0x5EED_CA7C }
    }
}

/// Số đo của một lần cắt (xem đầu file).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThongKeCat {
    /// Trọng số bỏ khỏi hàng thuộc xương ngoài khung, lớn nhất trên một đỉnh.
    pub mat_max: f32,
    /// Tổng trọng số bị dời đi (Σ max(0, w − x)) lớn nhất trên một đỉnh.
    pub don_max: f32,
    /// Trọng số của các xương bị bỏ khỏi hàng lớn nhất trên một đỉnh — "w cắt" nghĩa gốc.
    pub bo_max: f32,
}

/// Trả (da mới, w BỎ lớn nhất trên một đỉnh = `bo_max`, nghĩa gốc "w cắt"). w mất/dời: `cat_k_chi_tiet`.
pub fn cat_k(da: &Da, khung: &BoKhung, k: usize) -> (Da, f32) {
    let (d, tk) = cat_k_chi_tiet(da, khung, k);
    (d, tk.bo_max)
}

/// Như `cat_k` nhưng trả đủ số đo.
pub fn cat_k_chi_tiet(da: &Da, khung: &BoKhung, k: usize) -> (Da, ThongKeCat) {
    cat_k_cau_hinh(da, khung, k, &CauHinh::default())
}

/// Như `cat_k_chi_tiet` với tham số luật tuỳ chọn.
pub fn cat_k_cau_hinh(da: &Da, khung: &BoKhung, k: usize, ch: &CauHinh) -> (Da, ThongKeCat) {
    cat_k_voi_dinh(da, khung, k, ch, None)
}

/// Như `cat_k_cau_hinh`; biết toạ độ đỉnh nghỉ (`dinh`) thì dò quanh đỉnh thật thay vì điểm ước.
pub fn cat_k_voi_dinh(da: &Da, khung: &BoKhung, k: usize, ch: &CauHinh, dinh: Option<&[glam::Vec3]>) -> (Da, ThongKeCat) {
    let (goc, _) = da.cat_k(0);
    let mut tk = ThongKeCat::default();
    if k == 0 {
        return (goc, tk);
    }
    let dai: Vec<usize> = (0..goc.so_dinh()).filter(|&i| goc.hang(i).0.len() > k).collect();
    let mut moi: Vec<Vec<f64>> = vec![Vec::new(); dai.len()];
    if !dai.is_empty() {
        let mh = mau::MoHinh::moi(khung, ch);
        let rho = ch.ban_kinh_do * mh.co();
        for (o, r) in moi.iter_mut().enumerate() {
            *r = mot_hang(&goc, dai[o], &mh, rho, k, dinh.map(|d| d[dai[o]].as_dvec3()), ch.minimax);
        }
    }
    let n = khung.so_xuong();
    let mut ra = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    let mut j = 0;
    for i in 0..goc.so_dinh() {
        let (xs, ws) = goc.hang(i);
        if xs.len() <= k {
            ra.xuong.extend_from_slice(xs);
            ra.trong_so.extend_from_slice(ws);
            ra.con_tro.push(ra.xuong.len() as u32);
            continue;
        }
        let x = &moi[j];
        j += 1;
        let (mut bo, mut don, mut mat) = (0.0f64, 0.0f64, 0.0f64);
        for (t, (&b, &w)) in xs.iter().zip(ws).enumerate() {
            let w = w as f64;
            don += (w - x[t]).max(0.0);
            if x[t] <= NHO {
                bo += w;
                if b as usize >= n {
                    mat += w;
                }
            }
        }
        tk.bo_max = tk.bo_max.max(bo as f32);
        tk.don_max = tk.don_max.max(don as f32);
        tk.mat_max = tk.mat_max.max(mat as f32);
        ghi_hang(&mut ra, xs, x);
    }
    (ra, tk)
}

/// Trọng số mới (theo vị trí trong hàng) của hàng `i` (m > k).
fn mot_hang(goc: &Da, i: usize, mh: &mau::MoHinh, rho: f64, k: usize, that: Option<DVec3>, minimax: bool) -> Vec<f64> {
    let (xs, ws) = goc.hang(i);
    let ws: Vec<f64> = ws.iter().map(|&w| w as f64).collect();
    let p0 = that.unwrap_or_else(|| mh.uoc_dinh(xs, &ws));
    let mut do_ = vec![(p0, 1.0)];
    for a in [DVec3::X, DVec3::Y, DVec3::Z] {
        do_.push((p0 + a * rho, 1.0 / 6.0));
        do_.push((p0 - a * rho, 1.0 / 6.0));
    }
    let mut qs = mh.q_mau(xs, &ws, &do_);
    if !minimax {
        qs = vec![qs.iter().fold(vec![vec![0.0; xs.len()]; xs.len()], |mut a, q| {
            a.iter_mut().flatten().zip(q.iter().flatten()).for_each(|(x, y)| *x += y);
            a
        })];
    }
    // Quá nhiều tập con → chỉ cho giữ trong m' xương nặng nhất (hàng đã sắp giảm dần).
    let mut m2 = xs.len();
    while m2 > k && qp::so_tap(m2, k) > TO_HOP_TOI_DA {
        m2 -= 1;
    }
    let duoc: Vec<usize> = if m2 < xs.len() { (0..m2).collect() } else { Vec::new() };
    qp::minimax(&qs, &ws, k, &duoc).0
}

/// Ghi hàng: các vị trí x > 0, sắp ổn định giảm dần, chuẩn hoá Σ = 1 (f64).
fn ghi_hang(ra: &mut Da, xs: &[u32], x: &[f64]) {
    let mut thu_tu: Vec<usize> = (0..xs.len()).filter(|&t| x[t] > NHO).collect();
    thu_tu.sort_by(|&a, &b| x[b].total_cmp(&x[a]));
    let tong: f64 = thu_tu.iter().map(|&t| x[t]).sum();
    for &t in &thu_tu {
        ra.xuong.push(xs[t]);
        ra.trong_so.push((x[t] / tong) as f32);
    }
    ra.con_tro.push(ra.xuong.len() as u32);
}

