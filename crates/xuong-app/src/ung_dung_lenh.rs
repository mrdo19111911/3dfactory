//! Vòng lệnh của `UngDungXuong`: `Lenh` → lịch sử + tầng bẩn → thợ nền; kết quả thợ → chờ vẽ; phím tắt.
//! Không hàm nào ở đây chờ luồng nền (chỉ `gui` / `try_recv`). Gửi thợ: `ung_dung_gui.rs`.
use crate::kieu::{DuAn, Lenh, LenhXem, TangId};
use crate::lenh::sua_du_an;
use crate::nhat_ky_app as nk;
use crate::tang::bao_dong_xuoi;
use crate::ung_dung::UngDungXuong;
use crate::ung_dung_xem::LOP_LA;
use egui::{Key, Modifiers};

/// Tầng gốc có tham số khác nhau giữa hai dự án (chưa lan). Dùng cho hoàn tác / làm lại / mở tệp.
pub fn tang_doi(cu: &DuAn, moi: &DuAn) -> Vec<TangId> {
    // cài đặt tầng (`DuAn::cai_dat`) chỉ làm bẩn tầng của nó
    let cap = [
        (khoa_than_doi(cu, moi).next().is_some(), TangId::Than),
        (cu.cai_dat.cach_gan != moi.cai_dat.cach_gan, TangId::Da),
        (cu.cai_dat.mo_phong_vai != moi.cai_dat.mo_phong_vai, TangId::Vai),
        (cu.mat != moi.mat || cu.nut_gat_tay != moi.nut_gat_tay, TangId::Mat),
        (cu.toc != moi.toc || cu.toc_nang_mm != moi.toc_nang_mm, TangId::Toc),
        (cu.do_mac != moi.do_mac || cu.do_lot != moi.do_lot, TangId::Vai),
        (cu.clip != moi.clip || cu.giay != moi.giay || cu.xoay_tay != moi.xoay_tay, TangId::Dong),
    ];
    cap.into_iter().filter(|c| c.0).map(|c| c.1).collect()
}

/// Các khoá của `than` có giá trị khác nhau (hoặc chỉ có ở một bên) giữa hai dự án.
pub fn khoa_than_doi<'a>(cu: &'a DuAn, moi: &'a DuAn) -> impl Iterator<Item = &'a str> + 'a {
    let a = cu.than.iter().filter(|(k, v)| moi.than.get(*k).map(|x| x.to_bits()) != Some(v.to_bits()));
    let b = moi.than.keys().filter(|k| !cu.than.contains_key(*k));
    a.map(|(k, _)| k.as_str()).chain(b.map(|k| k.as_str()))
}

/// Kết quả tầng tóc/áo `t` tính từ `a` còn dùng được cho `b`: cùng kiểu tóc / cùng đồ đang mặc (thân, màu khác nhau thì được).
fn cung_lua_chon(t: TangId, a: &DuAn, b: &DuAn) -> bool {
    match t {
        TangId::Toc => a.toc == b.toc,
        _ => a.do_mac == b.do_mac && a.do_lot.mac == b.do_lot.mac && a.cai_dat.mo_phong_vai == b.cai_dat.mo_phong_vai,
    }
}

impl UngDungXuong {
    /// Xử lý lệnh bảng phát ra: lệnh xem tại chỗ; lệnh sửa dự án → lịch sử + tầng bẩn; cuối cùng gửi thợ nền
    /// (một lần cho cả lô, chỉ khi có tầng mới bẩn).
    pub fn xu_ly(&mut self, lenh: &[Lenh]) {
        for l in lenh {
            match l {
                Lenh::Xem(x) => self.xu_ly_xem(x),
                Lenh::Phat(p) => {
                    nk::xem(l);
                    self.dang_phat = *p;
                }
                _ if !sua_du_an(l) => {
                    self.lich_su.thuc_hien(&mut self.du_an, l);
                    if matches!(l, Lenh::BatDauKeo | Lenh::KetThucKeo) && xuong_nhat_ky::dang_bat() {
                        nk::keo(matches!(l, Lenh::BatDauKeo), self.lich_su.so_buoc_lui());
                    }
                }
                _ => {
                    let truoc = self.du_an.clone();
                    self.lich_su.thuc_hien(&mut self.du_an, l);
                    nk::lenh(l, self.du_an != truoc, self.lich_su.dang_keo());
                    if self.du_an.toc != truoc.toc && xuong_nhat_ky::dang_bat() {
                        xuong_nhat_ky::buoc!("lenh", "đổi kiểu tóc {:?} → {:?}, Chân tóc {} → {} mm", truoc.toc, self.du_an.toc, truoc.toc_nang_mm, self.du_an.toc_nang_mm);
                    }
                    if self.du_an != truoc {
                        nk::ly_do(|| format!("lệnh {}", nk::ten_lenh(l)));
                        self.danh_dau_lenh(l);
                        self.danh_dau_long_mu(&truoc);
                    }
                }
            }
        }
        self.gui_tho();
    }

    /// Lệnh chỉ đổi cách xem: không vào lịch sử, không làm tầng nào bẩn.
    pub fn xu_ly_xem(&mut self, x: &LenhXem) {
        nk::xem(x);
        match x {
            LenhXem::Goc(g) => self.lenh_cam_cho = Some(crate::canh::lenh_cam(*g)),
            LenhXem::KhungDay(b) => self.canh.khung_day = *b,
            LenhXem::HienXuong(b) => self.canh.hien_xuong = *b,
            LenhXem::LechPhapTuyen(b) => self.canh.lpt.bat = *b,
            LenhXem::TachNhap(x) => self.canh.xt.nhap = x.filter(|n| n.hop_le()),
            LenhXem::AnhSang(ma) => self.chon_anh_sang(ma),
            LenhXem::ChonXuong(t) => self.chon_xuong = t.clone(),
            LenhXem::TocDo(v) if v.is_finite() => self.toc_do = *v,
            LenhXem::TocDo(_) => {}
            LenhXem::XoaLoi => self.nhat_ky.xoa(),
            LenhXem::Xuat(d) => self.bam_xuat(*d), // lỗi vào nhật ký, thành công vào `thong_bao_xuat`
            LenhXem::MoTep => self.bam_mo(),
            LenhXem::Luu => self.luu_nhanh(),
            LenhXem::HoanTac => drop(self.hoan_tac()), // như Ctrl+Z
            LenhXem::LamLai => drop(self.lam_lai()), // như Ctrl+Y
            LenhXem::ChopMat(b) => self.mat_song.chop = *b,
            LenhXem::NhinTheo(b) => self.mat_song.nhin = *b,
            LenhXem::TocDungDua(b) => {
                self.toc_song.bat = *b;
                nk::ly_do(|| format!("tóc đung đưa = {b}"));
                self.do_thi.danh_dau_tang(TangId::Dong); // đưa lại tóc lên cảnh ngay cả khi đang dừng
            }
            LenhXem::ChayCongCu { dung, tham_so } => self.chay_cong_cu(dung, tham_so),
            LenhXem::HuyCongCu => self.huy_cong_cu(),
            LenhXem::AoDungDua(b) => {
                self.ao_song.bat = *b;
                nk::ly_do(|| format!("áo đung đưa = {b}"));
                self.do_thi.danh_dau_tang(TangId::Dong);
            }
            LenhXem::ThayNhanVat { sinh_xuong } => self.bam_thay(*sinh_xuong),
            LenhXem::GiuNhanVat => self.bam_giu(),
            LenhXem::QuayLaiNhanVatCu => self.bam_quay_lai(),
            LenhXem::SinhLaiXuong => self.bam_sinh_lai_xuong(),
        }
    }

    /// Hoàn tác một bước (Ctrl+Z). Lịch sử đã về đầu mà còn nhân vật cũ (đã thay bằng kết quả công cụ) ⇒ trả nhân vật cũ.
    /// false = hết bước.
    pub fn hoan_tac(&mut self) -> bool {
        if self.lich_su.so_buoc_lui() == 0 && self.tra_nhan_vat_cu("Hoàn tác") {
            return true;
        }
        let cu = self.du_an.clone();
        let co = self.lich_su.hoan_tac(&mut self.du_an);
        crate::nhat_ky_nguon::hoan_tac("Hoàn tác", co, &cu, &self.du_an, self.lich_su.so_buoc_lui(), self.lich_su.so_buoc_toi());
        nk::ly_do(|| "Hoàn tác".into());
        self.toc_song.can_dat_lai = true;
        self.ao_song.can_dat_lai = true;
        self.danh_dau_khac(&cu);
        self.gui_tho();
        co
    }

    /// Làm lại một bước (Ctrl+Y / Ctrl+Shift+Z). false = hết bước.
    pub fn lam_lai(&mut self) -> bool {
        let cu = self.du_an.clone();
        let co = self.lich_su.lam_lai(&mut self.du_an);
        crate::nhat_ky_nguon::hoan_tac("Làm lại", co, &cu, &self.du_an, self.lich_su.so_buoc_lui(), self.lich_su.so_buoc_toi());
        nk::ly_do(|| "Làm lại".into());
        self.toc_song.can_dat_lai = true;
        self.ao_song.can_dat_lai = true;
        self.danh_dau_khac(&cu);
        self.gui_tho();
        co
    }

    /// Đánh dấu bẩn các tầng có tham số khác giữa `cu` và dự án hiện tại (kèm tầng phụ thuộc).
    pub(crate) fn danh_dau_khac(&mut self, cu: &DuAn) {
        for t in tang_doi(cu, &self.du_an) {
            if t == TangId::Than && !self.than_doi_xuong(khoa_than_doi(cu, &self.du_an)) {
                self.do_thi.danh_dau_thanh_than(false);
            } else {
                self.do_thi.danh_dau_tang(t);
            }
        }
        self.danh_dau_long_mu(cu);
    }

    /// Bật/tắt lông vùng kín (`ngoai_hinh.long_mu`) đổi số đỉnh lưới LongMu ở tầng GanDa → chỉ khi cờ này đổi mới bẩn GanDa
    /// (kéo màu/thanh khác không bẩn tầng nào). Dùng chung cho lệnh thường, hoàn tác và làm lại.
    fn danh_dau_long_mu(&mut self, cu: &DuAn) {
        if cu.ngoai_hinh.long_mu != self.du_an.ngoai_hinh.long_mu {
            self.do_thi.danh_dau_tang(TangId::GanDa);
        }
    }

    /// Nhận kết quả + lỗi thợ (không chặn): gỡ cờ bẩn theo thế hệ, giữ kết quả chờ vẽ, lỗi → nhật ký. Kết quả giữa chừng
    /// của tóc/áo cũng chờ vẽ nhưng KHÔNG gỡ cờ bẩn; tính từ kiểu tóc/đồ đã đổi thì bỏ.
    pub fn nhan_ket_qua(&mut self) {
        for kq in self.tho.nhan() {
            let Some(t) = kq.tang else { continue };
            self.do_thi.xong_the_he(t, kq.the_he);
            if t == TangId::Xuong {
                crate::nhat_ky_nguon::nhan_vat(self.so_lan_mo, &kq);
                self.cap_nhat_cay_xuong(&kq);
            }
            for g in &kq.ghi_chu {
                self.nhat_ky.ghi(&crate::kieu::LoiApp::Tang { tang: t, noi_dung: g.clone() });
            }
            // không mặc được thì bỏ chọn, để nút món đúng với thực tế; món lạ giữ lại cho người dùng tự cởi (`dong_bo_du_an`)
            for id in kq.du_lieu.khong_mac.iter().filter(|id| self.xem.chon_do.mon.iter().any(|m| m.id == **id && m.lop != LOP_LA)) {
                self.du_an.do_mac.remove(id);
            }
            // chiều cao lưới nghỉ ở cỡ gốc, cho thanh Chiều cao (chỉ tầng Than có `dinh_nghi`)
            if let Some(d) = &kq.du_lieu.dinh_nghi {
                let (a, b) = d.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p.y), b.max(p.y)));
                self.xem.tao_than.cao_goc_m = b - a;
            }
            self.giua.remove(&t);
            self.kho.insert(t, kq.clone());
            self.cho_ve.insert(t, kq);
        }
        for (t, (kq, du_an)) in self.tho.lay_giua() {
            if cung_lua_chon(t, &du_an, &self.du_an) {
                self.giua.insert(t);
                self.kho.insert(t, kq.clone());
                self.cho_ve.insert(t, kq);
            }
        }
        for e in self.tho.lay_loi() {
            if let crate::kieu::LoiApp::Tang { tang, .. } | crate::kieu::LoiApp::Panic { tang, .. } = &e {
                self.bi_loi.extend(bao_dong_xuoi(&[*tang], None));
            }
            self.nhat_ky.ghi(&e);
        }
        self.giua.retain(|t| !self.bi_loi.contains(t));
    }

    /// Phím tắt (bỏ qua khi ô chữ đang nhận bàn phím): Ctrl+Shift+Z / Ctrl+Y làm lại, Ctrl+Z hoàn tác, Ctrl+S lưu.
    pub(crate) fn phim_tat(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let (mut lui, mut toi, mut luu) = (0usize, 0usize, false);
        ctx.input_mut(|i| {
            // khớp "logic": Ctrl+Z cũng khớp Ctrl+Shift+Z → lấy Ctrl+Shift+Z trước
            toi = i.count_and_consume_key(shift, Key::Z) + i.count_and_consume_key(Modifiers::COMMAND, Key::Y);
            lui = i.count_and_consume_key(Modifiers::COMMAND, Key::Z);
            luu = i.consume_key(Modifiers::COMMAND, Key::S);
        });
        for _ in 0..lui {
            self.hoan_tac();
        }
        for _ in 0..toi {
            self.lam_lai();
        }
        if luu {
            self.luu_nhanh();
        }
    }
}
