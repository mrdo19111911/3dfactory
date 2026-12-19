//! KIỂM ĐỘC LẬP đợt 7 (DA-2.9 hệ số xương phụ + nhóm B cân lặp). Chạy từng phần (release, tuần tự):
//! `cargo test -p xuong-do-da --release --test kiem_da_dot7b -- --ignored --nocapture --test-threads=1 <tên>`.

mod chung_cong;
#[allow(dead_code)]
#[path = "ba_dang/dang.rs"]
mod dang;

use chung_cong::lbs;
use dang::{nap, CUC_TRI_1, CUC_TRI_2, MAC_DINH};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::can_lap::CauHinhLap;
use xuong_phu::cau_hinh::{them_theo, them_theo_lap, CauHinhPhu};
use xuong_phu::chuoi::{ba_loai, them_chuoi};
use xuong_phu::vung_tron::CauHinhNoi;

const DE_XUAT_14: CauHinhPhu =
    CauHinhPhu { k_tran: 0.10, rong_ban_le: 2.0, rong_cau: 2.0, so_vong: 3, noi: CauHinhNoi { dai: 1.0, vanh: 1.0 } };

fn dat(kq: &KetQuaCong) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty()).count()
}

/// Σ lật của tư thế `tt`.
fn lat_tt(kq: &KetQuaCong, tt: &str) -> u32 {
    kq.o.iter().filter(|o| o.tu_the == tt).map(|o| o.chi_so.lat).sum()
}

/// 9 chỉ tiêu (nhỏ = tốt, trừ ô P đạt để ở dạng âm) tự gom từ kết quả cổng P — không dùng `tim_he_so::tong_hop`.
fn chi_tieu(p: &KetQuaCong) -> [f64; 9] {
    let s = |f: fn(&ChiSo) -> u32| p.o.iter().map(|o| f(&o.chi_so)).sum::<u32>() as f64;
    let vxau = p.o.iter().map(|o| (o.chi_so.v_v0 as f64 - 1.0).abs()).fold(0.0, f64::max);
    let loi = p.o.iter().map(|o| o.chi_so.loi_mm as f64).fold(f64::MIN, f64::max);
    let cat = p.chung.cat_k.as_ref().map_or(f64::NAN, |c| c.lech_mm as f64);
    [vxau, s(|c| c.lat), s(|c| c.xuyen_them), s(|c| c.nep_moi), loi, s(|c| c.gian2), -(dat(p) as f64), p.the_tich_than as f64, cat]
}

/// Số chỉ tiêu tốt hơn (> 1e-6 tương đối) và tệ hơn > 5 % — nền 0 mà tăng → vô hạn.
fn so_nen(nen: &[f64; 9], moi: &[f64; 9]) -> (usize, Vec<usize>) {
    let (mut tot, mut te) = (0, vec![]);
    for i in 0..9 {
        let (n, m) = if i == 6 { (-nen[i], -moi[i]) } else { (nen[i], moi[i]) };
        let w = if i == 6 { n - m } else { m - n };
        let r = if w.is_nan() { f64::INFINITY } else if n.abs() > 0.0 { w / n.abs() } else if w == 0.0 { 0.0 } else { w.signum() * f64::INFINITY };
        tot += (r < -1e-6) as usize;
        if r > 0.05 {
            te.push(i);
        }
    }
    (tot, te)
}

/// (A) Mặc định trùng bit chuỗi cũ (Antonia thật + 2 cực trị); tắt cân lặp trùng bit `them_theo`.
#[test]
#[ignore = "nặng"]
fn a_mac_dinh_va_tat_trung_bit() {
    let d = CauHinhPhu::V1;
    assert_eq!((d.k_tran, d.rong_ban_le, d.rong_cau, d.so_vong, d.noi.tat()), (0.15, 2.0, 2.0, 3, true));
    for dg in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        let nv = nap(&dg).unwrap();
        let cu = them_chuoi(&nv, &ba_loai()).unwrap();
        let moi = them_theo(&nv, &d).unwrap();
        assert_eq!(moi, cu, "{}: mặc định khác chuỗi cũ", dg.ma);
        assert_eq!(them_theo_lap(&nv, &d, &CauHinhLap::default()).unwrap(), moi, "{}: lap tắt khác them_theo", dg.ma);
        assert!(!CauHinhLap::default().bat);
        println!("A {}: mặc định = chuỗi cũ từng bit; lap tắt = them_theo từng bit ({} xương)", dg.ma, moi.khung.so_xuong());
    }
}

/// (B) Tự đo #14 và nền trên 3 dáng: cổng P (cắt k = 6) → 9 chỉ tiêu; cổng N → ô N; tiêu chuẩn tính độc lập.
#[test]
#[ignore = "nặng"]
fn b_do_lai_14() {
    let ten = ["|V-1|", "lật", "xuyên", "nếp", "lồi", "giãn2", "-ôP", "Vthân", "lệch cắt"];
    for dg in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        let nv = nap(&dg).unwrap();
        let cap = |nvp: &NhanVat, c: CapCong| chay_cong_k(nvp, &lbs, &xuong_phu::chuoi::mac_dinh(), c, &CauHinhCong::v1());
        let (nen_v, moi_v) = (them_theo(&nv, &CauHinhPhu::V1).unwrap(), them_theo(&nv, &DE_XUAT_14).unwrap());
        let (np, mp) = (cap(&nen_v, CapCong::P), cap(&moi_v, CapCong::P));
        let (nn, mn) = (cap(&nen_v, CapCong::N), cap(&moi_v, CapCong::N));
        let (cn, cm) = (chi_tieu(&np), chi_tieu(&mp));
        let (tot, te) = so_nen(&cn, &cm);
        println!("B {}: ô P {} → {} · ô N {} → {} · xương {} → {} · lật gối120 {} → {} · vai150 {} → {}", dg.ma, dat(&np), dat(&mp), dat(&nn), dat(&mn),
                 nen_v.khung.so_xuong(), moi_v.khung.so_xuong(), lat_tt(&np, "goi_120"), lat_tt(&mp, "goi_120"),
                 lat_tt(&np, "vai_150"), lat_tt(&mp, "vai_150"));
        for i in 0..9 {
            println!("     {:<9} {:.4} → {:.4}", ten[i], cn[i].abs(), cm[i].abs());
        }
        println!("   tốt hơn {tot}, tệ hơn >5 % {:?} → {}", te.iter().map(|&i| ten[i]).collect::<Vec<_>>(), if tot >= 3 && te.is_empty() { "ĐẠT" } else { "KHÔNG" });
        assert!(tot >= 3 && te.is_empty(), "{}", dg.ma);
    }
}
