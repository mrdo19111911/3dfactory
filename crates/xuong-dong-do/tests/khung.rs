//! Test khói DONG-0.2 cho `xuong-dong-do`.

use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia::ra_nghi_gia;
use xuong_dong_do::kieu::*;

#[test]
fn do_tat_ca_chay() {
    let k = khung_gia(0, true, &[]);
    let ra = ra_nghi_gia(&k, 8);
    let (kq, dat) = do_tat_ca(&k, &ra, &Nguong::default());
    assert!(dat);
    assert_eq!(kq.vuot_gioi_han.0, 0);
    assert_eq!(vi_tri_khop(&k, &ra.cd).len(), 8 * k.so_xuong());
    let bang = bang_bao_cao(&[DongBaoCao { ten: "nghi".into(), ket_qua: kq, dat }]);
    assert!(bang.contains("PASS"));
    // DONG-7.5: SVG thật mở đầu bằng khai báo XML rồi mới tới <svg.
    assert!(ve_nguoi_que(&k, &ra.cd, &[0, 4], "nghi").contains("<svg xmlns"));
}
