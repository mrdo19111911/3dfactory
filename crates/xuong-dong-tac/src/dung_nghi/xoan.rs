//! Giữ XOẮN cổ chân trong biên khi chân đứng yên (đứng nghỉ).
//!
//! Gốc lỗi DONG-8.1: bàn chân đặt cố định theo hướng nghỉ, còn hướng ống chân do IK quyết theo mặt phẳng chứa
//! hướng gối `TRUOC`. Khi hông nghiêng / dời ngang (đung đưa), mặt phẳng chân quay quanh phương đứng nên ống chân xoay
//! theo → xoắn cổ chân đổi. Khung thật có xoắn lúc nghỉ ~14,2° / biên 15° (dư địa < 1°) nên đung đưa lớn vượt biên.
//!
//! Sửa theo hình học khung: mỗi khung, nếu xoắn vượt biên (trừ dự phòng) thì quay hướng gối quanh phương đứng một
//! góc φ NHỎ NHẤT đủ đưa xoắn về trong biên (chia đôi trên chính IK + phép đo). Bàn chân và cổ chân không đổi nên
//! điểm tì không trượt; chỉ phía gối chìa ra lệch φ. Khung không vượt thì không động tới (kết quả cũ giữ nguyên).

use xuong_dong::gioi_han::goc_khop;
use xuong_dong::huong::q_sang_d;

use crate::kieu::{bat, dat_chan_khung, theo_ben, tra_gioi_han, Ben, BoKhung, ChuyenDong, DichChan, LoiDong, TenVrm, M3};

/// Dự phòng trong biên (độ) và φ lớn nhất được thử (độ).
const DU_PHONG: f64 = 0.3;
const PHI_MAX: f64 = 45.0;

/// Với mọi khung, chỉnh hướng gối chân `ben` để xoắn cổ chân trong biên. `dich(f)` = đích đã đặt cho khung `f`.
/// Trả φ lớn nhất đã dùng (độ, trị tuyệt đối) và mức xoắn còn vượt lớn nhất (độ; 0 = hết vượt).
pub fn giu_xoan(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, dich: &dyn Fn(usize) -> DichChan) -> Result<(f64, f64), LoiDong> {
    let t = theo_ben(ben, TenVrm::LeftFoot);
    let Some(gh) = tra_gioi_han(t) else { return Ok((0.0, 0.0)) };
    let i_f = bat(k, t)?;
    let (mut phi_max, mut con_vuot) = (0.0f64, 0.0f64);
    for f in 0..cd.so_khung {
        let d0 = dich(f);
        let thu = |cd: &mut ChuyenDong, phi: f64| -> Result<f64, LoiDong> {
            let d = DichChan { huong_goi: M3::from_rotation_y(phi) * d0.huong_goi, ..d0 };
            dat_chan_khung(k, cd, ben, f, &d)?;
            let x = goc_khop(k, &gh, i_f, q_sang_d(cd.xoay[cd.o(f, i_f)]))[0];
            Ok((gh.xoan.0 + DU_PHONG - x).max(x - gh.xoan.1 + DU_PHONG).max(0.0))
        };
        if thu(cd, 0.0)? <= 0.0 {
            continue;
        }
        let h = 0.5f64.to_radians();
        let s = if thu(cd, h)? <= thu(cd, -h)? { 1.0 } else { -1.0 };
        let (mut lo, mut hi, mut ok) = (0.0, h, false);
        while hi <= PHI_MAX.to_radians() {
            if thu(cd, s * hi)? <= 0.0 {
                ok = true;
                break;
            }
            lo = hi;
            hi *= 2.0;
        }
        let phi = if ok {
            for _ in 0..30 {
                let m = 0.5 * (lo + hi);
                if thu(cd, s * m)? > 0.0 { lo = m } else { hi = m }
            }
            s * hi
        } else {
            s * lo
        };
        let v = thu(cd, phi)?;
        phi_max = phi_max.max(phi.abs().to_degrees());
        con_vuot = con_vuot.max((v - DU_PHONG).max(0.0));
    }
    Ok((phi_max, con_vuot))
}
