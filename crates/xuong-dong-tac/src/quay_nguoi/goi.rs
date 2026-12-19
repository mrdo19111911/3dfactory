//! Đặt chân cho `quay_nguoi` sao cho Ở TƯ THẾ NGHỈ ra ĐÚNG xoay nghỉ của khung.
//!
//! `dat_chan_khung` (IK hai đoạn) đặt gối trong mặt phẳng (háng, cổ chân, `huong_goi`) và dựng cuộn (roll) xương theo
//! pháp tuyến n = (cổ chân − háng) × `huong_goi`, còn khung nghỉ dựng cuộn theo hướng TRƯỚC. Khung có gối nghỉ hơi
//! cong lệch sang bên (chụm/choãi) thì: `huong_goi` = TRƯỚC ⇒ gối lệch chỗ nghỉ (đùi/cẳng lệch 0,7–1,6°);
//! `huong_goi` = phía gối nghỉ ⇒ đúng chỗ nhưng cuộn lệch 14–16°. Cách ở đây: gối đặt theo `goi_dat` (nội suy từ phía
//! gối nghỉ ở hai đầu clip sang TRƯỚC ở giữa), rồi xoay đùi/cẳng quanh CHÍNH TRỤC của nó cho cuộn khớp với pháp tuyến
//! tính bằng `goi_cuon` (TRƯỚC đã quay theo bàn chân) — xoay quanh trục xương không dời đầu/đuôi xương, nên cổ chân
//! vẫn đúng đích; sau đó đặt lại bàn/ngón theo hướng đích.

use crate::kieu::{
    bat, dat_chan_khung, dat_delta, delta, don_vi, the_gioi_d, theo_ben, Ben, BoKhung, ChuyenDong, DichChan, LoiDong,
    TenVrm, LEN, M3, TRAI, V3,
};

/// Pháp tuyến mặt phẳng chân như IK: đơn vị(đơn vị(cổ − háng) × hướng gối).
fn phap(goc: V3, co: V3, hg: V3) -> V3 {
    don_vi(don_vi(co - goc, Some(-LEN)).cross(hg), Some(TRAI))
}

/// Góc có dấu (rad) quay `a` sang `b` quanh trục đơn vị `t` (chiếu lên mặt ⟂ t).
fn goc_quanh(t: V3, a: V3, b: V3) -> f64 {
    let (a, b) = (a - t * a.dot(t), b - t * b.dot(t));
    t.dot(a.cross(b)).atan2(a.dot(b))
}

/// Đặt chân `ben` ở khung `f`: gối theo `goi_dat`, cuộn theo `goi_cuon` (xem doc đầu file).
pub fn dat_chan(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, f: usize, d: &DichChan, goi_cuon: V3) -> Result<(), LoiDong> {
    dat_chan_khung(k, cd, ben, f, d)?;
    let b = |t: TenVrm| bat(k, theo_ben(ben, t));
    let (iu, il, i_f) = (b(TenVrm::LeftUpperLeg)?, b(TenVrm::LeftLowerLeg)?, b(TenVrm::LeftFoot)?);
    let w = the_gioi_d(k, cd, f);
    let goc = w[iu].w_axis.truncate();
    let beta = goc_quanh(don_vi(w[il].w_axis.truncate() - goc, Some(-LEN)), phap(goc, d.co_chan, d.huong_goi), phap(goc, d.co_chan, goi_cuon));
    if beta.abs() < 1e-12 {
        return Ok(());
    }
    let ds = [(iu, goc, w[il].w_axis.truncate()), (il, w[il].w_axis.truncate(), w[i_f].w_axis.truncate())]
        .map(|(i, dau, duoi)| (i, M3::from_axis_angle(don_vi(duoi - dau, Some(-LEN)), beta) * delta(k, cd, f, i)));
    for (i, dd) in ds {
        dat_delta(k, cd, f, i, dd);
    }
    dat_delta(k, cd, f, i_f, d.d_ban);
    if let Some(i_t) = k.vrm_xuong(theo_ben(ben, TenVrm::LeftToes)) {
        dat_delta(k, cd, f, i_t, d.d_ngon.unwrap_or(d.d_ban));
    }
    Ok(())
}
