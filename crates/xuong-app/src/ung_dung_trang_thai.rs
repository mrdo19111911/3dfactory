//! Trạng thái dễ hiểu cho dải trên (G3): việc đang làm + số giây, lỗi mới nhất bằng lời thường, cỡ chữ của app.
//! App điền `XemBoCuc::de_dung` mỗi khung (`ung_dung_xem.rs` gọi `xem_de_dung`).
use crate::ung_dung::UngDungXuong;
use egui::TextStyle;
use xuong_bang::kieu::{DongLoi, TangId, XemDeDung};

/// Việc đang làm theo tầng (thứ tự `TangId::TAT_CA`; `Ve` = rỗng).
pub const VIEC: [&str; 9] = [
    "Đang dựng dáng người",
    "Đang dựng khung xương",
    "Đang gắn da",
    "Đang tạo nét mặt",
    "Đang đội tóc",
    "Đang mặc áo",
    "Đang tạo dáng",
    "Đang ghép hình",
    "",
];

/// Chữ sau `prefix` (nếu có), còn không giữ nguyên.
fn sau<'a>(s: &'a str, prefix: &str) -> &'a str {
    s.strip_prefix(prefix).unwrap_or(s).trim()
}

/// Một dòng lỗi bằng lời thường (theo tầng gây lỗi). Chi tiết gốc nằm ở `DongLoi::noi_dung`.
pub fn loi_de_hieu(d: &DongLoi) -> String {
    let n = d.noi_dung.as_str();
    let Some(t) = d.tang else {
        return if n.starts_with("lỗi tệp") {
            format!("Không mở/ghi được tệp: {}", sau(n, "lỗi tệp"))
        } else if n.starts_with("sai định dạng") {
            format!("Tệp không đúng định dạng: {}", sau(n, "sai định dạng:"))
        } else if n.starts_with("đã huỷ") {
            "Đã huỷ vì có thay đổi mới hơn".into()
        } else if n.starts_with("chưa có") {
            "Tính năng này chưa có".into()
        } else {
            n.to_owned()
        };
    };
    let ct = n.split_once(": ").map_or(n, |x| x.1);
    let viec = VIEC[t as usize].trim_start_matches("Đang ").to_lowercase();
    match t {
        _ if n.contains("(panic)") => format!("Có lỗi bất ngờ khi {viec} — thử lại hoặc xem bảng Báo lỗi"),
        TangId::Vai if ct.contains("không có món đồ") => "Không tìm thấy bộ quần áo này".into(),
        TangId::Vai if ct.starts_with("Bộ ") => ct.into(), // kho vải đã nói đủ câu (`chan_manh_loai`)
        TangId::Vai => format!("Không mặc được bộ đồ này: {ct}"),
        TangId::Toc if ct.contains("không có kiểu tóc") => "Không tìm thấy kiểu tóc này".into(),
        TangId::Toc => format!("Không đội được tóc: {ct}"),
        _ => format!("Lỗi khi {viec}: {ct}"),
    }
}

impl UngDungXuong {
    /// Dữ liệu dải trên của khung này.
    pub fn xem_de_dung(&self) -> XemDeDung {
        let mat_song = self.mat_song.chop || self.mat_song.nhin; // chớp mắt làm Mat bẩn định kỳ: không tính là "đang tính"
        let phat = self.dang_phat; // đang phát clip: tầng Dong/GanDa bẩn mỗi khung, không phải "việc nặng"
        let dang = self.do_thi.ban().into_iter().find(|&t| t != TangId::Ve && !self.bi_loi.contains(&t) && !(mat_song && t == TangId::Mat) && !(phat && matches!(t, TangId::Dong | TangId::GanDa)));
        let mut x = XemDeDung { chop_mat: self.mat_song.chop, nhin_theo: self.mat_song.nhin, toc_dung_dua: self.toc_song.bat, ao_dung_dua: self.ao_song.bat, ao_cho: self.ao_cho(), ..Default::default() };
        x.loi_moi = self.nhat_ky.xem().loi.last().map(|d| format!("{}\n{}", loi_de_hieu(d), d.noi_dung));
        x.trang_thai = match dang {
            _ if self.dang_xuat_nen() => {
                x.dang_tinh = true;
                "Đang xuất…".into()
            }
            Some(t) => {
                x.dang_tinh = true;
                let giay = self.luc_gui.map_or(0, |l| l.elapsed().as_secs());
                if giay > 0 { format!("{}… {giay} s", VIEC[t as usize]) } else { format!("{}…", VIEC[t as usize]) }
            }
            None => match &self.thong_bao_xuat {
                Some(t) => format!("Sẵn sàng · {t}"),
                None => "Sẵn sàng".into(),
            },
        };
        x
    }

    /// Đặt cỡ chữ của app MỘT lần (cờ `da_dat_chu`): Body/Button 16, Heading 20, Small 13, Monospace 15.
    pub fn dat_co_chu(&mut self, ctx: &egui::Context) {
        if self.da_dat_chu {
            return;
        }
        self.da_dat_chu = true;
        ctx.global_style_mut(|s| {
            for (k, c) in [(TextStyle::Body, 16.0), (TextStyle::Button, 16.0), (TextStyle::Heading, 20.0), (TextStyle::Small, 13.0), (TextStyle::Monospace, 15.0)] {
                if let Some(f) = s.text_styles.get_mut(&k) {
                    f.size = c;
                }
            }
        });
    }
}
