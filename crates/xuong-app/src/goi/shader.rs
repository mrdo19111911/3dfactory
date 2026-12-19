//! Nạp nóng shader cho bản thử: khi có thư mục shader (biến `XUONG_SHADER_DIR`, chỉ `ung_dung_chay::dung_app` đọc),
//! mỗi `CHU_KY` dò 12 tệp `<tên>.wgsl` (`xuong_ve::shader_nong::SHADER_NONG`); bộ dấu tệp đổi thì đọc MỌI tệp đang có
//! rồi gọi `bv.dung_lai_shader(..)`. Shader sai → hình giữ nguyên + một dòng lỗi trong nhật ký. Không có thư mục →
//! `buoc_shader` trả về ngay, không đụng đĩa.
use crate::kieu::LoiApp;
use crate::ung_dung::UngDungXuong;
use std::path::PathBuf;
use std::time::Instant;
use xuong_goi::{DauTep, TOI_DA_BYTE};
use xuong_ve::kieu::{BoVe, NguonShader, SHADER_NONG};

/// Dấu của 12 tệp (cùng thứ tự `SHADER_NONG`); `None` = tệp vắng.
type BoDau = [Option<DauTep>; SHADER_NONG.len()];

/// Trạng thái dò shader.
pub struct DoShader {
    /// Thư mục chứa các tệp `.wgsl` đang sửa; `None` = tắt nạp nóng.
    pub thu_muc: Option<PathBuf>,
    /// Lúc dò gần nhất (`None` = chưa dò).
    lan_do: Option<Instant>,
    /// Bộ dấu đã áp (hoặc đã báo lỗi) gần nhất; ban đầu = không tệp nào (thư mục trống thì khỏi gọi).
    da_ap: BoDau,
    /// Bộ dấu mà lần dò trước không đọc được tệp: nhịp sau còn y nguyên mới báo.
    nghi: Option<BoDau>,
    /// Nguồn đang chờ bộ vẽ (nó trả `Ok(false)`): gọi lại ở khung sau.
    cho: Option<(BoDau, NguonShader)>,
}

impl DoShader {
    /// Tắt nạp nóng (mặc định, bản giao).
    pub fn tat() -> Self {
        DoShader { thu_muc: None, lan_do: None, da_ap: [None; SHADER_NONG.len()], nghi: None, cho: None }
    }
}

impl UngDungXuong {
    /// Đặt thư mục shader nạp nóng (`None` = tắt).
    pub fn dat_thu_muc_shader(&mut self, thu_muc: Option<PathBuf>) {
        self.goi.shader.thu_muc = thu_muc;
    }

    /// Việc định kỳ trong `khung()`: dò dấu tệp mỗi `CHU_KY`, đổi thì dựng lại shader; `Ok(false)` thì thử lại khung sau.
    pub fn buoc_shader(&mut self, bay_gio: Instant, bv: &mut dyn BoVe) {
        let Some(thu_muc) = self.goi.shader.thu_muc.clone() else { return };
        if let Some((dau, nguon)) = self.goi.shader.cho.take() {
            self.ap_shader(&thu_muc, dau, nguon, bv);
            return;
        }
        if self.goi.shader.lan_do.is_some_and(|t| bay_gio.saturating_duration_since(t) < super::CHU_KY) {
            return;
        }
        self.goi.shader.lan_do = Some(bay_gio);
        let dau: BoDau = SHADER_NONG.map(|ten| DauTep::cua(&thu_muc.join(format!("{ten}.wgsl"))));
        if dau == self.goi.shader.da_ap {
            self.goi.shader.nghi = None;
            return;
        }
        match doc_nguon(&thu_muc, &dau) {
            Ok(nguon) => {
                self.goi.shader.nghi = None;
                self.ap_shader(&thu_muc, dau, nguon, bv);
            }
            Err(loi) if self.goi.shader.nghi == Some(dau) => {
                self.nhat_ky.ghi(&LoiApp::Tep { duong: thu_muc.display().to_string(), noi_dung: loi });
                self.goi.shader.da_ap = dau;
                self.goi.shader.nghi = None;
            }
            Err(_) => self.goi.shader.nghi = Some(dau), // chờ một nhịp rồi mới báo
        }
    }

    /// Đưa `nguon` cho bộ vẽ; kết quả quyết định nhớ dấu, ghi lỗi, hay chờ khung sau.
    fn ap_shader(&mut self, thu_muc: &std::path::Path, dau: BoDau, nguon: NguonShader, bv: &mut dyn BoVe) {
        match bv.dung_lai_shader(&nguon) {
            Ok(true) => self.goi.shader.da_ap = dau,
            Ok(false) => self.goi.shader.cho = Some((dau, nguon)),
            Err(e) => {
                self.nhat_ky.ghi(&LoiApp::Tep { duong: thu_muc.display().to_string(), noi_dung: e });
                self.goi.shader.da_ap = dau; // không báo lại, không dựng lại cho tới khi có tệp đổi
            }
        }
    }
}

/// Đọc mọi tệp đang có (theo `dau`) thành nguồn; tệp quá lớn / không UTF-8 / đọc lỗi → dòng lỗi nêu tên tệp.
fn doc_nguon(thu_muc: &std::path::Path, dau: &BoDau) -> Result<NguonShader, String> {
    let mut nguon = NguonShader::new();
    for (ten, d) in SHADER_NONG.iter().zip(dau) {
        let Some(d) = d else { continue };
        if d.co() > TOI_DA_BYTE {
            return Err(format!("{ten}.wgsl: lớn hơn {TOI_DA_BYTE} byte"));
        }
        let nd = std::fs::read_to_string(thu_muc.join(format!("{ten}.wgsl"))).map_err(|e| format!("{ten}.wgsl: không đọc được ({e})"))?;
        nguon.insert(ten.to_string(), nd);
    }
    Ok(nguon)
}
