//! DA đợt 14 — CHẨN ĐOÁN gốc ngón khi nắm tay từ MỐC (`ke_hoach/bao_cao/da_nguong_moc.md`), chỉ đo:
//! - 12 ô (8 gốc 4 ngón + thumb.01/.02) từng chỉ số cho B_LBS / B_DQS (da gốc rig, cùng trọng số, khác phép trộn), APP
//!   (không ngón), APP_E (`GOC_GON`), KHUYEN_DUNG (không khớp gốc) — mỗi cái LBS và DQS, A18 (LBS/DQS), ứng viên `goc4`;
//! - hồ sơ trọng số gốc ngón dọc đốt 1 (bàn / phần quay φ / chuỗi kề), vị trí đỉnh lồi max, kẽ cái–trỏ của A18;
//! - 12 ô ở "chỉ 4 ngón" và gập riêng từng ngón.
//! Cần `MOC_THU_MUC` (npz mốc: `da/moc_a18.npz`). Thước + ngưỡng P của cổng, LBS/DQS của `xuong-da`, k = 6.
//! Chạy: `MOC_THU_MUC=… cargo test -p xuong-do-da --release --test goc_ngon_cd -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "goc_ngon_cd/bang.rs"]
mod bang;
#[path = "ngon4_cong/chan.rs"]
mod chan;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[path = "moc_tham_chieu/nap.rs"]
mod nap;
#[path = "nam_tay_cd/pose.rs"]
mod pose;
#[path = "ngon4_cong/thu.rs"]
mod thu;
#[path = "goc_ngon_cd/ts.rs"]
mod ts;
#[path = "goc_ngon_cd/uv.rs"]
mod uv;

use ctx::Ca;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{self, goc4, CauHinhNgon};

fn dqs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs);
    g.chuan_bi(nv);
    g
}

/// Ca của `nv`; `dqs` = gắn DQS thay LBS; `phu` = false → không tính xương phụ (mốc B/A18 không có).
fn ca_voi(nv: &NhanVat, dung_dqs: bool, phu: bool) -> Ca {
    let mut c = uv::ca(nv);
    if dung_dqs {
        c.gan = dqs(&c.nv);
    }
    if !phu {
        c.phu = Vec::new();
    }
    c
}

/// Góc nghỉ đốt 1 cái–trỏ, khoảng hai đầu, góc tư thế chuỗi cái (độ) — so kẽ cái–trỏ Antonia với A18.
fn ke_cai(ma: &str, ca: &Ca) {
    let kh = &ca.nv.khung;
    for s in 0..2 {
        let (c, t) = (ca.dai[s][1][0], ca.dai[s][2][0]);
        let g = kh.xuong[c].nghi.y_axis.truncate().angle_between(kh.xuong[t].nghi.y_axis.truncate()).to_degrees();
        let ban = kh.xuong[ca.dai[s][0][0]].dai;
        let goc: Vec<String> = ca.tt_nam.ghi.iter().filter(|x| ca.chuoi[x.xuong] == 1 && ca.ben[x.xuong] == s as u8)
            .map(|x| format!("{} {:.1}°", kh.xuong[x.xuong].ten, (x.goc as f64).to_degrees())).collect();
        println!("  KE {ma} {}: góc nghỉ cái1–trỏ1 {g:.1}° · |đầu cái1 − đầu trỏ1| {:.1} mm (bàn {:.1} mm) · tư thế cái: {}",
                 ctx::TAY[s], kh.dau(c).distance(kh.dau(t)) * 1e3, ban * 1e3, goc.join(", "));
    }
}

#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn goc_ngon_cd() {
    let goc = chung_cong::antonia();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let app_e = ngon::them_vao(&app, &CauHinhNgon::GOC_GON).unwrap();
    let kd = ngon::them_vao(&app, &CauHinhNgon::KHUYEN_DUNG).unwrap();
    let a18 = nap::nhan_vat("moc_a18");
    let mut ds: Vec<(String, Ca)> = vec![
        ("B_LBS".into(), ca_voi(&goc, false, false)), ("B_DQS".into(), ca_voi(&goc, true, false)),
        ("APP".into(), ca_voi(&app, false, true)), ("APP_DQS".into(), ca_voi(&app, true, true)),
        ("APP_E".into(), ca_voi(&app_e, false, true)), ("APP_E_DQS".into(), ca_voi(&app_e, true, true)),
        ("KD".into(), ca_voi(&kd, false, true)), ("KD_DQS".into(), ca_voi(&kd, true, true)),
        ("A18".into(), ca_voi(&a18, false, false)), ("A18_DQS".into(), ca_voi(&a18, true, false)),
    ];
    for (ma, ch) in uv::ds() {
        ds.push((format!("G4:{ma}"), ca_voi(&goc4::them_vao(&app, &ch).unwrap(), false, true)));
    }
    let dong: Vec<bang::Dong> = ds.iter().map(|(ma, ca)| bang::do_dong(ma, ca, &ca.dang(&ca.tt_nam))).collect();
    bang::in_bang("nắm tay (tư thế cổng)", &dong);
    println!("\n### Hồ sơ trọng số gốc ngón (tay trái)");
    for (ma, ca) in ds.iter().filter(|(m, _)| ["B_LBS", "APP_E", "KD", "A18", "G4:DE_XUAT_GOC"].contains(&m.as_str())) {
        ts::ho_so(ma, ca);
    }
    println!("\n### Đỉnh lồi max 8 ô gốc + kẽ cái–trỏ");
    for (ma, ca) in ds.iter().filter(|(m, _)| ["B_LBS", "B_DQS", "APP_E", "A18", "G4:DE_XUAT_GOC"].contains(&m.as_str())) {
        println!("[{ma}]");
        thu::chi_tiet_goc(ca, &ca.dang(&ca.tt_nam));
        ke_cai(ma, ca);
    }
    if std::env::var("G4_PHU").is_ok() {
        let chon: Vec<(String, Ca)> = ds.into_iter().filter(|(m, _)| ["B_LBS", "B_DQS", "APP_E", "G4:DE_XUAT_GOC"].contains(&m.as_str())).collect();
        uv::dang_phu(&chon);
    }
}
