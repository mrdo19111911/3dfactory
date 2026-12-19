//! Gửi việc cho thợ nền + đo trễ lệnh → hình (GD-2.2 phần app, GD-2.3).
//!
//! "Rảnh mới gửi" (`gui_khi_ranh`, mặc định bật): khi thế hệ đang tính chưa về đủ, thế hệ mới CHỜ (đánh dấu bẩn
//! vẫn ngay) và được gửi ở khung đầu tiên sau khi lượt trước về hết (`khung` / `cho_tinh_xong` gọi `gui_tho`).
//! Lý do: thợ huỷ tầng bị bẩn lại giữa chừng; nếu kéo nhanh hơn thời gian cả chuỗi tầng, các tầng cuối (GanDa…)
//! sẽ không bao giờ xong trong lúc kéo. Gửi khi rảnh → mỗi lượt chạy trọn, trễ ≤ ~2 lượt chuỗi tầng + 1 khung.
//! Lượt coi là xong khi mọi tầng có máy được chờ (`phai_cho`) đã gửi đi có kết quả thế hệ ≥ lượt đó, hoặc đang lỗi.
//! Tóc/áo (`tho::RIENG`) tính ở luồng riêng: lượt sau KHÔNG chờ chúng (thân luôn bám tay kéo; tóc/áo theo sau bằng kết quả
//! giữa chừng, `Tho::lay_giua`), và chúng chỉ được gửi lại khi bẩn lại. Trừ khi chỉ mặc đồ lót, hoặc mọi món đang
//! mặc là đồ may sẵn đã lên người: tính nhanh ngang chuỗi chính, lệch nhịp là lòi da → vẫn chờ.
//! Không hàm nào chờ luồng nền.
use crate::canh::TANG_HIEN;
use crate::kieu::{KetQuaTang, TangId};
use crate::tho::RIENG;
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// Chu kỳ ghi dòng tóm tắt trễ vào log (chỉ khi có mẫu mới).
pub const CHU_KY_LOG_TRE: Duration = Duration::from_secs(10);

impl UngDungXuong {
    /// Gửi thợ nền (không chặn) nếu đồ thị có thế hệ mới so với lần gửi trước và (khi `gui_khi_ranh`) lượt trước
    /// đã về hết. Tầng được gửi lại → bỏ trạng thái lỗi cũ của nó. Luôn ghi mốc "lệnh vào" cho đo trễ.
    pub(crate) fn gui_tho(&mut self) {
        let g = self.do_thi.the_he();
        if self.da_gui == Some(g) {
            crate::nhat_ky_app::bo_ly_do_cu(); // lý do không kéo theo tầng bẩn nào (vd mở dự án y hệt) → bỏ, khỏi dính lượt sau
            return;
        }
        let luc = Instant::now();
        self.tre.bat_dau(g, luc);
        if self.gui_khi_ranh && self.con_bay() {
            return;
        }
        let truoc = self.da_gui.replace(g);
        let mut ban = self.do_thi.ban();
        // Tầng đang lỗi (mọi tầng, không riêng tóc/áo): lỗi là tất định theo đầu vào nên CHỈ gửi lại khi chính nó bị
        // đánh dấu bẩn sau lần gửi đã lỗi (lệnh mới / nguồn mới). Trước đây gửi lại ở mọi thế hệ mới (mắt sống: mỗi khung).
        ban.retain(|t| {
            if self.bi_loi.contains(t) {
                self.do_thi.ban_tu(*t) > self.tho.da_gui_tang(*t)
            } else {
                !RIENG.contains(t) || truoc.is_none_or(|g0| self.do_thi.ban_tu(*t) > g0)
            }
        });
        self.luc_gui = Some(luc);
        self.ao_song.gio += std::mem::take(&mut self.ao_song.gio_cho);
        if xuong_nhat_ky::dang_bat() {
            let lai: Vec<TangId> = ban.iter().copied().filter(|t| RIENG.contains(t) && self.bi_loi.contains(t)).collect();
            crate::nhat_ky_app::gui(g, &ban, &lai);
        }
        self.bi_loi.retain(|t| !ban.contains(t)); // tầng gửi lại bỏ dấu lỗi cũ; tầng không gửi giữ dấu (không "đang tính" mãi)
        let mut cho = [false; 9];
        for &t in &ban {
            cho[t as usize] = self.phai_cho(t) && self.co_may[t as usize];
        }
        self.dang_bay = Some((g, cho));
        let hien = TANG_HIEN.iter().filter(|t| ban.contains(t)).map(|&t| t as usize);
        self.tre.gui_kenh(g, hien, luc);
        let du_an = {
            let mut d = self.du_an.clone();
            self.phu_mat_song(&mut d); // chớp/nhìn theo chỉ vào BẢN gửi thợ
            d
        };
        self.tho.gui_the_he(du_an, ban, g);
    }

    /// Lượt sau có phải chờ tầng `t` không (xem đầu file).
    fn phai_cho(&self, t: TangId) -> bool {
        match t {
            TangId::Ve | TangId::Toc => false,
            TangId::Vai => {
                let may = self.kho.get(&t).and_then(|k| k.du_lieu.che_da.as_ref());
                self.du_an.do_mac.is_empty() || may.is_some_and(|c| c.mon == self.du_an.do_mac)
            }
            _ => true,
        }
    }

    /// Lượt đã gửi còn tầng chưa về (gỡ `dang_bay` khi đã về hết).
    pub(crate) fn con_bay(&mut self) -> bool {
        let Some((g, cho)) = self.dang_bay else { return false };
        let ve = |t: &TangId| self.bi_loi.contains(t) || self.kho.get(t).is_some_and(|k| k.the_he >= g);
        let xong = TangId::TAT_CA.iter().filter(|t| cho[**t as usize]).all(ve);
        if xong {
            self.dang_bay = None;
        }
        !xong
    }

    /// Ghi dòng tóm tắt trễ (`DoTre::ghi_log`) vào `log_tre` nếu đã đủ `CHU_KY_LOG_TRE` từ lần ghi trước (lần đầu:
    /// từ lúc gọi đầu tiên) VÀ có mẫu mới. Gọi mỗi khung với đồng hồ `bay_gio` (test đưa đồng hồ giả).
    /// Trả true nếu vừa ghi. Lỗi tệp → nhật ký (thử lại ở chu kỳ sau).
    pub fn buoc_log_tre(&mut self, bay_gio: Instant) -> bool {
        let Some(p) = self.log_tre.clone() else { return false };
        let (luc, da_ghi) = self.tre_da_ghi;
        let Some(luc) = luc else {
            self.tre_da_ghi.0 = Some(bay_gio);
            return false;
        };
        let tong = self.tre.tong_mau();
        if bay_gio.saturating_duration_since(luc) < CHU_KY_LOG_TRE || tong == da_ghi {
            return false;
        }
        self.tre_da_ghi = (Some(bay_gio), tong);
        self.ghi_log_tre_vao(&p)
    }

    /// Ghi NGAY dòng tóm tắt trễ vào `log_tre` (nếu có tệp và có mẫu chưa ghi) — vd lúc thoát. Trả true nếu đã ghi.
    pub fn ghi_log_tre(&mut self) -> bool {
        let Some(p) = self.log_tre.clone() else { return false };
        let tong = self.tre.tong_mau();
        if tong == self.tre_da_ghi.1 {
            return false;
        }
        self.tre_da_ghi.1 = tong;
        self.ghi_log_tre_vao(&p)
    }

    fn ghi_log_tre_vao(&mut self, p: &std::path::Path) -> bool {
        match self.tre.ghi_log(p) {
            Ok(()) => true,
            Err(e) => {
                self.nhat_ky.ghi(&e);
                false
            }
        }
    }

    /// Báo bộ đo trễ các tầng hiện vừa được dựng lên cảnh khung này, rồi chốt mẫu.
    pub(crate) fn bao_tre(&mut self, moi: &BTreeMap<TangId, KetQuaTang>, luc: Instant) {
        for t in TANG_HIEN.iter().filter(|t| moi.contains_key(t)) {
            if let Some(g) = self.canh.the_he_tang(*t) {
                self.tre.kenh_hien(*t as usize, g);
            }
        }
        self.tre.chot(luc);
    }
}

#[cfg(test)]
#[path = "ung_dung_gui_thu.rs"]
mod thu;
