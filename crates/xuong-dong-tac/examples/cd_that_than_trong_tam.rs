//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_than_trong_tam`
//! Bảng thước (a) giật thân và (b) trọng tâm ngoài đế chân: 7 động tác × {khung giả, thật makima hạ tay 45,
//! antonia_e `ThamSo::default`}. CHỈ ĐO + IN (chưa chấm). Ngồi in thêm dòng "ngoi↓" = chỉ đoạn ngồi xuống (tới cham_ghe).
use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong_do::than_trong_tam::{do_than_trong_tam, NgoaiDe, XoayThan};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_kieu::kieu::{BoKhung, TuyChonDung};
use xuong_nguon::dung::tu_newcharmorph;

fn goc() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn dung(mac_dinh: bool) -> BoKhung {
    let g = goc();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).expect("nạp antonia_e");
    let ts = if mac_dinh {
        xuong_nguon::kieu::ThamSo::default()
    } else {
        xuong_nguon::tham_so::nap(&g.join("newcharmorph").join("du_lieu").join("tham_so_makima.json")).expect("nạp tham số")
    };
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 }).expect("dựng khung").nv.khung
}

fn dong(nhan: &str, ten: &str, xoay: &XoayThan, de: &NgoaiDe) {
    let (xt, tk) = xoay.iter().max_by(|a, b| a.1.toc_do_khung.partial_cmp(&b.1.toc_do_khung).unwrap()).unwrap();
    let (xg, tg) = xoay.iter().max_by(|a, b| a.1.giat_khung.partial_cmp(&b.1.giat_khung).unwrap()).unwrap();
    println!(
        "{nhan:<10}{ten:<13}| xoay max {:>6.2}°/kh {:>7.1}°/s ({}, kh {}, nền {:.2}) | giật max {:>6.2}°/kh {:>8.0}°/s² ({}, kh {}) | tâm ngoài {}/{} khung, vượt {:>5.1} mm (kh {}); riêng z {}, {:>5.1} mm; bay {}, bỏ {}",
        tk.toc_do_khung, tk.toc_do_giay, xt.ten(), tk.khung_toc_do, tk.trung_vi_khung,
        tg.giat_khung, tg.giat_giay2, xg.ten(), tg.khung_giat,
        de.so_khung_ngoai, de.so_khung_xet, de.vuot_max_mm, de.khung_vuot, de.so_khung_ngoai_z, de.vuot_z_max_mm, de.so_khung_bay, de.so_khung_bo_qua
    );
}

fn main() {
    let khungs: Vec<(&str, BoKhung)> = vec![("giả", khung_gia(0, true, &[])), ("thật45", dung(false)), ("macdinh45", dung(true))];
    for (nhan, k) in &khungs {
        for b in danh_sach() {
            let ten = b.ten();
            let ra = match b.sinh(k, &ThamSo::moi(30.0)) {
                Ok(r) => r,
                Err(e) => {
                    println!("{nhan:<10}{ten:<13}| LỖI sinh: {e}");
                    continue;
                }
            };
            let (xoay, de) = do_than_trong_tam(k, &ra, None);
            dong(nhan, ten, &xoay, &de);
            if let Some(m) = ra.moc.iter().find(|m| m.0 == "cham_ghe") {
                let nx = (m.1 * ra.cd.fps as f64).round() as usize;
                let (xoay2, de2) = do_than_trong_tam(k, &ra, Some(nx));
                dong(nhan, "ngoi↓", &xoay2, &de2);
            }
        }
    }
}
