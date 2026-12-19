//! Kiểm độc lập (1) tư thế cũ còn nguyên (so golden `lbs_antonia` không bị sửa), (2) 15 tư thế còn lại + 67 ô + ngưỡng P
//! không đổi, (5-B) mặc định xương phụ mới = `them_theo_18` hai cờ bật, đúng từng bit, đường #14 vẫn dựng được.

use crate::chung_cong::antonia;
use xuong_do_da::kieu::CapCong;
use xuong_do_da::nguong::nguong;
use xuong_do_da::tu_the_chuan::*;
use xuong_kieu::kieu::*;
use xuong_phu::cau_hinh::{them_mac_dinh, them_theo, CauHinhPhu};
use xuong_phu::cau_hinh_16::do_lai_cau_doan;
use xuong_phu::cau_hinh_18::{do_lai_ban_le_goc, them_theo_18, CauHinhPhu18, MAC_DINH};
use xuong_phu::kieu::GhiPhu;

fn bit(q: &Quat) -> [u32; 4] {
    q.to_array().map(f32::to_bits)
}

/// 17 tư thế: dựng bằng `voi_tu_the_cu` = golden Python (|Δq| ≤ 1e-6); 15 tư thế khác tư thế mới = cũ TỪNG BIT; nắm tay chỉ
/// đổi 6 xương ngón cái, vai 150° chỉ đổi 4 xương (đòn + cánh tay hai bên); vùng đo/đối xứng giữ; tổng 67 ô.
#[test]
fn tu_the_cu_dung_golden_15_tu_the_khong_doi() {
    let nv = antonia();
    let k = &nv.khung;
    let g = xuong_vang::nap::nap("da", "lbs_antonia").unwrap().unwrap();
    let ten_golden: Vec<String> = g.chuoi("vao.tu_the.ten").unwrap();
    assert_eq!(ten_golden, TEN_17.map(String::from).to_vec(), "thứ tự/tên 17 tư thế");
    let (mut so_o, mut lech_cu) = (0usize, 0f64);
    for ten in TEN_17 {
        let moi = tu_the(k, ten, CachVai::KhongChiaDon).unwrap();
        let cu = voi_tu_the_cu(|| tu_the(k, ten, CachVai::KhongChiaDon).unwrap());
        let q = g.quat(&format!("vao.xoay.{ten}")).unwrap();
        for b in 0..k.so_xuong() {
            let (x, y) = (cu.xoay[b].as_dquat(), q[b].as_dquat());
            lech_cu = lech_cu.max((x - if x.dot(y) < 0.0 { -y } else { y }).length());
        }
        so_o += moi.vung.len();
        assert_eq!((&moi.vung, moi.doi_xung, &moi.ten), (&cu.vung, cu.doi_xung, &cu.ten), "{ten}: vùng/đối xứng/tên đổi");
        let doi: Vec<&str> = (0..k.so_xuong()).filter(|&b| bit(&moi.xoay[b]) != bit(&cu.xoay[b])).map(|b| k.vrm_cua(b).map_or("(phụ)", |t| t.ten())).collect();
        match ten {
            "nam_tay" => {
                assert_eq!(doi.len(), 6, "{doi:?}");
                assert!(doi.iter().all(|t| t.contains("Thumb")), "nắm tay đổi ngoài ngón cái: {doi:?}");
            }
            "vai_150" => {
                let mut d = doi.clone();
                d.sort();
                assert_eq!(d, ["leftShoulder", "leftUpperArm", "rightShoulder", "rightUpperArm"], "{doi:?}");
            }
            _ => {
                assert!(doi.is_empty(), "{ten} đổi xương {doi:?}");
                assert_eq!(moi, cu, "{ten}: tư thế khác bản cũ");
            }
        }
    }
    println!("DO golden_cu_lech_q={lech_cu:.2e} so_o={so_o}");
    assert!(lech_cu <= 1e-6, "{lech_cu}");
    assert_eq!(so_o, 67);
}

/// Ngưỡng P của 17 tư thế: bảng A không đổi (snapshot các giá trị đã đọc ở `nguong/bang_p.rs`, file không sửa hôm nay).
#[test]
fn nguong_p_vai_150_nam_tay_giu() {
    let v = nguong("vai_150", CapCong::P);
    assert_eq!((v.canh_min_min, v.canh_max_max), (Some(0.43), Some(3.0)));
    assert!((v.v_min.unwrap() - 0.95).abs() < 1e-6 && (v.v_max.unwrap() - 1.05).abs() < 1e-6);
    assert_eq!(v.bep05_max, Some(37));
    let n = nguong("nam_tay", CapCong::P);
    assert_eq!((n.v_min, n.v_max, n.lat_max, n.loi_max_mm), (Some(0.93), Some(1.05), Some(0), Some(2.0)));
    assert_eq!(v.loi_max_mm, None, "P không có trần lồi cho vai_150");
}

fn ghi(nv: &NhanVat) -> Vec<GhiPhu> {
    GhiPhu::doc_tu(nv).unwrap()
}

/// `them_mac_dinh` = `them_theo_18(MAC_DINH)` = tay dựng `them_theo(#14)` → `do_lai_cau_doan` (#16) → `do_lai_ban_le_goc` (#18):
/// từng bit (xương, da, ghi chú); hai cờ đều đổi ghi so #14 và so với chỉ-một-cờ; đường #14 tường minh vẫn dựng được.
#[test]
fn mac_dinh_la_them_theo_18_hai_co_bat_tung_bit() {
    let goc = antonia();
    let c14 = CauHinhPhu::DE_XUAT_14;
    let ch = CauHinhPhu18 { co_so: c14, k_tran_cao: 0.30, he_khe: 1.0, k_doan_chi: true };
    assert_eq!(MAC_DINH, ch);
    assert!(!ch.la_tat() && CauHinhPhu::default() == c14);
    let m = them_mac_dinh(&goc).unwrap();
    let t18 = them_theo_18(&goc, &ch).unwrap();
    let tay = do_lai_ban_le_goc(&do_lai_cau_doan(&them_theo(&goc, &c14).unwrap(), c14.k_tran).unwrap(), &ch).unwrap();
    let n14 = them_theo(&goc, &c14).unwrap();
    for (ten, x) in [("them_theo_18", &t18), ("dựng tay", &tay)] {
        assert_eq!((&m.khung, &m.da, &m.dinh), (&x.khung, &x.da, &x.dinh), "{ten}: khung/da/đỉnh");
        assert_eq!(ghi(&m), ghi(x), "{ten}: ghi xương phụ");
    }
    // xương + trọng số = #14; chỉ bảng K trong ghi chú đổi
    assert_eq!((&m.khung, &m.da), (&n14.khung, &n14.da));
    assert_ne!(ghi(&m), ghi(&n14), "mặc định mới phải đổi bảng K so với #14");
    let chi16 = them_theo_18(&goc, &CauHinhPhu18 { k_tran_cao: c14.k_tran, ..ch }).unwrap();
    let chi18 = them_theo_18(&goc, &CauHinhPhu18 { k_doan_chi: false, ..ch }).unwrap();
    assert_ne!(ghi(&chi16), ghi(&m), "thiếu #18 mà vẫn = mặc định");
    assert_ne!(ghi(&chi18), ghi(&m), "thiếu #16 mà vẫn = mặc định");
    assert_ne!(ghi(&chi16), ghi(&n14), "cờ #16 không đổi gì");
    assert_ne!(ghi(&chi18), ghi(&n14), "cờ #18 không đổi gì");
    // đường #14 tường minh = tắt hai cờ
    let tat = them_theo_18(&goc, &CauHinhPhu18::tat(c14)).unwrap();
    assert_eq!(ghi(&tat), ghi(&n14));
    assert_eq!(n14.khung.so_xuong(), 206);
}
