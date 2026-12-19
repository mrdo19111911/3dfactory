//! Test giả của `sua_dang` trên đầu giả có mí của MAT-2.5 (`gia_dang`): eyeBlink giả làm ở mặt gốc, "xương"
//! không làm gì (hình sửa = cả L3), đưa sang 5 dáng thử.

use super::*;
use crate::cap_khep::{cap_khep_tu_hinh, TY_LE_GAN};
use crate::kieu::NutArkit;
use crate::sua::sua_tu_khop;
use xuong_mat_hinh::gia_dang::{chop_gia, dau_gia_dang, DangThu};
use xuong_mat_hinh::khep_do::{do_xuyen, khe_lon_nhat};
use xuong_mat_hinh::khung_dinh::khung_dinh;

struct Ca {
    goc: Vec<Vec3>,
    sua: HinhSua,
    cap: CapLech,
}

fn ca() -> Ca {
    let (goc, tam, mi) = dau_gia_dang(DangThu::Goc);
    let l3 = chop_gia(&goc, &mi, 0.00005, 0.8);
    let chon = vec![true; goc.len()];
    let khung = khung_dinh(&goc, &tam, &Ke::tu_tam(&tam, goc.len()));
    let cap = cap_khep_tu_hinh(&goc, &l3, &chon, &khung, TY_LE_GAN).unwrap();
    let sua = sua_tu_khop(NutArkit::EyeBlinkLeft, &goc, &l3, &goc, &khung, &chon, 0.0).unwrap();
    Ca { goc, sua, cap }
}

#[test]
fn khep_o_5_dang_thu_va_giu_mat_goc() {
    let c = ca();
    for dang in DangThu::TAT_CA {
        let (moi, tam, mi) = dau_gia_dang(dang);
        let ke = Ke::tu_tam(&tam, moi.len());
        let khung = khung_dinh(&moi, &tam, &ke);
        let mat: Vec<NhanCau> = mi.iter().map(|m| NhanCau { tam: m.tam, ban_kinh: m.ban_kinh }).collect();
        let mut chi_khung = moi.clone();
        ap_hinh_sua(&c.sua, 1.0, &khung, &mut chi_khung);
        let s = sua_theo_dang(&c.sua, &c.cap, &moi, &moi, &ke, &khung, &mat).unwrap();
        let mut out = moi.clone();
        ap_hinh_sua(&s, 1.0, &khung, &mut out);
        let khe = |p: &[Vec3]| mi.iter().map(|m| khe_lon_nhat(p, &m.cap)).fold(0.0f32, f32::max) * 1e3;
        let xuyen = mi.iter().map(|m| do_xuyen(&moi, &out, &m.cap, &m.tren, &m.duoi)).fold(0.0f32, f32::max) * 1e3;
        println!("{dang:?}: khe chỉ khung {:.3} mm → sau khép {:.3} mm; xuyên {xuyen:.4} mm", khe(&chi_khung), khe(&out));
        assert!(khe(&out) <= 0.3, "{dang:?}: khe {}", khe(&out));
        assert!(xuyen < 0.05, "{dang:?}: xuyên {xuyen}");
        if dang == DangThu::Goc {
            let lech = out.iter().zip(&chi_khung).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
            assert!(lech < 1e-7, "mặt gốc phải giữ nguyên, lệch {lech}");
        }
        if dang == DangThu::MatTo {
            assert!(khe(&chi_khung) > 0.3, "ca thử phải hở khi chỉ đổi khung");
        }
    }
}

#[test]
fn cap_rong_giu_nguyen_va_bao_loi() {
    let c = ca();
    let (moi, tam, _) = dau_gia_dang(DangThu::MatTo);
    let ke = Ke::tu_tam(&tam, moi.len());
    let khung = khung_dinh(&moi, &tam, &ke);
    assert_eq!(sua_theo_dang(&c.sua, &CapLech::default(), &moi, &moi, &ke, &khung, &[]).unwrap(), c.sua);
    assert!(matches!(sua_theo_dang(&c.sua, &c.cap, &moi, &moi[1..], &ke, &khung, &[]), Err(LoiMat::KichThuoc { .. })));
    let mut sai = c.cap.clone();
    sai.tren[0] = c.goc.len() as u32;
    assert!(matches!(sua_theo_dang(&c.sua, &sai, &moi, &moi, &ke, &khung, &[]), Err(LoiMat::KichThuoc { .. })));
    // Không có nhãn cầu: cặp tịnh tiến, vẫn khép.
    let s = sua_theo_dang(&c.sua, &c.cap, &moi, &moi, &ke, &khung, &[]).unwrap();
    let mut out = moi.clone();
    ap_hinh_sua(&s, 1.0, &khung, &mut out);
    let khe = c.cap.tren.iter().zip(&c.cap.duoi).map(|(&a, &b)| out[a as usize].distance(out[b as usize])).fold(0.0f32, f32::max);
    assert!(khe <= 0.0003, "{khe}");
    let mut le = c.cap.clone();
    le.lech_khung.pop();
    assert!(matches!(sua_theo_dang(&c.sua, &le, &moi, &moi, &ke, &khung, &[]), Err(LoiMat::KichThuoc { .. })));
}
