//! Bố cục chung (thiết kế 2026-12-16): dải TRÊN một dòng (Mở/Lưu/Xuất + trạng thái, `thanh_tren`); cột "Các bước" (212 điểm:
//! 7 thẻ, mục con của Dáng người, đáy: Cài đặt / Thông tin / Báo lỗi đóng sẵn; cả cột cuộn khi thiếu chỗ); cột nội dung của thẻ (bấm thẻ chỉ đổi
//! trạng thái xem); dải hẹp Góc nhìn/Khung dây/Hiện xương trên vùng 3D; dải DƯỚI là dòng thời gian; phần còn lại là vùng
//! 3D (trả về qua `ve_bo_cuc`, ghi `vung_3d`). Thẻ (thứ tự `THU_TU_HIEN`): Dáng người (tạo thân + thư viện) · Quần áo · Tóc ·
//! Biểu cảm (+ "Chi tiết" = tạo mặt) · Chuyển động · Xương · Công cụ (plugin). Space chỉ do bảng dòng thời gian xử lý → đúng 1 `Phat`.
use crate::kieu::{Bang, Lenh, LenhXem, XemBoCuc, XemTaoThan};
use crate::nav::{hang_nav, CHU, CHU_PHU};
use crate::{
    bao_loi::BangBaoLoi, bieu_cam::BangBieuCam, cai_dat::BangCaiDat, cay_xuong::BangCayXuong, chon_do::BangChonDo, chon_toc::BangChonToc,
    chuyen_dong::BangChuyenDong, dong_thoi_gian::BangDongThoiGian, goc_nhin::BangGocNhin, nut_gat::BangNutGat,
    quan_ao::BangQuanAo, tao_mat::BangTaoMat, tao_than::BangTaoThan, thanh_tren::BangThanhTren, thong_tin::BangThongTin,
    thu_vien::BangThuVien, tham_so::BangThamSo, cong_cu::BangCongCu,
};
use egui::{Rect, Ui};

/// Bề rộng mặc định / khoảng co giãn của dải trái (điểm). Tối đa 520 trên 1280 vẫn để vùng 3D > 50 %.
pub const RONG_TRAI: f32 = 340.0;
/// Bề rộng cột "Các bước" (cố định).
pub const RONG_BUOC: f32 = 212.0;
pub const KHOANG_TRAI: std::ops::RangeInclusive<f32> = 220.0..=520.0;
/// Dải trái không rộng quá tỉ lệ này của bề rộng cửa sổ (cửa sổ nhỏ vẫn chừa chỗ cho vùng 3D).
pub const TI_LE_TRAI_MAX: f32 = 0.45;

/// Bề rộng tối đa của dải trái với cửa sổ rộng `rong`: min(520, 45 % cửa sổ), không dưới 220.
pub fn rong_trai_toi_da(rong: f32) -> f32 {
    let (a, b) = (*KHOANG_TRAI.start(), *KHOANG_TRAI.end());
    if rong.is_finite() { (rong * TI_LE_TRAI_MAX).clamp(a, b) } else { b }
}

/// Thẻ của dải trái.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum The {
    #[default]
    Tao,
    ChuyenDong,
    Xuong,
    QuanAo,
    Toc,
    BieuCam,
    CongCu,
}

impl The {
    /// Mọi thẻ; chỉ số 0..2 giữ như cũ (`o_the[k]` theo thứ tự này).
    pub const TAT_CA: [The; 7] = [The::Tao, The::ChuyenDong, The::Xuong, The::QuanAo, The::Toc, The::BieuCam, The::CongCu];
    /// Thứ tự HIỆN trên hàng thẻ.
    pub const THU_TU_HIEN: [The; 7] = [The::Tao, The::QuanAo, The::Toc, The::BieuCam, The::ChuyenDong, The::Xuong, The::CongCu];

    /// Chữ trên thẻ.
    pub fn chu(self) -> &'static str {
        match self {
            The::Tao => "Dáng người",
            The::QuanAo => "Quần áo",
            The::Toc => "Tóc",
            The::BieuCam => "Biểu cảm",
            The::ChuyenDong => "Chuyển động",
            The::Xuong => "Xương",
            The::CongCu => "Công cụ",
        }
    }
}

/// Giữ mọi bảng con (trạng thái riêng của chúng sống qua các khung) + thẻ đang mở.
#[derive(Clone, Debug)]
pub struct BangBoCuc {
    pub thanh_tren: BangThanhTren,
    pub quan_ao: BangQuanAo,
    pub bieu_cam: BangBieuCam,
    pub thong_tin: BangThongTin,
    pub goc_nhin: BangGocNhin,
    pub cai_dat: BangCaiDat,
    pub nut_gat: BangNutGat,
    pub cay_xuong: BangCayXuong,
    pub tao_than: BangTaoThan,
    pub tao_mat: BangTaoMat,
    pub chon_toc: BangChonToc,
    pub chon_do: BangChonDo,
    pub chuyen_dong: BangChuyenDong,
    pub dong_thoi_gian: BangDongThoiGian,
    pub thu_vien: BangThuVien,
    pub bao_loi: BangBaoLoi,
    /// Tham số của kiểu tóc đang đội (thẻ Tóc, dưới hàng màu).
    pub tham_so_toc: BangThamSo,
    pub cong_cu: BangCongCu,
    /// Thẻ đang mở ở dải trái.
    pub the: The,
    /// Ô của từng thẻ (theo thứ tự `The::TAT_CA`) ở khung vừa rồi.
    pub o_the: [Rect; 7],
    /// Vùng 3D (phần cửa sổ không bị dải nào che) ở khung vừa rồi.
    pub vung_3d: Rect,
    /// Phần đáy của cột "Các bước" (Cài đặt / Thông tin / Báo lỗi) và phần trên của nó (thẻ + mục con, có thể cuộn) ở khung vừa rồi.
    pub o_duoi: Rect,
    pub o_buoc: Rect,
    /// Cao khối đáy (kể cả vạch ngăn) ở khung trước, để đẩy nó sát đáy cột khi đủ chỗ.
    pub cao_duoi: f32,
}

impl Default for BangBoCuc {
    fn default() -> Self {
        let mut bao_loi = BangBaoLoi::default();
        bao_loi.dong_san = true;
        let (mut nut_gat, mut chon_do, mut thu_vien) = (BangNutGat::default(), BangChonDo::default(), BangThuVien::default());
        (nut_gat.dong_san, chon_do.dong_san, thu_vien.dong_san) = (true, true, true);
        BangBoCuc {
            thanh_tren: Default::default(),
            quan_ao: Default::default(),
            bieu_cam: Default::default(),
            thong_tin: BangThongTin { dong_san: true },
            goc_nhin: Default::default(),
            cai_dat: BangCaiDat { dong_san: true, co_nut_xuat: false, ..Default::default() },
            nut_gat: nut_gat,
            cay_xuong: Default::default(),
            tao_than: Default::default(),
            tao_mat: Default::default(),
            chon_toc: Default::default(),
            chon_do: chon_do,
            chuyen_dong: Default::default(),
            dong_thoi_gian: Default::default(),
            thu_vien: thu_vien,
            bao_loi,
            tham_so_toc: Default::default(),
            cong_cu: Default::default(),
            the: The::Tao,
            o_the: [Rect::NOTHING; 7],
            vung_3d: Rect::NOTHING,
            o_duoi: Rect::NOTHING,
            o_buoc: Rect::NOTHING,
            cao_duoi: 0.0,
        }
    }
}

impl BangBoCuc {
    /// Vẽ cả bố cục, trả hình chữ nhật vùng 3D (toạ độ điểm egui của cửa sổ).
    pub fn ve_bo_cuc(&mut self, ui: &mut Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) -> Rect {
        let toi_da = rong_trai_toi_da(ui.max_rect().width());
        // Chữ rõ: chữ thường và chữ phụ đều ≥ 4,5:1 trên nền tối (mặc định egui: 140 / 70 → mờ như bị khoá). Nút khoá vẫn mờ.
        ui.visuals_mut().widgets.noninteractive.fg_stroke.color = CHU;
        ui.visuals_mut().weak_text_color = Some(CHU_PHU);
        // Dải trên (1 dòng) vẽ trước nhất: chiếm hết bề ngang trên cùng.
        egui::Panel::top("bo_cuc_tren").resizable(false).show(ui, |ui| {
            self.thanh_tren.ve(ui, xem, ra);
        });
        // Dải dưới vẽ TRƯỚC để chiếm hết bề ngang dưới đáy; dải trái nằm phía trên nó.
        egui::Panel::bottom("bo_cuc_duoi").resizable(false).show(ui, |ui| {
            self.dong_thoi_gian.ve(ui, &xem.dong_thoi_gian, ra);
        });
        // Cột "Các bước" (thẻ + mục con của Dáng người + Cài đặt/Thông tin/Báo lỗi đóng sẵn ở đáy), rồi cột nội dung.
        egui::Panel::left("bo_cuc_buoc").resizable(false).default_size(RONG_BUOC).show(ui, |ui| {
            // Cả cột là MỘT vùng cuộn: thẻ ở trên, Cài đặt / Thông tin / Báo lỗi ở dưới; đủ chỗ thì đáy dính sát đáy cột, thiếu thì cuộn.
            let cao_cot = ui.available_height();
            let tren = egui::ScrollArea::vertical().id_salt("bo_cuc_buoc_cuon").auto_shrink([false, false]).show(ui, |ui| {
                let y0 = ui.cursor().top();
                self.hang_the(ui, &xem.tao_than);
                let cao_tren = ui.cursor().top() - y0;
                ui.add_space((cao_cot - cao_tren - self.cao_duoi - 8.0).max(0.0));
                let y1 = ui.cursor().top();
                ui.separator();
                self.cai_dat.ve(ui, &xem.cai_dat, ra);
                self.thong_tin.ve(ui, &xem.thong_tin, ra);
                self.bao_loi.ve(ui, &xem.bao_loi, ra);
                let y2 = ui.cursor().top();
                self.cao_duoi = y2 - y1;
                self.o_duoi = Rect::from_min_max(egui::pos2(ui.max_rect().left(), y1), egui::pos2(ui.max_rect().right(), y2));
            });
            self.o_buoc = tren.inner_rect;
        });
        let toi_da_noi_dung = (toi_da - RONG_BUOC).max(*KHOANG_TRAI.start());
        egui::Panel::left("bo_cuc_trai").default_size(RONG_TRAI.min(toi_da_noi_dung)).size_range(*KHOANG_TRAI.start()..=toi_da_noi_dung).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("bo_cuc_cuon").auto_shrink([false, false]).show(ui, |ui| {
                self.noi_dung_the(ui, xem, ra);
            });
        });
        // Dải hẹp Góc nhìn + Khung dây + Hiện xương phía trên vùng 3D (vùng 3D trừ dải này).
        egui::Panel::top("bo_cuc_goc_nhin").resizable(false).show(ui, |ui| {
            self.goc_nhin.ve(ui, &xem.goc_nhin, ra);
        });
        self.vung_3d = ui.available_rect_before_wrap();
        self.vung_3d
    }

    /// Cột các bước: bấm một thẻ → mở thẻ đó (chỉ đổi trạng thái XEM, không phát lệnh); dưới "Dáng người" (khi đang
    /// mở) là các mục con.
    fn hang_the(&mut self, ui: &mut Ui, tao: &XemTaoThan) {
        ui.add_space(4.0);
        ui.label(egui::RichText::new("CÁC BƯỚC").small().weak());
        for the in The::THU_TU_HIEN {
            let r = hang_nav(ui, the.chu(), "", self.the == the, false, 0.0);
            let k = The::TAT_CA.iter().position(|t| *t == the).unwrap_or(0);
            self.o_the[k] = r.rect;
            if r.clicked() {
                self.the = the;
            }
            if the == The::Tao && self.the == The::Tao {
                self.tao_than.nav(ui, tao);
            }
        }
    }

    /// Các bảng của thẻ đang mở.
    fn noi_dung_the(&mut self, ui: &mut Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) {
        let mut mat_mo = false;
        if !matches!(self.the, The::Tao | The::ChuyenDong) {
            ui.heading(self.the.chu());
        }
        match self.the {
            The::Tao => {
                self.tao_than.ve(ui, &xem.tao_than, ra);
                let (chinh, loc) = (self.tao_than.ds.muc == 0, self.tao_than.ds.chi_da_chinh || !self.tao_than.loc.chu().is_empty());
                if !xem.thu_vien.mau.is_empty() && (!crate::tao_than::la_vung(&xem.tao_than.thanh) || (chinh && !loc)) {
                    self.thu_vien.ve(ui, &xem.thu_vien, ra);
                }
            }
            The::QuanAo => self.quan_ao.ve(ui, xem, ra),
            The::Toc => {
                self.chon_toc.ve_kieu(ui, &xem.chon_toc, ra);
                self.chon_toc.ve_dieu_chinh(ui, &xem.chon_toc, Some((&xem.tao_than.ngoai_hinh, &xem.tao_than.bang_mau.toc)), ra);
                self.tham_so_toc.ve(ui, &xem.chon_toc.tham_so, ra);
            }
            The::BieuCam => {
                self.bieu_cam.ve(ui, xem, ra);
                let tao_mat = &mut self.tao_mat;
                let r = egui::CollapsingHeader::new("Chi tiết").id_salt("bieu_cam_chi_tiet").show(ui, |ui| tao_mat.ve(ui, &xem.tao_mat, ra));
                mat_mo = r.body_returned.is_some();
            }
            The::ChuyenDong => {
                self.chuyen_dong.ve(ui, &xem.chuyen_dong, ra);
                let mut b = xem.de_dung.toc_dung_dua;
                if ui.checkbox(&mut b, "Tóc đung đưa").changed() {
                    ra.push(Lenh::Xem(LenhXem::TocDungDua(b)));
                }
                let (mut b, cho) = (xem.de_dung.ao_dung_dua, xem.de_dung.ao_cho.as_deref());
                let chu = cho.map_or("Áo đung đưa".into(), |c| format!("Áo đung đưa ({c})"));
                if ui.add_enabled(b || cho.is_none(), egui::Checkbox::new(&mut b, chu)).changed() {
                    ra.push(Lenh::Xem(LenhXem::AoDungDua(b)));
                }
            }
            The::Xuong => {
                self.cay_xuong.ve(ui, &xem.cay_xuong, ra);
                self.nut_gat.ve(ui, &xem.nut_gat, ra);
                self.chon_do.ve(ui, &xem.chon_do, ra);
            }
            The::CongCu => self.cong_cu.ve(ui, &xem.cong_cu, ra),
        }
        // Bảng không được vẽ khung này (thẻ ẩn / mục gập): kết thúc mọi lần kéo dở của chúng.
        if self.the != The::Tao {
            self.tao_than.dung_keo(ra);
        }
        if self.the != The::Toc {
            self.chon_toc.dung_keo(ra);
            self.tham_so_toc.dung_keo(ra);
        }
        if !mat_mo {
            self.tao_mat.dung_keo(ra);
        }
        if self.the != The::Xuong {
            self.cay_xuong.dung_keo(ra);
            self.nut_gat.dung_keo(ra);
        }
    }
}

impl Bang for BangBoCuc {
    type Xem = XemBoCuc;

    fn ten(&self) -> &'static str {
        "bo_cuc"
    }

    fn ve(&mut self, ui: &mut Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) {
        self.ve_bo_cuc(ui, xem, ra);
    }
}
