//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_de_chan` (DONG-8.1, CHỈ IN SỐ, không đổi cổng).
//! Bảng TRƯỚC/SAU của hai số trọng tâm (trục z, bao lồi 2D; mm, max qua clip + số khung ngoài) khi đế bàn chân là đoạn
//! (bề ngang 0) so với đế thật 4 điểm/chân (`xuong_nguon::de_chan::de_hai_chan`, đổi sang `DeChan` ở đây).
//! Khung thật makima hạ tay 45° và 0°. Cách dựng như `do_dong_that.rs`.

use std::path::{Path, PathBuf};
use xuong_dong_do::ngoai_de::DeChan;
use xuong_dong_do::than_trong_tam::NgoaiDe;
use xuong_dong_do::than_trong_tam::do_than_trong_tam_co_de;
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_kieu::kieu::{BoKhung, TuyChonDung};
use xuong_nguon::de_chan::{de_hai_chan, DeBanChan};
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn mang(b: &DeBanChan) -> [[f64; 3]; 4] {
    [b.got_trong, b.got_ngoai, b.mui_trong, b.mui_ngoai].map(|v| [v.x as f64, v.y as f64, v.z as f64])
}

fn dung(ha_tay_do: f32) -> Result<(BoKhung, DeChan, [f32; 4]), String> {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).map_err(|e| format!("nạp antonia_e: {e}"))?;
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph").join("du_lieu").join("tham_so_makima.json")).map_err(|e| format!("nạp tham số: {e}"))?;
    let kq = tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do, so_xuong_moi_dinh: 0 }).map_err(|e| format!("dựng khung: {e}"))?;
    let d = de_hai_chan(&kq).map_err(|e| format!("đế: {e}"))?;
    let (t, p) = (d.trai.ok_or("thiếu đế trái")?, d.phai.ok_or("thiếu đế phải")?);
    let kich = [t.nua_ngang_got() * 2e3, t.nua_ngang_mui() * 2e3, p.nua_ngang_got() * 2e3, p.nua_ngang_mui() * 2e3];
    Ok((kq.nv.khung, DeChan { trai: mang(&t), phai: mang(&p) }, kich))
}

fn dong(ten: &str, k: &BoKhung, ts: &ThamSo, den_ghe: bool, de: &DeChan, ten_bs: &str) {
    let Some(bs) = danh_sach().into_iter().find(|b| b.ten() == ten_bs) else { return println!("{ten}: không có bộ sinh") };
    let ra = match bs.sinh(k, ts) {
        Ok(r) => r,
        Err(e) => return println!("{ten}: LỖI sinh {e}"),
    };
    let den = if den_ghe { ra.moc.iter().find(|m| m.0 == "cham_ghe").map(|m| (m.1 * ra.cd.fps as f64).round() as usize) } else { None };
    let cu: NgoaiDe = do_than_trong_tam_co_de(k, &ra, den, None).1;
    let moi: NgoaiDe = do_than_trong_tam_co_de(k, &ra, den, Some(de)).1;
    println!("{ten:<22} z {:>7.1} -> {:>7.1} ({:>3} -> {:>3} kh) | 2D {:>7.1} -> {:>7.1} ({:>3} -> {:>3} kh) | xét {}/{}",
             cu.vuot_z_max_mm, moi.vuot_z_max_mm, cu.so_khung_ngoai_z, moi.so_khung_ngoai_z,
             cu.vuot_max_mm, moi.vuot_max_mm, cu.so_khung_ngoai, moi.so_khung_ngoai, cu.so_khung_xet, moi.so_khung_xet);
}

fn main() {
    for ha_tay in [45.0f32, 0.0] {
        let (k, de, kich) = match dung(ha_tay) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("LỖI: {e}");
                std::process::exit(2);
            }
        };
        println!("\n=== makima, hạ tay {ha_tay}° — đế đo được (mm, bề ngang trong–ngoài): trái gót {:.1} mũi {:.1}; phải gót {:.1} mũi {:.1}", kich[0], kich[1], kich[2], kich[3]);
        println!("(mm, max qua clip; \"trước\" = đế đoạn → \"sau\" = đế thật; số khung ngoài trong ngoặc)");
        for bs in danh_sach() {
            dong(bs.ten(), &k, &ThamSo::moi(30.0), false, &de, bs.ten());
        }
        dong("ngoi cao_ghe 0.40", &k, &ThamSo::moi(30.0).dat("cao_ghe", 0.40), false, &de, "ngoi");
        dong("ngoi B (tay<=90, ->ghe)", &k, &ThamSo::moi(30.0).dat("tay_truoc_toi_da", 90.0), true, &de, "ngoi");
    }
}
