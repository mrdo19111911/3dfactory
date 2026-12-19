//! DA đợt 14 — chẩn đoán thể tích cổ khi ngửa (`co_ngua_40`, ô neck/head). Chỉ đo, không đổi cổng. Mỗi số một dòng `DO`.
//! Mốc: cần `MOC_THU_MUC` (như `moc_tham_chieu`). Chạy:
//! `cargo test -p xuong-do-da --release --test co_ngua_cd -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "co_ngua_cd/ca.rs"]
mod ca;
#[path = "co_ngua_cd/phan_ra.rs"]
mod phan_ra;
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[path = "moc_tham_chieu/nap.rs"]
mod nap;

use ca::{v_cua, Ca};
use chung_cong::{antonia, lbs};
use xuong_kieu::kieu::*;

fn dqs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs);
    g.chuan_bi(nv);
    g
}

/// (mã, ca) của app và các mốc.
fn cac_ca() -> Vec<(&'static str, Ca)> {
    let goc = antonia();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let a18 = nap::nhan_vat("moc_a18");
    let goc_tron = |nvk: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(nvk, true)) };
    let goc_lbs = |nvk: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(nvk, false)) };
    vec![
        ("APP", Ca::moi(&app, &lbs, true)),
        ("APP_DQS", Ca::moi(&app, &dqs, true)),
        ("B_LBS", Ca::moi(&goc, &lbs, false)),
        ("B_DQS", Ca::moi(&goc, &dqs, false)),
        ("B_GOC", Ca::moi(&goc, &goc_tron, false)),
        ("B_GOC_LBS", Ca::moi(&goc, &goc_lbs, false)),
        ("A18", Ca::moi(&a18, &lbs, false)),
        ("A18_DQS", Ca::moi(&a18, &dqs, false)),
    ]
}

/// V neck/head ở 4 tư thế cổ cho app và mọi mốc.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn cd_moc() {
    for (ma, ca) in cac_ca() {
        for tt in ["co_cui_40", "co_ngua_40", "co_xoay_40", "co_nghieng_40"] {
            let kq = ca.do_o(tt, 1.0);
            println!("DO {ma}_{tt}_neck_V={:.4}", v_cua(&kq, "neck"));
            println!("DO {ma}_{tt}_head_V={:.4}", v_cua(&kq, "head"));
        }
    }
}

/// Phân rã ΔV ô neck/head ở co_ngua_40 (trước/sau, xương trội).
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn cd_phan_ra() {
    for (ma, ca) in cac_ca() {
        for vrm in ["neck", "head"] {
            phan_ra::phan_ra(&ca, "co_ngua_40", 1.0, vrm, ma);
        }
    }
}

/// Quét góc ngửa 0–40° (f = 0..1).
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn cd_quet() {
    for (ma, ca) in cac_ca() {
        for i in 0..=8 {
            let f = i as f32 / 8.0;
            let kq = ca.do_o("co_ngua_40", f);
            println!("DO {ma}_quet{:.0}_neck_V={:.4}", f * 40.0, v_cua(&kq, "neck"));
            println!("DO {ma}_quet{:.0}_head_V={:.4}", f * 40.0, v_cua(&kq, "head"));
        }
    }
}

/// Ứng viên `xuong_phu::co_ngua`: bảng cấu hình (CO_CH="bat,so_vong,rong,k_tran;…") × V neck/head ở 4 tư thế cổ.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture --test-threads=1"]
fn cd_ung_vien() {
    use xuong_phu::co_ngua::{them_vao, CauHinhCo, DE_XUAT_CO};
    let app = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let s = std::env::var("CO_CH").unwrap_or("3,3,2,0.1".into());
    for c in s.split(';').filter(|x| !x.trim().is_empty()) {
        let f: Vec<f64> = c.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let ch = CauHinhCo { bat: f[0] as u8, so_vong: f[1] as usize, rong: f[2], k_tran: f[3], ..DE_XUAT_CO };
        let nv = them_vao(&app, &ch).unwrap();
        let ca = Ca::moi(&nv, &lbs, true);
        println!("===== [{c}] {} xương", nv.khung.so_xuong());
        for tt in ["co_cui_40", "co_ngua_40", "co_xoay_40", "co_nghieng_40"] {
            let kq = ca.do_o(tt, 1.0);
            println!("DO ung[{c}]_{tt}_neck_V={:.4}", v_cua(&kq, "neck"));
            println!("DO ung[{c}]_{tt}_head_V={:.4}", v_cua(&kq, "head"));
        }
        phan_ra::phan_ra(&ca, "co_ngua_40", 1.0, "neck", &format!("ung[{c}]"));
    }
}
