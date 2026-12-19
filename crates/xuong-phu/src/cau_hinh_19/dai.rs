//! Nhận khớp ĐAI theo cấu trúc khung (không tên) + hai loại xương phụ của chuỗi #19 (bản lề như `cau_hinh::BanLeCH`,
//! khớp cầu tách dải đai/khác).

use xuong_kieu::kieu::{BoKhung, LopXuong, NhanVat, TuThe};

use crate::ban_le::{them_sua_khop_voi, ThamSoVong};
use crate::cau_hinh::CauHinhPhu;
use crate::khop_cau::them_khop_cau_voi;
use crate::kieu::{GhiPhu, LoiPhu, LuatPhu, XuongPhu};

/// Xương `g` là ĐAI: có cha (nối vào thân) và đúng MỘT con lớp Chính (gốc chi). Xương phụ (lớp khác) không tính.
pub fn la_dai(k: &BoKhung, g: usize) -> bool {
    k.xuong.get(g).is_some_and(|x| x.cha.is_some())
        && k.con(g).filter(|&j| k.xuong[j].lop == LopXuong::Chinh).count() == 1
}

/// Tách luật khớp cầu thành (tren là đai, còn lại), giữ thứ tự trong mỗi nhóm.
pub fn tach_dai(k: &BoKhung, luat: &[LuatPhu]) -> (Vec<LuatPhu>, Vec<LuatPhu>) {
    luat.iter().cloned().partition(|l| k.vi_tri(&l.tren).is_some_and(|i| la_dai(k, i)))
}

/// Luật khớp GỐC ĐAI: với mỗi luật khớp cầu mặc định (đai G, gốc chi) có G là đai → khớp cầu (cha(G), G).
pub fn luat_goc_dai(k: &BoKhung) -> Vec<LuatPhu> {
    let (dai, _) = tach_dai(k, &crate::luat::luat_khop_mac_dinh(k));
    dai.into_iter().filter_map(|l| {
        let g = k.vi_tri(&l.tren)?;
        let c = k.xuong[g].cha?;
        Some(LuatPhu { loai: "khop_cau".into(), tren: k.xuong[c].ten.clone(), duoi: Some(l.tren) })
    }).collect()
}

/// Bản lề theo cấu hình — như `cau_hinh::BanLeCH` (riêng tư ở đó): không cắt k, dải `rong_ban_le`.
pub(super) struct BanLe19(pub CauHinhPhu);

impl XuongPhu for BanLe19 {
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

/// Khớp cầu theo cấu hình `c`, nhưng luật có `tren` là đai dùng nửa dải `rong_dai`·r và `vong_dai` vòng. Hai nhóm thêm
/// lần lượt (khác trước, đai sau) — chúng không chung đỉnh nên phần chia thân như khi thêm một lượt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KhopCauDai {
    pub c: CauHinhPhu,
    pub rong_dai: f64,
    pub vong_dai: usize,
}

impl XuongPhu for KhopCauDai {
    fn loai(&self) -> &'static str {
        "khop_cau"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_khop_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        let c = &self.c;
        let (dai, khac) = tach_dai(&nv.khung, luat);
        let (mut cur, mut ghi) = (nv.clone(), Vec::new());
        for (ds, rong, vong) in [(khac, c.rong_cau, c.so_vong), (dai, self.rong_dai, self.vong_dai)] {
            if ds.is_empty() {
                continue;
            }
            let (moi, g) = them_khop_cau_voi(&cur, &ds, None, vong, rong, c.k_tran)?;
            cur = moi;
            ghi.extend(g);
        }
        Ok((cur, ghi))
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::khop_cau_tinh::tinh_khop(ghi, khung, tt)
    }
}
