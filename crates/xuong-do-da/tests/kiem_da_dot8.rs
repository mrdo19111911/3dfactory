//! KIỂM ĐỘC LẬP đợt 8 (DA-5.2 + DA-2.9 vòng 2). Tự viết, không dùng test của tác giả (chỉ mượn `chung_cong`).
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_da_dot8 -- --ignored --nocapture --test-threads=1`.
//! (a) mặc định #14: N 67/67 + toàn cục; P 24/67, phân nhóm 43 ô trượt, in bảng (đo / ngưỡng / thiếu);
//! (b) V1 + `CauHinhCong::v1()` N 67/67 so nền v4; (c) thử phá: tắt xương phụ → N phải trượt; (d) 206 xương, V1 174.

mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::{them_mac_dinh, them_theo, CauHinhPhu};

fn chay(nv: &NhanVat, cap: CapCong, ch: &CauHinhCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, ch)
}

fn nhom(tu_the: &str) -> &'static str {
    match tu_the {
        "nam_tay" => "nắm tay",
        t if t.starts_with("khuyu") => "khuỷu",
        t if t.starts_with("vai") => "vai",
        t if t.starts_with("co_") => "cổ ngửa",
        "hang_90" | "ngoi_xom" => "háng/ngồi xổm",
        _ => "khác",
    }
}

/// Số đo / ngưỡng của từng chỉ số trượt (chuỗi, để in bảng).
fn chi_tiet(o: &KetQuaTuThe) -> String {
    let (c, n) = (&o.chi_so, &o.nguong);
    o.truot.iter().map(|t| match t.as_str() {
        "v_min" => format!("V {:.3} (≥ {:?})", c.v_v0, n.v_min),
        "v_max" => format!("V {:.3} (≤ {:?})", c.v_v0, n.v_max),
        "lat" => format!("lật {} (≤ {:?})", c.lat, n.lat_max),
        "xuyen" => format!("xuyên {} (≤ {:?})", c.xuyen_them, n.xuyen_max),
        "bep05" => format!("bẹp {} (≤ {:?})", c.bep05, n.bep05_max),
        "canh_max" => format!("cạnhmax {:.2} (≤ {:?})", c.canh_max, n.canh_max_max),
        "canh_min" => format!("cạnhmin {:.2} (≥ {:?})", c.canh_min, n.canh_min_min),
        "loi" => format!("lồi {:.2} mm (≤ {:?})", c.loi_mm, n.loi_max_mm),
        x => format!("{x}"),
    }).collect::<Vec<_>>().join("; ")
}

#[test]
#[ignore = "nặng: cổng N và P mặc định, chạy tay --release -- --ignored"]
fn a_mac_dinh_n_va_p() {
    let nvp = them_mac_dinh(&antonia()).unwrap();
    assert_eq!(nvp.khung.so_xuong(), 206);
    let ch = CauHinhCong::default();
    let n = chay(&nvp, CapCong::N, &ch);
    let dat_n = n.o.iter().filter(|o| o.truot.is_empty()).count();
    println!("N: {dat_n}/{} ô, dat={}, toàn cục trượt {:?}", n.o.len(), n.dat, n.chung.truot);
    assert!(n.dat && dat_n == 67);
    let p = chay(&nvp, CapCong::P, &ch);
    let tr: Vec<&KetQuaTuThe> = p.o.iter().filter(|o| !o.truot.is_empty()).collect();
    println!("P: {}/{} ô đạt = {:.1} %; toàn cục trượt {:?} (lệch T/P {:.3} mm)", p.o.len() - tr.len(), p.o.len(),
             100.0 * (p.o.len() - tr.len()) as f64 / p.o.len() as f64, p.chung.truot, p.lech_trai_phai_mm);
    let mut dem = std::collections::BTreeMap::new();
    for o in &tr {
        *dem.entry(nhom(&o.tu_the)).or_insert(0) += 1;
        println!("TRUOT {} {} | {}", o.tu_the, o.vung, chi_tiet(o));
    }
    println!("NHOM {dem:?}");
    assert_eq!((p.o.len() - tr.len(), tr.len()), (24, 43));
    let want = [("nắm tay", 30), ("khuỷu", 4), ("vai", 4), ("cổ ngửa", 1), ("háng/ngồi xổm", 4)];
    for (k, v) in want {
        assert_eq!(dem.get(k).copied(), Some(v), "nhóm {k}");
    }
    assert_eq!(dem.len(), want.len(), "có nhóm lạ: {dem:?}");
}

#[test]
#[ignore = "nặng: V1 tái lập và thử phá, chạy tay --release -- --ignored"]
fn b_v1_tai_lap_va_thu_pha() {
    let nv = antonia();
    let v1 = them_theo(&nv, &CauHinhPhu::V1).unwrap();
    assert_eq!(v1.khung.so_xuong(), 174);
    let kq = chay(&v1, CapCong::N, &CauHinhCong::v1());
    let dat = kq.o.iter().filter(|o| o.truot.is_empty()).count();
    println!("V1 + nền v4: N {dat}/67 dat={}; P {}/67", kq.dat, chay(&v1, CapCong::P, &CauHinhCong::v1()).o.iter().filter(|o| o.truot.is_empty()).count());
    assert!(kq.dat && dat == 67);
    // thử phá: không xương phụ (54 xương) chấm với nền v5 phải trượt N
    let khong = chay_cong_k(&nv, &lbs, &Vec::new(), CapCong::N, &CauHinhCong::default());
    let d0 = khong.o.iter().filter(|o| o.truot.is_empty()).count();
    println!("tắt phụ + nền v5: N {d0}/67 dat={}, toàn cục trượt {:?}", khong.dat, khong.chung.truot);
    assert!(!khong.dat && d0 < 67);
}

/// (c) hai dáng cực trị: ô P/N của #14 (nền v5) và của V1 (nền v4) — số đếm trong `SO_SANH_DA.md` mục 4.
#[test]
#[ignore = "nặng: hai dáng cực trị P/N, chạy tay --release -- --ignored"]
fn c_cuc_tri_p_n() {
    for ca in ["dang_cuc_tri_1", "dang_cuc_tri_2"] {
        let nv = chung_cong::nap_nv(ca, ca).unwrap().expect("golden dáng");
        let dem = |n: &NhanVat, cap, ch: &CauHinhCong| chay(n, cap, ch).o.iter().filter(|o| o.truot.is_empty()).count();
        let (m, v1) = (them_mac_dinh(&nv).unwrap(), them_theo(&nv, &CauHinhPhu::V1).unwrap());
        let d = CauHinhCong::default();
        let v = CauHinhCong::v1();
        println!("{ca}: #14 N {} P {} | V1(nền v4) N {} P {}", dem(&m, CapCong::N, &d), dem(&m, CapCong::P, &d),
                 dem(&v1, CapCong::N, &v), dem(&v1, CapCong::P, &v));
    }
}
