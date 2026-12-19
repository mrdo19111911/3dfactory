//! DA đợt 14 — đo ứng viên cổ ngửa (`xuong_phu::co_ngua`) trên TOÀN cổng (67 ô P + N, nền v6, LBS, k = 6): bảng mặc định
//! (`them_mac_dinh`) → ứng viên cho 8 ô cổ/đầu (4 tư thế cổ × neck/head) từng chỉ số; P /67, N /67 + toàn cục; ô đạt → trượt
//! (phải 0); (ô, chỉ số) tệ hơn > 5 %. Không đổi ngưỡng/cổng/tư thế. Mỗi số một dòng `DO`.
//! Cấu hình thử: biến `CO_CH="bat,so_vong,rong,k_tran;…"` (mặc định: `DE_XUAT_CO`).
//! Chạy: `cargo test -p xuong-do-da --release --test co_ngua_cong -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "ngon_cai_cong/so.rs"]
mod so;

use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_phu::co_ngua::{them_vao, CauHinhCo, DE_XUAT_CO};

const TU_THE_CO: [&str; 4] = ["co_cui_40", "co_ngua_40", "co_xoay_40", "co_nghieng_40"];

fn o_co(kq: &KetQuaCong) -> Vec<&xuong_do_da::kieu::KetQuaTuThe> {
    kq.o.iter().filter(|o| TU_THE_CO.contains(&o.tu_the.as_str())).collect()
}

fn in_o_co(nhan: &str, kq: &KetQuaCong) {
    for o in o_co(kq) {
        let (c, k) = (&o.chi_so, format!("{nhan}_{}_{}", o.tu_the, o.vung));
        println!("DO {k}_V={:.4} r={:.4} lat={} xuyen={} nep={} gian2={} bep05={} canh_max={:.3} loi={:.2} lom={:.2} dat={}",
                 c.v_v0, c.r_r0, c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max, c.loi_mm, c.lom_mm, o.truot.is_empty() as u8);
        if !o.truot.is_empty() {
            println!("   {k} trượt {:?}", o.truot);
        }
    }
}

fn tom(ten: &str, p: &KetQuaCong, n: &KetQuaCong) {
    println!("[{ten}] P {}/{} · N {}/{} · chung P {:?} N {:?} · lệch T/P {:.3}", so::dat(p, None), p.o.len(), so::dat(n, None), n.o.len(),
             p.chung.truot, n.chung.truot, p.lech_trai_phai_mm);
    println!("DO {ten}_P={}", so::dat(p, None));
    println!("DO {ten}_N={}", so::dat(n, None));
    for t in TU_THE_CO {
        println!("DO {ten}_dat_{t}={}", so::dat(&KetQuaCong { o: p.o.iter().filter(|o| o.tu_the == t).cloned().collect(), ..Default::default() }, None));
    }
    in_o_co(&format!("{ten}_P"), p);
}

#[test]
#[ignore = "nặng (vài phút): --release -- --ignored --nocapture --test-threads=1"]
fn cong_67() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    let moc = [so::chay(&nvp, CapCong::P), so::chay(&nvp, CapCong::N)];
    tom("MAC_DINH", &moc[0], &moc[1]);
    let s = std::env::var("CO_CH").unwrap_or_else(|_| format!("{},{},{},{}", DE_XUAT_CO.bat, DE_XUAT_CO.so_vong, DE_XUAT_CO.rong, DE_XUAT_CO.k_tran));
    for c in s.split(';').filter(|x| !x.trim().is_empty()) {
        let f: Vec<f64> = c.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let ch = CauHinhCo { bat: f[0] as u8, so_vong: f[1] as usize, rong: f[2], k_tran: f[3], ..DE_XUAT_CO };
        let nv = them_vao(&nvp, &ch).unwrap();
        let t = std::time::Instant::now();
        let uv = [so::chay(&nv, CapCong::P), so::chay(&nv, CapCong::N)];
        let ten = format!("CO[{c}]");
        tom(&ten, &uv[0], &uv[1]);
        for (i, cap) in ["P", "N"].iter().enumerate() {
            let (mat, duoc, te) = so::so(&moc[i], &uv[i]);
            println!("--- {ten} cổng {cap}: đạt→trượt {mat}, trượt→đạt {duoc}, (ô, chỉ số) tệ > 5 %: {} ({:.0} s)", te.len(), t.elapsed().as_secs_f64());
            println!("DO {ten}_{cap}_dat_truot={mat}");
            println!("DO {ten}_{cap}_duoc={duoc}");
            println!("DO {ten}_{cap}_te5={}", te.len());
            te.iter().for_each(|s| println!("    {s}"));
        }
    }
}
