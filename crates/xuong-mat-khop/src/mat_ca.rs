//! Ca dựng mặt thật — DỜI từ test (2026-12-15, `tests/dung` `CaThat::dung` và `tests/tron_mat` `dung_mat`), không
//! đổi thuật toán: xương MAT-4.3 + trọng số MAT-4.4 (dựng một lần ở mặt gốc), khớp MAT-6.1 (xương răng khoá) cho 24
//! núm có L3; rồi 8 vùng (mức phim) + nguồn L3 (khớp 6.1 + hình sửa 6.2 trên lưới GỐC, delta gỡ cài là lớp nền cộng sau).

use crate::gia_luoi::lbs_gia;
use crate::kieu::{KhopXuong, NutArkit, TuyChonKhop, VaoKhop};
use crate::sua::TY_LE_BO;
use crate::{dich_cua_nut, duoc_doi_khoa_rang, khop_nhieu, nut_co_l3, ra_nguon_l3, sua_tu_khop, NenGo, VungL3, NUT_NGUON_L3};
use xuong_kieu::kieu::{Da, Hinh, KhopDinh, NhanVat, Vec3};
use xuong_mat::kieu::{KhopRigify, LoiMat, Muc, NhomTrongSo, RaVung, VaoVung, VungMat, XuongMat, KHONG_CHA};
use xuong_mat_hinh::{khung_dinh::khung_dinh, kieu::Ke};
use xuong_mat_vung::{ham::VungHam, luoi::VungLuoi, ma::VungMa, may::VungMay, mi::VungMi, moi::VungMoi, mui::VungMui, nhan_cau::VungNhanCau};
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::kieu::{BoXuongPhim, ThamSoTrongSo, VaoTrongSo};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::mat_na::y_moi_duoi;
use xuong_mat_xuong::rigify::dung_rigify;
use xuong_mat_xuong::trong_so_mat::dung_trong_so;

/// 9 nguồn: 8 vùng + nguồn L3 (cuối).
pub fn vung9() -> [&'static dyn VungMat; 9] {
    [&VungMay, &VungMi, &VungNhanCau, &VungMui, &VungMa, &VungMoi, &VungHam, &VungLuoi, &VungL3]
}

/// Đầu vào lõi (mọi toạ độ glTF, chỉ số đỉnh chung).
pub struct VaoMatGoc<'a> {
    /// Lưới nghỉ GỐC (chưa gỡ cặp môi cài).
    pub dinh: &'a [Vec3],
    /// Mọi tam giác (da, mắt, răng, lưỡi).
    pub tam: &'a [[u32; 3]],
    /// Mảnh từng đỉnh, thứ tự 8 mảnh của `mat_vat_lieu`: 0 da, 1/2 cầu mắt L/R, 3/4 mống mắt L/R, 5/6 răng trên/dưới, 7 lưỡi.
    pub manh: &'a [u32],
    pub khop: &'a KhopRigify,
    pub nhom: &'a NhomTrongSo,
    /// Hình L3 (tên CharMorph).
    pub l3: &'a [Hinh],
    /// Mốc: 48 + 8 ước lượng + mốc môi từ khớp (`moc_tu_khop`).
    pub moc: &'a [(String, u32)],
    /// Da thân (phải có xương `head`), tên xương thân.
    pub da_than: &'a Da,
    pub ten_than: &'a [String],
}

pub struct CaMat {
    pub bo: BoXuongPhim,
    pub da: Da,
    pub so_than: usize,
    pub ke_da: Ke,
    pub nut: Vec<NutArkit>,
    pub dich: Vec<Hinh>,
    pub khop: Vec<KhopXuong>,
    /// Đỉnh da (mảnh 0) và tam giác da (ba đỉnh da, thứ tự gốc).
    pub la_da: Vec<bool>,
    pub tam_da: Vec<[u32; 3]>,
}

/// Ra của `dung_ra`.
pub struct MatRa {
    pub ra: Vec<RaVung>,
    /// Dáng đường L3 ở w = 1 của 4 núm nguồn (gốc + khớp + sửa 6.2 + lớp nền gỡ cài).
    pub duong: Vec<(NutArkit, Vec<Vec3>)>,
    /// Lệch (m) giữa đường L3 ở mọi núm = 0 và lưới đã gỡ.
    pub lech_nghi_l3: f32,
}

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

impl CaMat {
    /// Xương + trọng số (chưa khớp: `khop` rỗng, gọi `khop_l3`).
    pub fn dung(v: &VaoMatGoc) -> Result<CaMat, LoiMat> {
        let nen = v.dinh;
        let la_da: Vec<bool> = v.manh.iter().map(|&m| m == 0).collect();
        let tam_da: Vec<[u32; 3]> = v.tam.iter().copied().filter(|t| t.iter().all(|&i| la_da[i as usize])).collect();
        let be = BeMat::moi(nen, &tam_da)?;
        let duong = dung_duong_mat(&be, v.moc)?;
        let rig = dung_rigify(v.khop, v.nhom)?;
        let bo = dung_lop(&be, &duong, &rig.xuong, &bang_lop())?;
        let ke_da = Ke::tu_tam(&tam_da, nen.len());
        let y_moi = y_moi_duoi(&bo, nen)?;
        let vao_ts = VaoTrongSo { dinh: nen, ke_da: &ke_da, bo: &bo, nhom: v.nhom, da_than: v.da_than, ten_than: v.ten_than, y_moi_duoi: y_moi, manh: v.manh };
        let dm = dung_trong_so(&vao_ts, &ThamSoTrongSo::default())?;
        let nut = nut_co_l3();
        let dich = nut.iter().map(|&k| dich_cua_nut(k, v.l3)).collect::<Result<Vec<Hinh>, LoiMat>>()?;
        Ok(CaMat { bo, da: dm.da, so_than: dm.so_than, ke_da, nut, dich, khop: Vec::new(), la_da, tam_da })
    }

    /// Khớp MAT-6.1 (xương răng khoá) cho 24 núm có L3 trên lưới `nen` (gốc).
    pub fn khop_l3(&mut self, nen: &[Vec3]) -> Result<(), LoiMat> {
        let dau = self.dau(nen);
        let duoc_doi = duoc_doi_khoa_rang((0..dau.len()).map(|b| b.checked_sub(self.so_than).map(|m| self.bo.xuong[m].ten.as_str())));
        let vao = VaoKhop { nen, da: &self.da, dau: &dau, duoc_doi: &duoc_doi };
        self.khop = khop_nhieu(&vao, &self.dich, &TuyChonKhop::default()).into_iter().collect::<Result<_, _>>()?;
        Ok(())
    }

    /// Đầu xương (tâm xoay) ở dáng `dinh`: xương thân không dùng (không được dời) → 0; xương mặt bám lưới.
    pub fn dau(&self, dinh: &[Vec3]) -> Vec<Vec3> {
        let mut dau = vec![Vec3::ZERO; self.so_than];
        dau.extend(self.bo.xuong.iter().map(|x| x.dau.vi_tri(dinh)));
        dau
    }
}

/// 8 vùng (mức phim) trên `nv` (lưới ĐÃ gỡ, có nhóm mắt/răng/lưỡi) + nguồn L3. `goc` = lưới gốc, `go` = delta gỡ cài.
pub fn dung_ra(ca: &CaMat, goc: &[Vec3], nv: &NhanVat, go: &[Vec3], nhom: &NhomTrongSo, khop: &KhopRigify) -> Result<MatRa, LoiMat> {
    let (nen, la_da, tam_da) = (&nv.dinh, &ca.la_da, &ca.tam_da);
    let vao = VaoVung { luoi: nv, nen_goc: nen, l3: &[], nhom, khop, muc: Muc::Phim };
    let mut ra: Vec<RaVung> = vung9()[..8].iter().map(|v| v.dung(&vao)).collect::<Result<_, _>>()?;
    // Hình sửa cho bộ trộn (lưới nghỉ đã gỡ, đầu xương trên lưới đã gỡ như BoTron) = dáng đường L3 − LBS trên lưới
    // đã gỡ, để BoTron ở w = 1 ra đúng dáng đường L3.
    let ng = NenGo::moi(goc, go)?;
    let (khung_goc, khung0) = (khung_dinh(goc, tam_da, &ca.ke_da), khung_dinh(nen, tam_da, &ca.ke_da));
    let (dau_goc, dau_go) = (ca.dau(goc), ca.dau(nen));
    let lech_nghi_l3 = lech(&ng.dang(&ca.da, &dau_goc, &[], &[], &khung_goc)?, nen);
    let (mut khop_l3, mut sua, mut duong) = (Vec::new(), Vec::new(), Vec::new());
    for nut in NUT_NGUON_L3 {
        let k = ca.nut.iter().position(|&x| x == nut).ok_or_else(|| LoiMat::ThieuDuLieu(format!("núm có L3 {}", nut.ten())))?;
        let x = &ca.khop.get(k).ok_or_else(|| LoiMat::ThieuDuLieu("khớp L3 (chưa gọi khop_l3)".into()))?.xuong;
        let s_goc = sua_tu_khop(nut, goc, &ca.dich[k], &lbs_gia(goc, &ca.da, &dau_goc, x), &khung_goc, la_da, TY_LE_BO)?;
        let dang = ng.dang(&ca.da, &dau_goc, x, &[s_goc], &khung_goc)?;
        let dich_go = ng.dich_tren_go(nut.ten(), &dang)?;
        sua.push(sua_tu_khop(nut, nen, &dich_go, &lbs_gia(nen, &ca.da, &dau_go, x), &khung0, la_da, TY_LE_BO)?);
        khop_l3.push((nut, x.as_slice()));
        duong.push((nut, dang));
    }
    let mut xuong: Vec<XuongMat> = (0..ca.so_than)
        .map(|i| XuongMat { ten: format!("than.{i}"), cha: KHONG_CHA, dau: KhopDinh::co_dinh(Vec3::ZERO), duoi: KhopDinh::co_dinh(Vec3::Y) })
        .collect();
    xuong.extend(ca.bo.xuong.iter().cloned());
    ra.push(ra_nguon_l3(xuong, ca.da.clone(), &khop_l3, &sua, &khung0)?);
    Ok(MatRa { ra, duong, lech_nghi_l3 })
}
