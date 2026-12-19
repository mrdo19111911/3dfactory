//! Test NGUON-4.5 trên nhân vật giả: lỗi (không xương, chỉ số ngoài phạm vi, thanh lạ, hạ tay thiếu xương),
//! báo cáo, đổi trục, tâm xoay.

use super::*;
use crate::gia::{ncm_gia, ncm_gia_rigify, tham_so_gia};

fn tc(ha_tay_do: f32, k: u32) -> TuyChonDung {
    TuyChonDung { ha_tay_do, so_xuong_moi_dinh: k }
}

#[test]
fn khong_xuong_la_loi() {
    let nv = NcmNhanVat { xuong: None, ..ncm_gia() };
    assert!(matches!(tu_newcharmorph(&nv, &ThamSo::default(), &tc(0.0, 0)), Err(LoiNguon::KhongCoXuong(t)) if t == "gia"));
}

#[test]
fn chi_so_ngoai_pham_vi_la_loi() {
    let hong = |f: &dyn Fn(&mut crate::kieu::BoXuongNguon)| {
        let mut nv = ncm_gia_rigify();
        if let Some(x) = nv.xuong.as_mut() {
            f(x);
        }
        tu_newcharmorph(&nv, &ThamSo::default(), &tc(0.0, 0))
    };
    assert!(matches!(hong(&|x| x.khop_dau[2] = 99), Err(LoiNguon::KhongHoTro(m)) if m.contains("khop_dau[2]")));
    assert!(matches!(hong(&|x| x.khop_duoi[0] = -2), Err(LoiNguon::KhongHoTro(m)) if m.contains("khop_duoi[0]")));
    assert!(matches!(hong(&|x| x.cha[3] = 6), Err(LoiNguon::KhongHoTro(m)) if m.contains("cha[3]")));
    assert!(matches!(hong(&|x| x.d_xuong[0] = 6), Err(LoiNguon::KhongHoTro(m)) if m.contains("d_xuong[0]")));
    assert!(matches!(hong(&|x| { x.khop_duoi.pop(); }), Err(LoiNguon::SaiCo { .. })));
    assert!(matches!(hong(&|x| { x.d_con_tro.pop(); }), Err(LoiNguon::SaiCo { .. })));
    // CSR khớp/da hỏng → lỗi trước khi chạm debug_assert của khop_tu_luoi / lbs.
    assert!(matches!(hong(&|x| x.k_chi_so[4] = 12), Err(LoiNguon::KhongHoTro(m)) if m.contains("k_chi_so[4]")));
    assert!(matches!(hong(&|x| x.k_con_tro[2] = 1), Err(LoiNguon::KhongHoTro(m)) if m.contains("k_con_tro giảm")));
    assert!(matches!(hong(&|x| x.d_con_tro[3] = 0), Err(LoiNguon::KhongHoTro(m)) if m.contains("d_con_tro giảm")));
    assert!(matches!(hong(&|x| { x.k_trong_so.pop(); }), Err(LoiNguon::SaiCo { .. })));
    assert!(matches!(hong(&|x| { x.k_lech.pop(); }), Err(LoiNguon::SaiCo { .. })));
}

#[test]
fn thanh_la_va_ha_tay_thieu_xuong() {
    let mut p = ThamSo::default();
    p.gia_tri.insert("khong_co".into(), 1.0);
    assert!(matches!(tu_newcharmorph(&ncm_gia_rigify(), &p, &tc(0.0, 0)), Err(LoiNguon::TenLa { .. })));
    // ncm_gia() không có upper_arm.L/R → không hạ tay được; hạ 0° thì vẫn dựng được.
    assert!(matches!(tu_newcharmorph(&ncm_gia(), &tham_so_gia(), &tc(30.0, 0)), Err(LoiNguon::KhongHoTro(m)) if m.contains("leftUpperArm")));
    assert!(tu_newcharmorph(&ncm_gia(), &tham_so_gia(), &tc(0.0, 0)).is_ok());
}

#[test]
fn bao_cao_va_truc() {
    let nv = ncm_gia_rigify();
    let mut p = tham_so_gia();
    let (ten, gt) = p.gia_tri.iter().next().map(|(t, &v)| (t.clone(), v)).unwrap();
    p.gia_tri.insert(ten.clone(), gt + 100.0); // vượt khoảng → bị kẹp
    let kq = tu_newcharmorph(&nv, &p, &tc(45.0, 4)).unwrap();
    let k = nv.thanh.ten.iter().position(|t| *t == ten).unwrap();
    assert_eq!(kq.bao_cao.thanh_da_kep[&ten], nv.thanh.lon_nhat[k]);
    assert_eq!(kq.bao_cao.thanh_da_kep.len(), p.gia_tri.len());
    assert_eq!((kq.bao_cao.so_xuong, kq.bao_cao.so_xuong_moi_dinh, kq.bao_cao.ha_tay_do), (6, 4, 45.0));
    assert!(kq.bao_cao.so_xuong_moi_dinh_nguon > 4 && kq.bao_cao.cat_k4 > 0.0 && kq.bao_cao.cat == kq.bao_cao.cat_k4);
    assert_eq!(kq.nv.ghi_chu["nguon"], "newcharmorph:gia_rigify");
    assert_eq!(kq.tam_xoay.len(), 6);
    let da = kq.nv.da.as_ref().unwrap();
    assert!(da.con_tro.windows(2).all(|c| c[1] - c[0] <= 4));
    // Nhân vật giả đứng theo trục z (Python) → glTF đứng theo y: đầu "goc" thấp hơn "spine.001".
    let y = |b: usize| kq.nv.khung.xuong[b].nghi.w_axis.y;
    assert!(y(1) >= y(0));
    assert_eq!(dem_hang_da_rong(nv.xuong.as_ref().unwrap()), 0);
}

#[test]
fn dem_hang_rong() {
    let mut x = ncm_gia_rigify().xuong.unwrap();
    let (a, e) = (x.d_con_tro[0], x.d_con_tro[1]);
    x.d_trong_so[a..e].iter_mut().for_each(|w| *w = 0.0);
    assert_eq!(dem_hang_da_rong(&x), 1);
}
