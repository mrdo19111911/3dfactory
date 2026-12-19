//! KIỂM ĐỘC LẬP đợt 12 phần C (vai/B): so cổng P giữa các cấu hình, in ô vai (ngưỡng thật, lý do trượt) và ô háng đổi.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_vai -- --nocapture --test-threads=1`
mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_phu::cau_hinh::CauHinhPhu;
use xuong_phu::cau_hinh_16::{them_theo_16, CauHinhPhu16, DE_XUAT_16};
use xuong_phu::kieu::GhiPhu;

fn chay(ch: &CauHinhPhu16) -> (xuong_kieu::kieu::NhanVat, KetQuaCong) {
    let nv = them_theo_16(&antonia(), ch).unwrap();
    let kq = chay_cong_k(&nv, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &CauHinhCong::default());
    (nv, kq)
}

fn dat(o: &KetQuaTuThe) -> bool { o.truot.is_empty() }

#[test]
fn kiem_vai_so_sanh() {
    let tat = CauHinhPhu16::default();
    let b = CauHinhPhu16 { k_doan_chi: true, ..tat };
    let cs = [("tắt", tat), ("B", b), ("DE_XUAT_14", CauHinhPhu16::tat(CauHinhPhu::DE_XUAT_14)), ("DE_XUAT_16", DE_XUAT_16)];
    let kq: Vec<_> = cs.iter().map(|(_, c)| chay(c)).collect();
    for ((t, _), (_, k)) in cs.iter().zip(&kq) {
        println!("TONG {t}: P {}/{} lệch T/P {:.3}", k.o.iter().filter(|o| dat(o)).count(), k.o.len(), k.chung.lech_trai_phai_mm);
    }
    // so tắt → B, và 14 → 16 từng ô
    for (ia, ib) in [(0usize, 1usize), (2, 3)] {
        println!("ĐỔI {} → {}", cs[ia].0, cs[ib].0);
        for (x, y) in kq[ia].1.o.iter().zip(&kq[ib].1.o) {
            let (cx, cy) = (&x.chi_so, &y.chi_so);
            let doi = (cx.v_v0 - cy.v_v0).abs() > 1e-6 || dat(x) != dat(y) || x.truot != y.truot;
            if doi {
                println!("  {:>16}/{:<14} V {:.3}→{:.3} {} → {}   truot {:?} → {:?}", x.tu_the, x.vung, cx.v_v0, cy.v_v0,
                         if dat(x) { "DAT" } else { "TRUOT" }, if dat(y) { "DAT" } else { "TRUOT" }, x.truot, y.truot);
            }
        }
    }
    println!("Ô VAI (tắt): ngưỡng thật + lý do trượt");
    for o in kq[0].1.o.iter().filter(|o| o.tu_the.starts_with("vai_") && o.vung.starts_with("upper_arm")) {
        println!("  {}/{} V {:.3} truot {:?} ngưỡng V [{:?}, {:?}] r_min {:?} lat_max {:?} gian2_max {:?} bep05_max {:?} cmax_max {:?} loi {:?} lom {:?}",
                 o.tu_the, o.vung, o.chi_so.v_v0, o.truot, o.nguong.v_min, o.nguong.v_max, o.nguong.r_min, o.nguong.lat_max, o.nguong.gian2_max, o.nguong.bep05_max,
                 o.nguong.canh_max_max, o.nguong.loi_max_mm, o.nguong.lom_min_mm);
        println!("      chi_so {:?}", o.chi_so);
    }
    println!("Ô VAI (B):");
    for o in kq[1].1.o.iter().filter(|o| o.tu_the.starts_with("vai_") && o.vung.starts_with("upper_arm")) {
        println!("  {}/{} V {:.3} truot {:?}", o.tu_the, o.vung, o.chi_so.v_v0, o.truot);
    }
    println!("Ô HÁNG / mọi ô có 'upper_leg': (tắt → B)");
    for (x, y) in kq[0].1.o.iter().zip(&kq[1].1.o).filter(|(x, _)| x.vung.starts_with("upper_leg")) {
        println!("  {}/{} V {:.4}→{:.4} r {:.3}→{:.3} {}→{} {:?}", x.tu_the, x.vung, x.chi_so.v_v0, y.chi_so.v_v0, x.chi_so.r_r0, y.chi_so.r_r0,
                 if dat(x) { "DAT" } else { "TRUOT" }, if dat(y) { "DAT" } else { "TRUOT" }, y.truot);
    }
    // bảng K khớp cầu: đổi những khớp nào
    let (ga, gb) = (GhiPhu::doc_tu(&kq[0].0).unwrap(), GhiPhu::doc_tu(&kq[1].0).unwrap());
    for (x, y) in ga.iter().zip(&gb).filter(|(x, _)| x.loai == "khop_cau") {
        let d = match (&x.bang_k, &y.bang_k) { (Some(a), Some(b)) => a.k.iter().zip(&b.k).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max), _ => f64::NAN };
        println!("K khop_cau {:?} (tren {:?} duoi {:?} rong {:?}): max|ΔK| {d:.4}", x.ten, x.tren, x.duoi, x.rong);
    }
    println!("TOAN CUC tắt {:?} / B {:?}", kq[0].1.chung.truot, kq[1].1.chung.truot);
}
