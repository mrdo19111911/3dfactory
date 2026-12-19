//! Chuột trong vùng 3D → chọn xương (đoạn gần nhất theo px, `xuong_ve::kieu::doan_gan_nhat`) và kéo gizmo xoay
//! (`xuong_ve::gizmo::Gizmo`) → `Lenh::XoayXuong`. Mục GD-7.2.
//!
//! Quy ước:
//! - Chỉ nút TRÁI; nút phải/giữa trả false (máy quay dùng). Con trỏ ngoài `vung` → không chọn.
//! - Nhấn: trúng vòng gizmo của xương đang chọn → bắt đầu kéo (`BatDauKeo`); không thì trúng đoạn xương → chọn
//!   (`Xem(ChonXuong(Some))`, trả true); trượt hết → bỏ chọn (`Xem(ChonXuong(None))` nếu đang chọn) và trả false
//!   để máy quay xoay như thường.
//! - Kéo: mỗi sự kiện phát `XoayXuong { moi: delta · xoay_lúc_bắt_đầu }` (delta = quaternion THẾ GIỚI của vòng,
//!   tính từ lúc nhấn → không cộng dồn sai số); thả: `KetThucKeo`. Lịch sử gộp cả lần kéo thành MỘT bước.
//! - Gizmo đặt ở ĐẦU đoạn của xương, hệ trục thế giới; vẽ bằng đoạn thẳng gộp vào `Canh::doan` (`ve_vao`).
use crate::kieu::{Doan, Lenh, LenhXem, Quat};
use std::collections::BTreeMap;
use xuong_ve::chuot::trong_vung;
use xuong_ve::gizmo::Gizmo;
use xuong_ve::kieu::{doan_gan_nhat, LoaiChuot, MayQuay, NutChuot, SuKienChuot, Tia};

/// Bấm cách đoạn xương xa hơn ngần này (px) → không trúng.
pub const NGUONG_XUONG_PX: f32 = 12.0;

/// Tên xương có đoạn gần con trỏ nhất. `ten_doan[i]` = tên xương của `doan[i]` (thiếu/rỗng → không chọn được).
pub fn chon_xuong(t: &Tia, su_kien: &SuKienChuot, doan: &[Doan], ten_doan: &[String]) -> Option<String> {
    if !trong_vung(su_kien.px, su_kien.vung) {
        return None;
    }
    let i = doan_gan_nhat(t, doan, NGUONG_XUONG_PX, &su_kien.may, su_kien.vung)?;
    ten_doan.get(i).filter(|s| !s.is_empty()).cloned()
}

/// Dữ liệu app đưa vào mỗi sự kiện chuột (mượn trong một lời gọi).
#[derive(Clone, Copy, Debug, Default)]
pub struct NguCanhChon<'a> {
    /// Đoạn xương đang hiện (rỗng = không chọn được xương).
    pub doan: &'a [Doan],
    pub ten_doan: &'a [String],
    /// Xoay tay hiện tại của dự án (để lấy giá trị lúc bắt đầu kéo). None = coi như đơn vị.
    pub xoay_tay: Option<&'a BTreeMap<String, Quat>>,
}

/// Trạng thái chọn xương + kéo gizmo xoay của xương đang chọn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeoGizmo {
    pub xuong: Option<String>,
    /// Gizmo tại đầu xương đang chọn (None = chưa chọn / xương không có đoạn).
    pub gizmo: Option<Gizmo>,
    /// Đang kéo: xoay tay của xương lúc nhấn (`Some(None)` = xương chưa có khoá → đơn vị).
    pub xoay_dau: Option<Option<Quat>>,
    /// Máy quay + vùng 3D của sự kiện chuột gần nhất (để vẽ gizmo đúng bán kính px).
    pub nhin: Option<(MayQuay, [u32; 4])>,
    /// Lần kéo hiện tại đã phát `XoayXuong` nào chưa (chưa → kéo 0 độ không phát gì, khỏi tạo bước rỗng).
    pub da_xoay: bool,
}

impl KeoGizmo {
    /// Như `chuot_voi` nhưng không có đoạn xương / xoay tay (chỉ kéo được gizmo đã đặt). Trả true nếu đã dùng.
    pub fn chuot(&mut self, t: &Tia, su_kien: &SuKienChuot, ra: &mut Vec<Lenh>) -> bool {
        self.chuot_voi(t, su_kien, &NguCanhChon::default(), ra)
    }

    /// Xử lý một sự kiện chuột; ghi lệnh phát ra vào `ra` (theo quy ước đầu file). Trả true nếu đã dùng sự kiện.
    pub fn chuot_voi(&mut self, t: &Tia, sk: &SuKienChuot, nc: &NguCanhChon, ra: &mut Vec<Lenh>) -> bool {
        self.nhin = Some((sk.may.clone(), sk.vung));
        if sk.nut != NutChuot::Trai {
            return false;
        }
        match sk.loai {
            LoaiChuot::Nhan => self.nhan(t, sk, nc, ra),
            LoaiChuot::Keo => self.keo(sk, ra),
            LoaiChuot::Tha => self.tha(ra),
        }
    }

    fn nhan(&mut self, t: &Tia, sk: &SuKienChuot, nc: &NguCanhChon, ra: &mut Vec<Lenh>) -> bool {
        if !trong_vung(sk.px, sk.vung) {
            return false;
        }
        if let (Some(g), Some(ten)) = (self.gizmo.as_mut(), self.xuong.as_ref()) {
            if g.bat_dau(sk.px, &sk.may, sk.vung).is_some() {
                self.xoay_dau = Some(nc.xoay_tay.and_then(|m| m.get(ten).copied()));
                self.da_xoay = false;
                ra.push(Lenh::BatDauKeo);
                return true;
            }
        }
        let ten = chon_xuong(t, sk, nc.doan, nc.ten_doan);
        let trung = ten.is_some();
        if ten != self.xuong {
            ra.push(Lenh::Xem(LenhXem::ChonXuong(ten.clone())));
            self.dat_xuong(ten.as_deref(), nc.doan, nc.ten_doan);
        }
        trung
    }

    fn keo(&mut self, sk: &SuKienChuot, ra: &mut Vec<Lenh>) -> bool {
        let (Some(g), Some(ten), Some(dau)) = (self.gizmo.as_mut(), self.xuong.as_ref(), self.xoay_dau) else {
            return false;
        };
        let Some(d) = g.keo(sk.px, &sk.may, sk.vung) else { return false };
        let moi = (d * dau.unwrap_or(Quat::IDENTITY)).normalize();
        let chua_doi = !self.da_xoay && moi.abs_diff_eq(dau.unwrap_or(Quat::IDENTITY), 1e-6);
        if moi.is_finite() && !chua_doi {
            self.da_xoay = true;
            ra.push(Lenh::XoayXuong { xuong: ten.clone(), cu: dau, moi: Some(moi) });
        }
        true
    }

    fn tha(&mut self, ra: &mut Vec<Lenh>) -> bool {
        if self.xoay_dau.take().is_none() {
            return false;
        }
        if let Some(g) = self.gizmo.as_mut() {
            g.ket_thuc();
        }
        ra.push(Lenh::KetThucKeo);
        true
    }

    /// Đồng bộ với xương đang chọn của app (gọi mỗi khung + khi chọn): đặt gizmo ở đầu đoạn của xương `ten`,
    /// dời tâm theo đoạn mới khi không kéo; xương không có đoạn / `None` → bỏ gizmo. Không cấp phát khi không đổi.
    pub fn dat_xuong(&mut self, ten: Option<&str>, doan: &[Doan], ten_doan: &[String]) {
        if self.xuong.as_deref() != ten {
            self.xuong = ten.map(String::from);
            self.gizmo = None;
        }
        let tam = ten.and_then(|n| ten_doan.iter().position(|s| s == n)).and_then(|i| doan.get(i)).map(|d| d.0);
        match (tam, self.gizmo.as_mut()) {
            (None, _) => self.gizmo = None,
            (Some(p), Some(g)) => {
                if g.keo_hien().is_none() {
                    g.tam = p;
                }
            }
            (Some(p), None) => self.gizmo = Some(Gizmo::moi(p, Quat::IDENTITY)),
        }
    }

    /// Ghi nối đoạn của gizmo (nếu có, và đã biết máy quay qua một sự kiện chuột) vào `ra`.
    pub fn ve_vao(&self, ra: &mut Vec<Doan>) {
        if let (Some(g), Some((may, vung))) = (&self.gizmo, &self.nhin) {
            g.ve_vao(may, vung[3], ra);
        }
    }
}
