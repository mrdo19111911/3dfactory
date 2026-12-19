//! DA-2.9 (người kiểm độc lập, chỉ ĐO): ô N đạt /67 của #14 trên Antonia — đúng thứ `tim_he_so::do_antonia_ba_dang` đo —
//! trong lưới điều kiện nền × tư thế × thước. Ngưỡng N tính như `tong_hop` (`nguong_o_voi(nền, ..)` + `nhan_mm`).
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_da_2_9_doc_lap -- --nocapture --test-threads=1`

mod chung_cong;
#[allow(dead_code)]
#[path = "ba_dang/dang.rs"]
mod dang;

use chung_cong::lbs;
use dang::{nap, MAC_DINH};
use xuong_do_da::cong::ban_kinh_vung::ti_le_co;
use xuong_do_da::cong::tam_cha::voi_thuoc_cu;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tim_he_so::do_cau_hinh;
use xuong_do_da::tu_the_chuan::{voi_nam_tay_cu, voi_tu_the_cu, voi_vai_150_cu};
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::{noi_theo, them_sau_xoan, them_xoan, CauHinhPhu};

fn chay(nvp: &NhanVat, nen: BoNen, cu_tt: bool, cu_thuoc: bool, cap: CapCong) -> KetQuaCong {
    let cc = CauHinhCong { nen, ..CauHinhCong::default() };
    let f = || chay_cong_k(nvp, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &cc);
    match (cu_tt, cu_thuoc) {
        (false, false) => f(),
        (true, false) => voi_tu_the_cu(f),
        (false, true) => voi_thuoc_cu(f),
        (true, true) => voi_tu_the_cu(|| voi_thuoc_cu(f)),
    }
}

fn dem(nvp: &NhanVat, kq: &KetQuaCong, ng: BoNen) -> (usize, Vec<String>) {
    let vrm = |t: &str| nvp.khung.vi_tri(t).and_then(|i| nvp.khung.vrm_cua(i)).map(|x| x.ten()).unwrap_or("");
    let s = ti_le_co(&nvp.dinh);
    let mut dat = 0;
    let mut truot = Vec::new();
    for o in &kq.o {
        let t = kiem(&o.chi_so, &nhan_mm(&nguong_o_voi(ng, &o.tu_the, vrm(&o.vung), CapCong::N), s));
        if t.is_empty() { dat += 1 } else { truot.push(format!("{}/{}: {}", o.tu_the, vrm(&o.vung), t.join(","))) }
    }
    (dat, truot)
}

#[test]
fn doc_lap_da_2_9() {
    let ch = CauHinhPhu::default();
    let nv = nap(&MAC_DINH).unwrap();
    // (0) hàm thật của bộ dò
    let ra = do_cau_hinh(&nv, &[ch], &lbs, 1);
    println!("KIEM do_cau_hinh(#14).o_n_dat = {}", ra[0].kq.as_ref().unwrap().o_n_dat);
    let nvp = noi_theo(&them_sau_xoan(&them_xoan(&nv).unwrap(), &ch).unwrap(), &ch).unwrap();
    for (nen, cu_tt, cu_th) in [
        (BoNen::V6, false, false), (BoNen::V5, false, false), (BoNen::V5, true, true), (BoNen::V6, true, true),
        (BoNen::V5, true, false), (BoNen::V5, false, true), (BoNen::V6, true, false), (BoNen::V6, false, true),
    ] {
        let kq = chay(&nvp, nen, cu_tt, cu_th, CapCong::P);
        for ng in [nen, BoNen::V6] {
            if ng == BoNen::V6 && nen == BoNen::V6 { continue }
            let (d, t) = dem(&nvp, &kq, ng);
            println!("KIEM chay={nen:?} tt_cu={cu_tt} thuoc_cu={cu_th} nguong={ng:?}: {d}/{}", kq.o.len());
            if nen == BoNen::V6 && !cu_tt && !cu_th { for x in &t { println!("KIEM   truot: {x}") } }
        }
        if nen == BoNen::V6 {
            let (d, t) = dem(&nvp, &kq, BoNen::V6);
            println!("KIEM chay=V6 tt_cu={cu_tt} thuoc_cu={cu_th} nguong=V6: {d}/{}", kq.o.len());
            if !cu_tt && !cu_th { for x in &t { println!("KIEM   truot: {x}") } }
        }
    }
    // tách tư thế cũ: chỉ nắm tay / chỉ vai 150° (nền V5, ngưỡng V5, thước mới)
    let cc = CauHinhCong { nen: BoNen::V5, ..CauHinhCong::default() };
    let f = || chay_cong_k(&nvp, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &cc);
    let (d, t) = dem(&nvp, &voi_nam_tay_cu(f), BoNen::V5);
    println!("KIEM V5 chi nam_tay cu: {d}/67 {t:?}");
    let (d, t) = dem(&nvp, &voi_vai_150_cu(f), BoNen::V5);
    println!("KIEM V5 chi vai_150 cu: {d}/67 {t:?}");
    let (d, t) = dem(&nvp, &f(), BoNen::V5);
    println!("KIEM V5 moi/moi truot: {t:?} ({d})");
    // điều kiện chot_da.rs:133 (cổng cấp N, kq.o.truot rỗng) trên cùng nvp của bộ dò
    let kn = chay(&nvp, BoNen::V5, true, true, CapCong::N);
    println!("KIEM cap N, V5, cu+cu: o.truot rong = {}/{}", kn.o.iter().filter(|o| o.truot.is_empty()).count(), kn.o.len());
}
