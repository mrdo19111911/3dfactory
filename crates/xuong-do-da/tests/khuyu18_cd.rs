//! Khuỷu 140° (DA-5.2 đợt 13): chẩn đoán vì sao nâng trần K bản lề làm khuỷu tốt lên mà cẳng chân ngồi xổm xuyên
//! thêm, và đo ứng viên `DE_XUAT_18` bằng đúng thước cổng P (LBS, k = 6, `CauHinhCong::default()`).
//! Chạy: `cargo test -p xuong-do-da --release --test khuyu18_cd -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "khuyu18_cd/chan.rs"]
mod chan;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh_15::{them_theo_15, CauHinhPhu15, DE_XUAT_15};
use xuong_phu::cau_hinh_18::{them_theo_18, CauHinhPhu18, DE_XUAT_18};

/// Ô in đủ chỉ số (khuỷu 90/120/140, gối 120, ngồi xổm cẳng/đùi, khuỷu 45/70).
const O_IN: [(&str, &str); 14] = [
    ("khuyu_45", "forearm.L"), ("khuyu_70", "forearm.L"), ("khuyu_70", "forearm.R"), ("khuyu_90", "forearm.L"),
    ("khuyu_90", "forearm.R"), ("khuyu_120", "forearm.L"), ("khuyu_120", "forearm.R"), ("khuyu_140", "forearm.L"),
    ("khuyu_140", "forearm.R"), ("goi_120", "shin.L"), ("goi_120", "shin.R"), ("ngoi_xom", "shin.L"),
    ("ngoi_xom", "shin.R"), ("ngoi_xom", "thigh.L"),
];

fn in_o(o: &KetQuaTuThe) {
    let c = &o.chi_so;
    println!("  {:10} {:10} V {:.3} r {:.3} lat {:3} xuyen {:4} nep {:3} gian {:3} bep {:4} cmax {:.2} loi {:.2} lom {:.2} | {:?}",
             o.tu_the, o.vung, c.v_v0, c.r_r0, c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max, c.loi_mm,
             c.lom_mm, o.truot);
}

/// Các biến thể đo: (tên, nhân vật có phụ).
fn bien_the(goc: &NhanVat) -> Vec<(String, NhanVat)> {
    let mut v = vec![
        ("#14".to_string(), them_theo_15(goc, &CauHinhPhu15::default()).unwrap()),
        ("#15".to_string(), them_theo_15(goc, &DE_XUAT_15).unwrap()),
        ("#16".to_string(), xuong_phu::cau_hinh_16::them_theo_16(goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap()),
        ("#18".to_string(), them_theo_18(goc, &DE_XUAT_18).unwrap()),
        ("#18+#16".to_string(), them_theo_18(goc, &CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 }).unwrap()),
    ];
    if let Ok(s) = std::env::var("K18_QUET") {
        // "tran_cao,he_ho;..." — trần bản lề cao và hệ số khe hở (xem `cau_hinh_18`).
        for m in s.split(';').filter(|x| !x.trim().is_empty()) {
            let x: Vec<f64> = m.split(',').map(|t| t.trim().parse().unwrap()).collect();
            let ch = CauHinhPhu18 { k_tran_cao: x[0], he_khe: x.get(1).copied().unwrap_or(DE_XUAT_18.he_khe), ..DE_XUAT_18 };
            v.push((format!("quet[{m}]"), them_theo_18(goc, &ch).unwrap()));
        }
    }
    v
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn khuyu18_chan_doan() {
    let goc = antonia();
    for (ten, ch) in [("#14", CauHinhPhu15::default()), ("#15", DE_XUAT_15)] {
        let nv = them_theo_15(&goc, &ch).unwrap();
        println!("==== CHẨN ĐOÁN {ten}");
        chan::bang_ban_le(&nv);
        for (t, x) in [("khuyu_140", "forearm.L"), ("ngoi_xom", "shin.L"), ("goi_120", "shin.L")] {
            chan::soi_o(&nv, t, x);
        }
    }
}

/// Mức N (nền v5, so với #14) + mức P gọn: số ô đạt, ô N đạt → trượt kèm chỉ số, khuỷu 120/140 P.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn khuyu18_muc_n() {
    let goc = antonia();
    for (ten, nv) in bien_the(&goc) {
        let n = chay_cong_k(&nv, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::N, &CauHinhCong::default());
        let p = chay_cong_k(&nv, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &CauHinhCong::default());
        let dem = |k: &KetQuaCong| k.o.iter().filter(|o| o.truot.is_empty()).count();
        let khuyu: Vec<String> = p.o.iter().filter(|o| o.tu_the == "khuyu_120" || o.tu_the == "khuyu_140")
            .map(|o| format!("{}/{} V {:.3} {}", o.tu_the, o.vung, o.chi_so.v_v0, if o.truot.is_empty() { "đạt" } else { "TRƯỢT" })).collect();
        println!("== {ten}: N {}/{} (chung trượt {:?}) · P {}/{} · {}", dem(&n), n.o.len(), n.chung.truot, dem(&p), p.o.len(), khuyu.join(", "));
        for o in n.o.iter().filter(|o| !o.truot.is_empty()) {
            let c = &o.chi_so;
            println!("  N TRƯỢT {}/{} {:?}: V {:.3} lat {} xuyen {} nep {} gian {} bep {} cmax {:.2} loi {:.2} lom {:.2} | ngưỡng loi {:?} gian {:?} cmax {:?}",
                     o.tu_the, o.vung, o.truot, c.v_v0, c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max, c.loi_mm,
                     c.lom_mm, o.nguong.loi_max_mm, o.nguong.gian2_max, o.nguong.canh_max_max);
        }
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn khuyu18_do_cong() {
    let goc = antonia();
    let mut nen: Option<Vec<KetQuaTuThe>> = None;
    for (ten, nv) in bien_the(&goc) {
        let kq = chay_cong_k(&nv, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &CauHinhCong::default());
        let dat = kq.o.iter().filter(|o| o.truot.is_empty()).count();
        println!("== {ten}: P {dat}/{}  lệch T/P {:.3} mm  chung trượt {:?}  cat_k {:?}", kq.o.len(),
                 kq.chung.lech_trai_phai_mm, kq.chung.truot, kq.chung.cat_k.as_ref().map(|c| c.w_cat_max));
        chan::in_k_ban_le(&nv);
        for (t, v) in O_IN {
            if let Some(o) = kq.o.iter().find(|o| o.tu_the == t && o.vung == v) {
                in_o(o);
            }
        }
        match &nen {
            None => nen = Some(kq.o.clone()),
            Some(n) => chan::so_voi(n, &kq.o),
        }
    }
}
