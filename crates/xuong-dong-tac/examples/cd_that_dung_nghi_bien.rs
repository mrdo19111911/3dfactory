//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_dung_nghi_bien` (DONG-8.1, chẩn đoán dung_nghi).
//!
//! Mỗi ca tham số × {giả, thật45, thật0, mặcđịnh45}: PASS/FAIL (`do_tat_ca`), rồi với cổ chân hai bên: vượt lớn nhất
//! (độ), trục (xoắn/gập/dạng), khung, chân trụ hay nghỉ. In thêm mọi khớp khác vượt (nếu có).

use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::{goc_khop, vuot_thanh_phan};
use xuong_dong::gioi_han_bang::tra_gioi_han;
use xuong_dong_do::kieu::{bang_gioi_han, do_tat_ca, ds_vuot, nguong_cho};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::*;

fn goc() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn that(ha: f32, mac_dinh: bool) -> BoKhung {
    let g = goc();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).expect("nạp antonia_e");
    let ts = if mac_dinh {
        xuong_nguon::kieu::ThamSo::default()
    } else {
        xuong_nguon::tham_so::nap(&g.join("newcharmorph").join("du_lieu").join("tham_so_makima.json")).expect("nạp tham số")
    };
    let tc = xuong_kieu::kieu::TuyChonDung { ha_tay_do: ha, so_xuong_moi_dinh: 0 };
    xuong_nguon::dung::tu_newcharmorph(&nv, &ts, &tc).expect("dựng khung").nv.khung
}

fn ca_ds() -> Vec<(String, Vec<(&'static str, f64)>)> {
    let mut v: Vec<(String, Vec<(&'static str, f64)>)> = vec![("mặc định".into(), vec![])];
    for bt in [0.0, 1.0] {
        v.push((format!("chỉ ben_tru={bt}"), vec![("ben_tru", bt)]));
    }
    for bt in [0.0, 1.0] {
        for (ten, g) in [("nghieng_hong", [3.0, 8.0]), ("dung_dua", [0.0, 0.03]), ("chu_ky", [2.0, 10.0])] {
            for x in g {
                v.push((format!("bt={bt} riêng {ten}={x}"), vec![("ben_tru", bt), (ten, x)]));
            }
        }
        for (nh, dd, ck) in [(3.0, 0.0, 2.0), (8.0, 0.03, 10.0), (5.0, 0.01, 6.0)] {
            v.push((format!("bt={bt} tổ hợp {nh}/{dd}/{ck}"), vec![("ben_tru", bt), ("nghieng_hong", nh), ("dung_dua", dd), ("chu_ky", ck)]));
        }
    }
    v
}

fn main() {
    let sinh = danh_sach().into_iter().find(|b| b.ten() == "dung_nghi").unwrap();
    let ng = nguong_cho("dung_nghi");
    let khs: Vec<(&str, BoKhung)> = vec![("giả", khung_gia(0, true, &[])), ("thật45", that(45.0, false)), ("thật0", that(0.0, false)), ("mđ45", that(45.0, true))];
    let (mut tong, mut fail) = (0, 0);
    for (nhan, gs) in ca_ds() {
        println!("-- {nhan}");
        let mut ts = ThamSo::moi(30.0);
        for (k, v) in &gs {
            ts = ts.dat(k, *v);
        }
        let bt = gs.iter().find(|(k, _)| *k == "ben_tru").map_or(0.0, |x| x.1);
        for (tk, k) in &khs {
            tong += 1;
            let ra = match sinh.sinh(k, &ts) {
                Ok(r) => r,
                Err(e) => {
                    println!("   {tk:<7} LỖI sinh {e}");
                    fail += 1;
                    continue;
                }
            };
            let (kq, dat) = do_tat_ca(k, &ra, &ng);
            if !dat {
                fail += 1;
            }
            let mut best: Option<(f64, &str, usize, &str, f64, bool)> = None;
            for (ben, t) in [("trái", TenVrm::LeftFoot), ("phải", TenVrm::RightFoot)] {
                let (Some(gh), Some(i)) = (tra_gioi_han(t), k.vrm_xuong(t)) else { continue };
                let la_tru = (ben == "trái") == (bt < 0.5);
                for f in 0..ra.cd.so_khung {
                    let g = goc_khop(k, &gh, i, xuong_dong::huong::q_sang_d(ra.cd.xoay[ra.cd.o(f, i)]));
                    let vt = vuot_thanh_phan(&gh, g);
                    for (a, tr) in ["xoắn", "gập", "dạng"].into_iter().enumerate() {
                        if best.map_or(true, |b| vt[a] > b.0) {
                            best = Some((vt[a], tr, f, ben, g[a], la_tru));
                        }
                    }
                }
            }
            let b = best.map_or("-".to_string(), |b| format!("cổ chân {} ({}) trục {} vượt {:.2}° (góc {:.1}°) khung {}", b.3, if b.5 { "TRỤ" } else { "nghỉ" }, b.1, b.0, b.4, b.2));
            let mut xs: Vec<String> = ds_vuot(k, &ra.cd, &bang_gioi_han(), ng.gioi_han_do).iter()
                .map(|v| format!("{}:{:.2}", k.vrm_cua(v.xuong).map_or(k.xuong[v.xuong].ten.clone(), |t| t.ten().to_string()), v.do_vuot)).collect();
            xs.sort();
            xs.dedup();
            println!("   {tk:<7} {} | {b} | cham.vuot {:?} | khớp {:?}", if dat { "PASS" } else { "FAIL" }, kq.vuot_gioi_han, xs.iter().take(4).collect::<Vec<_>>());
            if let (Some(a), Some(b)) = (ra.cd.meta.get("xoay_goi_giu_xoan_do"), ra.cd.meta.get("xoan_co_chan_con_vuot_do")) {
                if a != "0.000" || b != "0.000" {
                    println!("           giữ xoắn: quay gối tối đa {a}°, xoắn còn vượt {b}°");
                }
            }
        }
    }
    println!("TỔNG {tong} lượt, {fail} FAIL");
}
