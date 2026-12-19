//! Mô phỏng tóc trên khung gộp: đặt tư thế thân → FK → collider ra thế giới → bước lò xo có pha rộng — phần
//! của TOC-3.6 (lắng 6 tư thế) và TOC-3.8 (đầu–cuối). Không cấp phát mỗi khung sau khung đầu.

use crate::kieu::{DemBuoc, LocVaCham, Mat4, MoPhongToc, TuThe, Vec3, XuatLoXo};
use xuong_kieu::kieu::{lbs_dinh, ma_tran_da, nghi_cuc_bo, the_gioi, Da};
use xuong_lo_xo::buoc::khoi_tao;
use xuong_lo_xo::buoc_loc::buoc_loc;
use xuong_va_cham::the_gioi::ra_the_gioi_vao;

impl MoPhongToc {
    /// Dựng ở tư thế nghỉ, trạng thái lò xo = đuôi nghỉ. `so_xuong_than` = số xương của khung thân gốc.
    pub fn moi(x: &XuatLoXo, so_xuong_than: usize) -> MoPhongToc {
        let nghi = nghi_cuc_bo(&x.khung);
        let tu_the = TuThe { cuc_bo: nghi.clone(), hinh: Vec::new() };
        let mut mp = MoPhongToc {
            khung: x.khung.clone(),
            chuoi: x.chuoi.clone(),
            va_cham: x.va_cham.clone(),
            so_xuong_than: so_xuong_than.min(nghi.len()),
            tu_the,
            mt: Vec::new(),
            dem: DemBuoc::default(),
            // Đường tóc: va chạm theo đoạn xương (TOC-3.6).
            loc: { let mut l = LocVaCham::default(); l.doan = true; l },
            nghi,
            st: Vec::new(),
            vc: Default::default(),
        };
        mp.dat_lai();
        mp
    }

    /// Chép TRS cục bộ của các xương thân từ `than` (cùng thứ tự khung thân; thừa/thiếu bỏ qua). Tóc giữ.
    pub fn dat_than(&mut self, than: &TuThe) {
        let n = self.so_xuong_than.min(than.cuc_bo.len());
        self.tu_the.cuc_bo[..n].copy_from_slice(&than.cuc_bo[..n]);
    }

    /// Đặt lại tóc: xoay tóc về nghỉ, FK, đuôi = đuôi nghỉ gắn cứng theo tư thế thân hiện tại, vận tốc 0.
    pub fn dat_lai(&mut self) {
        let n = self.so_xuong_than;
        self.tu_the.cuc_bo[n..].copy_from_slice(&self.nghi[n..]);
        the_gioi(&self.khung, &self.tu_the, &mut self.mt);
        self.st = khoi_tao(&self.chuoi, &self.khung, &self.mt);
        self.dem = DemBuoc::default();
    }

    /// Một bước `dt` (giây): FK theo tư thế hiện tại, collider ra thế giới, lò xo. Trả đếm của bước.
    pub fn buoc(&mut self, dt: f32) -> DemBuoc {
        the_gioi(&self.khung, &self.tu_the, &mut self.mt);
        ra_the_gioi_vao(&self.va_cham, &self.mt, &mut self.vc);
        let d = buoc_loc(&self.chuoi, &mut self.st, &self.khung, &mut self.tu_the, &mut self.mt, &self.vc, &mut self.loc, dt);
        self.dem.cong(&d);
        d
    }

    /// Số hình trung bình mỗi khớp phải thử: (sau lọc, trước lọc), cộng dồn từ lúc dựng.
    pub fn hinh_moi_khop(&self) -> (f64, f64) {
        let n = self.loc.so_khop.max(1) as f64;
        (self.loc.so_hinh_thu as f64 / n, self.loc.so_hinh_goc as f64 / n)
    }

    /// Gắn da một lưới (vd lưới tóc với `KetQuaToc::da`) theo `mt` hiện tại.
    pub fn gan_da(&self, dinh: &[Vec3], da: &Da, ra: &mut Vec<Vec3>) {
        let mut mtd: Vec<Mat4> = Vec::with_capacity(self.mt.len());
        ma_tran_da(&self.khung, &self.mt, &mut mtd);
        lbs_dinh(dinh, da, &mtd, ra);
    }

    /// Như `gan_da` cho pháp tuyến: chỉ xoay (bỏ phần dời), chuẩn hoá lại.
    pub fn gan_phap(&self, phap: &[Vec3], da: &Da, ra: &mut Vec<Vec3>) {
        let mut mtd: Vec<Mat4> = Vec::with_capacity(self.mt.len());
        ma_tran_da(&self.khung, &self.mt, &mut mtd);
        mtd.iter_mut().for_each(|m| m.w_axis = Mat4::IDENTITY.w_axis);
        lbs_dinh(phap, da, &mtd, ra);
        ra.iter_mut().for_each(|n| *n = n.normalize_or(Vec3::Y));
    }
}
