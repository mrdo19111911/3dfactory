//! Hỏi rồi mới thay nhân vật bằng kết quả công cụ (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_THAY_NHAN_VAT.md` T-1, T-2, T-4).
//! - Công cụ trả lưới ⇒ thẻ "Kết quả" chờ quyết (`the_thay`: số liệu + chú thích những gì sẽ mất), KHÔNG tự thay.
//! - `Thay nhân vật`: dựng nguồn mới ở luồng nền (`dung_nguon`, tuỳ chọn chép xương bằng `xuong_chuyen_xuong`), rồi
//!   cất nhân vật cũ vào ngăn `ngan` (ngan.rs) và `doi_nguon`. Hoàn tác khi lịch sử nhân vật mới đã về đầu ⇒ trả lại.
//! - Nhân vật gốc để chép xương = nhân vật đọc từ TỆP VÀO của chính lượt chạy (`KetQuaRa::cu`), giữ trong bộ nhớ.
//! Phần nối vào app: `lenh.rs`.
mod lenh;
mod ngan;

use crate::kieu_ghep::NguonGhep;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use xuong_bang::kieu::TheThayXem;
use xuong_chuyen_xuong::BaoCaoChuyen;
use xuong_glb::kieu::KetQuaDoc;
use xuong_kieu::kieu::NhanVat;

pub use ngan::NhanVatCu;

/// Chú thích luôn có / theo điều kiện của thẻ (cũng dùng trong test).
pub const MAT_THANH: &str = "Nếu thay: mất thanh dáng người và màu sắc.";
pub const KHONG_XUONG: &str = "Kết quả không có xương: không tạo dáng, không chạy động tác, không đội tóc được, trừ khi sinh lại xương.";
pub const HOAN_TAC_TRA_LAI: &str = "Hoàn tác sẽ trả lại nhân vật cũ.";
/// Dòng trạng thái khi bấm Sinh lại xương mà lưới tĩnh không có nhân vật gốc (mở thẳng từ tệp).
pub const KHONG_GOC: &str = "Không có nhân vật gốc để chép xương.";

/// Lưới công cụ trả về, đã đọc ở luồng nền (vật liệu thiếu ảnh đã mượn màu từ tệp vào).
pub struct KetQuaRa {
    pub kq: KetQuaDoc,
    /// Nhân vật đọc từ tệp vào của lượt chạy (`None` = đọc lỗi).
    pub cu: Option<Arc<NhanVat>>,
    /// Tệp lưới ra (tên cuối).
    pub tep: PathBuf,
    /// Dòng báo "đã lấy lại màu" (chỉ hiện khi thay thật).
    pub dong_mau: Option<String>,
    pub the: TheThayXem,
}

/// Thẻ đang chờ quyết.
pub(crate) struct ChoThay {
    pub ra: Arc<KetQuaRa>,
    pub dung: String,
}

/// Việc dựng nhân vật mới ở luồng nền: thay từ thẻ hay sinh lại xương cho lưới tĩnh đang xem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Viec {
    Thay,
    SinhLai,
}

pub(crate) type KqDung = (Viec, Arc<KetQuaRa>, Result<(NguonGhep, Option<BaoCaoChuyen>), String>);

/// Trạng thái thay nhân vật của app.
#[derive(Default)]
pub struct ThayNhanVat {
    pub(crate) cho: Option<ChoThay>,
    /// Ngăn nhân vật cũ (đỉnh = lần thay gần nhất).
    pub ngan: Vec<NhanVatCu>,
    pub(crate) dang: Option<Receiver<KqDung>>,
    /// Nguồn đang xem là lưới tĩnh (GLB / kết quả công cụ).
    pub la_tinh: bool,
    /// Lưới tĩnh đang xem đến từ kết quả công cụ: giữ để "Sinh lại xương" (có `cu`).
    pub(crate) tinh: Option<Arc<KetQuaRa>>,
}

impl ThayNhanVat {
    /// Đang dựng nhân vật mới ở luồng nền.
    pub fn dang_dung(&self) -> bool {
        self.dang.is_some()
    }

    /// `doi_nguon` gọi: nguồn mới (mở tệp / thay) ⇒ ngăn nhân vật cũ bỏ (lịch sử cũng bỏ), không còn lưới tĩnh từ công cụ.
    pub(crate) fn nguon_moi(&mut self, la_tinh: bool) {
        if !self.ngan.is_empty() {
            xuong_nhat_ky::buoc!("nguon", "đổi nguồn: bỏ ngăn {} nhân vật cũ", self.ngan.len());
        }
        (self.la_tinh, self.tinh) = (la_tinh, None);
        self.ngan.clear();
    }
}

/// Không có xương dùng được (0 xương hoặc không có bảng gắn da).
pub fn khong_xuong(nv: &NhanVat) -> bool {
    nv.khung.so_xuong() == 0 || nv.da.is_none()
}

/// Thẻ "Kết quả" tính từ phép so nhân vật trước khi chạy (`cu`, đọc từ tệp vào) với kết quả `ra` (không ghi cứng theo công cụ).
pub fn the_thay(tep: &Path, cu: Option<&KetQuaDoc>, ra: &KetQuaDoc) -> TheThayXem {
    let n = &ra.nhan_vat;
    let ten = tep.file_name().map_or_else(|| tep.display().to_string(), |t| t.to_string_lossy().into_owned());
    let so_lieu = format!("{ten}: {} đỉnh, {} tam giác, {} xương", n.dinh.len(), n.tam.len(), n.khung.so_xuong());
    let mut chu_thich = vec![MAT_THANH.to_string()];
    let cu_co_xuong = cu.is_some_and(|c| !khong_xuong(&c.nhan_vat));
    if khong_xuong(n) && cu_co_xuong {
        chu_thich.push(KHONG_XUONG.into());
    }
    if let Some(c) = cu {
        let muc = [
            ("nút biểu cảm", c.nhan_vat.hinh.len(), n.hinh.len()),
            ("ảnh bề mặt", c.anh.len(), ra.anh.len()),
            ("vật liệu", c.vat_lieu.len(), ra.vat_lieu.len()),
        ];
        let giam: Vec<String> = muc.iter().filter(|m| m.2 < m.1).map(|(t, a, b)| format!("{t} ({a} → {b})")).collect();
        if !giam.is_empty() {
            chu_thich.push(format!("Kết quả không còn: {}.", giam.join(", ")));
        }
    }
    chu_thich.push(HOAN_TAC_TRA_LAI.into());
    TheThayXem { so_lieu, chu_thich, sinh_xuong: (khong_xuong(n) && cu_co_xuong).then_some(true), dang_thay: false }
}

/// Dựng nguồn mới từ kết quả (luồng nền). `sinh` = chép xương / bảng gắn da / nút gạt từ `ra.cu`.
pub fn dung_nguon(ra: &KetQuaRa, sinh: bool) -> Result<(NguonGhep, Option<BaoCaoChuyen>), String> {
    let mut kq = ra.kq.clone();
    let bc = if sinh {
        let cu = ra.cu.as_deref().ok_or("không có nhân vật gốc để chép xương")?;
        let (nv, bc) = xuong_chuyen_xuong::sinh_lai_xuong(cu, &kq.nhan_vat).map_err(|e| format!("không sinh lại được xương: {e}"))?;
        kq.nhan_vat = nv;
        Some(bc)
    } else {
        None
    };
    crate::ghep::nguon_glb::nguon_tu_kq(kq, &ra.tep, &crate::ghep::goc_du_an()).map(|n| (n, bc))
}

/// Dòng trạng thái sau khi chép xương: lệch nhiều (p99 > 1 mm) ⇒ cảnh báo.
pub fn dong_chep(bc: &BaoCaoChuyen) -> Option<String> {
    (bc.lech_p99_mm > 1.0).then(|| format!("Hình kết quả lệch nhân vật cũ nhiều (p99 {:.1} mm): xương có thể bám chưa chuẩn.", bc.lech_p99_mm))
}
