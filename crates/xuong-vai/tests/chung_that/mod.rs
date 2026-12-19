//! Phần dùng chung của test đầu-cuối THẬT (VAI-3.5 `dau_cuoi`, VAI-3.6 `toan_kho`): chạy trọn đường ống một
//! bộ đồ của kho trên thân A, 6 tư thế: phân loại → vừa dáng → da/ghim → mô phỏng (mảnh rộng qua proxy XPBD)
//! / đẩy áo (mảnh ôm) → đo. Danh sách bộ CHỈ lấy qua `nap_kho` (bộ loại cứng không bao giờ xuất hiện).
//! Cách dùng: test khai `mod chung_vua; mod chung_that;` (chung_vua do `vua_dang.rs` dùng, KHÔNG sửa).
#![allow(dead_code)]

pub mod bo;
pub mod buoc;
pub mod cung;
pub mod kho;
pub mod om;
pub mod phien;
pub mod rong;
pub mod tu_the;

use std::fmt::Write as _;
use std::path::PathBuf;

/// Khung hình mỗi giây của phép thử (một nguồn: `xuong_vai::mac_khung`).
pub use xuong_vai::mac_khung::DT;
/// Ngưỡng đạt toàn kho: xuyên max (mm) và giãn (tỉ lệ).
pub const XUYEN_MAX_MM: f32 = 5.0;
pub const GIAN_MAX: f32 = 0.05;
/// Đỉnh mảnh rộng tính là xuyên khi sâu hơn ngưỡng này (m) — như VAI-3.3.
pub const NGUONG_RONG: f32 = 0.001;

/// Số đo phụ của mảnh ôm (mảnh rộng để 0): vượt p99 (a), vượt (b) = bỏ cạnh áo không dài hơn nghỉ, giãn THÔ max, giãn
/// của THÂN (cùng thước thô). Gộp = max. `SoManh::gian` của mảnh ôm là VƯỢT max (a); mảnh rộng vẫn là giãn thô.
#[derive(Clone, Copy, Debug, Default)]
pub struct Phu {
    pub vuot_p99: f32,
    pub vuot_b_p99: f32,
    pub vuot_b_max: f32,
    pub tho: f32,
    pub than: f32,
}

impl Phu {
    pub fn gop(&mut self, o: &Phu) {
        self.vuot_p99 = self.vuot_p99.max(o.vuot_p99);
        self.vuot_b_p99 = self.vuot_b_p99.max(o.vuot_b_p99);
        self.vuot_b_max = self.vuot_b_max.max(o.vuot_b_max);
        self.tho = self.tho.max(o.tho);
        self.than = self.than.max(o.than);
    }
}

/// Kết quả một mảnh ở MỘT tư thế (đã lấy max qua khung nếu là giãn).
#[derive(Clone, Debug, Default)]
pub struct SoManh {
    pub so_dinh: u32,
    pub dinh_xuyen: u32,
    pub xuyen_max_mm: f32,
    /// Giãn lớn nhất (tỉ lệ, 0.05 = 5 %).
    pub gian: f32,
    pub phu: Phu,
    pub khong_huu_han: u32,
    /// Băm bit đỉnh cuối.
    pub bam: u64,
    /// Tổng thời gian xử lý mảnh (ms) và số khung.
    pub ms: f64,
    pub khung: u32,
    pub loi: Option<String>,
    /// Mảnh cứng: tịnh tiến đẩy ra khỏi thân (mm); mảnh khác 0.
    pub day_mm: f32,
}

/// Kết quả một tư thế của cả bộ.
#[derive(Clone, Debug, Default)]
pub struct SoTuThe {
    pub ten: String,
    pub dinh_xuyen: u32,
    pub xuyen_max_mm: f32,
    pub gian: f32,
    pub phu: Phu,
}

/// Kết quả một bộ (gộp mọi mảnh Om/Rong/Cung × 6 tư thế).
#[derive(Clone, Debug, Default)]
pub struct SoBo {
    pub ten: String,
    pub glb: String,
    pub om: usize,
    pub rong: usize,
    pub cung: usize,
    pub so_dinh: u32,
    pub dinh_xuyen: u32,
    pub xuyen_max_mm: f32,
    pub gian: f32,
    pub phu: Phu,
    pub khong_huu_han: u32,
    /// Kiểm đầu vào: tổng số mảnh của bộ và mảnh ôm bị loại vì không nằm trên thân (tên, trung vị |kc| m).
    pub manh_tong: usize,
    pub manh_hong: Vec<(String, f32)>,
    pub ms_khung: f64,
    pub bam: u64,
    pub tu_the: Vec<SoTuThe>,
    pub ly_do: Vec<String>,
    /// Mảnh Cung đã đo (tư thế, tên mảnh, số đo) — đã gộp vào số của bộ; giữ riêng để in/CSV.
    pub cung_do: Vec<(String, String, SoManh)>,
}

impl SoBo {
    /// Đạt tiêu chí VAI-3.6: 0 đỉnh xuyên, xuyên max ≤ 5 mm, giãn ≤ 5 %, không lỗi.
    pub fn dat(&self) -> bool {
        self.ly_do.is_empty()
    }

    /// Điền `ly_do` theo ngưỡng (gọi sau khi gộp xong).
    pub fn chot(&mut self) {
        if self.dinh_xuyen > 0 {
            self.ly_do.push(format!("{} đỉnh xuyên", self.dinh_xuyen));
        }
        if !(self.xuyen_max_mm <= XUYEN_MAX_MM) {
            self.ly_do.push(format!("xuyên max {:.2} mm > {XUYEN_MAX_MM}", self.xuyen_max_mm));
        }
        if !(self.gian <= GIAN_MAX) {
            self.ly_do.push(format!("giãn/vượt {:.2} % > {}", self.gian * 100.0, GIAN_MAX * 100.0));
        }
        if self.khong_huu_han > 0 {
            self.ly_do.push(format!("{} đỉnh không hữu hạn", self.khong_huu_han));
        }
    }

    /// Dòng CSV (đúng cột `TIEU_DE`).
    pub fn dong_csv(&self, lap_lai: Option<bool>) -> String {
        let mut s = String::new();
        let hong = self.manh_hong.iter().map(|(t, d)| format!("{t} {:.1} cm", d * 100.0)).collect::<Vec<_>>().join("; ");
        let ld = self.ly_do.join("; ").replace('"', "'");
        let ll = lap_lai.map_or(String::from("-"), |b| (b as u8).to_string());
        let _ = write!(s, "{},{},{},{},{},{},{},{:.3},{:.3},{:.3},{},{:016x},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{}/{},\"{hong}\",\"{ld}\"", self.ten, self.glb, self.om, self.rong,
            self.cung, self.so_dinh, self.dinh_xuyen, self.xuyen_max_mm, self.gian * 100.0, self.ms_khung, self.khong_huu_han,
            self.bam, ll, self.dat() as u8, self.phu.vuot_p99 * 100.0, self.phu.vuot_b_p99 * 100.0, self.phu.vuot_b_max * 100.0, self.phu.tho * 100.0, self.phu.than * 100.0, self.manh_tong - self.manh_hong.len(), self.manh_tong);
        let c = self.cung_do.iter().fold((0u32, 0f32, 0f32, 0f32), |a, (_, _, s)| (a.0.max(s.dinh_xuyen), a.1.max(s.xuyen_max_mm), a.2.max(s.gian), a.3.max(s.day_mm)));
        let _ = write!(s, ",{},{:.3},{:.6},{:.1}", c.0, c.1, c.2 * 100.0, c.3);
        s
    }
}

/// Tiêu đề CSV khớp `SoBo::dong_csv`.
pub const TIEU_DE: &str = "bo,glb,manh_om,manh_rong,manh_cung,so_dinh,so_dinh_xuyen,xuyen_max_mm,gian_pct,ms_khung,khong_huu_han,bam,lap_lai_bit,dat,vuot_p99_pct,vuot_b_p99_pct,vuot_b_max_pct,gian_tho_pct,gian_than_pct,manh_hop_le,manh_hong,ly_do,cung_dinh_xuyen,cung_xuyen_max_mm,cung_doi_canh_pct,cung_day_max_mm\n";

/// Nạp thân A cho test `#[ignore]` chạy rõ ràng: thiếu dữ liệu thì THẤT BẠI (không `return` xanh giả).
pub fn than_bat_buoc() -> bo::ThanThat {
    bo::ThanThat::nap().unwrap_or_else(|| panic!("THIẾU DỮ LIỆU: không nạp được thân A (nap_than_a); test này chạy rõ nên không được bỏ qua êm"))
}

/// Như `than_bat_buoc` nhưng cho test thường: thiếu thân A là ĐỎ; chỉ trả None (bỏ qua) khi `XUONG_CHO_THIEU_THAN_A=1`.
pub fn than_hoac_bo_qua() -> Option<bo::ThanThat> {
    crate::chung_vua::bat_buoc(bo::ThanThat::nap(), "không nạp được thân A (ThanThat::nap)")
}

/// Thư mục ra `xuong/_thu/vai/` (tạo nếu thiếu).
pub fn thu_muc_ra() -> PathBuf {
    let d = crate::chung_vua::goc_du_an().join("xuong").join("_thu").join("vai");
    std::fs::create_dir_all(&d).expect("tạo _thu/vai");
    d
}

/// Băm FNV-1a của dãy đỉnh (so lặp lại bit).
pub fn bam_dinh(dinh: &[xuong_vai::kieu::Vec3], mut h: u64) -> u64 {
    if h == 0 {
        h = 0xcbf2_9ce4_8422_2325;
    }
    for p in dinh {
        for x in p.to_array() {
            for b in x.to_bits().to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    h
}

/// Giãn cạnh lớn nhất (tỉ lệ) của `dinh` so với `goc` trên cạnh tam giác dài ≥ 1 mm ở `goc`.
pub fn gian_canh_max(dinh: &[xuong_vai::kieu::Vec3], goc: &[xuong_vai::kieu::Vec3], tam: &[[u32; 3]]) -> f32 {
    let mut m = 0.0f32;
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = goc[a].distance(goc[b]);
            if l0 >= 1e-3 {
                let l = dinh[a].distance(dinh[b]);
                m = m.max((l - l0) / l0);
            }
        }
    }
    m
}
