//! Thân đã chuẩn bị cho MỘT khung của đẩy áo nhanh (VAI-2.7; tối ưu 2026-12-12). Mọi phần chỉ phụ thuộc THÂN —
//! tam giác tính sẵn (`mat_tam`), khớp lại cây hộp bao `OThan`, đánh dấu tam giác nguy (`o_than_nguy`) — tính MỘT
//! lần mỗi khung rồi dùng chung, chỉ đọc, cho mọi mảnh áo (`DayAoNhanh::day_voi`). Trước đây mỗi mảnh tự làm lại
//! phần này mỗi khung (~1 s/mảnh/khung trên thân A 72k tam giác).
//! Điều kiện dùng chung: mọi `DayAoNhanh` phải dựng từ CÙNG thân nghỉ (cùng đỉnh, cùng tam giác) với
//! `ThanKhung::moi` — cây `OThan` khi đó trùng nhau, kết quả trùng từng bit với đường cũ (`DayAoNhanh::day`).

use crate::kieu::Vec3;
use crate::mat_tam::MatTam;
use crate::o_than::OThan;

/// Khoảng xét tam giác nguy (m) theo khoảng hở `offset` của đẩy áo.
#[inline]
pub fn khoang_nguy(offset: f32) -> f32 {
    2.0 * (offset * 1.25 + 5e-4)
}

/// Phần thân của một khung (dựng một lần, `chuan_bi` mỗi khung).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThanKhung {
    pub(crate) mat: Vec<MatTam>,
    pub(crate) o: OThan,
    /// Khoảng hở đã dùng khi đánh dấu nguy (NaN = chưa chuẩn bị).
    pub(crate) offset: f32,
}

impl ThanKhung {
    /// Dựng cây hộp bao từ thân NGHỈ (`dinh`, `tam` như lúc dựng các `DayAoNhanh`). Chưa chuẩn bị khung nào.
    pub fn moi(than_nghi: &[Vec3], than_tam: &[[u32; 3]]) -> ThanKhung {
        ThanKhung::tu_cay(OThan::moi(than_nghi, than_tam))
    }

    pub(crate) fn tu_cay(o: OThan) -> ThanKhung {
        ThanKhung { mat: Vec::new(), o, offset: f32::NAN }
    }

    /// Chuẩn bị cho tư thế `dinh` (cùng topology `tam` lúc dựng): tam giác tính sẵn (chia luồng theo đoạn tam giác,
    /// mỗi tam giác độc lập → trùng bit), khớp lại cây, đánh dấu tam giác nguy trong `khoang_nguy(offset)`.
    pub fn chuan_bi(&mut self, dinh: &[Vec3], tam: &[[u32; 3]], offset: f32) {
        dung_mat_song_song(dinh, tam, &mut self.mat);
        self.o.khop(dinh, tam, &self.mat);
        self.o.danh_dau_nguy(khoang_nguy(offset), dinh, tam, &self.mat);
        self.offset = offset;
    }

    /// Đã có cây hộp bao (dựng bằng `moi` trên thân có tam giác).
    pub fn co_cay_dung(&self) -> bool {
        !self.o.nut.is_empty()
    }

    /// Số tam giác đã chuẩn bị.
    pub fn so_tam(&self) -> usize {
        self.mat.len()
    }

    /// Thân khung này có tam giác nguy (nếp gập / chạm) không.
    pub fn co_nguy(&self) -> bool {
        self.o.co_nguy
    }

    /// Khoảng hở của lần chuẩn bị gần nhất (NaN = chưa).
    pub fn offset(&self) -> f32 {
        self.offset
    }
}

/// Số tam giác tối thiểu mỗi luồng khi tính `mat` (dưới mức này tạo luồng không lợi).
const TAM_MOI_LUONG: usize = 16384;

/// `mat_tam::dung_mat` chia luồng (`std::thread::scope`); kết quả không phụ thuộc số luồng.
fn dung_mat_song_song(dinh: &[Vec3], tam: &[[u32; 3]], mat: &mut Vec<MatTam>) {
    mat.clear();
    mat.resize(tam.len(), MatTam::default());
    let k = so_luong().clamp(1, (tam.len() / TAM_MOI_LUONG).max(1));
    let co = tam.len().div_ceil(k).max(1);
    let lam = |ra: &mut [MatTam], vao: &[[u32; 3]]| {
        for (m, t) in ra.iter_mut().zip(vao) {
            let [a, b, c] = t.map(|i| dinh[i as usize]);
            *m = MatTam::moi(a, b, c);
        }
    };
    std::thread::scope(|s| {
        for (ra, vao) in mat.chunks_mut(co).zip(tam.chunks(co)) {
            s.spawn(move || lam(ra, vao));
        }
    });
}

/// Số luồng phần cứng.
pub fn so_luong() -> usize {
    std::thread::available_parallelism().map_or(1, |x| x.get())
}
