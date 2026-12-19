//! Mảnh ÔM bước theo khung (dời nguyên `OmGoc::moi_ts` + `OmChay::khung_voi` từ `tests/chung_that`): bám da sản phẩm
//! `BamOm` + đẩy áo `DayAoNhanh` dựng một lần ở thân nghỉ, mỗi khung `BamOm::khung` với thân khung chung `ThanKhung`.
//! Tự sở hữu bộ nhớ (không mượn `Manh`).

use crate::bam_mat::ThamSoBamMat;
use crate::bam_om::{BamOm, NhoBamOm, SoBamOm};
use crate::gian_vuot::ThanNghi;
use crate::kieu::{DayAoNhanh, Manh, ThanMac, Vec3, KHOANG_HO};
use crate::om_gioi_han::ThamSoGioiHan;
use crate::than_khung::ThanKhung;
use xuong_kieu::kieu::Mat4;

/// Dựng phần nghỉ của mảnh ôm: (đẩy áo hoặc lỗi, thân nghỉ + cây truy vấn, bám da). `tg` = tham số giới hạn giãn.
pub fn dung_om(m: &Manh, than_nghi: &ThanMac, tg: ThamSoGioiHan) -> (Result<DayAoNhanh, String>, ThanNghi, BamOm) {
    let day0 = DayAoNhanh::moi(&m.dinh, than_nghi.dinh, than_nghi.tam).map_err(|e| format!("DayAoNhanh::moi: {e}"));
    let tn = ThanNghi::moi(than_nghi.dinh, than_nghi.tam);
    let bo = BamOm::moi(&m.dinh, &m.tam, than_nghi, &tn, &ThamSoBamMat::default(), tg);
    (day0, tn, bo)
}

/// Một khung bám da: `bo.khung` rồi cộng số đếm vào `so`. `tk` đã `chuan_bi(than, tam, KHOANG_HO)`.
#[allow(clippy::too_many_arguments)]
pub fn khung_om(bo: &BamOm, dinh0: &[Vec3], mt: &[Mat4], than: &[Vec3], tam: &[[u32; 3]], day: &mut DayAoNhanh, tk: &ThanKhung,
    nho: &mut NhoBamOm, dinh: &mut Vec<Vec3>, so: &mut SoBamOm) {
    assert_eq!(tk.offset().to_bits(), KHOANG_HO.to_bits(), "thân khung chuẩn bị với khoảng hở khác");
    let s = bo.khung(dinh0, mt, than, tam, day, tk, nho, dinh);
    so.khong_huu_han += s.khong_huu_han;
    so.vuot_truoc += s.vuot_truoc;
    so.vuot_sau = s.vuot_sau;
    so.vong += s.vong;
    so.dinh_day += s.dinh_day;
}

/// Mảnh áo ôm đang chạy.
pub struct OmSong {
    dinh0: Vec<Vec3>,
    bo: BamOm,
    day: DayAoNhanh,
    nho: NhoBamOm,
    dinh: Vec<Vec3>,
    /// "DayAoNhanh::moi: ..." nếu dựng đẩy lỗi; Some ⇒ `buoc` trả đỉnh nghỉ.
    pub loi: Option<String>,
    /// Cộng dồn số đếm (chẩn đoán).
    pub so: SoBamOm,
}

impl OmSong {
    /// Dựng ở dáng nghỉ (một lần). `m` = mảnh ĐÃ vừa dáng (`mac_nghi`); tham số mặc định như phép thử.
    pub fn moi(m: &Manh, than_nghi: &ThanMac) -> OmSong {
        let (day0, _tn, bo) = dung_om(m, than_nghi, ThamSoGioiHan::default());
        let (day, loi) = match day0 {
            Ok(d) => (d, None),
            Err(e) => (DayAoNhanh::default(), Some(e)),
        };
        OmSong { dinh0: m.dinh.clone(), bo, day, nho: NhoBamOm::default(), dinh: m.dinh.clone(), loi, so: SoBamOm::default() }
    }

    /// MỘT khung: `mt` = ma trận da khung này, `than`/`tam` = thân đã skin cùng khung, `tk` ĐÃ
    /// `chuan_bi(than, tam, KHOANG_HO)` (một lần mỗi khung cho mọi mảnh ôm). Trả đỉnh áo, hợp lệ tới lần gọi sau.
    pub fn buoc(&mut self, mt: &[Mat4], than: &[Vec3], tam: &[[u32; 3]], tk: &ThanKhung) -> &[Vec3] {
        if self.loi.is_none() {
            khung_om(&self.bo, &self.dinh0, mt, than, tam, &mut self.day, tk, &mut self.nho, &mut self.dinh, &mut self.so);
        }
        &self.dinh
    }

    /// Đỉnh áo của khung gần nhất.
    pub fn dinh(&self) -> &[Vec3] {
        &self.dinh
    }
}
