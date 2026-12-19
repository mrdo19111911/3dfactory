//! Tự vừa khung khi ĐỔI DÁNG (D38): đổi thanh dáng người (`du_an.than`) hoặc Chiều cao (`du_an.co_nguoi`) mà người dùng
//! chưa tự xoay / kéo / cuộn máy → app đòi `LenhCam::TuVua` (máy quay của bộ vẽ tự bỏ qua nếu `MayQuay::tu_chinh` bật;
//! cờ nằm ở máy quay vì chỉ nó thấy chuột). Chỉ đổi tâm + khoảng cách, giữ hướng nhìn. Tư thế / clip / biểu cảm /
//! tóc / đồ / màu không nằm trong dấu → không bao giờ kích hoạt. Mở dự án / đổi nhân vật → `BoTuChinh`.
use crate::kieu::{DuAn, TangId};
use crate::ung_dung::UngDungXuong;
use xuong_ve::kieu::{LenhCam, Vec3};

#[derive(Default)]
pub struct TuVua {
    dau: Option<u64>,
    /// `UngDungXuong::so_lan_mo` đã thấy ở khung trước.
    so_lan_mo: u64,
    /// Đã đổi dáng, còn chờ hình mới (hộp bao) về.
    cho: bool,
    /// Hộp bao lúc vừa khung lần trước.
    hop: (Vec3, Vec3),
}

fn bam(h: u64, byte: &[u8]) -> u64 {
    byte.iter().fold(h, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Dấu dáng người: tên + bit f32 của mọi thanh `than`, và `co_nguoi` (thanh Chiều cao).
pub fn dau_dang(d: &DuAn) -> u64 {
    let mut h = bam(0xcbf2_9ce4_8422_2325, &(d.than.len() as u64).to_le_bytes());
    for (k, v) in &d.than {
        h = bam(bam(bam(h, &(k.len() as u64).to_le_bytes()), k.as_bytes()), &v.to_bits().to_le_bytes());
    }
    bam(h, &d.co_nguoi.to_bits().to_le_bytes())
}

impl UngDungXuong {
    /// Gọi mỗi khung, SAU `canh.cap_nhat` (hộp bao mới) và TRƯỚC khi lấy `lenh_cam_cho`.
    pub(crate) fn tu_vua_khung(&mut self) {
        let dau = dau_dang(&self.du_an);
        let Some(cu) = self.tu_vua.dau.replace(dau) else {
            self.tu_vua.so_lan_mo = self.so_lan_mo; // khung đầu: chỉ ghi nhớ
            return;
        };
        self.tu_vua.cho |= cu != dau;
        if self.tu_vua.so_lan_mo != self.so_lan_mo {
            // nơi mở / tạo mới dự án báo thẳng qua bộ đếm (LƯU không đếm → giữ cờ "tự chỉnh")
            self.tu_vua.so_lan_mo = self.so_lan_mo;
            self.lenh_cam_cho.get_or_insert(LenhCam::BoTuChinh);
            return; // TuVua (nếu đang chờ) đi ở khung sau
        }
        if self.lenh_cam_cho.is_some() {
            self.tu_vua.cho = false; // người dùng vừa bấm góc nhìn: nhường hẳn, không để TuVua chờ sẵn ghi đè sau
            return;
        }
        if !self.tu_vua.cho {
            return;
        }
        let hop = self.canh.hop;
        let xong = !self.do_thi.ban().iter().any(|t| matches!(t, TangId::Than | TangId::GanDa | TangId::Vai) && !self.bi_loi.contains(t));
        if hop != self.tu_vua.hop || xong {
            self.tu_vua.hop = hop;
            self.lenh_cam_cho = Some(LenhCam::TuVua);
        }
        self.tu_vua.cho = !xong;
    }
}
