//! Tóc chạy theo từng khung hình cho app: lò xo → gắn da → đẩy khỏi thân. Dời nguyên từ `tests/day_toc_that.rs`.
//! Không thuật toán mới. `moi` (BLOCKING ~giây: dựng bộ đẩy), `buoc` chạy mỗi khung với dt cố định `DT_CHUAN`.

use crate::kieu::{Da, DayTocNhanh, DemBuoc, DemDay, KetQuaToc, LuoiToc, Mat4, MoPhongToc, NhanVat, TuThe, Vec3, DT_CHUAN};
use crate::vung_than::cac_vung;
use crate::xuat_lo_xo::xuat;
use xuong_kieu::kieu::{lbs_dinh, ma_tran_da, nghi_cuc_bo};

/// Khe tối thiểu tóc–da (m).
pub const TOI: f32 = 1e-3;
/// `DayTocNhanh::gioi_han_buoc`: đổi độ dời đẩy tối đa mỗi khung (m).
pub const GIOI_HAN: f32 = 0.003;

/// Tóc đang chạy: sở hữu lò xo, bộ đẩy và bộ đệm đỉnh ra.
#[derive(Clone)]
pub struct TocSong {
    pub mp: MoPhongToc,
    /// Bộ đẩy khỏi thân (trạng thái đi bộ giữa các khung). Đặt lại bằng gán bản sao khi cần.
    pub day: DayTocNhanh,
    dinh0: Vec<Vec3>,
    da: Da,
    ra: Vec<Vec3>,
    /// Ma trận da của `mp.mt` hiện tại (dựng ở `gan_da`, dùng lại ở `phap`; `mtd_ok` = còn khớp `mp.mt`) và bản bỏ phần
    /// dời cho pháp tuyến: không cấp phát mỗi khung, không tính lại.
    mtd: Vec<Mat4>,
    mtd_phap: Vec<Mat4>,
    mtd_ok: bool,
}

impl TocSong {
    /// `toc` = lưới tóc đã căn, `kq` = `dung_toc` (+ `nhuong_tu_the`), `nv` = thân (đỉnh, tam giác, khung, da).
    /// Dựng ở dáng nghỉ; sau đó `buoc` ngay được.
    pub fn moi(toc: &LuoiToc, kq: &KetQuaToc, nv: &NhanVat) -> Result<TocSong, String> {
        let da_than = nv.da.as_ref().ok_or("thân không có da")?;
        let nghi = TuThe { cuc_bo: nghi_cuc_bo(&nv.khung), hinh: vec![0.0; nv.hinh.len()] };
        let mut mp = MoPhongToc::moi(&xuat(kq, &nv.khung)?, nv.khung.so_xuong());
        mp.dat_than(&nghi);
        mp.dat_lai();
        let mut r0 = Vec::new();
        mp.gan_da(&toc.dinh, &kq.da, &mut r0);
        let vung = cac_vung(&nv.dinh, &nv.tam, da_than, &nv.khung);
        let mut day = DayTocNhanh::moi_nhieu(vung, &nv.dinh, &r0);
        day.gioi_han_buoc = GIOI_HAN;
        Ok(TocSong { mp, day, dinh0: toc.dinh.clone(), da: kq.da.clone(), ra: r0, mtd: Vec::new(), mtd_phap: Vec::new(), mtd_ok: false })
    }

    /// MỘT khung: `tt` = tư thế thân khung này, `than` = MỌI đỉnh thân đã skin khung này. Trả đỉnh tóc (m).
    pub fn buoc(&mut self, tt: &TuThe, than: &[Vec3], dt: f32) -> &[Vec3] {
        self.mp.dat_than(tt);
        self.lo_xo(dt);
        self.gan_da();
        self.day_toi(than);
        &self.ra
    }

    /// Nhảy tư thế / đổi nhân vật: đặt thân + đặt lại tóc (không dựng lại bộ đẩy).
    pub fn dat_lai(&mut self, tt: &TuThe) {
        self.mp.dat_than(tt);
        self.mp.dat_lai();
        self.mtd_ok = false;
    }

    /// Các pha riêng của `buoc` (để đo thời gian từng pha): đặt thân, bước lò xo, gắn da, đẩy.
    pub fn dat_than(&mut self, tt: &TuThe) {
        self.mp.dat_than(tt);
    }
    pub fn lo_xo(&mut self, dt: f32) -> DemBuoc {
        self.mtd_ok = false;
        self.mp.buoc(dt)
    }
    /// Như `MoPhongToc::gan_da` (cùng phép tính), giữ ma trận da cho `phap`.
    pub fn gan_da(&mut self) {
        ma_tran_da(&self.mp.khung, &self.mp.mt, &mut self.mtd);
        self.mtd_ok = true;
        lbs_dinh(&self.dinh0, &self.da, &self.mtd, &mut self.ra);
    }
    pub fn day_toi(&mut self, than: &[Vec3]) -> DemDay {
        self.day.day(&mut self.ra, than, TOI)
    }
    /// Pháp tuyến khung gần nhất = pháp tuyến dáng nghỉ `nghi` (cùng thứ tự đỉnh) xoay theo da: giữ cách tô của tệp,
    /// đi bộ và đứng yên giống nhau.
    /// Cùng phép tính `MoPhongToc::gan_phap`, dùng lại ma trận da của `gan_da` khi `mp.mt` chưa đổi.
    pub fn phap(&mut self, nghi: &[Vec3], ra: &mut Vec<Vec3>) {
        if !self.mtd_ok {
            ma_tran_da(&self.mp.khung, &self.mp.mt, &mut self.mtd);
            self.mtd_ok = true;
        }
        self.mtd_phap.clear();
        self.mtd_phap.extend(self.mtd.iter().map(|m| Mat4 { w_axis: Mat4::IDENTITY.w_axis, ..*m }));
        lbs_dinh(nghi, &self.da, &self.mtd_phap, ra);
        ra.iter_mut().for_each(|n| *n = n.normalize_or(Vec3::Y));
    }
    /// Đỉnh tóc ra của khung gần nhất.
    pub fn ra(&self) -> &[Vec3] {
        &self.ra
    }
}

/// Bước thời gian chuẩn của tóc (= `DT_CHUAN`).
pub const DT: f32 = DT_CHUAN;
