//! Các TUỲ CHỌN THỬ của xương sửa đốt ngón (DA-2.10), gom một chỗ; mặc định (`KHUYEN_DUNG`, `VONG_1`) không dùng cái
//! nào (`hinh = None`, `vanh = 0`, `gian_k = 0` → trả y nguyên). Giữ để tái hiện các vòng thử (`ngon_cong.rs`,
//! biến `NGON_QUET`). Thứ tự áp: hình đẩy `hinh` → vành `vanh` (`vung_tron`) → trần giãn cạnh `gian_k`.

use xuong_kieu::kieu::NhanVat;

use super::{gian_k, CauHinhNgon};
use crate::kieu::{GhiPhu, LoiPhu};
use crate::vung_tron::{noi_tat_ca_tran, CauHinhNoi};

/// Áp các tuỳ chọn thử của `ch` lên kết quả bản lề ngón (`ra`, ghi mới `moi`).
pub(super) fn ap_tuy_chon(ra: NhanVat, mut moi: Vec<GhiPhu>, ch: &CauHinhNgon)
                          -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    if let Some(h) = ch.hinh {
        moi.iter_mut().for_each(|g| g.hinh = Some(h));
        crate::can::can_bang(&ra, &mut moi, None, ch.k_tran)?; // đo lại bảng K với hình mới
    }
    let (ra, mut moi) = if ch.vanh > 0.0 && !moi.is_empty() { them_vanh(ra, &moi, ch)? } else { (ra, moi) };
    if ch.gian_k > 0.0 {
        gian_k::gioi_han_k(&ra, &mut moi, ch.gian_k)?;
    }
    Ok((ra, moi))
}

/// Vành chỉ cho các khớp ngón vừa thêm: nới trên bản tạm chỉ chứa ghi ngón, rồi trả ghi chú cũ.
fn them_vanh(ra: NhanVat, moi: &[GhiPhu], ch: &CauHinhNgon) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let mut tam = ra.clone();
    GhiPhu::ghi_vao(moi, &mut tam);
    let mut noi = noi_tat_ca_tran(&tam, &CauHinhNoi { dai: 0.0, vanh: ch.vanh }, ch.k_tran)?;
    let moi = GhiPhu::doc_tu(&noi)?;
    noi.ghi_chu = ra.ghi_chu;
    Ok((noi, moi))
}
