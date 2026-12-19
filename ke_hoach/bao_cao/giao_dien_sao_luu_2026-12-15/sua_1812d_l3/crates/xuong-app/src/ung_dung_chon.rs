//! Chuột trong vùng 3D của app (GD-7.2): chọn xương + kéo gizmo (`chon.rs`) → lệnh qua `xu_ly` (lịch sử: một lần
//! kéo = một bước); mỗi khung đồng bộ gizmo với xương đang chọn và gộp đoạn gizmo vào cảnh.
use crate::chon::NguCanhChon;
use crate::ung_dung::UngDungXuong;
use xuong_ve::kieu::{LenhCam, LoaiChuot, MayQuay, SuKienChuot, Tia, Vec3};

impl UngDungXuong {
    /// Một sự kiện chuột trong vùng 3D (thân của `UngDung::chuot`). Nhấn khi con trỏ đang trên bảng egui → bỏ qua.
    /// Trả true = app đã dùng sự kiện (máy quay đứng yên).
    pub fn chuot_3d(&mut self, t: Tia, sk: SuKienChuot) -> bool {
        if sk.loai == LoaiChuot::Nhan && self.chuot_tren_bang {
            return false;
        }
        let nc = NguCanhChon {
            doan: if self.canh.hien_xuong { &self.canh.doan } else { &[] },
            ten_doan: &self.canh.ten_doan,
            xoay_tay: Some(&self.du_an.xoay_tay),
        };
        let mut ra = Vec::new();
        let dung = self.keo_gizmo.chuot_voi(&t, &sk, &nc, &mut ra);
        if !ra.is_empty() {
            self.xu_ly(&ra);
        }
        dung
    }

    /// Bộ vẽ sắp áp `l` lên máy quay của nó trong khung này → áp y hệt lên bản sao máy quay dùng để vẽ/bắt gizmo
    /// (máy của sự kiện chuột gần nhất, hoặc máy dự phòng nếu chưa có), để cỡ gizmo luôn theo máy HIỆN TẠI.
    pub(crate) fn theo_lenh_cam(&mut self, l: LenhCam) {
        let (mut may, vung) = self.keo_gizmo.nhin.take().unwrap_or_else(|| self.nhin_du_phong());
        self.tu_dong_ban_sao(&mut may); // đúng thứ tự bộ vẽ: `tu_dong` (có thể hạ cờ `tu_chinh`) rồi mới đến lệnh
        may.lenh(l, self.canh.hop);
        self.keo_gizmo.nhin = Some((may, vung));
    }

    /// Chạy `MayQuay::tu_dong` trên bản sao máy quay của gizmo với đúng đầu vào bộ vẽ dùng cho máy thật (L8): lưới đổi
    /// cỡ > 1,5 lần → máy thật đặt lại + hạ cờ `tu_chinh`, bản sao đi theo thay vì giữ cờ cũ tới sự kiện chuột kế.
    fn tu_dong_ban_sao(&self, may: &mut MayQuay) {
        let c = self.canh.canh();
        may.tu_dong(!c.vat.is_empty(), xuong_ve::canh_ve::the_he(&c), c.hop);
    }

    /// Đồng bộ gizmo với `chon_xuong` + đoạn xương hiện tại, ghi đoạn gizmo vào cảnh (gọi mỗi khung).
    /// Chưa có sự kiện chuột nào (vd chọn xương từ cây xương ngay sau khi mở) → vẽ bằng máy quay dự phòng
    /// (`nhin_du_phong`) để gizmo hiện NGAY, không chờ chuột.
    pub(crate) fn cap_nhat_gizmo(&mut self) {
        let c = &self.canh;
        self.keo_gizmo.dat_xuong(self.chon_xuong.as_deref(), &c.doan, &c.ten_doan);
        let mut gz = std::mem::take(&mut self.canh.doan_gizmo);
        gz.clear();
        match (&self.keo_gizmo.nhin, &self.keo_gizmo.gizmo) {
            (None, Some(g)) => {
                let (may, vung) = self.nhin_du_phong();
                g.ve_vao(&may, vung[3], &mut gz);
            }
            _ => self.keo_gizmo.ve_vao(&mut gz),
        }
        self.canh.doan_gizmo = gz;
        self.canh.dung_doan_ve();
    }

    /// Máy quay + vùng 3D (px) khi chưa có sự kiện chuột: máy quay đã lưu trong dự án (`du_an.may_quay`) nếu có,
    /// không thì máy mặc định vừa khung hộp cảnh; vùng = vùng 3D của bố cục × điểm ảnh/điểm (chưa vẽ khung nào →
    /// 1280×800). Cùng cách bộ vẽ đặt máy lúc mở → bán kính gizmo trên màn hình đúng như sau khi có chuột.
    pub fn nhin_du_phong(&self) -> (MayQuay, [u32; 4]) {
        let r = self.vung_3d;
        let k = if self.diem_anh > 0.0 { self.diem_anh } else { 1.0 };
        let vung = if r.is_positive() && r.is_finite() {
            let px = |v: f32| (v * k).round().max(0.0) as u32;
            [px(r.min.x), px(r.min.y), px(r.width()).max(1), px(r.height()).max(1)]
        } else {
            [0, 0, 1280, 800]
        };
        let mut may = MayQuay::default();
        match self.du_an.may_quay.filter(|m| m.iter().all(|v| v.is_finite())) {
            Some([x, y, z, huong, nghieng, kc]) => {
                if self.canh.hop.0 != self.canh.hop.1 {
                    may.vua_khung(self.canh.hop); // đặt bán kính cảnh (near/far), rồi ghi đè vị trí đã lưu
                }
                (may.tam, may.huong, may.nghieng, may.khoang_cach) = (Vec3::new(x, y, z), huong, nghieng, kc.max(1e-3));
            }
            None if self.canh.hop.0 != self.canh.hop.1 => may.vua_khung(self.canh.hop),
            None => {}
        }
        may.ti_le = vung[2] as f32 / vung[3] as f32;
        (may, vung)
    }
}
