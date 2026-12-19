//! Đi bộ: đưa CỔ CHÂN và NGÓN CHÂN vào biên bảng giới hạn khớp khi hình học chân làm chúng vượt (DONG-8.1).
//!
//! Gốc lỗi: hướng bàn/ngón chân đặt theo THẾ GIỚI (`ban_chan_tu_mui`), ống chân do IK quyết.
//! - Cổ chân: góc gập = chênh hướng ống chân và bàn chân, không ai ràng buộc. Lúc gót vừa nhấc (mũi + ngón bám),
//!   khung có mắt cá thấp / bàn chân ngắn bị gập mu quá biên. Sửa bằng `chay::co_chan::chinh_co_chan` (luật chung:
//!   xoay thêm bàn chân quanh điểm tì nên điểm tì đứng yên, Δ chia đôi trên chính IK + `goc_khop`, làm trơn theo pha).
//! - Ngón chân: ngón gập/duỗi so với bàn chân quanh trục TRÁI–PHẢI thế giới; Toes nghỉ chéo ra ngoài thì phép xoay
//!   ấy có thành phần XOẮN quanh trục ngón. Ở pha vung (đầu ngón không chạm) bỏ phần xoắn vượt bằng cách xoay ngón
//!   quanh CHÍNH trục ngón — đúng bằng lượng vượt (phép tách swing·twist: swing giữ nguyên, chỉ góc xoắn đổi).
//!
//! Chỉ chạy khi có khung vượt biên − `DU_PHONG`; không vượt thì không đụng gì (khung giả: trùng từng bit).

use xuong_dong::gioi_han::goc_khop;
use xuong_dong::huong::{q_sang_d, xoay_nghi};

use crate::kieu::{tra_gioi_han, tuy, BanChan, Ben, BoKhung, ChuyenDong, GioiHanKhop, LoiDong, TenVrm, ThamSoBuoc, M3, theo_ben};

/// Dự phòng trong biên (độ), như `chay::co_chan`.
const DU_PHONG: f64 = 0.3;
/// Mức vượt (độ) tối thiểu ở khung bàn phẳng để chắc chắn từ chối (≫ sai số làm tròn ~1e-12).
const NGUONG_PHANG: f64 = 1e-3;

/// Xương `t` bên `ben` có trong khung và có giới hạn → (chỉ số, giới hạn).
fn khop(k: &BoKhung, ben: Ben, t: TenVrm) -> Option<(usize, GioiHanKhop)> {
    let t = theo_ben(ben, t);
    Some((tuy(k, t)?, tra_gioi_han(t)?))
}

/// Góc (xoắn, gập, dạng) độ của xương `i` ở khung `f`, đo như bộ chấm.
fn goc(k: &BoKhung, cd: &ChuyenDong, (i, gh): &(usize, GioiHanKhop), f: usize) -> [f64; 3] {
    goc_khop(k, gh, *i, q_sang_d(cd.xoay[cd.o(f, *i)]))
}

/// Lượng vượt có dấu (độ) của góc `g` so với biên `b` thu hẹp `DU_PHONG`: > 0 vượt trên, < 0 vượt dưới, 0 trong biên.
fn vuot_co_dau(g: f64, b: (f64, f64)) -> f64 {
    if g > b.1 - DU_PHONG {
        g - (b.1 - DU_PHONG)
    } else if g < b.0 + DU_PHONG {
        g - (b.0 + DU_PHONG)
    } else {
        0.0
    }
}

/// Cổ chân bên `ben` có khung nào vượt biên − dự phòng (trục bất kỳ)?
fn co_chan_vuot(k: &BoKhung, cd: &ChuyenDong, ben: Ben) -> bool {
    let Some(kh) = khop(k, ben, TenVrm::LeftFoot) else { return false };
    let b = [kh.1.xoan, kh.1.gap, kh.1.dang];
    (0..cd.so_khung).any(|f| goc(k, cd, &kh, f).iter().zip(b).any(|(&g, b)| vuot_co_dau(g, b) != 0.0))
}

/// Bỏ phần xoắn vượt của ngón chân ở các khung đầu ngón không chạm (pha `u` ≥ `ti_le_cham`). Trả có sửa không.
fn chinh_xoan_ngon(k: &BoKhung, cd: &ChuyenDong, ben: Ben, d: &mut BanChan, t: &[f64], tb: &ThamSoBuoc) -> bool {
    let Some(kh) = khop(k, ben, TenVrm::LeftToes) else { return false };
    let truc = xoay_nghi(k, kh.0).y_axis.normalize();
    let mut sua = false;
    for f in 0..cd.so_khung {
        let u = super::chan::pha_ben(ben, t[f]).rem_euclid(1.0);
        if u < tb.ti_le_cham {
            continue;
        }
        let e = vuot_co_dau(goc(k, cd, &kh, f)[0], kh.1.xoan);
        if e != 0.0 {
            d.d_ngon[f] = d.d_ngon[f] * M3::from_axis_angle(truc, (-e).to_radians());
            sua = true;
        }
    }
    sua
}

/// Mức vượt lớn nhất (độ, biên bảng thật, ≥ 0) trên mọi khung của [cổ chân, ống chân, ngón chân] bên `ben`.
fn vuot_chan(k: &BoKhung, cd: &ChuyenDong, ben: Ben) -> [f64; 3] {
    [TenVrm::LeftFoot, TenVrm::LeftLowerLeg, TenVrm::LeftToes].map(|t| {
        let Some(kh) = khop(k, ben, t) else { return 0.0 };
        let b = [kh.1.xoan, kh.1.gap, kh.1.dang];
        (0..cd.so_khung)
            .flat_map(|f| goc(k, cd, &kh, f).into_iter().zip(b).map(|(g, b)| (b.0 - g).max(g - b.1)))
            .fold(0.0, f64::max)
    })
}

/// Cổ chân vượt biên THẬT (> `NGUONG_PHANG`, vượt hẳn mọi sai số làm tròn) ở một khung pha bàn phẳng → chắc chắn bị
/// từ chối: `chinh_co_chan` giữ Δ = 0 ở pha đó (`la_phang`) nên góc cổ chân khung ấy không đổi, `sau[0]` > 0. Bỏ qua
/// phần tính đắt, kết quả trùng bit đường chậm. Đường chậm giữ lại (chỉ test) để so.
fn chac_bi_tu_choi(k: &BoKhung, cd: &ChuyenDong, ben: Ben, t: &[f64], tb: &ThamSoBuoc) -> bool {
    #[cfg(test)]
    if super::kiem_trung_bit::CHAM.with(|c| c.get()) {
        return false;
    }
    let Some(kh) = khop(k, ben, TenVrm::LeftFoot) else { return false };
    let b = [kh.1.xoan, kh.1.gap, kh.1.dang];
    (0..cd.so_khung).any(|f| {
        crate::chay::co_chan::la_phang(super::chan::pha_ben(ben, t[f]).rem_euclid(1.0), tb)
            && goc(k, cd, &kh, f).iter().zip(b).any(|(&g, b)| (b.0 - g).max(g - b.1) > NGUONG_PHANG)
    })
}

fn dat(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, d: &BanChan) -> Result<(), LoiDong> {
    super::dat_nhanh::dat_chan_nhanh(k, cd, ben, d)
}

/// Gọi SAU khi đã `dat_chan` mọi bên vào `cd` (hông/thân đã xong). Bên nào cổ chân hoặc ngón vượt thì chỉnh đích
/// `dich` của bên đó rồi đặt lại chân bên đó. Không vượt → không đổi gì.
///
/// Chỉnh cổ chân chỉ được NHẬN khi cổ chân về HẲN trong biên và ống chân / ngón chân không vượt quá mức cũ; không
/// thì giữ nguyên bản cũ (từng bit), chỉ sửa xoắn ngón. Sải dài: cổ chân vượt ngay pha bàn phẳng (gót + đế cùng
/// chạm) — xoay bàn chân quanh điểm tì không gỡ được mà dồn sang ngón — nên không nhận nửa vời.
pub fn chinh_bien_chan(k: &BoKhung, cd: &mut ChuyenDong, dich: &mut [(Ben, BanChan)], t: &[f64], tb: &ThamSoBuoc) -> Result<(), LoiDong> {
    for (b, d) in dich.iter_mut() {
        if co_chan_vuot(k, cd, *b) && !chac_bi_tu_choi(k, cd, *b, t, tb) {
            let truoc = vuot_chan(k, cd, *b);
            let mut d2 = d.clone();
            crate::chay::co_chan::chinh_co_chan(k, cd, *b, &mut d2, t, tb)?;
            dat(k, cd, *b, &d2)?;
            if chinh_xoan_ngon(k, cd, *b, &mut d2, t, tb) {
                dat(k, cd, *b, &d2)?;
            }
            let sau = vuot_chan(k, cd, *b);
            if sau[0] <= 0.0 && (1..3).all(|j| sau[j] <= truoc[j]) {
                *d = d2;
                continue;
            }
            dat(k, cd, *b, d)?;
        }
        if chinh_xoan_ngon(k, cd, *b, d, t, tb) {
            dat(k, cd, *b, d)?;
        }
    }
    Ok(())
}
