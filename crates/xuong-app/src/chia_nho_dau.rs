//! "Dấu nghỉ" của Chia nhỏ (GIAO_DIEN_XUAT X-7): băm FNV-1a 64 các trường của `DuAn` quyết định HÌNH NGHỈ của da và
//! vải. `ChiaCanh` lập lại bảng chia khi dấu này đổi và đã yên đủ khung. Hàm nhận `DuAn` THẬT của app, không phải
//! bản đã `phu_mat_song` (chớp mắt tự nhiên đổi mí mỗi khung nhưng không phải hình nghỉ).
//!
//! ĐÃ GỒM (đổi một trong các trường này thì đỉnh da / vải ở tư thế nghỉ đổi):
//! - `than`: thanh dáng người (tên + bit f32, duyệt `BTreeMap` theo khoá nên tất định);
//! - `mat`: núm ARKit + thanh hình mặt / biểu cảm do người dùng đặt;
//! - `nut_gat_tay`: nút gạt chỉnh tay;
//! - `cai_dat.mo_phong_vai`: bật mô phỏng vải đổi hình áo mà id lưới Vai không đổi;
//! - `cai_dat.cach_gan`: LBS / DQS / CoR cho đỉnh da khác nhau khi có tư thế (nút gạt tay), id lưới GanDa không đổi.
//!
//! ĐÃ LOẠI: `phien_ban`, `toc` (tóc không chia), `do_mac` (mặc / cởi đồ đổi id lưới nên `ChiaCanh` đã lập lại),
//! `clip`, `giay`, `xoay_tay` (tư thế, không phải hình nghỉ: phát clip giữ bảng), `may_quay`, `co_nguoi` (chỉ phóng lúc vẽ,
//! đỉnh `ChiaCanh` thấy không đổi; ngưỡng đã chia theo cỡ người ở `tach::tham_so_tach_co`), `ngoai_hinh`
//! (màu), `do_lot` (màu / bật: lót là lưới riêng, không đổi hình áo / da), `tham_so` (tóc, ánh sáng).
use crate::kieu::DuAn;
use std::collections::BTreeMap;

const GOC: u64 = 0xcbf2_9ce4_8422_2325;
const NGUYEN_TO: u64 = 0x0000_0100_0000_01b3;

fn bam(mut h: u64, byte: &[u8]) -> u64 {
    for b in byte {
        h = (h ^ u64::from(*b)).wrapping_mul(NGUYEN_TO);
    }
    h
}

/// Băm một map: số phần tử rồi từng (khoá, độ dài khoá, bit f32); `nhan` ngăn trộn lẫn hai map.
fn bam_map(mut h: u64, nhan: u8, m: &BTreeMap<String, f32>) -> u64 {
    h = bam(h, &[nhan]);
    h = bam(h, &(m.len() as u64).to_le_bytes());
    for (k, v) in m {
        h = bam(h, &(k.len() as u64).to_le_bytes());
        h = bam(h, k.as_bytes());
        h = bam(h, &v.to_bits().to_le_bytes());
    }
    h
}

/// Dấu nghỉ của dự án (xem đầu tệp: trường nào gồm / loại). Không bao giờ = 0 (0 = Tách tắt, chưa tính).
pub fn dau_nghi(d: &DuAn) -> u64 {
    let h = bam_map(GOC, 1, &d.than);
    let h = bam_map(h, 2, &d.mat);
    let h = bam_map(h, 3, &d.nut_gat_tay);
    bam(h, &[d.cai_dat.cach_gan as u8, u8::from(d.cai_dat.mo_phong_vai)]) | 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i_dau_nghi() {
        let goc = DuAn::default();
        let d = |f: &dyn Fn(&mut DuAn)| {
            let mut x = goc.clone();
            f(&mut x);
            dau_nghi(&x)
        };
        let n0 = dau_nghi(&goc);
        assert_ne!(n0, 0, "0 = chưa tính (Tách tắt)");
        assert_ne!(d(&|x| _ = x.than.insert("phinh".into(), 1.0)), n0);
        assert_ne!(d(&|x| _ = x.than.insert("phinh".into(), 1.0)), d(&|x| _ = x.than.insert("phinh".into(), 1.5)));
        assert_ne!(d(&|x| _ = x.than.insert("a".into(), 1.0)), d(&|x| _ = x.mat.insert("a".into(), 1.0)), "hai map không trộn");
        assert_ne!(d(&|x| _ = x.nut_gat_tay.insert("a".into(), 1.0)), n0);
        assert_ne!(d(&|x| _ = x.mat.insert("jawOpen".into(), 0.5)), n0);
        assert_eq!(d(&|x| x.clip = Some("c".into())), n0);
        assert_eq!(d(&|x| x.giay = 1.5), n0);
        assert_eq!(d(&|x| x.toc = Some("toc".into())), n0);
        assert_eq!(d(&|x| _ = x.do_mac.insert("ao".into())), n0);
        assert_ne!(d(&|x| x.cai_dat.mo_phong_vai = !x.cai_dat.mo_phong_vai), n0);
        assert_ne!(d(&|x| x.cai_dat.cach_gan = crate::kieu::CachGanDa::Dqs), n0);
        assert_eq!(d(&|x| x.co_nguoi = 1.2), n0);
        assert_eq!(d(&|x| x.may_quay = Some([0.0; 6])), n0);
        assert_eq!(d(&|x| _ = x.tham_so.insert("toc/a/b".into(), 2.0)), n0);
        assert_eq!(d(&|x| x.tach = Some(crate::kieu::NguongTach { canh_mm: 1.0, goc_do: 15.0 })), n0, "ngưỡng Tách không phải hình nghỉ");
    }
}
