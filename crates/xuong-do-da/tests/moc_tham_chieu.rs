//! MỐC THAM CHIẾU cho ngưỡng P da (CHỈ ĐO, không đổi ngưỡng/cổng/tư thế): chạy CÙNG cổng P (17 tư thế chuẩn,
//! 67 ô, `CauHinhCong::default()`, k = 6) trên các bộ da tham chiếu KHÔNG phải của app, cùng lần chạy với app:
//! - APP   : app mặc định (`them_mac_dinh`, LBS) — đối chứng; APP_E: + ngón `GOC_GON` (app tốt nhất không hình sửa).
//! - A14   : (a) đáp án Python #14 — da `phu14_antonia_f32` (`ra.da_phu`, Python sinh) trên cây #14 Rust (cùng tên/cha,
//!           cách tính xương phụ Rust = Python, xem `chot_da.rs`).  AV1: (a) Python vòng 1 (`phu_antonia`, 174 xương).
//! - B_LBS : (b) da gốc rig nguồn gộp 54 xương (= `lbs_antonia`, k nguồn ≤ 6 nên không cắt), LBS — cũng là "Python LBS thuần".
//! - B_DQS : như B_LBS, DQS toàn phần.
//! - B_GOC : (b) rig gốc dựng lại: + 6 xương biến dạng gốc (knee, thigh-lateral/medial) + trộn DQS theo đỉnh của CharMorph.
//! - B_GOC_LBS: như B_GOC nhưng LBS thuần (tách tác dụng xương trợ).
//! Cần `MOC_THU_MUC` (npz của `vang_py/_moc_tham_chieu.py`). Ghi markdown vào `MOC_MD` nếu đặt.
//! Chạy: `cargo test -p xuong-do-da --release --test moc_tham_chieu -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "moc_tham_chieu/bang.rs"]
mod bang;
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[path = "moc_tham_chieu/nap.rs"]
mod nap;

use bang::Dong;
use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, do_mot_o_voi, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{la_tam_theo_cha, nguong_o_voi, BoNen};
use xuong_do_da::nguong::kiem;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

fn cong(nv: &NhanVat, tao: &dyn Fn(&NhanVat) -> Box<dyn GanDa>, phu: &[Box<dyn XuongPhu>]) -> KetQuaCong {
    chay_cong_k(nv, tao, phu, CapCong::P, &CauHinhCong::default())
}

fn dqs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs);
    g.chuan_bi(nv);
    g
}

/// Tư thế NGHỈ (ma trận da = I) đo bằng cùng thước một ô + ngưỡng P của từng tư thế: (ô trượt, |V−1| max, Σ đếm, lồi max).
fn do_nghi(nv: &NhanVat) -> (Vec<String>, f32, u32, f32) {
    let nvk = cat_nhan_vat(nv, CauHinhCong::default().k);
    let bo = bo_17(&nvk).expect("17 tư thế");
    let tt = TuThe { cuc_bo: nghi_cuc_bo(&nvk.khung), hinh: Vec::new() };
    let mut tg = Vec::new();
    the_gioi(&nvk.khung, &tt, &mut tg);
    let mtd = vec![Mat4::IDENTITY; nvk.khung.so_xuong()];
    let (mut truot, mut dv, mut dem, mut loi) = (Vec::new(), 0f32, 0u32, 0f32);
    for t in &bo {
        for v in &t.vung {
            let vrm = nvk.khung.vrm_cua(v.xuong).map(|x| x.ten()).unwrap_or("");
            let vd = chuan_bi_vung(&nvk, v);
            let c = do_mot_o_voi(&nvk, &vd, &mtd, &tg, &nvk.dinh, la_tam_theo_cha(&t.ten, vrm));
            let tr = kiem(&c, &nguong_o_voi(BoNen::V6, &t.ten, vrm, CapCong::P));
            dv = dv.max((c.v_v0 - 1.0).abs());
            dem += c.lat + c.xuyen_them + c.nep_moi + c.gian2 + c.bep05;
            loi = loi.max(c.loi_mm.abs()).max(c.lom_mm.abs());
            if !tr.is_empty() {
                truot.push(format!("{}/{vrm} {tr:?}", t.ten));
            }
        }
    }
    (truot, dv, dem, loi)
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn moc_tham_chieu() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let khong: Vec<Box<dyn XuongPhu>> = Vec::new();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let app_e = xuong_phu::ngon::them_vao(&app, &xuong_phu::ngon::CauHinhNgon::GOC_GON).expect("GOC_GON");
    let nv14 = xuong_phu::cau_hinh::them_theo(&goc, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14).expect("#14");
    let a14 = nap::da_python(&nv14, "phu14_antonia_f32");
    let v1 = xuong_phu::chuoi::them_chuoi(&goc, &phu).expect("V1");
    let av1 = nap::da_python(&v1, "phu_antonia");
    let goc_tron = |nvk: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(nvk, true)) };
    let goc_lbs = |nvk: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(nvk, false)) };
    let mut ds: Vec<Dong> = Vec::new();
    let mut them = |ma: &str, mo_ta: &str, nv: &NhanVat, tao: &dyn Fn(&NhanVat) -> Box<dyn GanDa>, p: &[Box<dyn XuongPhu>]| {
        let t = std::time::Instant::now();
        let kq = cong(nv, tao, p);
        println!("DO {ma} P={}/67 nam_tay={}/30 lech_tp={:.3} ({} xương, {:.0} s)", bang::dat(&kq, None), bang::dat(&kq, Some("nam_tay")),
                 kq.lech_trai_phai_mm, nv.khung.so_xuong(), t.elapsed().as_secs_f64());
        ds.push(Dong { ma: ma.into(), mo_ta: mo_ta.into(), kq, khung: nv.khung.clone() });
    };
    them("APP", "app mặc định (#14+#18+#16, LBS, k=6) — đối chứng", &app, &lbs, &phu);
    them("APP_E", "app + ngón GOC_GON (LBS; app tốt nhất KHÔNG hình sửa)", &app_e, &lbs, &phu);
    them("A14", "(a) da Python #14 (phu14_antonia_f32) trên cây #14", &a14, &lbs, &phu);
    them("AV1", "(a) da Python vòng 1 (phu_antonia, 174 xương)", &av1, &lbs, &phu);
    them("B_LBS", "(b) da gốc rig nguồn gộp 54 xương, LBS (= Python LBS thuần)", &goc, &lbs, &khong);
    them("B_DQS", "(b) da gốc gộp 54 xương, DQS", &goc, &dqs, &khong);
    them("B_GOC", "(b) rig gốc: + knee/thigh-lateral/medial gốc + trộn DQS theo đỉnh CharMorph", &goc, &goc_tron, &khong);
    them("B_GOC_LBS", "(b) rig gốc: + xương trợ gốc, LBS thuần", &goc, &goc_lbs, &khong);
    let a18 = nap::nhan_vat("moc_a18");
    them("C_A18", "(c) A18T: da gốc Rigify gộp 54 xương, LBS (rig A18 dùng LBS)", &a18, &lbs, &khong);
    them("C_A18_DQS", "(c) A18T như trên, DQS (thông tin)", &a18, &dqs, &khong);
    let mut md = String::from("## Kết quả từng dòng (cổng P, cùng lần chạy)\n");
    for d in &ds {
        md += &bang::tom_tat(d);
    }
    md += "\n## Bảng 18 ô × chỉ số có ngưỡng P (`*` = trượt)\n";
    md += &bang::bang_18(&ds);
    md += "\n## Đối chiếu 67 ô (mốc = A14, AV1, B_LBS, B_DQS, B_GOC, B_GOC_LBS, C_A18, C_A18_DQS)\n";
    md += &bang::doi_chieu(&ds, 2);
    md += "\n## Tư thế nghỉ (ma trận da = I), cùng thước + ngưỡng P từng tư thế\n\n";
    for (ma, nv) in [("APP", &app), ("APP_E", &app_e), ("A14", &a14), ("AV1", &av1), ("B (mọi dòng B)", &goc), ("C_A18", &a18)] {
        let (tr, dv, dem, loi) = do_nghi(nv);
        md += &format!("- {ma}: ô trượt ở nghỉ {} {tr:?}; |V−1| max {dv:.2e}; Σ đếm {dem}; |lồi/lõm| max {loi:.3} mm\n", tr.len());
    }
    println!("{md}");
    if let Ok(p) = std::env::var("MOC_MD") {
        std::fs::write(&p, &md).expect("ghi md");
        println!("ĐÃ GHI {p}");
    }
}
