//! Kiểm độc lập đợt 13 (khuỷu #18): bảng 67 ô P/N, độ nhạy, lồi tuyệt đối, tắt trùng bit trên Antonia, ghép #16, hai dáng cực trị.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_khuyu18 -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs, nap_nv};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::ban_le_tinh::PHI_BANG_DO;
use xuong_phu::cau_hinh::{them_theo, CauHinhPhu};
use xuong_phu::cau_hinh_16::{them_theo_16, DE_XUAT_16};
use xuong_phu::cau_hinh_18::{phan_cao, them_theo_18, CauHinhPhu18, DE_XUAT_18};
use xuong_phu::kieu::GhiPhu;

type Cs = (&'static str, fn(&ChiSo) -> f64, bool); // tên, lấy, true = lớn là tệ

const CHI_SO: [Cs; 10] = [
    ("V", |c| c.v_v0 as f64, false), ("r", |c| c.r_r0 as f64, false), ("lat", |c| c.lat as f64, true),
    ("xuyen", |c| c.xuyen_them as f64, true), ("nep", |c| c.nep_moi as f64, true), ("gian2", |c| c.gian2 as f64, true),
    ("bep", |c| c.bep05 as f64, true), ("cmax", |c| c.canh_max as f64, true), ("cmin", |c| c.canh_min as f64, false),
    ("loi", |c| c.loi_mm as f64, true),
];

fn chay(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong::default())
}
fn so_dat(k: &KetQuaCong) -> usize {
    k.o.iter().filter(|o| o.truot.is_empty()).count()
}
fn tim<'a>(k: &'a KetQuaCong, t: &str, v: &str) -> &'a KetQuaTuThe {
    k.o.iter().find(|o| o.tu_the == t && o.vung == v).unwrap()
}
fn bien_the(g: &NhanVat) -> Vec<(&'static str, NhanVat)> {
    vec![
        ("#14", them_theo(g, &CauHinhPhu::default()).unwrap()),
        ("#18", them_theo_18(g, &DE_XUAT_18).unwrap()),
        ("#18+#16", them_theo_18(g, &CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 }).unwrap()),
    ]
}
fn lon_nhat_lom(k: &KetQuaCong) -> Vec<String> {
    k.o.iter().filter(|o| !o.truot.is_empty()).map(|o| format!("{}/{}", o.tu_the, o.vung)).collect()
}

/// So hai kết quả cùng cổng: ô đổi trạng thái; (ô, chỉ số) tệ hơn nền > 5 %.
fn so(ten: &str, nen: &KetQuaCong, k: &KetQuaCong) {
    for (a, b) in nen.o.iter().zip(&k.o) {
        assert_eq!((&a.tu_the, &a.vung), (&b.tu_the, &b.vung));
        let (da, db) = (a.truot.is_empty(), b.truot.is_empty());
        if da != db {
            println!("  [{ten}] ĐỔI {}/{}: {} -> {}  (trượt {:?} -> {:?})", a.tu_the, a.vung, if da { "đạt" } else { "trượt" },
                     if db { "đạt" } else { "trượt" }, a.truot, b.truot);
        }
        for (n, f, lon) in CHI_SO {
            let (x, y) = (f(&a.chi_so), f(&b.chi_so));
            let te = if lon { (y - x) / x.abs().max(1.0) } else { (x - y) / x.abs().max(1e-9) };
            if te > 0.05 && (x - y).abs() > 1e-6 {
                println!("  [{ten}] TỆ>5% {}/{} {n}: {x:.3} -> {y:.3}  ({})", a.tu_the, a.vung, if db { "đạt" } else { "trượt" });
            }
        }
    }
}

#[test]
#[ignore = "nặng"]
fn kiem_bang_p_va_loi() {
    let g = antonia();
    let bt = bien_the(&g);
    let kq: Vec<KetQuaCong> = bt.iter().map(|(_, nv)| chay(nv, CapCong::P)).collect();
    for ((t, _), k) in bt.iter().zip(&kq) {
        println!("== P {t}: {}/{}  trượt chung {:?}", so_dat(k), k.o.len(), k.chung.truot);
    }
    so("#18", &kq[0], &kq[1]);
    so("#18+#16", &kq[0], &kq[2]);
    let (mut dat14, mut tru18) = (0, 0);
    for (a, b) in kq[0].o.iter().zip(&kq[2].o) {
        dat14 += a.truot.is_empty() as usize;
        tru18 += (a.truot.is_empty() && !b.truot.is_empty()) as usize;
    }
    println!("== #14 đạt {dat14}; ô đạt #14 bị trượt ở #18+#16: {tru18}");
    println!("== LỒI tuyệt đối (mm) #14 / #18 / #18+#16 (trần điều phối: khuỷu/gối <= 7, vai_90 <= 4)");
    for (i, o) in kq[2].o.iter().enumerate() {
        let tran = if o.tu_the.starts_with("khuyu_") || o.tu_the.starts_with("goi_") || o.tu_the == "ngoi_xom" { 7.0 }
        else if o.tu_the == "vai_90" { 4.0 } else { continue };
        let l = o.chi_so.loi_mm as f64;
        println!("  {:10} {:10} {:.2} / {:.2} / {:.2} {}", o.tu_the, o.vung, kq[0].o[i].chi_so.loi_mm, kq[1].o[i].chi_so.loi_mm, l,
                 if l > tran { "<<< VƯỢT" } else { "" });
    }
}

#[test]
#[ignore = "nặng"]
fn kiem_muc_n() {
    let g = antonia();
    let bt = bien_the(&g);
    let kq: Vec<KetQuaCong> = bt.iter().map(|(_, nv)| chay(nv, CapCong::N)).collect();
    for ((t, _), k) in bt.iter().zip(&kq) {
        println!("== N {t}: {}/{} chung {:?}", so_dat(k), k.o.len(), k.chung.truot);
        println!("   trượt: {:?}", lon_nhat_lom(k));
    }
    for (j, ten) in [(1, "#18"), (2, "#18+#16")] {
        for (a, b) in kq[0].o.iter().zip(&kq[j].o) {
            if a.truot.is_empty() && !b.truot.is_empty() {
                let c = &b.chi_so;
                println!("  [{ten}] MỚI TRƯỢT {}/{} {:?}: V {:.3} gian2 {} (<= {:?}) cmax {:.2} (<= {:?}) loi {:.2} (<= {:?}) lat {} xuyen {} nep {} bep {}",
                         b.tu_the, b.vung, b.truot, c.v_v0, c.gian2, b.nguong.gian2_max, c.canh_max, b.nguong.canh_max_max,
                         c.loi_mm, b.nguong.loi_max_mm, c.lat, c.xuyen_them, c.nep_moi, c.bep05);
            }
        }
    }
    so("N #18", &kq[0], &kq[1]);
}

/// Độ nhạy: he_khe × trần cao → P, N, 4 ô khuỷu P; và hàng nào được trần cao ở mỗi bản lề.
#[test]
#[ignore = "nặng"]
fn kiem_do_nhay() {
    let g = antonia();
    let nen = them_theo(&g, &CauHinhPhu::default()).unwrap();
    for gh in GhiPhu::doc_tu(&nen).unwrap().iter().filter(|x| x.loai == "ban_le") {
        let h_r = gh.rong as f64 / gh.ban_kinh as f64;
        let hang: Vec<String> = PHI_BANG_DO.iter().map(|&d| format!("{d}:{:.2}", phan_cao(d as f64, h_r, 1.0))).collect();
        println!("BL {:12} r {:.4} rong {:.4} h/r {:.2} | {}", gh.duoi.as_deref().unwrap_or("?"), gh.ban_kinh, gh.rong, h_r, hang.join(" "));
    }
    let hes: Vec<f64> = std::env::var("KIEM_HE").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![0.5, 0.7, 1.0, 1.3, 1.5]);
    for he in hes {
        for tc in [0.2, 0.25, 0.3] {
            let nv = them_theo_18(&g, &CauHinhPhu18 { k_tran_cao: tc, he_khe: he, ..DE_XUAT_18 }).unwrap();
            let (p, n) = (chay(&nv, CapCong::P), chay(&nv, CapCong::N));
            let kh: Vec<String> = p.o.iter().filter(|o| o.tu_the == "khuyu_120" || o.tu_the == "khuyu_140")
                .map(|o| format!("{:.3}{}", o.chi_so.v_v0, if o.truot.is_empty() { "ok" } else { "X" })).collect();
            let sx = p.o.iter().filter(|o| o.tu_the == "ngoi_xom" && o.vung.starts_with("shin"))
                .map(|o| o.chi_so.xuyen_them.to_string()).collect::<Vec<_>>().join("/");
            println!("he_khe {he} tran {tc}: P {} N {} | khuyu120/140 V {} | cang xuyen {sx} | N trượt {:?}", so_dat(&p), so_dat(&n), kh.join(" "), lon_nhat_lom(&n));
        }
    }
}

/// Tắt trùng bit trên Antonia thật; cờ #16 riêng = them_theo_16; bật cả hai khớp cầu như #16, bản lề như #18.
#[test]
fn kiem_tat_va_ghep_antonia() {
    let g = antonia();
    let a = them_theo(&g, &CauHinhPhu::default()).unwrap();
    assert_eq!(them_theo_18(&g, &CauHinhPhu18::default()).unwrap(), a, "tắt != them_theo trên Antonia");
    let chi16 = CauHinhPhu18 { k_doan_chi: true, ..CauHinhPhu18::default() };
    let c16 = them_theo_16(&g, &DE_XUAT_16).unwrap();
    assert_eq!(them_theo_18(&g, &chi16).unwrap(), c16, "cờ #16 != them_theo_16 trên Antonia");
    let ca = them_theo_18(&g, &CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 }).unwrap();
    let c18 = them_theo_18(&g, &DE_XUAT_18).unwrap();
    let (g2, g16, g18) = (GhiPhu::doc_tu(&ca).unwrap(), GhiPhu::doc_tu(&c16).unwrap(), GhiPhu::doc_tu(&c18).unwrap());
    for ((x, p), q) in g2.iter().zip(&g16).zip(&g18) {
        assert_eq!(x, if x.loai == "ban_le" { q } else { p });
    }
    // #18 khác #14 ở bao nhiêu ô bảng bản lề (không có ghi khác)
    let ga = GhiPhu::doc_tu(&a).unwrap();
    let doi = ga.iter().zip(&g18).filter(|(x, y)| x != y).count();
    println!("ghi bản lề đổi so #14: {doi}/{}", ga.iter().filter(|x| x.loai == "ban_le").count());
}

/// Hai dáng cực trị (golden NGUON): P và N của #14 / #18 / #18+#16.
#[test]
#[ignore = "nặng"]
fn kiem_hai_dang() {
    for (ca, ten) in [("dang_cuc_tri_1", "cuc_tri_1"), ("dang_cuc_tri_2", "cuc_tri_2")] {
        let Some(g) = nap_nv(ca, ten).ok().flatten() else { println!("thiếu {ca}"); continue };
        let bt = bien_the(&g);
        for cap in [CapCong::P, CapCong::N] {
            let kq: Vec<KetQuaCong> = bt.iter().map(|(_, nv)| chay(nv, cap)).collect();
            let s: Vec<String> = bt.iter().zip(&kq).map(|((t, _), k)| format!("{t} {}/{}", so_dat(k), k.o.len())).collect();
            println!("== {ten} {cap:?}: {}", s.join(" | "));
            so(&format!("{ten} {cap:?} #18"), &kq[0], &kq[1]);
            for (a, b) in kq[0].o.iter().zip(&kq[1].o) {
                if a.truot.is_empty() && !b.truot.is_empty() {
                    println!("  MỚI TRƯỢT {}/{} {:?}", b.tu_the, b.vung, b.truot);
                }
            }
            for o in kq[1].o.iter().filter(|o| o.tu_the == "khuyu_120" || o.tu_the == "khuyu_140") {
                let o14 = tim(&kq[0], &o.tu_the, &o.vung);
                println!("  khuyu {}/{} V {:.3} -> {:.3} loi {:.2} -> {:.2} {}", o.tu_the, o.vung, o14.chi_so.v_v0, o.chi_so.v_v0,
                         o14.chi_so.loi_mm, o.chi_so.loi_mm, if o.truot.is_empty() { "đạt" } else { "trượt" });
            }
        }
    }
}
