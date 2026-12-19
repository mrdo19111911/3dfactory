//! Nhận khớp cầu GỐC theo cấu trúc khung (không tên) + hai loại xương phụ của chuỗi #20 (bản lề như
//! `cau_hinh::BanLeCH`, khớp cầu tách gốc/khác với dải gốc kẹp theo dài `duoi`).

use xuong_kieu::kieu::{BoKhung, NhanVat, TuThe};

use crate::ban_le::{ban_kinh_khop, them_sua_khop_voi, ThamSoVong};
use crate::cau_hinh::CauHinhPhu;
use crate::khop_cau::{phan_chia, them_khop_cau_voi};
use crate::kieu::{GhiPhu, LoiPhu, LuatPhu, XuongPhu};
use crate::trong_so as ts;

/// Xương `g` là GỐC khung (không có cha): khớp cầu có `tren` là gốc = chi nối thẳng vào gốc (háng).
pub fn la_goc(k: &BoKhung, g: usize) -> bool {
    k.xuong.get(g).is_some_and(|x| x.cha.is_none())
}

/// Tách luật khớp cầu thành (tren là gốc, còn lại), giữ thứ tự trong mỗi nhóm.
pub fn tach_goc(k: &BoKhung, luat: &[LuatPhu]) -> (Vec<LuatPhu>, Vec<LuatPhu>) {
    luat.iter().cloned().partition(|l| k.vi_tri(&l.tren).is_some_and(|i| la_goc(k, i)))
}

/// Bán kính chi r của từng luật khớp cầu `ds` (đúng cách `them_khop_cau_voi` tính, trên da hiện có); None = không trộn.
pub fn ban_kinh_goc(nv: &NhanVat, ds: &[LuatPhu]) -> Result<Vec<Option<f64>>, LoiPhu> {
    let (kh, n) = (&nv.khung, nv.dinh.len());
    let bb = ts::da_bo_ba(nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let (chia, _, _) = phan_chia(kh, &bb, ds, n);
    let mut ra = Vec::with_capacity(ds.len());
    for (l, pk) in ds.iter().zip(&chia) {
        let idu = l.duoi.as_deref().and_then(|d| kh.vi_tri(d)).ok_or_else(|| LoiPhu::KhongCoXuong(l.tren.clone()))?;
        let nhuong: Vec<f64> = pk.w_duoi.iter().zip(&pk.phan_than).map(|(x, y)| x.min(*y)).collect();
        ra.push(ban_kinh_khop(&ts::mui(kh, &nv.dinh, idu).r, &nhuong));
    }
    Ok(ra)
}

/// Bản lề theo cấu hình — như `cau_hinh::BanLeCH` (riêng tư ở đó): không cắt k, dải `rong_ban_le`.
pub struct BanLe20(pub CauHinhPhu);

impl XuongPhu for BanLe20 {
    fn loai(&self) -> &'static str {
        "ban_le"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_sua_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        let c = &self.0;
        let vong = ThamSoVong { so_vong: c.so_vong, rong: c.rong_ban_le, k_tran: c.k_tran, ..ThamSoVong::default() };
        them_sua_khop_voi(nv, luat, None, &vong)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::ban_le_tinh::tinh_sua(ghi, khung, tt, false)
    }
}

/// Khớp cầu theo cấu hình `c`, nhưng luật có `tren` là gốc dùng nửa dải `rong_goc`·r (kẹp ≤ `tran_dai`·dài `duoi`, lấy
/// min mọi luật gốc để hai bên như nhau) và `vong_goc` vòng. Hai nhóm thêm lần lượt (khác trước, gốc sau); các khớp gốc
/// thêm CÙNG một lượt (đáy chậu chung đỉnh hai bên).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KhopCauGoc {
    pub c: CauHinhPhu,
    pub rong_goc: f64,
    pub vong_goc: usize,
    pub tran_dai: f64,
}

impl KhopCauGoc {
    /// Nửa dải (bội r) thật cho nhóm gốc `ds` trên `nv`: min(`rong_goc`, `tran_dai`·dài duoi / r) mọi luật.
    pub fn rong_that(&self, nv: &NhanVat, ds: &[LuatPhu]) -> Result<f64, LoiPhu> {
        if !self.tran_dai.is_finite() {
            return Ok(self.rong_goc);
        }
        let r = ban_kinh_goc(nv, ds)?;
        let mut rong = self.rong_goc;
        for (l, r) in ds.iter().zip(r) {
            let (Some(r), Some(i)) = (r, l.duoi.as_deref().and_then(|d| nv.khung.vi_tri(d))) else { continue };
            if r > 0.0 {
                rong = rong.min(self.tran_dai * nv.khung.xuong[i].dai as f64 / r);
            }
        }
        Ok(rong)
    }
}

impl XuongPhu for KhopCauGoc {
    fn loai(&self) -> &'static str {
        "khop_cau"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_khop_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        let c = &self.c;
        let (goc, khac) = tach_goc(&nv.khung, luat);
        let (mut cur, mut ghi) = (nv.clone(), Vec::new());
        if !khac.is_empty() {
            let (moi, g) = them_khop_cau_voi(&cur, &khac, None, c.so_vong, c.rong_cau, c.k_tran)?;
            cur = moi;
            ghi.extend(g);
        }
        if !goc.is_empty() {
            let rong = self.rong_that(&cur, &goc)?;
            let (moi, g) = them_khop_cau_voi(&cur, &goc, None, self.vong_goc, rong, c.k_tran)?;
            cur = moi;
            ghi.extend(g);
        }
        Ok((cur, ghi))
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::khop_cau_tinh::tinh_khop(ghi, khung, tt)
    }
}
