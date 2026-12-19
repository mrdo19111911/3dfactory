//! Cổng MAT-10.1 (tổng kiểm miền MẶT): kiểu chỉ số + kết quả cổng + bảng in + mã thoát.
//! Interface cho `examples/do_mat.rs`; đo thật nằm ở `cong_mat_do` (trong tiến trình) và `cong_mat_test` (chạy test
//! thật của các crate MAT con). Không đặt ngưỡng ở đây: mọi số nhận từ lời `ke_hoach/04_mat.md` do chỗ gọi truyền vào.

/// Chiều so của ngưỡng.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NguongCong {
    ToiDa(f64),
    ToiThieu(f64),
    Khoang(f64, f64),
    /// Đúng bằng (số đếm: 52 núm, 0 xuyên).
    Bang(f64),
    /// Không có số, chỉ có đạt/trượt (kết quả của một test thật).
    Khong,
}

/// Kết luận một chỉ số.
#[derive(Clone, Debug, PartialEq)]
pub enum TrangThai {
    Dat,
    Truot,
    /// Chưa chạy (thiếu cờ, thiếu dữ liệu, phụ thuộc chưa xong): kèm lý do.
    ChuaChay(String),
}

/// Một số đo máy đọc được, in từ test thật bằng dòng `DO <khoa>=<số> [don_vi]` (xem `cong_mat_chay`).
#[derive(Clone, Debug, PartialEq)]
pub struct SoDo {
    pub khoa: String,
    pub so: f64,
    pub don_vi: String,
}

/// Một dòng của bảng cổng.
#[derive(Clone, Debug, PartialEq)]
pub struct ChiSo {
    /// Mục kế hoạch sinh ra ý này (vd "MAT-7.1").
    pub muc: &'static str,
    pub ten: String,
    pub gia_tri: Option<f64>,
    pub nguong: NguongCong,
    pub don_vi: &'static str,
    pub trang_thai: TrangThai,
    pub ghi_chu: String,
    /// Số đo lấy từ dòng `DO ...` của test thật (rỗng với ý đo trong tiến trình hoặc ý chưa chạy).
    pub so_do: Vec<SoDo>,
}

/// So `x` với ngưỡng; `Khong` không so được số → None.
pub fn so_nguong(nguong: NguongCong, x: f64) -> Option<bool> {
    if x.is_nan() {
        return Some(false);
    }
    match nguong {
        NguongCong::ToiDa(a) => Some(x <= a),
        NguongCong::ToiThieu(a) => Some(x >= a),
        NguongCong::Khoang(a, b) => Some(x >= a && x <= b),
        NguongCong::Bang(a) => Some(x == a),
        NguongCong::Khong => None,
    }
}

impl ChiSo {
    /// Chỉ số đo được bằng số: đạt/trượt theo ngưỡng (`Khong` + có số → trượt vì không kết luận được).
    pub fn do_so(muc: &'static str, ten: &str, x: f64, nguong: NguongCong, don_vi: &'static str) -> ChiSo {
        let dat = so_nguong(nguong, x).unwrap_or(false);
        let trang_thai = if dat { TrangThai::Dat } else { TrangThai::Truot };
        ChiSo { muc, ten: ten.to_string(), gia_tri: Some(x), nguong, don_vi, trang_thai, ghi_chu: String::new(), so_do: Vec::new() }
    }

    /// Chỉ số chỉ có đạt/trượt (kết quả test thật) kèm ghi chú.
    pub fn dat_truot(muc: &'static str, ten: &str, dat: bool, ghi_chu: String) -> ChiSo {
        let trang_thai = if dat { TrangThai::Dat } else { TrangThai::Truot };
        ChiSo { muc, ten: ten.to_string(), gia_tri: None, nguong: NguongCong::Khong, don_vi: "", trang_thai, ghi_chu, so_do: Vec::new() }
    }

    /// Chỉ số chưa chạy, kèm lý do.
    pub fn chua_chay(muc: &'static str, ten: &str, ly_do: &str) -> ChiSo {
        let (nguong, trang_thai) = (NguongCong::Khong, TrangThai::ChuaChay(ly_do.to_string()));
        ChiSo { muc, ten: ten.to_string(), gia_tri: None, nguong, don_vi: "", trang_thai, ghi_chu: String::new(), so_do: Vec::new() }
    }

    pub fn nhan(&self) -> &'static str {
        match self.trang_thai {
            TrangThai::Dat => "ĐẠT",
            TrangThai::Truot => "TRƯỢT",
            TrangThai::ChuaChay(_) => "CHƯA CHẠY",
        }
    }
}

/// Kết quả cả cổng.
#[derive(Clone, Debug, Default)]
pub struct KetQuaCong {
    pub chi_so: Vec<ChiSo>,
}

impl KetQuaCong {
    fn dem(&self, f: impl Fn(&TrangThai) -> bool) -> usize {
        self.chi_so.iter().filter(|c| f(&c.trang_thai)).count()
    }
    pub fn so_dat(&self) -> usize {
        self.dem(|t| *t == TrangThai::Dat)
    }
    pub fn so_truot(&self) -> usize {
        self.dem(|t| *t == TrangThai::Truot)
    }
    pub fn so_chua_chay(&self) -> usize {
        self.dem(|t| matches!(t, TrangThai::ChuaChay(_)))
    }
    /// 0 = mọi ý đạt; 1 = có ý trượt; 2 = không trượt nhưng còn ý chưa chạy (cổng chưa đạt, không được tính là đạt).
    pub fn ma_thoat(&self) -> i32 {
        if self.so_truot() > 0 {
            1
        } else if self.so_chua_chay() > 0 || self.chi_so.is_empty() {
            2
        } else {
            0
        }
    }

    pub fn so_va_nguong(c: &ChiSo) -> String {
        let n = match c.nguong {
            NguongCong::ToiDa(a) => format!("<= {a}"),
            NguongCong::ToiThieu(a) => format!(">= {a}"),
            NguongCong::Khoang(a, b) => format!("[{a}; {b}]"),
            NguongCong::Bang(a) => format!("= {a}"),
            NguongCong::Khong => "-".to_string(),
        };
        let v = c.gia_tri.map_or("-".to_string(), |x| format!("{x:.4}"));
        format!("{v} {} (ngưỡng {n})", c.don_vi)
    }

    /// Bảng chữ: mỗi dòng `[nhãn] mục | tên | số (ngưỡng) | ghi chú / lý do`, cuối là dòng tổng.
    pub fn in_bang(&self) -> String {
        let mut s = String::new();
        for c in &self.chi_so {
            let ghi = match &c.trang_thai {
                TrangThai::ChuaChay(l) => l.clone(),
                _ => c.ghi_chu.clone(),
            };
            s += &format!("[{:<9}] {:<8} | {} | {} | {}\n", c.nhan(), c.muc, c.ten, Self::so_va_nguong(c), ghi);
            for d in &c.so_do {
                s += &format!("             DO {}={} {}\n", d.khoa, d.so, d.don_vi);
            }
        }
        s += &format!(
            "TỔNG: {} đạt, {} trượt, {} chưa chạy -> mã thoát {}\n",
            self.so_dat(),
            self.so_truot(),
            self.so_chua_chay(),
            self.ma_thoat()
        );
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_nguong_dung_chieu() {
        assert_eq!(so_nguong(NguongCong::ToiDa(1.5), 1.5), Some(true));
        assert_eq!(so_nguong(NguongCong::ToiDa(1.5), 1.6), Some(false));
        assert_eq!(so_nguong(NguongCong::ToiThieu(52.0), 51.0), Some(false));
        assert_eq!(so_nguong(NguongCong::Khoang(22.0, 30.0), 26.0), Some(true));
        assert_eq!(so_nguong(NguongCong::Bang(0.0), 0.0), Some(true));
        assert_eq!(so_nguong(NguongCong::Khong, 1.0), None);
        assert_eq!(so_nguong(NguongCong::ToiDa(1.0), f64::NAN), Some(false), "NaN không bao giờ đạt");
    }

    #[test]
    fn ma_thoat_theo_trang_thai() {
        let dat = ChiSo::do_so("MAT-X", "a", 1.0, NguongCong::ToiDa(2.0), "mm");
        let truot = ChiSo::do_so("MAT-X", "b", 3.0, NguongCong::ToiDa(2.0), "mm");
        let chua = ChiSo::chua_chay("MAT-X", "c", "cờ tắt");
        let kq = |v: Vec<ChiSo>| KetQuaCong { chi_so: v };
        assert_eq!(kq(vec![dat.clone()]).ma_thoat(), 0);
        assert_eq!(kq(vec![dat.clone(), chua.clone()]).ma_thoat(), 2);
        assert_eq!(kq(vec![dat, chua, truot]).ma_thoat(), 1, "trượt thắng chưa chạy");
        assert_eq!(KetQuaCong::default().ma_thoat(), 2, "rỗng không phải đạt");
    }

    #[test]
    fn bang_in_du_dong_va_tong() {
        let kq = KetQuaCong {
            chi_so: vec![
                ChiSo::do_so("MAT-7.1", "tốc độ", 0.4, NguongCong::ToiDa(1.5), "ms"),
                ChiSo::chua_chay("MAT-6.3", "phối hợp", "cờ tắt"),
                ChiSo::dat_truot("MAT-5.6", "môi", false, "FAILED x".into()),
            ],
        };
        let b = kq.in_bang();
        assert_eq!(b.lines().count(), 4);
        assert!(b.contains("[ĐẠT") && b.contains("[CHƯA CHẠY") && b.contains("[TRƯỢT"));
        assert!(b.contains("1 đạt, 1 trượt, 1 chưa chạy -> mã thoát 1"));
    }
}
