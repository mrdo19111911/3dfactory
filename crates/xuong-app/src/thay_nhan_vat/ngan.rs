//! Ngăn nhân vật cũ (T-2): cất NGUYÊN trạng thái sống của nhân vật trước khi thay (thợ + máy tầng, dự án, lịch sử,
//! bảng, gói tóc / đồ) để Hoàn tác trả lại y hệt (thanh, màu, tóc, tách, lịch sử cũ dùng tiếp được).
use super::KetQuaRa;
use crate::goi::toc::GoiToc;
use crate::kieu::{DuAn, TangId, XemBoCuc};
use crate::kieu_ghep::DsGoi;
use crate::lich_su::LichSu;
use crate::tho::Tho;
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

/// Một nhân vật đã cất.
pub struct NhanVatCu {
    tho: Tho,
    co_may: [bool; 9],
    du_an: DuAn,
    lich_su: LichSu,
    duong_du_an: Option<PathBuf>,
    xem: XemBoCuc,
    thanh_khong_doi_xuong: BTreeSet<String>,
    goi: (Option<DsGoi<GoiToc>>, Option<DsGoi<String>>),
    la_tinh: bool,
    tinh: Option<Arc<KetQuaRa>>,
}

impl NhanVatCu {
    /// Số bước hoàn tác của lịch sử đã cất (để ghi nhật ký).
    pub fn so_buoc_lui(&self) -> usize {
        self.lich_su.so_buoc_lui()
    }
}

impl UngDungXuong {
    /// Lấy trạng thái nhân vật đang xem ra (để `doi_nguon` dựng nhân vật mới ngay sau). Thợ cũ giữ nguyên máy tầng.
    pub(crate) fn cat_nhan_vat(&mut self) -> NhanVatCu {
        NhanVatCu {
            tho: std::mem::replace(&mut self.tho, Tho::moi(Vec::new())),
            co_may: self.co_may,
            du_an: self.du_an.clone(),
            lich_su: std::mem::replace(&mut self.lich_su, LichSu::moi()),
            duong_du_an: self.duong_du_an.clone(),
            xem: self.xem.clone(),
            thanh_khong_doi_xuong: self.thanh_khong_doi_xuong.clone(),
            goi: (self.goi.toc.ds.clone(), self.goi.bo_do.ds.clone()),
            la_tinh: self.thay.la_tinh,
            tinh: self.thay.tinh.clone(),
        }
    }

    /// Trả nhân vật cũ trên đỉnh ngăn (nhân vật đang xem bị bỏ). false = ngăn rỗng.
    pub(crate) fn tra_nhan_vat_cu(&mut self, vi_sao: &str) -> bool {
        let Some(c) = self.thay.ngan.pop() else { return false };
        xuong_nhat_ky::buoc!("nguon", "{vi_sao}: TRẢ nhân vật cũ (lịch sử {} bước; ngăn còn {}); bỏ nhân vật đang xem ({})", c.lich_su.so_buoc_lui(), self.thay.ngan.len(), self.xem.thong_tin.tep);
        self.cong_cu.nguon_da_doi();
        self.so_lan_mo += 1;
        (self.tho, self.co_may, self.du_an, self.lich_su, self.duong_du_an) = (c.tho, c.co_may, c.du_an, c.lich_su, c.duong_du_an);
        self.thanh_khong_doi_xuong = c.thanh_khong_doi_xuong;
        (self.goi.toc.ds, self.goi.bo_do.ds) = c.goi;
        crate::goi::toc::chep(self);
        crate::goi::bo_do::ap(self);
        let giu = (std::mem::take(&mut self.xem.goc_nhin), std::mem::take(&mut self.xem.thu_vien), std::mem::take(&mut self.xem.cong_cu));
        self.xem = XemBoCuc { goc_nhin: giu.0, thu_vien: giu.1, cong_cu: giu.2, ..c.xem };
        (self.thay.la_tinh, self.thay.tinh) = (c.la_tinh, c.tinh);
        self.kho.clear();
        self.cho_ve.clear();
        self.bi_loi.clear();
        self.dang_bay = None;
        self.da_gui = None;
        self.chon_xuong = None;
        if let Some(tl) = &mut self.tu_luu {
            tl.dat_da_luu(&self.du_an); // đã tự lưu ngay trước lần thay
        }
        self.toc_song.can_dat_lai = true;
        self.ao_song.can_dat_lai = true;
        self.tham_so_nguon_moi();
        crate::nhat_ky_app::ly_do(|| vi_sao.to_string());
        self.do_thi.danh_dau_tang(TangId::Than);
        self.gui_tho();
        true
    }
}
