//! Test khói DONG-0.2 cho `xuong-dong-ik`: gọi hàm thân giả, không panic.

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia};
use xuong_dong_ik::gia::{ca_hai_doan_gia, dich_co_chan_nghi};
use xuong_dong_ik::kieu::*;

#[test]
fn ik_va_chan_chay() {
    let (g, d, a, b, h) = ca_hai_doan_gia();
    let (d1, d2, thieu) = ik_hai_doan(g, d, a, b, h);
    assert!(d1.is_finite() && d2.is_finite() && thieu >= 0.0);
    let k = khung_gia(0, true, &[]);
    let mut cd = chuyen_dong_nghi_gia(&k, 6, 30.0);
    let dich = dich_co_chan_nghi(&k, Ben::Trai, 6);
    assert_eq!(dich.len(), 6);
    dat_chan(&k, &mut cd, Ben::Trai, &dich, None, None).unwrap();
    let qd = quy_dao_buoc(&[0.0, 0.5], 0.65, V3::new(0.0, 0.0, -0.2), &ThamSoBuoc::default());
    assert_eq!(qd.tien.len(), 2);
    let bc = ban_chan_tu_mui(&k, Ben::Phai, &dich, &[0.0; 6], &[1.0; 6]).unwrap();
    assert_eq!(bc.d_ban.len(), 6);
}

#[test]
fn tay_nhin_bam_san_chay() {
    let k = khung_gia(0, false, &[]);
    let mut cd = chuyen_dong_nghi_gia(&k, 3, 30.0);
    let dich = vec![V3::new(0.3, 1.3, 0.3); 3];
    assert_eq!(voi_tay(&k, &mut cd, Ben::Trai, &dich, -TRUOC, None).unwrap().len(), 3);
    assert_eq!(nhin_theo(&k, &mut cd, &dich, &PHAN_NHIN_MAC_DINH).unwrap().len(), 3);
    // DONG-2.6: bam_san thật — đứng nghỉ trên sàn thì dò được chạm của hai chân (thân giả cũ trả rỗng).
    assert!(!bam_san(&k, &mut cd, None).is_empty());
}
