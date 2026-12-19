//! Chẩn đoán khuỷu 140° L/R, vai 90° R, vai 150° L/R (DA-5.2 đợt 11): in số từng ô theo từng biến thể cấu hình xương phụ
//! (`CauHinhPhu`) + bảng K của khuỷu/vai (trần K có kẹp không). LBS, k = 6, `CauHinhCong::default()`.
//! Chạy: `cargo test -p xuong-do-da --release --test khuyu_vai_cd -- --ignored --nocapture --test-threads=1`.
//! Biến thể thêm bằng env `KV_QUET="k_tran,rong_bl,rong_cau,so_vong,noi_dai,noi_vanh;..."`.

mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_phu::cau_hinh::CauHinhPhu;
use xuong_phu::cau_hinh_15::{them_theo_15, CauHinhPhu15};
use xuong_phu::kieu::GhiPhu;

const O_CAN: [(&str, &str); 11] = [
    ("khuyu_120", "forearm.L"), ("khuyu_140", "forearm.L"), ("khuyu_140", "forearm.R"),
    ("vai_90", "upper_arm.L"), ("vai_90", "upper_arm.R"),
    ("vai_150", "upper_arm.L"), ("vai_150", "upper_arm.R"), ("khuyu_90", "forearm.L"), ("goi_120", "shin.L"), ("ngoi_xom", "shin.L"), ("co_ngua_40", "neck"),
];

fn in_o(o: &KetQuaTuThe) {
    let c = &o.chi_so;
    println!("  {:10} {:13} V {:.3} lat {:3} xuyen {:4} bep {:4} cmax {:.2} cmin {:.2} loi {:.2} lom {:.2} | trượt {:?}",
             o.tu_the, o.vung, c.v_v0, c.lat, c.xuyen_them, c.bep05, c.canh_max, c.canh_min, c.loi_mm, c.lom_mm, o.truot);
}

/// Bảng K trung bình / min / max theo ψ ở các hàng φ của ghi khuỷu/vai.
fn in_bang(nv: &xuong_kieu::kieu::NhanVat) {
    for g in GhiPhu::doc_tu(nv).unwrap().iter().filter(|g| {
        g.loai != "xoan" && g.duoi.as_deref().is_some_and(|d| { let d = d.to_lowercase(); d.contains("lowerarm") || d.contains("upperarm") || d.contains("forearm") || d.contains("upper_arm") })
    }) {
        let Some(b) = &g.bang_k else { continue };
        let hang: Vec<String> = (3..b.so_phi).map(|i| {
            let v: Vec<f64> = (0..b.so_psi).map(|j| b.o(i, j)).collect();
            let (mn, mx) = (v.iter().cloned().fold(9.0, f64::min), v.iter().cloned().fold(-9.0, f64::max));
            format!("phi{}: {:.3}..{:.3}", i * 30, mn, mx)
        }).collect();
        println!("  K {:16} {:9} r {:.4} rong {:.4} | {}", g.duoi.as_deref().unwrap(), g.loai, g.ban_kinh, g.rong,
                 hang.join(" | "));
    }
}

fn bien_the() -> Vec<(String, CauHinhPhu15)> {
    let d = CauHinhPhu::default();
    let mut v = vec![("mac_dinh(#14)".to_string(), CauHinhPhu15::tat(d))];
    // KV_QUET="k_ban_le,k_cau[,alpha,beta,gamma];..." (bỏ trống = bộ mặc định dưới)
    let mac_dinh = "0.3,0.1,0,1,-1;0.3,0.1,1,1,-1;0.3,0.1,0.5,1,-0.5;0.2,0.1,0,1,-1;0.2,0.1,1,1,-1;0.3,0.1,0,1,-0.5";
    let s = std::env::var("KV_QUET").unwrap_or_else(|_| mac_dinh.to_string());
    for (i, m) in s.split(';').filter(|x| !x.trim().is_empty()).enumerate() {
        let x: Vec<f64> = m.split(',').map(|t| t.trim().parse().unwrap()).collect();
        let hinh = (x.len() > 4).then(|| [x[2], x[3], x[4]]);
        v.push((format!("quet{i}[{m}]"), CauHinhPhu15 { co_so: d, k_tran_ban_le: x[0], k_tran_cau: x[1], hinh_ban_le: hinh }));
    }
    v.push(("DE_XUAT_15".into(), xuong_phu::cau_hinh_15::DE_XUAT_15));
    v
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn khuyu_vai_chan_doan() {
    let goc = antonia();
    let mut co_so: Vec<String> = Vec::new();
    for (ten, ch) in bien_the() {
        let nv = them_theo_15(&goc, &ch).expect("dựng phụ");
        println!("== {ten}: {} xương, {:?}", nv.khung.so_xuong(), ch);
        in_bang(&nv);
        let kq = chay_cong_k(&nv, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &CauHinhCong::default());
        let dat = kq.o.iter().filter(|o| o.truot.is_empty()).count();
        println!("  P {dat}/{}  lệch T/P {:.3} mm  chung trượt {:?}  cat_k {:?}", kq.o.len(), kq.chung.lech_trai_phai_mm,
                 kq.chung.truot, kq.chung.cat_k.as_ref().map(|c| c.w_cat_max));
        for (t, v) in O_CAN {
            if let Some(o) = kq.o.iter().find(|o| o.tu_the == t && o.vung == v) {
                in_o(o);
            }
        }
        let tat_ca: Vec<String> = kq.o.iter().filter(|o| !o.truot.is_empty()).map(|o| format!("{}/{}", o.tu_the, o.vung)).collect();
        if co_so.is_empty() {
            co_so = tat_ca.clone();
        } else {
            let hong: Vec<&String> = tat_ca.iter().filter(|x| !co_so.contains(x)).collect();
            let tot: Vec<&String> = co_so.iter().filter(|x| !tat_ca.contains(x)).collect();
            println!("  so với mặc định: MỚI TRƯỢT {hong:?}; MỚI ĐẠT {tot:?}");
            for o in kq.o.iter().filter(|o| hong.iter().any(|h| **h == format!("{}/{}", o.tu_the, o.vung))) {
                in_o(o);
            }
        }
        let moi_truot: Vec<String> = kq.o.iter().filter(|o| !o.truot.is_empty())
            .filter(|o| !o.tu_the.starts_with("nam_tay") && o.tu_the != "ngoi_xom" && o.tu_the != "hang_90")
            .map(|o| format!("{}/{}", o.tu_the, o.vung)).collect();
        println!("  trượt (không nắm tay/ngồi xổm/háng): {moi_truot:?}");
    }
}

/// Phụ TẮT (bộ tính rỗng, múi đứng yên) trên nhân vật có xương phụ #14: V các ô khuỷu/vai có đổi so với phụ BẬT không.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn khuyu_vai_phu_tat() {
    let nv = them_theo_15(&antonia(), &CauHinhPhu15::default()).expect("dựng phụ");
    for (ten, phu) in [("phụ BẬT", xuong_phu::chuoi::mac_dinh()), ("phụ TẮT (múi nghỉ)", Vec::new())] {
        let kq = chay_cong_k(&nv, &lbs, &phu, CapCong::P, &CauHinhCong::default());
        println!("== {ten}");
        for (t, v) in O_CAN {
            if let Some(o) = kq.o.iter().find(|o| o.tu_the == t && o.vung == v) {
                in_o(o);
            }
        }
    }
}
