//! DA-2.9 (chỉ ĐO, không đổi gì): ô N đạt /67 của cấu hình mặc định #14 trên ba dáng, dưới nền V5 và V6.
//! Cấu hình dựng đúng như `tim_he_so::do_cau_hinh` (xoắn → xương phụ → nối theo cấu hình, cổng P, k = 6).
//! Mỗi nền in hai số: ngưỡng N CÙNG nền với lần chạy cổng, và ngưỡng N mặc định (V6) như `tong_hop`/`o_n_dat` đang dùng.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_da_2_9_nen -- --nocapture --test-threads=1`

mod chung_cong;
#[allow(dead_code)]
#[path = "ba_dang/dang.rs"]
mod dang;

use chung_cong::lbs;
use dang::{nap, CUC_TRI_1, CUC_TRI_2, MAC_DINH};
use xuong_do_da::cong::ban_kinh_vung::ti_le_co;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::CapCong;
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_phu::cau_hinh::{noi_theo, them_sau_xoan, them_xoan, CauHinhPhu};

#[test]
fn do_n_mac_dinh_hai_nen() {
    let ch = CauHinhPhu::default();
    for d in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        let Some(nv) = nap(&d) else { println!("{}: thiếu golden dáng", d.ma); continue };
        let nvp = noi_theo(&them_sau_xoan(&them_xoan(&nv).unwrap(), &ch).unwrap(), &ch).unwrap();
        let vrm = |ten: &str| nvp.khung.vi_tri(ten).and_then(|i| nvp.khung.vrm_cua(i)).map(|x| x.ten()).unwrap_or("");
        let s = ti_le_co(&nvp.dinh);
        for nen in [BoNen::V5, BoNen::V6] {
            let cc = CauHinhCong { nen, ..CauHinhCong::default() };
            let kq = chay_cong_k(&nvp, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &cc);
            for ng_nen in [nen, BoNen::V6] {
                let mut dat = 0;
                let mut truot = Vec::new();
                for o in &kq.o {
                    let t = kiem(&o.chi_so, &nhan_mm(&nguong_o_voi(ng_nen, &o.tu_the, vrm(&o.vung), CapCong::N), s));
                    if t.is_empty() { dat += 1 } else { truot.push(format!("{}/{}: {}", o.tu_the, vrm(&o.vung), t.join(","))) }
                }
                println!("DA29 dáng={} chạy_nền={nen:?} ngưỡng_nền={ng_nen:?}: N {dat}/{}", d.ma, kq.o.len());
                if nen == BoNen::V6 && ng_nen == BoNen::V6 {
                    for x in &truot { println!("DA29   trượt v6: {x}") }
                }
            }
        }
    }
}
