//! Chẩn đoán DONG-8.1 (ngồi) trên 3 khung thật, ghế 0,45/0,40, trần tay đưa trước 180 (= không trần) / 90 / 60 / 45°:
//! trọng tâm ra ngoài đế theo thước chấm (`xuong_dong_do::than_trong_tam`, trục trước–sau): mm, số khung, khung ngoài
//! đầu tiên (hông cách mặt ghế bao nhiêu cm, bao nhiêu ms trước khi chạm ghế), và kết quả `do_tat_ca`. Chỉ in.
//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_ngoi`

use std::path::Path;
use xuong_dong_do::than_trong_tam::do_than_trong_tam;
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::ngoi::{day_chau, ngoi};
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn khung_that(ha: f32, mac_dinh: bool) -> BoKhung {
    let g = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).expect("nạp");
    let ts = if mac_dinh { xuong_nguon::kieu::ThamSo::default() } else {
        xuong_nguon::tham_so::nap(&g.join("newcharmorph/du_lieu/tham_so_makima.json")).expect("tham số")
    };
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: ha, so_xuong_moi_dinh: 0 }).expect("dựng").nv.khung
}

/// Bảng theo trần tay: trọng tâm ra ngoài đế (thước chấm), khung ngoài đầu tiên, chấm `do_tat_ca`.
fn tran_tay(ten: &str, k: &BoKhung) {
    let ng = xuong_dong_do::kieu::nguong_cho("ngoi");
    for cao in [0.45, 0.40] {
        for tran in [180.0, 90.0, 60.0, 45.0] {
            let ra = ngoi(k, &ThamSo::moi(30.0).dat("cao_ghe", cao).dat("tay_truoc_toi_da", tran)).unwrap();
            let nx = (ra.moc[0].1 * 30.0).round() as usize;
            let (_, de) = do_than_trong_tam(k, &ra, Some(nx));
            let (kq, dat) = xuong_dong_do::kieu::do_tat_ca(k, &ra, &ng);
            let ld = xuong_dong_do::bao_cao::ly_do_truot(&kq, &ng);
            let tay = ra.cd.meta.get("tay_truoc_max_do").cloned().unwrap_or("0".into());
            let mut s = format!("  {ten} ghế {cao} trần {tran:.0}°: tay {tay}°, dư {:.1} mm {}/{} khung", de.vuot_z_max_mm, de.so_khung_ngoai_z, de.so_khung_xet);
            let (got, mui) = (0..2).fold((f64::MAX, f64::MIN), |m, b| {
                let d = diem_de(k, if b == 0 { Ben::Trai } else { Ben::Phai }).unwrap();
                [Some(d.got), Some(d.de), d.dau_ngon].into_iter().flatten().fold(m, |m, x| (m.0.min(x.vi_tri.z), m.1.max(x.vi_tri.z)))
            });
            if let Some(g) = (0..nx).find(|&g| {
                let z = xuong_dong_do::trong_tam::trong_tam_the_gioi(k, &xuong_dong::xoay_tg::the_gioi_d(k, &ra.cd, g)).z;
                z < got || z > mui
            }) {
                s += &format!(", từ khung {g}: hông cách ghế {:.1} cm, {:.0} ms trước chạm", (day_chau(k, &ra.cd, g).unwrap().y - cao) * 100.0, (nx - g) as f64 / 30.0 * 1000.0);
            }
            println!("{s} | {} {}", if dat { "PASS" } else { "FAIL" }, ld.join(","));
        }
    }
}

fn main() {
    for (ten, ha, md) in [("thật45", 45.0, false), ("thật0", 0.0, false), ("macdinh45", 45.0, true)] {
        tran_tay(ten, &khung_that(ha, md));
    }
}
