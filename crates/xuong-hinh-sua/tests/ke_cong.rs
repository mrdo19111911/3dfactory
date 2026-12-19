//! Cổng của nguồn hình sửa "kẽ" (`xuong_hinh_sua::ke`, DA-5.2 đợt 14). Nền = Antonia + xương phụ mặc định
//! (`them_mac_dinh`) + `CauHinhNgon::GOC_GON`, LBS, cổng mặc định (k = 6, nền N v6), không đổi ngưỡng/cổng/tư thế.
//! TẮT (= LBS) và BẬT (`CauHinhKe::default()` hoặc `KE_CH="tau,goc_day,truot0,truot1[,giu0,giu1]"`) trong CÙNG lần chạy:
//! 1. P/67, nắm /30, N/67, lệch T/P, |V thân − 1|; ô đạt→trượt P, N; (ô, chỉ số) tệ > 5 %; 4 ô gốc trỏ/giữa đủ chỉ số.
//! 2. Tư thế nắm tay CŨ (`voi_nam_tay_cu`): như 1.
//! 3. Ngoài mẫu (`ke_cong/mau.rs`): nắm 0,33 / 0,67, chỉ cái, chỉ 4 ngón — 30 ô mỗi dáng.
//! Mỗi số chốt một dòng `DO`. Chạy: `cargo test -p xuong-hinh-sua --release --test ke_cong -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;
#[path = "ke_cong/mau.rs"]
mod mau;
#[path = "ke_cong/so.rs"]
mod so;

use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_hinh_sua::ke::{boc, CauHinhKe};
use xuong_hinh_sua::kieu::*;

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

fn cau_hinh() -> CauHinhKe {
    let Ok(s) = std::env::var("KE_CH") else { return CauHinhKe::default() };
    let f: Vec<f64> = s.split(',').map(|x| x.trim().parse().expect("số")).collect();
    let giu_hai = [f.get(4).copied().unwrap_or(0.0), f.get(5).copied().unwrap_or(0.0)];
    CauHinhKe { tau: f[0] as f32, goc_day: f[1], truot: [f[2], f[3]], giu_hai, ..Default::default() }
}

/// [P, N] của TẮT và BẬT.
fn cong(nv: &NhanVat, ch: CauHinhKe) -> [[KetQuaCong; 2]; 2] {
    let phu = xuong_phu::chuoi::mac_dinh();
    let cc = CauHinhCong::default();
    let tao_bat = |nvk: &NhanVat| boc(lbs(nvk), Some(ch), nvk);
    let tat = [chay_cong_k(nv, &lbs, &phu, CapCong::P, &cc), chay_cong_k(nv, &lbs, &phu, CapCong::N, &cc)];
    let bat = [chay_cong_k(nv, &tao_bat, &phu, CapCong::P, &cc), chay_cong_k(nv, &tao_bat, &phu, CapCong::N, &cc)];
    [tat, bat]
}

/// In tóm tắt + so; trả (đạt→trượt P + N, số (ô, chỉ số) tệ > 5 % ở P).
fn bao(nhan: &str, [tat, bat]: &[[KetQuaCong; 2]; 2]) -> (usize, usize) {
    for (ten, [p, n]) in [("TẮT", tat), ("BẬT", bat)] {
        println!("[{nhan} {ten}] P {}/67 · nắm {}/30 · N {}/67 · lệch T/P {:.3} mm · |V thân−1| {:.5} · chung P {:?} N {:?}",
                 so::dat(p, None), so::dat(p, Some("nam_tay")), so::dat(n, None), p.lech_trai_phai_mm, p.the_tich_than,
                 p.chung.truot, n.chung.truot);
        println!("DO {nhan}_{ten}_P={} nam={} N={} lech_tp={:.4} v_than={:.5}", so::dat(p, None), so::dat(p, Some("nam_tay")),
                 so::dat(n, None), p.lech_trai_phai_mm, p.the_tich_than);
    }
    for o in tat[0].o.iter().zip(&bat[0].o).filter(|(a, _)| a.tu_the == "nam_tay" && (a.vung.contains("index.01") || a.vung.contains("middle.01"))) {
        println!("  {} tắt {} {:?}\n  {:>14} bật {} {:?}", o.0.vung, so::dong(&o.0.chi_so), o.0.truot, "", so::dong(&o.1.chi_so), o.1.truot);
    }
    let mut mat_tong = 0;
    let mut te_p = 0;
    for (c, cap) in ["P", "N"].iter().enumerate() {
        let (mat, duoc, te) = so::so(&tat[c], &bat[c]);
        println!("--- {nhan} cổng {cap}: đạt→trượt {} {:?}, trượt→đạt {duoc}, (ô, chỉ số) tệ > 5 %: {}", mat.len(), mat, te.len());
        println!("DO {nhan}_{cap}_dat_truot={} te5={}", mat.len(), te.len());
        te.iter().for_each(|s| println!("    {s}"));
        mat_tong += mat.len();
        if c == 0 {
            te_p = te.len();
        }
    }
    (mat_tong, te_p)
}

#[test]
#[ignore = "nặng (vài phút): --release -- --ignored --nocapture --test-threads=1"]
fn ke_cong() {
    let nv0 = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv0).expect("phụ mặc định");
    let nv = xuong_phu::ngon::them_vao(&nvp, &xuong_phu::ngon::CauHinhNgon::GOC_GON).expect("GOC_GON");
    let ch = cau_hinh();
    println!("cấu hình {ch:?}");
    let t0 = std::time::Instant::now();
    let moi = cong(&nv, ch);
    let (mat_moi, te_moi) = bao("moi", &moi);
    let cu = xuong_do_da::tu_the_chuan::voi_nam_tay_cu(|| cong(&nv, ch));
    let (mat_cu, te_cu) = bao("cu", &cu);
    // ngoài mẫu: trên nhân vật đã cắt k như cổng
    let nvk = cat_nhan_vat(&nv, CauHinhCong::default().k);
    let t_nam = xuong_do_da::tu_the_chuan::bo_ten(&nvk, &["nam_tay"], Default::default()).unwrap().remove(0);
    let (tat, bat) = (lbs(&nvk), boc(lbs(&nvk), Some(ch), &nvk));
    let mut te_ngoai = 0;
    for k in mau::ngoai_mau(&nvk, &t_nam, tat.as_ref(), bat.as_ref()) {
        println!("[ngoài mẫu {}] đạt {} → {} /{} · đạt→trượt {:?} · (ô, chỉ số) tệ > 5 %: {}", k.ten, k.dat_tat, k.dat_bat, k.so_o, k.mat, k.te.len());
        println!("DO ngoai_{}_dat={}->{} te5={}", k.ten.replace(' ', "_"), k.dat_tat, k.dat_bat, k.te.len());
        k.te.iter().for_each(|s| println!("    {s}"));
        te_ngoai += k.te.len();
    }
    println!("DO tong dat_truot_moi={mat_moi} dat_truot_cu={mat_cu} te5_P_moi={te_moi} te5_P_cu={te_cu} te5_ngoai={te_ngoai}");
    println!("DO giay={:.1}", t0.elapsed().as_secs_f64());
    // TẮT của nguồn = LBS từng bit ⇒ không có gì để khẳng định ở đây; tiêu chí nhận in ra ở dòng DO (xem SO_SANH_HINH_SUA.md mục 9).
    assert_eq!(moi[0][0].o.len(), 67);
}
