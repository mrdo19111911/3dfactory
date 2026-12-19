//! KIỂM ĐỘC LẬP lượt CUỐI đợt 13 (miền DA, người ghi biên bản). Tự dựng, không dùng số của tác giả.
//! (1) Mọi ứng viên CHƯA BẬT (`GOC_KE2`, `ngon/ke3`, `DE_XUAT_CAI`, `DE_XUAT_19`, cờ cổng `lat_mot_o`/`dem_mot_o`) khi TẮT:
//!     nhân vật (xương + da + ghi chú) trùng đường mặc định `them_mac_dinh`, và kết quả cổng P trùng (so `==` và chuỗi Debug,
//!     tức trùng từng bit của số thực) với đường mặc định.
//! (2) Nền |V thân − 1| riêng: v5/v4 không đổi, `vai_150` v6 = 0,010467, 16 tư thế còn lại 0,004634 × 1,05.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_dot13 -- --include-ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_v_than_rieng, nguong_chung_o_voi, v_than_dat, BoNen};
use xuong_kieu::kieu::*;
use xuong_phu::cau_hinh::them_mac_dinh;
use xuong_phu::cau_hinh_18::MAC_DINH;
use xuong_phu::cau_hinh_19::{them_theo_19, CauHinhPhu19, DE_XUAT_19};
use xuong_phu::ngon::{them_vao2, them_vao3, CauHinhNgon2, CauHinhNgon3};
use xuong_phu::ngon_cai::{them_vao as them_cai, CauHinhNgonCai};

/// Nhân vật qua MỌI đường "tắt" của ứng viên chưa bật, xếp liên tiếp.
fn nhan_vat_tat_het(goc: &NhanVat) -> NhanVat {
    let a = them_theo_19(goc, &CauHinhPhu19::tat(MAC_DINH)).unwrap();
    let b = them_vao2(&a, &CauHinhNgon2::default()).unwrap();
    let c = them_vao3(&b, &CauHinhNgon3::default()).unwrap();
    them_cai(&c, &CauHinhNgonCai::default()).unwrap()
}

#[test]
fn mac_dinh_cua_ung_vien_la_tat() {
    assert!(CauHinhPhu19::default().la_tat() && !DE_XUAT_19.la_tat());
    let ch = CauHinhCong::default();
    assert!(!ch.lat_mot_o && !ch.dem_mot_o, "đếm một lần phải TẮT mặc định");
    assert_eq!(ch.nen, BoNen::V6);
    assert_eq!(ch.k, 6);
}

#[test]
fn nhan_vat_tat_trung_duong_mac_dinh() {
    let goc = antonia();
    let md = them_mac_dinh(&goc).unwrap();
    let tat = nhan_vat_tat_het(&goc);
    assert!(md == tat, "tắt mọi ứng viên phải trùng `them_mac_dinh`");
    // Từng cái riêng, trên nhân vật mặc định.
    assert!(them_vao2(&md, &CauHinhNgon2::default()).unwrap() == md, "ngon2 tắt");
    assert!(them_vao3(&md, &CauHinhNgon3::default()).unwrap() == md, "ke3 tắt");
    assert!(them_cai(&md, &CauHinhNgonCai::default()).unwrap() == md, "ngon_cai tắt");
    // Bật thật thì phải KHÁC (cờ không bị bỏ qua): DE_XUAT_19 và DE_XUAT_CAI đều đổi nhân vật.
    assert!(them_theo_19(&goc, &DE_XUAT_19).unwrap() != md, "DE_XUAT_19 bật không đổi gì: cờ chết?");
}

#[test]
fn cong_p_tat_trung_bit_duong_mac_dinh() {
    let goc = antonia();
    let md = them_mac_dinh(&goc).unwrap();
    let tat = nhan_vat_tat_het(&goc);
    let phu = xuong_phu::chuoi::mac_dinh();
    let ch = CauHinhCong::default();
    let t = std::time::Instant::now();
    let a = chay_cong_k(&md, &lbs, &phu, CapCong::P, &ch);
    let b = chay_cong_k(&tat, &lbs, &phu, CapCong::P, &CauHinhCong { lat_mot_o: false, dem_mot_o: false, ..ch });
    let dat = |k: &KetQuaCong| k.o.iter().filter(|o| o.truot.is_empty()).count();
    println!("DO tat_bit cong P: mac_dinh {}/{} ô đạt; tắt-hết {}/{}; {:.1}s", dat(&a), a.o.len(), dat(&b), b.o.len(), t.elapsed().as_secs_f64());
    assert!(a == b, "kết quả cổng P phải trùng (==)");
    assert_eq!(format!("{a:?}"), format!("{b:?}"), "trùng từng chữ số (Debug) của mọi chỉ số");
}

/// Thước đo thứ hai (tự viết): 17 tư thế cho |V thân − 1| qua `v_than_dat` ở cấp N, nền riêng chỉ `vai_150` của v6.
#[test]
fn nen_v_than_rieng_chi_vai_150_v6() {
    let tt = ["khuyu_45", "khuyu_70", "khuyu_90", "khuyu_120", "khuyu_140", "goi_120", "hang_90", "vai_90", "vai_150", "co_cui_40", "co_ngua_40", "co_xoay_40", "co_nghieng_40", "ngoi_xom", "van_than_45", "van_cang_tay_90", "nam_tay"];
    let chung = nguong_chung_o_voi(BoNen::V6, CapCong::N).the_tich_than.unwrap();
    assert!((chung - 0.004_633_863 * 1.05).abs() < 1e-9, "trần chung N = nền × 1,05, có {chung}");
    for t in tt {
        let co_rieng = nen_v_than_rieng(BoNen::V6, t);
        assert_eq!(co_rieng.is_some(), t == "vai_150", "{t}");
        for bo in [BoNen::V5, BoNen::V4] {
            assert!(nen_v_than_rieng(bo, t).is_none(), "{bo:?}/{t}: v5/v4 không có ngoại lệ");
            let m = nguong_chung_o_voi(bo, CapCong::N).the_tich_than.unwrap();
            assert!(v_than_dat(bo, CapCong::N, t, m, Some(m)) && !v_than_dat(bo, CapCong::N, t, m * 1.01, Some(m)), "{bo:?}/{t}");
        }
        // v6: ngoài vai_150 trần = chung; vai_150 trần = 0,010467 × 1,05.
        let tran = co_rieng.map_or(chung, |n| n * 1.05);
        assert!(v_than_dat(BoNen::V6, CapCong::N, t, tran * 0.999, Some(chung)), "{t} dưới trần phải đạt");
        assert!(!v_than_dat(BoNen::V6, CapCong::N, t, tran * 1.001, Some(chung)), "{t} trên trần phải trượt");
        // Cấp P không có ngoại lệ.
        let p = nguong_chung_o_voi(BoNen::V6, CapCong::P).the_tich_than.unwrap();
        assert!(v_than_dat(BoNen::V6, CapCong::P, t, p * 0.999, Some(p)) && !v_than_dat(BoNen::V6, CapCong::P, t, p * 1.001, Some(p)), "P/{t}");
    }
}

/// Bảng tự đo (KHÔNG hình sửa; hình sửa không dùng được ở crate này): P /67, nắm tay /30, N /67, toàn cục trượt cho
/// A mặc định, E = + `GOC_GON`, E+CAI = E + `DE_XUAT_CAI`, E19 = E trên `DE_XUAT_19`. Một dòng `DO` mỗi tổ hợp.
#[test]
#[ignore = "nặng (~vài phút): --release -- --ignored --nocapture --test-threads=1"]
fn bang_p_n_tu_do() {
    use xuong_phu::ngon::CauHinhNgon;
    let goc = antonia();
    let a = them_mac_dinh(&goc).unwrap();
    let a19 = them_theo_19(&goc, &DE_XUAT_19).unwrap();
    let e = |n: &NhanVat| them_vao2(n, &CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }).unwrap();
    let cai = |n: &NhanVat| {
        let mut c = CauHinhNgonCai::DE_XUAT_CAI;
        c.co_so.ngon = CauHinhNgon::GOC_GON;
        them_cai(n, &c).unwrap()
    };
    let phu = xuong_phu::chuoi::mac_dinh();
    let ch = CauHinhCong::default();
    for (ten, nv) in [("A", a.clone()), ("E", e(&a)), ("E+CAI", cai(&a)), ("E19", e(&a19))] {
        for cap in [CapCong::P, CapCong::N] {
            let k = chay_cong_k(&nv, &lbs, &phu, cap, &ch);
            let dat = k.o.iter().filter(|o| o.truot.is_empty()).count();
            let nt = k.o.iter().filter(|o| o.tu_the == "nam_tay" && o.truot.is_empty()).count();
            println!("DO bang {ten} {cap:?}: {dat}/{} ô; nắm tay {nt}/30; lệch T/P {:.3}; V thân {:.5}; toàn cục trượt {:?}", k.o.len(), k.lech_trai_phai_mm, k.the_tich_than, k.chung.truot);
            if cap == CapCong::N {
                for o in k.o.iter().filter(|o| !o.truot.is_empty()).take(80) {
                    println!("DO  N-truot {ten} {}/{} {:?}", o.tu_the, o.vung, o.truot);
                }
            }
        }
    }
}
