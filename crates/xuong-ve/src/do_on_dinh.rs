//! Số đo ổn định của bộ đo (XEM-8.1, tách từ `bo_do.rs`): gom theo cửa sổ `KHUNG_MOI_CUA_SO` khung, trung vị
//! (và nhỏ nhất) các cửa sổ. Thuần, không cấp phát mỗi khung.

use crate::bo_do::KHUNG_MOI_CUA_SO;

/// Gom số đo theo cửa sổ `KHUNG_MOI_CUA_SO` khung, trả trung vị các cửa sổ (không cấp phát mỗi khung:
/// chỉ thêm một số mỗi cửa sổ).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoOnDinh {
    /// Tổng trong cửa sổ đang gom: [ms gắn da, lần gắn da, ms ghi GPU, ms vẽ].
    gom: [f64; 4],
    so_khung: u32,
    /// Trung bình từng cửa sổ đã đủ khung (gắn da: chỉ cửa sổ có báo, tính theo lần).
    gan_da: Vec<f64>,
    ghi_gpu: Vec<f64>,
    ve: Vec<f64>,
}

impl DoOnDinh {
    /// Thêm một khung.
    pub fn them(&mut self, ms_ghi_gpu: f64, ms_ve: f64, ms_gan_da: f64, lan_gan_da: u64) {
        let g = &mut self.gom;
        (g[0], g[1], g[2], g[3]) = (g[0] + ms_gan_da, g[1] + lan_gan_da as f64, g[2] + ms_ghi_gpu, g[3] + ms_ve);
        self.so_khung += 1;
        if self.so_khung >= KHUNG_MOI_CUA_SO {
            self.chot();
        }
    }

    /// Đóng cửa sổ đang gom (nếu có khung) thành một mẫu.
    fn chot(&mut self) {
        if self.so_khung == 0 {
            return;
        }
        let [ms_da, lan, ghi, ve] = std::mem::take(&mut self.gom);
        let n = std::mem::take(&mut self.so_khung) as f64;
        if lan > 0.0 {
            self.gan_da.push(ms_da / lan);
        }
        self.ghi_gpu.push(ghi / n);
        self.ve.push(ve / n);
    }

    /// Số cửa sổ đã đủ.
    pub fn so_cua_so(&self) -> usize {
        self.ve.len()
    }

    /// [ms gắn da, ms ghi GPU, ms vẽ] = NHỎ NHẤT các cửa sổ (cửa sổ ít bị máy tải chen nhất — cho dòng
    /// không-vsync, ít nhiễu hơn trung vị khi máy bận). Không có khung nào → None.
    pub fn nho_nhat(&self) -> Option<[f64; 3]> {
        let mut t = self.clone();
        if t.so_cua_so() == 0 {
            t.chot();
        }
        let m = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
        (t.so_cua_so() > 0).then(|| [if t.gan_da.is_empty() { 0.0 } else { m(&t.gan_da) }, m(&t.ghi_gpu), m(&t.ve)])
    }

    /// [ms gắn da, ms ghi GPU, ms vẽ] = trung vị các cửa sổ. Chưa đủ cửa sổ nào thì dùng cửa sổ đang gom; không
    /// có khung nào → None. Cửa sổ dở cuối bị bỏ khi đã có cửa sổ đủ (ít khung hơn → nhiễu hơn).
    pub fn trung_vi(&self) -> Option<[f64; 3]> {
        let mut t = self.clone();
        if t.so_cua_so() == 0 {
            t.chot();
        }
        (t.so_cua_so() > 0).then(|| [trung_vi(&mut t.gan_da), trung_vi(&mut t.ghi_gpu), trung_vi(&mut t.ve)])
    }
}

/// Trung vị (0 nếu rỗng; NaN xếp cuối).
fn trung_vi(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

