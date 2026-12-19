//! Da NGÓN CÁI khi nắm tay (DA đợt 13) — lớp bọc ngoài `ngon` (không sửa `ngon.rs`/`ngon/**`), mặc định TẮT.
//! `CauHinhNgonCai { co_so, ro }`: `co_so` = cấu hình xương sửa đốt ngón (`ngon::CauHinhNgon2`: `GOC_GON` qua `.ngon`, hoặc
//! `GOC_KE2`); `ro` = luật "trọng số ngoài chuỗi rò lên ngón" (`ngon_cai/ro.rs`) áp lên da TRƯỚC khi thêm xương ngón (bảng
//! K đo trên da đã sửa). Tắt `ro` → `them_vao` = `ngon::them_vao2(nv, &co_so)` (= `ngon::them_vao(nv, &co_so.ngon)` khi kẽ
//! tắt) từng bit.
//!
//! Chẩn đoán (Antonia, mặc định mới, nắm tay mới; `xuong-do-da/tests/ngon_cai_cd.rs`):
//! - V ô `thumb.02` (vùng ±0,4 đốt quanh MCP) tăng TUYẾN TÍNH theo dạng CMC (TẮT 0,86 → 1,20; `GOC_GON` 1,10 → 1,49 khi dạng
//!   0 → −38,8°); chỉ quay CMC (MCP nghỉ) đã cho V 1,37. Hai nguồn: (1) da quanh MCP còn 0,13–0,21 trọng số BÀN (bàn giữ lại
//!   ≈ 0,2·|p − Rp| ≈ 8 mm); (2) vùng đo trùm da KẼ cái–trỏ (≥ 0,5 họ ngón cái), kẽ bị kéo căng khi dạng — sau khi bỏ (1),
//!   chỉ quay CMC vẫn V 1,31, ΔV phía kẽ +0,24. Không do xương sửa CMC (bỏ: V 1,484) hay LBS/DQS (DQS 1,40).
//! - Phần thêm của `GOC_GON`: xương sửa MCP (bỏ chúng: 1,49 → 1,19); chỉ gập MCP 31° đã cho V 1,106 (TẮT 0,868).
//! - V ô `thumb.01` 0,90 < 0,93: dạng CMC làm mất thể tích phía kẽ/bàn; xương sửa khớp gốc gọn làm tệ thêm (bỏ: 0,939).

pub mod loc;
pub mod ro;

use xuong_kieu::kieu::NhanVat;

use crate::kieu::LoiPhu;
use crate::ngon::{self, CauHinhNgon, CauHinhNgon2};

/// Cấu hình bọc ngoài. `Default` = TẮT cả hai (= `ngon::them_vao(nv, &CauHinhNgon::default())`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhNgonCai {
    pub co_so: CauHinhNgon2,
    pub ro: ro::CauHinhRo,
    /// Bỏ xương sửa ở `bo_lech` khớp đầu của chuỗi lệch (`ngon_cai/loc.rs`); 0 = không.
    pub bo_lech: usize,
    /// Ngưỡng góc (rad) đốt 1 với đốt 1 chuỗi kề để coi chuỗi là LỆCH (cho `bo_lech`).
    pub goc_lech: f64,
}

impl CauHinhNgonCai {
    /// ỨNG VIÊN đợt 13 (CHƯA ĐẠT đích, không thay mặc định): `GOC_GON` + bỏ xương sửa 2 khớp đầu của chuỗi lệch (đốt 1 lệch
    /// ≥ 0,3 rad với chuỗi kề — ngón cái). Luật rò (`ro`) TẮT: nó hạ V `thumb.02` 1,21 → 1,11 nhưng làm lồi `f_index.01`
    /// 12,6 → 26,2 mm (da kẽ cái–trỏ bị kéo theo cái nhiều hơn). Số: `SO_SANH_PHU.md` "Da ngón cái".
    pub const DE_XUAT_CAI: CauHinhNgonCai = CauHinhNgonCai {
        co_so: CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ke2: ngon::ke2::CauHinhKe2 { ram: 0.0, ..CauHinhNgon2::GOC_KE2.ke2 } },
        ro: ro::CauHinhRo { doc: [0.0; 2], chia: [0.0; 2], goc_lech: 0.0, gat: 0.0 },
        bo_lech: 2,
        goc_lech: 0.3,
    };
    /// Luật rò thử (đo, không dùng): dốc t 0,5 → 0,9 dọc đốt 1, phần chuỗi 0,3 → 0,6, chỉ chuỗi lệch ≥ 0,3 rad.
    pub const RO_THU: ro::CauHinhRo = ro::CauHinhRo { doc: [0.5, 0.9], chia: [0.3, 0.6], goc_lech: 0.3, gat: 0.0 };

    pub fn tat(&self) -> bool {
        self.co_so.ngon.tat() && self.co_so.ke2.tat() && self.ro.tat()
    }
}

/// Áp luật rò (nếu bật) rồi dựng xương ngón (`loc::them_loc` = `ngon::them_vao2` khi `bo_lech` = 0). Tắt `ro` và
/// `bo_lech` = 0 → đúng `ngon::them_vao2(nv, &co_so)` từng bit.
pub fn them_vao(nv: &NhanVat, ch: &CauHinhNgonCai) -> Result<NhanVat, LoiPhu> {
    let sua = if ch.ro.tat() { None } else { Some(ro::don_ro(nv, &ch.ro)?.0) };
    loc::them_loc(sua.as_ref().unwrap_or(nv), &ch.co_so, ch.bo_lech, ch.goc_lech)
}
