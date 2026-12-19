//! Bố cục chung (GD-3.6): dải TRÁI có hàng thẻ Tạo / Chuyển động / Xương (bấm chuột để đổi thẻ) chứa các bảng
//! tương ứng, dưới thẻ luôn có Góc nhìn, Thông tin, Báo lỗi; dải DƯỚI là dòng thời gian; phần còn lại là vùng 3D.
//! Vùng 3D trả về qua `ve_bo_cuc` (và ghi vào `vung_3d`) để app đặt cảnh vào đó.
//! Thẻ Tạo: tạo thân, tạo mặt, chọn tóc, chọn đồ, thư viện mẫu. Thẻ Chuyển động: chuyển động. Thẻ Xương: cây xương,
//! nút gạt. Space chỉ do bảng dòng thời gian xử lý (luôn vẽ ở dải dưới) → đúng 1 `Phat` mỗi lần bấm.
use crate::kieu::{Bang, Lenh, XemBoCuc};
use crate::{
    bao_loi::BangBaoLoi, cai_dat::BangCaiDat, cay_xuong::BangCayXuong, chon_do::BangChonDo, chon_toc::BangChonToc,
    chuyen_dong::BangChuyenDong, dong_thoi_gian::BangDongThoiGian, goc_nhin::BangGocNhin, nut_gat::BangNutGat,
    tao_mat::BangTaoMat, tao_than::BangTaoThan, thong_tin::BangThongTin, thu_vien::BangThuVien,
};
use egui::{Rect, Ui};

/// Bề rộng mặc định / khoảng co giãn của dải trái (điểm). Tối đa 520 trên 1280 vẫn để vùng 3D > 50 %.
pub const RONG_TRAI: f32 = 300.0;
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
}

impl The {
    pub const TAT_CA: [The; 3] = [The::Tao, The::ChuyenDong, The::Xuong];

    /// Chữ trên thẻ.
    pub fn chu(self) -> &'static str {
        match self {
            The::Tao => "Tạo",
            The::ChuyenDong => "Chuyển động",
            The::Xuong => "Xương",
        }
    }
}

/// Giữ mọi bảng con (trạng thái riêng của chúng sống qua các khung) + thẻ đang mở.
#[derive(Clone, Debug)]
pub struct BangBoCuc {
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
    /// Thẻ đang mở ở dải trái.
    pub the: The,
    /// Ô của từng thẻ (theo thứ tự `The::TAT_CA`) ở khung vừa rồi.
    pub o_the: [Rect; 3],
    /// Vùng 3D (phần cửa sổ không bị dải nào che) ở khung vừa rồi.
    pub vung_3d: Rect,
}

impl Default for BangBoCuc {
    fn default() -> Self {
        BangBoCuc {
            thong_tin: Default::default(),
            goc_nhin: Default::default(),
            cai_dat: Default::default(),
            nut_gat: Default::default(),
            cay_xuong: Default::default(),
            tao_than: Default::default(),
            tao_mat: Default::default(),
            chon_toc: Default::default(),
            chon_do: Default::default(),
            chuyen_dong: Default::default(),
            dong_thoi_gian: Default::default(),
            thu_vien: Default::default(),
            bao_loi: Default::default(),
            the: The::Tao,
            o_the: [Rect::NOTHING; 3],
            vung_3d: Rect::NOTHING,
        }
    }
}

impl BangBoCuc {
    /// Vẽ cả bố cục, trả hình chữ nhật vùng 3D (toạ độ điểm egui của cửa sổ).
    pub fn ve_bo_cuc(&mut self, ui: &mut Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) -> Rect {
        let toi_da = rong_trai_toi_da(ui.max_rect().width());
        // Dải dưới vẽ TRƯỚC để chiếm hết bề ngang dưới đáy; dải trái nằm phía trên nó.
        egui::Panel::bottom("bo_cuc_duoi").resizable(false).show(ui, |ui| {
            self.dong_thoi_gian.ve(ui, &xem.dong_thoi_gian, ra);
        });
        egui::Panel::left("bo_cuc_trai").default_size(RONG_TRAI.min(toi_da)).size_range(*KHOANG_TRAI.start()..=toi_da).show(ui, |ui| {
            self.hang_the(ui);
            ui.separator();
            egui::ScrollArea::vertical().id_salt("bo_cuc_cuon").auto_shrink([false, false]).show(ui, |ui| {
                self.noi_dung_the(ui, xem, ra);
                ui.separator();
                self.goc_nhin.ve(ui, &xem.goc_nhin, ra);
                self.cai_dat.ve(ui, &xem.cai_dat, ra);
                self.thong_tin.ve(ui, &xem.thong_tin, ra);
                self.bao_loi.ve(ui, &xem.bao_loi, ra);
            });
        });
        self.vung_3d = ui.available_rect_before_wrap();
        self.vung_3d
    }

    /// Hàng thẻ: bấm một thẻ → mở thẻ đó (chỉ đổi trạng thái XEM của bố cục, không phát lệnh).
    fn hang_the(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (k, the) in The::TAT_CA.into_iter().enumerate() {
                let r = ui.selectable_label(self.the == the, the.chu());
                self.o_the[k] = r.rect;
                if r.clicked() {
                    self.the = the;
                }
            }
        });
    }

    /// Các bảng của thẻ đang mở.
    fn noi_dung_the(&mut self, ui: &mut Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) {
        match self.the {
            The::Tao => {
                self.tao_than.ve(ui, &xem.tao_than, ra);
                self.tao_mat.ve(ui, &xem.tao_mat, ra);
                self.chon_toc.ve(ui, &xem.chon_toc, ra);
                self.chon_do.ve(ui, &xem.chon_do, ra);
                self.thu_vien.ve(ui, &xem.thu_vien, ra);
            }
            The::ChuyenDong => self.chuyen_dong.ve(ui, &xem.chuyen_dong, ra),
            The::Xuong => {
                self.cay_xuong.ve(ui, &xem.cay_xuong, ra);
                self.nut_gat.ve(ui, &xem.nut_gat, ra);
            }
        }
        // Bảng của thẻ đang ẩn không còn được vẽ: kết thúc mọi lần kéo dở của chúng.
        if self.the != The::Tao {
            self.tao_than.dung_keo(ra);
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
