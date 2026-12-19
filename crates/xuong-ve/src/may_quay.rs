//! Máy quay quỹ đạo: thuần toán, không đụng cửa sổ hay GPU (chép từ `xuong-xem/src/ve/may_quay.rs`, XEM-1.0).
//! `huong` = góc quanh trục y (0 → máy ở +z nhìn về −z), `nghieng` = góc ngẩng (dương → máy ở trên cao).

use crate::kieu::LenhCam;
use glam::{Mat4, Vec3, Vec4};

pub const GOC_NHIN: f32 = 35.0 * std::f32::consts::PI / 180.0;
const NGHIENG_TOI_DA: f32 = 1.55;
const DO_NHAY_XOAY: f32 = 0.008;
const DO_NHAY_PHONG: f32 = 0.15;

#[derive(Clone, Debug, PartialEq)]
pub struct MayQuay {
    pub tam: Vec3,
    pub huong: f32,
    pub nghieng: f32,
    pub khoang_cach: f32,
    /// Bán kính cảnh (nửa đường chéo hộp bao) — dùng để đặt near/far và giới hạn phóng.
    pub ban_kinh: f32,
    /// Rộng / cao của khung nhìn.
    pub ti_le: f32,
    /// (thế hệ, bán kính hộp) của lưới đã tự vừa khung lần gần nhất.
    da_thay: Option<(u64, f32)>,
    /// Cỡ người đang áp (`dat_co`).
    co: f32,
    /// Người dùng đã tự xoay / kéo / cuộn máy; bật thì `LenhCam::TuVua` không đụng máy. Mọi lệnh góc nhìn khác hạ cờ.
    pub tu_chinh: bool,
}

impl Default for MayQuay {
    fn default() -> Self {
        let mut m = MayQuay { tam: Vec3::new(0.0, 1.0, 0.0), huong: 0.0, nghieng: 0.0, khoang_cach: 4.0, ban_kinh: 1.0, ti_le: 1.6, da_thay: None, co: 1.0, tu_chinh: false };
        m.vua_khung((Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)));
        m
    }
}

fn hop_tot(hop: (Vec3, Vec3)) -> bool {
    hop.0.is_finite() && hop.1.is_finite()
}

impl MayQuay {
    /// Ba trục của máy trong hệ thế giới: (phải, lên, lùi). `lùi` chỉ từ tâm về phía máy.
    pub fn truc(&self) -> (Vec3, Vec3, Vec3) {
        let (sh, ch) = self.huong.sin_cos();
        let (sn, cn) = self.nghieng.sin_cos();
        let lui = Vec3::new(sh * cn, sn, ch * cn);
        let phai = Vec3::new(ch, 0.0, -sh);
        (phai, lui.cross(phai), lui)
    }

    pub fn mat(&self) -> Vec3 {
        self.tam + self.truc().2 * self.khoang_cach
    }

    /// (near, far) tự theo cỡ vật và khoảng cách.
    pub fn gan_xa(&self) -> (f32, f32) {
        let gan = (self.khoang_cach * 0.02).max(self.ban_kinh * 1e-3).max(1e-4);
        let xa = self.khoang_cach + (self.ban_kinh * 6.0).max(8.0);
        (gan, xa.max(gan * 10.0))
    }

    /// Ma trận chiếu × nhìn (độ sâu 0..1 như wgpu).
    pub fn nhin_chieu(&self) -> Mat4 {
        // tự viết (API camera của glam đổi theo bản): nhìn = hệ trục máy, chiếu = phối cảnh tay phải, độ sâu 0..1
        let (phai, len, lui) = self.truc();
        let (gan, xa) = self.gan_xa();
        let mat = self.mat();
        let nhin = Mat4::from_cols(
            Vec4::new(phai.x, len.x, lui.x, 0.0),
            Vec4::new(phai.y, len.y, lui.y, 0.0),
            Vec4::new(phai.z, len.z, lui.z, 0.0),
            Vec4::new(-phai.dot(mat), -len.dot(mat), -lui.dot(mat), 1.0),
        );
        let f = 1.0 / (GOC_NHIN * 0.5).tan();
        let chieu = Mat4::from_cols(
            Vec4::new(f / self.ti_le.max(1e-3), 0.0, 0.0, 0.0),
            Vec4::new(0.0, f, 0.0, 0.0),
            Vec4::new(0.0, 0.0, xa / (gan - xa), -1.0),
            Vec4::new(0.0, 0.0, gan * xa / (gan - xa), 0.0),
        );
        chieu * nhin
    }

    /// Kéo chuột trái: (dx, dy) điểm ảnh. Kéo sang phải → vật quay theo tay.
    pub fn xoay(&mut self, dx: f32, dy: f32) {
        self.tu_chinh |= dx != 0.0 || dy != 0.0; // không đổi gì thì không tính là tự chỉnh
        self.huong = (self.huong - dx * DO_NHAY_XOAY).rem_euclid(std::f32::consts::TAU);
        self.nghieng = (self.nghieng + dy * DO_NHAY_XOAY).clamp(-NGHIENG_TOI_DA, NGHIENG_TOI_DA);
    }

    /// Kéo chuột phải/giữa: điểm dưới con trỏ đi theo con trỏ. `cao_px` = chiều cao khung nhìn.
    pub fn doi(&mut self, dx: f32, dy: f32, cao_px: f32) {
        self.tu_chinh |= dx != 0.0 || dy != 0.0;
        let (phai, len, _) = self.truc();
        let met_moi_px = 2.0 * self.khoang_cach * (GOC_NHIN * 0.5).tan() / cao_px.max(1.0);
        self.tam += (len * dy - phai * dx) * met_moi_px;
    }

    /// Cuộn: `nac` dương = lại gần.
    pub fn phong(&mut self, nac: f32) {
        self.tu_chinh |= nac != 0.0;
        let (nho, lon) = (self.ban_kinh * 0.02, self.ban_kinh * 200.0);
        self.khoang_cach = (self.khoang_cach * (-nac * DO_NHAY_PHONG).exp()).clamp(nho.max(1e-3), lon.max(1.0));
    }

    /// Giữ hướng nhìn, đặt tâm và khoảng cách cho hộp bao nằm gọn trong khung.
    pub fn vua_khung(&mut self, hop: (Vec3, Vec3)) {
        if !hop_tot(hop) {
            return;
        }
        self.tam = (hop.0 + hop.1) * 0.5;
        self.ban_kinh = ((hop.1 - hop.0).length() * 0.5).max(1e-3);
        let nua_doc = GOC_NHIN * 0.5;
        let nua_ngang = (nua_doc.tan() * self.ti_le.max(1e-3)).atan();
        self.khoang_cach = self.ban_kinh / nua_doc.min(nua_ngang).sin() * 1.05;
    }

    pub fn lenh(&mut self, lenh: LenhCam, hop: (Vec3, Vec3)) {
        match lenh {
            LenhCam::TuVua => {
                if !self.tu_chinh {
                    self.vua_khung(hop); // giữ hướng nhìn, chỉ đổi tâm + khoảng cách
                }
                return;
            }
            LenhCam::BoTuChinh => return self.tu_chinh = false,
            _ => self.tu_chinh = false,
        }
        let huong = match lenh {
            LenhCam::Truoc | LenhCam::CanMat | LenhCam::CanDau => Some(0.0),
            LenhCam::Ben => Some(std::f32::consts::FRAC_PI_2),
            LenhCam::Sau => Some(std::f32::consts::PI),
            LenhCam::VuaKhung | LenhCam::TuVua | LenhCam::BoTuChinh => None,
        };
        if let Some(h) = huong {
            self.huong = h;
            self.nghieng = 0.0;
        }
        let ti_le = match lenh {
            LenhCam::CanMat => 0.13,
            LenhCam::CanDau => 0.22,
            _ => return self.vua_khung(hop),
        };
        // hộp đầu: khối lập phương cạnh `ti_le` × cao, giữa hộp theo x/z, sát đỉnh
        let (cao, tam) = (hop.1.y - hop.0.y, (hop.0 + hop.1) * 0.5);
        let canh = cao * ti_le;
        let (d, t) = (Vec3::new(canh, canh, canh) * 0.5, Vec3::new(tam.x, hop.1.y - canh * 0.5, tam.z));
        self.vua_khung((t - d, t + d));
    }

    /// Người phóng `k` lần quanh gốc toạ độ = máy quay co `k` lần (cảnh giữ cỡ gốc). Gọi mỗi khung, trước `tu_dong`.
    pub fn dat_co(&mut self, k: f32) {
        if k != self.co {
            let r = self.co / k;
            self.tam *= r;
            self.khoang_cach *= r;
            self.ban_kinh *= r;
            self.co = k;
        }
    }

    /// Gọi mỗi khung hình. Lần đầu có lưới, hoặc lưới mới (thế hệ đổi) to/nhỏ hơn hẳn 1,5 lần → nhìn từ trước + vừa khung.
    /// Trả true nếu đã tự đặt lại máy.
    pub fn tu_dong(&mut self, co_luoi: bool, the_he: u64, hop: (Vec3, Vec3)) -> bool {
        if !co_luoi || !hop_tot(hop) {
            return false;
        }
        let r = ((hop.1 - hop.0).length() * 0.5).max(1e-3);
        let dat_lai = match self.da_thay {
            None => true,
            Some((cu, r_cu)) => cu != the_he && (r / r_cu > 1.5 || r_cu / r > 1.5),
        };
        if dat_lai {
            self.lenh(LenhCam::Truoc, hop);
        }
        if dat_lai || self.da_thay.map(|d| d.0) != Some(the_he) {
            self.da_thay = Some((the_he, r));
        }
        dat_lai
    }
}

#[cfg(test)]
#[path = "may_quay_thu.rs"]
mod thu;
