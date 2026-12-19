//! Đồng bộ dữ liệu xem của bảng (`XemBoCuc`) từ dự án + trạng thái app, mỗi khung trước khi vẽ bảng.
//! Danh mục (thanh, kiểu tóc, món đồ, clip, xương, mẫu) GIỮ NGUYÊN như miền nạp vào `xem`; ở đây chỉ ghi GIÁ TRỊ.
//! Chi phí: một lượt qua các danh mục (≈ 200 mục), không cấp phát trừ chuỗi/bảng nhỏ.
use crate::kieu::{DuAn, TangId, XemBoCuc};
use crate::thu_vien::tom_tat_du;
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use xuong_bang::kieu::{Quat, TachXem, ThanhXem, XemCaiDat};

/// Ghi giá trị thanh từ bảng dự án (khoá vắng = mặc định của thanh).
fn dat_thanh(thanh: &mut [ThanhXem], bang: &BTreeMap<String, f32>) {
    for t in thanh {
        t.gia_tri = bang.get(&t.ten).copied().unwrap_or(t.mac_dinh);
    }
}

/// Lớp đánh dấu món không có trong kho.
pub(crate) const LOP_LA: &str = "(lạ)";

/// Ghi mọi giá trị phụ thuộc dự án vào `xem`.
pub fn dong_bo_du_an(xem: &mut XemBoCuc, d: &DuAn) {
    dat_thanh(&mut xem.tao_than.thanh, &d.than);
    xem.tao_than.co_nguoi = d.co_nguoi;
    xem.tao_than.ngoai_hinh = d.ngoai_hinh;
    xem.do_lot = d.do_lot;
    dat_thanh(&mut xem.tao_mat.num, &d.mat);
    dat_thanh(&mut xem.tao_mat.hinh, &d.mat);
    xem.chon_toc.dang_chon = d.toc.clone();
    xem.chon_toc.nang_mm = d.toc_nang_mm;
    // món lạ (không còn trong kho) vẫn hiện để người dùng cởi được; món lạ đã cởi thì gỡ khỏi bảng
    xem.chon_do.mon.retain(|m| m.lop != LOP_LA || d.do_mac.contains(&m.id));
    for m in &mut xem.chon_do.mon {
        m.dang_mac = d.do_mac.contains(&m.id);
    }
    let la: Vec<String> = d.do_mac.iter().filter(|id| !xem.chon_do.mon.iter().any(|m| &m.id == *id)).cloned().collect();
    for id in la {
        xem.chon_do.mon.push(xuong_bang::kieu::MonDoXem { ten: format!("{} (không còn, bấm để bỏ)", xuong_bang::ten_viet::ten(&id)), id, lop: LOP_LA.into(), dang_mac: true });
    }
    xem.chuyen_dong.dang_chon = d.clip.clone();
    xem.chuyen_dong.giay = d.giay;
    xem.dong_thoi_gian.giay = d.giay;
    let dai = xem.chuyen_dong.clip.iter().find(|c| Some(&c.ten) == d.clip.as_ref()).map_or(0.0, |c| c.dai);
    xem.dong_thoi_gian.dai = dai;
    for x in &mut xem.cay_xuong.xuong {
        x.xoay_tay = d.xoay_tay.get(&x.ten).copied().unwrap_or(Quat::IDENTITY);
    }
    for n in &mut xem.nut_gat.nut {
        n.tay = d.nut_gat_tay.get(&n.ten).copied();
        if let Some(v) = n.tay {
            n.gia_tri = v;
        }
    }
    xem.thu_vien.hien_tai = tom_tat_du(d);
    xem.cai_dat = XemCaiDat { cach_gan: d.cai_dat.cach_gan, mo_phong_vai: d.cai_dat.mo_phong_vai };
}

impl UngDungXuong {
    /// Đồng bộ `self.xem` từ dự án + trạng thái xem + nhật ký lỗi (gọi đầu `giao_dien`).
    pub fn dong_bo_xem(&mut self) {
        dong_bo_du_an(&mut self.xem, &self.du_an);
        let x = &mut self.xem;
        x.chuyen_dong.dang_phat = self.dang_phat;
        x.chuyen_dong.toc_do = self.toc_do;
        x.dong_thoi_gian.dang_phat = self.dang_phat;
        x.goc_nhin.khung_day = self.canh.khung_day;
        x.goc_nhin.hien_xuong = self.canh.hien_xuong;
        x.goc_nhin.lech_phap_tuyen = self.canh.lpt.bat.then(crate::lech_phap_tuyen::chu_giai);
        let so_tam = if self.canh.chia.bat { self.canh.chia.so_tam() } else { (0, 0) };
        x.goc_nhin.tach = TachXem { ap: self.du_an.tach, so_vuot: self.canh.xt.so_vuot(), so_tam, cham_tran: self.canh.chia.bat && self.canh.chia.cham_tran() };
        // bảng ô màu từ gói `mau/<mã>` (gán ở đây vì `xem` bị thay cả khối ở vài nơi; chỉ sao `Arc`)
        x.tao_than.bang_mau = std::sync::Arc::clone(&self.goi.mau.chup);
        x.cay_xuong.chon = self.chon_xuong.as_ref().and_then(|t| x.cay_xuong.xuong.iter().position(|v| &v.ten == t));
        x.bao_loi = self.nhat_ky.xem();
        x.thong_tin.so_buoc_lui = self.lich_su.so_buoc_lui();
        x.thong_tin.so_buoc_toi = self.lich_su.so_buoc_toi();
        let dang = self.do_thi.ban().into_iter().filter(|&t| t != TangId::Ve).count();
        x.thong_tin.trang_thai = match (dang, self.bi_loi.is_empty()) {
            (0, _) => format!("sẵn sàng · {} bước hoàn tác", self.lich_su.so_buoc_lui()),
            (n, true) => format!("đang tính {n} tầng…"),
            (n, false) => format!("{n} tầng chờ (có lỗi — xem bảng lỗi)"),
        };
        if let Some(t) = &self.thong_bao_xuat {
            x.thong_tin.trang_thai.push_str(" · ");
            x.thong_tin.trang_thai.push_str(t);
        }
        if let Some(p) = &self.duong_du_an {
            x.thong_tin.tep = p.display().to_string();
        }
        self.dong_bo_xem_thay(); // bảng Dáng người khi là lưới tĩnh; +1 bước hoàn tác khi còn nhân vật cũ
        self.xem.de_dung = self.xem_de_dung();
    }
}
