//! DA-5.2 đợt 12 "vai": đo 4 biến thể `CauHinhPhu16` (tắt / chỉ A đối xứng hoá / chỉ B K đoạn chi / A+B) trên cổng P,
//! LBS, k = 6, `CauHinhCong::default()`. MỖI biến thể MỘT DÒNG `DO`: 4 ô vai (V, bẹp, cạnh max), tổng ô P, lệch T/P
//! toàn cục, `cat_k_w_max`, số ô đang đạt (ở biến thể tắt) bị trượt + tên. Dòng `DX` = thống kê đối xứng hoá (A).
//! Chạy: `cargo test -p xuong-do-da --release --test vai_cd -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_phu::cau_hinh_16::{them_theo_16, CauHinhPhu16};

const O_VAI: [(&str, &str); 4] =
    [("vai_90", "upper_arm.L"), ("vai_90", "upper_arm.R"), ("vai_150", "upper_arm.L"), ("vai_150", "upper_arm.R")];

fn bien_the() -> Vec<(&'static str, CauHinhPhu16)> {
    let t = CauHinhPhu16::default();
    vec![("tat", t), ("chi_A", CauHinhPhu16 { doi_xung: true, ..t }), ("chi_B", CauHinhPhu16 { k_doan_chi: true, ..t }),
         ("A+B", CauHinhPhu16 { doi_xung: true, k_doan_chi: true, ..t })]
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai_bon_bien_the() {
    let goc = antonia();
    let (_, dx) = xuong_phu::doi_xung::doi_xung_hoa(&goc).expect("đối xứng hoá");
    println!("DX {dx:?}");
    let mut dat_tat: Vec<String> = Vec::new();
    let mut k_tat: Vec<f64> = Vec::new();
    for (ten, ch) in bien_the() {
        let nv = them_theo_16(&goc, &ch).expect("dựng phụ");
        let k_cau: Vec<f64> = xuong_phu::kieu::GhiPhu::doc_tu(&nv).unwrap().iter().filter(|g| g.loai == "khop_cau")
            .flat_map(|g| g.bang_k.as_ref().map(|b| b.k.clone()).unwrap_or_default()).collect();
        if ten == "tat" {
            k_tat = k_cau.clone();
        }
        let dk = k_cau.iter().zip(&k_tat).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        println!("DK {ten:6} | max |K khop_cau - K tat| {dk:.5}");
        let kq = chay_cong_k(&nv, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &CauHinhCong::default());
        let dat: Vec<String> = kq.o.iter().filter(|o| o.truot.is_empty()).map(|o| format!("{}/{}", o.tu_the, o.vung)).collect();
        if ten == "tat" {
            dat_tat = dat.clone();
        }
        let hong: Vec<&String> = dat_tat.iter().filter(|x| !dat.contains(x)).collect();
        let vai: Vec<String> = O_VAI.iter().filter_map(|(t, v)| kq.o.iter().find(|o| o.tu_the == *t && o.vung == *v))
            .map(|o| {
                let c = &o.chi_so;
                format!("{}/{} V {:.3} bep {} cmax {:.2} {}", o.tu_the, &o.vung[o.vung.len() - 1..], c.v_v0, c.bep05,
                        c.canh_max, if o.truot.is_empty() { "DAT" } else { "TRUOT" })
            }).collect();
        println!("DO {ten:6} | P {}/{} | lech_TP {:.3} mm | cat_k_w {:?} | chung_truot {:?} | {} | moi_truot {} {:?}",
                 dat.len(), kq.o.len(), kq.chung.lech_trai_phai_mm, kq.chung.cat_k.as_ref().map(|c| c.w_cat_max),
                 kq.chung.truot, vai.join(" ; "), hong.len(), hong);
    }
}
