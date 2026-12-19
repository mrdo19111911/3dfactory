//! DA-3.15: cổng + báo cáo. Antonia (golden `da/lbs_antonia`, 54 xương, LBS, tắt xương phụ): gắn da trùng golden,
//! mỗi ô = thước một ô đo lại trên đỉnh golden, mỗi ô = golden Python cùng thước (`nen_antonia_lbs_k0_v4`, thước v4, LBS thuần,
//! k = 0), JSON đọc lại được. Bật xương phụ + nền N: `tests/nen_cong.rs`.
//! Đợt 13: golden Python đo trên `nam_tay`, `vai_150` CŨ → các test so golden chạy trong `voi_tu_the_cu` (cổng mặc định dùng tư thế mới).

mod chung_cong;

use chung_cong::{antonia, lbs, lech_o, nap_nen, vrm_cua_ten};
use std::time::Instant;
use xuong_do_da::cong::tam_cha::voi_thuoc_cu;
use xuong_do_da::bao_cao::{bang_chu, doc_json, json};
use xuong_do_da::cong::{chuan_bi_vung, do_mot_o, gan_tu_the};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::voi_tu_the_cu;
use xuong_do_da::{gia, tu_the_chuan};

#[test]
fn gan_da_trung_golden_17_tu_the() {
    let nv = antonia();
    let g = lbs(&nv);
    let bo = voi_tu_the_cu(|| tu_the_chuan::bo_17(&nv)).unwrap();
    let mut lon = 0f32;
    for t in &bo {
        let (x, _, _) = gan_tu_the(&nv, g.as_ref(), &[], t).unwrap();
        let p = xuong_vang::nap::nap("da", &format!("lbs_antonia_{}", t.ten)).unwrap().expect("thiếu golden tư thế");
        let vang = p.vec3(&format!("ra.dinh.{}", t.ten)).unwrap();
        lon = x.iter().zip(&vang).map(|(a, b)| a.distance(*b)).fold(lon, f32::max);
    }
    println!("gắn da cổng vs golden LBS 17 tư thế: lệch lớn nhất {lon:.2e} m");
    assert!(lon <= 2e-5);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn cong_antonia_lbs_tat_phu() {
    let nv = antonia();
    let g = lbs(&nv);
    let t0 = Instant::now();
    let kq = voi_tu_the_cu(|| voi_thuoc_cu(|| chay_cong(&nv, g.as_ref(), &[], CapCong::N)));
    let giay = t0.elapsed().as_secs_f64();
    let kp = voi_tu_the_cu(|| voi_thuoc_cu(|| chay_cong(&nv, g.as_ref(), &[], CapCong::P)));
    println!("{}\n(chạy cổng N: {giay:.2} s)\n{}", bang_chu(&kq), bang_chu(&kp));
    // mọi tư thế có mặt, số ô = tổng số vùng, không NaN ở V/r
    let bo = voi_tu_the_cu(|| tu_the_chuan::bo_17(&nv)).unwrap();
    assert_eq!(kq.o.len(), bo.iter().map(|t| t.vung.len()).sum::<usize>());
    assert!(tu_the_chuan::TEN_17.iter().all(|t| kq.o.iter().any(|o| o.tu_the == *t)));
    assert!(kq.o.iter().all(|o| o.chi_so.v_v0.is_finite() && o.chi_so.r_r0.is_finite()));
    // ô = thước một ô đo lại trên đỉnh golden (≤ 1e-4 tương đối, số đếm trùng)
    for t in &bo {
        let p = xuong_vang::nap::nap("da", &format!("lbs_antonia_{}", t.ten)).unwrap().unwrap();
        let x = p.vec3(&format!("ra.dinh.{}", t.ten)).unwrap();
        let (_, tg, m) = gan_tu_the(&nv, g.as_ref(), &[], t).unwrap();
        for v in &t.vung {
            let cs = voi_thuoc_cu(|| do_mot_o(&nv, &chuan_bi_vung(&nv, v), &m, &tg, &x));
            let o = kq.o.iter().find(|o| o.tu_the == t.ten && o.vung == nv.khung.xuong[v.xuong].ten).unwrap();
            let c = &o.chi_so;
            let gan = |a: f32, b: f32| (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-4 * b.abs().max(1.0);
            assert!(gan(c.v_v0, cs.v_v0) && gan(c.r_r0, cs.r_r0) && gan(c.canh_max, cs.canh_max), "{} {}: {c:?} / {cs:?}", t.ten, o.vung);
            // lồi/lõm (mm): golden lệch cổng ≤ 2e-5 m ở đỉnh → so tuyệt đối 1e-3 mm (nhiễu f32 vị trí ~1e-7 m)
            assert!((c.loi_mm - cs.loi_mm).abs() <= 1e-3 && (c.lom_mm - cs.lom_mm).abs() <= 1e-3, "{} {}", t.ten, o.vung);
            assert_eq!((c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05), (cs.lat, cs.xuyen_them, cs.nep_moi, cs.gian2, cs.bep05), "{}", t.ten);
        }
    }
    // từng ô (cả hai bên) = golden Python cùng thước trên LBS thuần (`sinh_da_do_nen.py --phu tat`)
    let (vang, _, _) = nap_nen("nen_antonia_lbs_k0_v4");
    assert_eq!(vang.len(), kq.o.len());
    let lech: Vec<String> = kq
        .o
        .iter()
        .filter_map(|o| {
            let vr = vrm_cua_ten(&nv.khung, &o.vung);
            let g = vang.iter().find(|g| g.tu_the == o.tu_the && g.vung == vr).unwrap_or_else(|| panic!("{} {vr}", o.tu_the));
            let l = lech_o(&o.chi_so, g);
            (!l.is_empty()).then(|| format!("{} {vr}:{l}", o.tu_the))
        })
        .collect();
    println!("LBS thuần: {} ô so golden Python, {} ô lệch", kq.o.len(), lech.len());
    assert!(lech.is_empty(), "{lech:#?}");
    // toàn cục
    assert!(kq.chung.the_tich_than > 0.0 && kq.chung.the_tich_than < 0.15);
    // cắt k toàn cục: N và P đều đo ở k = NEN_K = 6 (LBS 54 xương ≤ 4 xương/đỉnh → không hàng nào bị cắt: w bỏ 0; lệch chỉ do chuẩn hoá lại hàng, < 1e-3 mm)
    for k in [&kq, &kp] {
        assert!(k.chung.cat_k.as_ref().is_some_and(|c| c.k == 6 && c.w_cat_max == 0.0 && c.lech_mm < 1e-3), "{:?}", k.chung.cat_k);
    }
    assert_eq!((kq.lech_trai_phai_mm, kq.the_tich_than), (kq.chung.lech_trai_phai_mm, kq.chung.the_tich_than));
    assert!(!kp.dat, "LBS tắt phụ không thể đạt cổng P");
    // JSON đọc lại được, trùng từng bit
    assert_eq!(doc_json(&json(&kq)).as_ref(), Some(&kq));
    assert_eq!(doc_json(&json(&kp)).as_ref(), Some(&kp));
    if !cfg!(debug_assertions) {
        assert!(giay <= 10.0, "cổng {giay:.2} s > 10 s");
    }
}

#[test]
fn json_doc_lai_none_nan_va_chuoi_la() {
    let o = KetQuaTuThe {
        tu_the: "khuyu_\"90\"\\\n".into(),
        vung: "lower_arm.L ổ".into(),
        chi_so: ChiSo { v_v0: 0.123456789, r_r0: 1e-7, lat: 3, canh_max: 4.5e30, loi_mm: f32::NAN, ..Default::default() },
        nguong: Nguong { v_min: Some(0.95), lat_max: Some(0), ..Default::default() },
        truot: vec!["v_min".into(), "lat".into()],
    };
    let chung = KetQuaChung {
        lech_trai_phai_mm: 0.04,
        the_tich_than: 0.01,
        cat_k: Some(KetQuaCatK { k: 4, w_cat_max: 0.2, lech_mm: 3.5 }),
        nguong: NguongChung { cat_k: Some(4), ..Default::default() },
        truot: vec!["cat_k_w_max".into()],
    };
    let kq = KetQuaCong { cap: CapCong::P, o: vec![o], lech_trai_phai_mm: 0.04, the_tich_than: 0.01, dat: false, chung };
    let s = json(&kq);
    let mut doc = doc_json(&s).expect("đọc lại");
    assert!(doc.o[0].chi_so.loi_mm.is_nan());
    let mut mong = kq.clone();
    (mong.o[0].chi_so.loi_mm, doc.o[0].chi_so.loi_mm) = (0.0, 0.0);
    assert_eq!(doc, mong);
    assert!(bang_chu(&kq).contains("TRƯỢT"));
    for hong in ["", "{}", "{\"cap\":\"X\"}", &s[..s.len() / 2], &format!("{s}x")] {
        assert!(doc_json(hong).is_none(), "{hong:?}");
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn khung_khong_vrm_hoac_thieu_phu_thi_truot_khong_panic() {
    let tru = gia::nhan_vat_tru(0.05, 0.3, 16);
    let g = lbs(&tru);
    let kq = chay_cong(&tru, g.as_ref(), &[], CapCong::N);
    assert!(!kq.dat && kq.o.is_empty() && kq.chung.truot.iter().any(|s| s.starts_with("tu_the")));
    let nv = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let gp = lbs(&nv);
    let kq = chay_cong(&nv, gp.as_ref(), &phu, CapCong::N);
    assert!(!kq.dat && kq.chung.truot.iter().any(|s| s.starts_with("phu:")), "{:?}", kq.chung.truot);
}

#[test]
#[ignore = "bật xương phụ Rust (xuong-phu đang sửa) — chạy tay: cargo test -p xuong-do-da --test cong -- --ignored --nocapture"]
fn cong_antonia_lbs_bat_phu() {
    let nv = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let nvp = match xuong_phu::cau_hinh::them_mac_dinh(&nv) {
        Ok(x) => x,
        Err(e) => return println!("không thêm được xương phụ: {e}"),
    };
    let g = lbs(&nvp);
    let t0 = Instant::now();
    let kq = chay_cong(&nvp, g.as_ref(), &phu, CapCong::N);
    println!("{} xương; {:.2} s\n{}", nvp.khung.so_xuong(), t0.elapsed().as_secs_f64(), bang_chu(&kq));
    let kp = chay_cong(&nvp, g.as_ref(), &phu, CapCong::P);
    println!("{}", bang_chu(&kp));
}
