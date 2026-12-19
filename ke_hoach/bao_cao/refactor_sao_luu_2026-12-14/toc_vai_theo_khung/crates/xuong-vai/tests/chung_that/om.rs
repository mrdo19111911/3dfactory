//! Mảnh ÔM trong phép thử thật: bám da mỗi khung qua ĐÚNG hàm sản phẩm `bam_om::BamOm::khung` (LBS mượt + bám mặt
//! thân → đẩy áo → loang + đẩy lại → giới hạn giãn theo da, khởi động ấm → đẩy cuối) → đo cuối tư thế (xuyên thân hiển
//! thị theo mặt nạ ẩn, giãn cạnh so với dáng nghỉ đã vừa). `da` (`chuyen_trong_so`) giữ cho chẩn đoán / xuất.
//! Tối ưu 2026-12-12: `DayAoNhanh` dựng MỘT lần mỗi mảnh (`OmGoc`), mỗi tư thế sao chép bản gốc (trùng bit với
//! dựng lại); mỗi khung dùng thân khung chung `ThanKhung` (`khung_voi`) thay vì mỗi mảnh tự chuẩn bị thân.

use super::{bam_dinh, gian_canh_max, SoManh};
use std::time::Instant;
use xuong_kieu::kieu::{Da, Mat4};
use xuong_vai::bam_mat::ThamSoBamMat;
use xuong_vai::bam_om::{BamOm, NhoBamOm, SoBamOm};
use xuong_vai::chuyen_trong_so::chuyen_trong_so;
use xuong_vai::do_xuyen::thu_do_xuyen_than;
use xuong_vai::gian_vuot::{do_canh, tong_hop, tong_hop_loc, ThamSoVuot, ThanNghi};
use xuong_vai::kieu::{DayAoNhanh, Manh, ThanMac, TruongKc, Vec3, KHOANG_HO};
use xuong_vai::om_gioi_han::ThamSoGioiHan;
use xuong_vai::than_khung::ThanKhung;

/// Mảnh ôm đã gắn da + đẩy áo dựng ở dáng nghỉ (dựng một lần cho cả bộ).
pub struct OmGoc<'a> {
    pub m: &'a Manh,
    pub da: Da,
    /// Thân nghỉ + cây truy vấn cho thước giãn vượt thân (dựng một lần mỗi mảnh).
    pub than_nghi: ThanNghi,
    day0: Result<DayAoNhanh, String>,
    /// Bám da sản phẩm (bám mặt thân + giới hạn giãn theo da).
    pub bo: BamOm,
}

impl<'a> OmGoc<'a> {
    pub fn moi(m: &'a Manh, than_nghi: &ThanMac) -> OmGoc<'a> {
        OmGoc::moi_ts(m, than_nghi, ThamSoGioiHan::default())
    }

    /// Như `moi` với tham số giới hạn giãn (`bat = false` (mặc định) hoặc `vong = 0` = tắt; dùng cho chẩn đoán tắt/bật).
    pub fn moi_ts(m: &'a Manh, than_nghi: &ThanMac, tg: ThamSoGioiHan) -> OmGoc<'a> {
        let day0 = DayAoNhanh::moi(&m.dinh, than_nghi.dinh, than_nghi.tam).map_err(|e| format!("DayAoNhanh::moi: {e}"));
        let tn = ThanNghi::moi(than_nghi.dinh, than_nghi.tam);
        let bo = BamOm::moi(&m.dinh, &m.tam, than_nghi, &tn, &ThamSoBamMat::default(), tg);
        OmGoc { m, da: chuyen_trong_so(m, than_nghi), than_nghi: tn, day0, bo }
    }
}

/// Trạng thái chạy một tư thế.
pub struct OmChay<'a> {
    pub g: &'a OmGoc<'a>,
    day: DayAoNhanh,
    pub dinh: Vec<Vec3>,
    nho: NhoBamOm,
    /// Cộng dồn số đo bám da qua các khung (vòng giới hạn, đỉnh đẩy, cạnh vượt sau).
    pub so: SoBamOm,
    pub ms: f64,
    pub khung: u32,
    loi: Option<String>,
}

impl<'a> OmChay<'a> {
    /// Bắt đầu tư thế ở dáng nghỉ (sao chép đẩy áo đã dựng ở `OmGoc`; `_than_nghi` giữ cho chữ ký cũ).
    pub fn moi(g: &'a OmGoc<'a>, _than_nghi: &ThanMac) -> OmChay<'a> {
        let (day, loi) = match &g.day0 {
            Ok(d) => (d.clone(), None),
            Err(e) => (DayAoNhanh::default(), Some(e.clone())),
        };
        OmChay { g, day, dinh: g.m.dinh.clone(), nho: NhoBamOm::default(), so: SoBamOm::default(), ms: 0.0, khung: 0, loi }
    }

    /// Một khung, mảnh tự chuẩn bị thân (chậm: dùng `khung_voi` khi có nhiều mảnh cùng thân).
    pub fn khung(&mut self, mt: &[Mat4], than: &[Vec3], tam: &[[u32; 3]]) {
        let mut tk = std::mem::take(&mut self.day.nho.than);
        tk.chuan_bi(than, tam, KHOANG_HO);
        self.khung_voi(mt, &tk, than, tam);
        self.day.nho.than = tk;
    }

    /// Một khung với thân khung chung `tk` (đã `chuan_bi(than, tam, KHOANG_HO)`), qua hàm sản phẩm `BamOm::khung`.
    pub fn khung_voi(&mut self, mt: &[Mat4], tk: &ThanKhung, than: &[Vec3], tam: &[[u32; 3]]) {
        assert_eq!(tk.offset().to_bits(), KHOANG_HO.to_bits(), "thân khung chuẩn bị với khoảng hở khác");
        if self.loi.is_some() {
            return;
        }
        let t0 = Instant::now();
        let g = self.g;
        let s = g.bo.khung(&g.m.dinh, mt, than, tam, &mut self.day, tk, &mut self.nho, &mut self.dinh);
        self.ms += t0.elapsed().as_secs_f64() * 1e3;
        self.khung += 1;
        self.so.khong_huu_han += s.khong_huu_han;
        self.so.vuot_truoc += s.vuot_truoc;
        self.so.vuot_sau = s.vuot_sau;
        self.so.vong += s.vong;
        self.so.dinh_day += s.dinh_day;
    }

    /// Ghi lỗi (ví dụ panic khi chạy song song) — mảnh dừng, `do_cuoi` báo lỗi.
    pub fn dat_loi(&mut self, loi: String) {
        self.loi.get_or_insert(loi);
    }

    /// Đo cuối tư thế: `than` = thân tư thế (ThanMac), `kc` = trường kc độc lập (KcHop), `an` = mặt nạ ẩn.
    pub fn do_cuoi(&self, than: &ThanMac, kc: &dyn TruongKc, an: &[bool]) -> SoManh {
        let m = self.g.m;
        let mut s = SoManh { so_dinh: m.dinh.len() as u32, ms: self.ms, khung: self.khung, loi: self.loi.clone(), ..Default::default() };
        if s.loi.is_some() {
            return s;
        }
        s.bam = bam_dinh(&self.dinh, 0);
        s.khong_huu_han = self.dinh.iter().filter(|p| !p.is_finite()).count() as u32;
        match thu_do_xuyen_than(&self.dinh, &m.tam, than, kc, an) {
            Ok(x) => {
                s.dinh_xuyen = x.so_dinh_xuyen;
                s.xuyen_max_mm = x.xuyen_max_mm;
                s.khong_huu_han += x.so_dinh_khong_huu_han;
            }
            Err(e) => s.loi = Some(format!("đo xuyên: {e}")),
        }
        if s.khong_huu_han == 0 {
            s.phu.tho = gian_canh_max(&self.dinh, &m.dinh, &m.tam);
            s.phu.than = gian_canh_max(than.dinh, &self.g.than_nghi.dinh, than.tam);
            // Thước "giãn vượt thân" (VAI-3.6): cạnh ≥ 1 mm lúc nghỉ như thước thô; chấm theo max (a).
            let ts = ThamSoVuot { l0_toi_thieu: 1e-3, ..Default::default() };
            let (c, ng, kt) = do_canh(&self.g.than_nghi, than.dinh, &m.dinh, &self.dinh, &m.tam, &ts);
            let (a, b) = (tong_hop(&c, ng, kt), tong_hop_loc(&c, ng, kt, |c| c.gian_tho > 0.0));
            s.gian = a.vuot_max.max(0.0);
            s.phu.vuot_p99 = a.vuot_p99.max(0.0);
            (s.phu.vuot_b_p99, s.phu.vuot_b_max) = (b.vuot_p99.max(0.0), b.vuot_max.max(0.0));
        }
        s
    }
}

