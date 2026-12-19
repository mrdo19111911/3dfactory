//! Đợt 13 lượt 3: thước lồi/lõm "tâm theo cha" (`src/cong/tam_cha.rs`) — PHẠM VI CHỈ hai ô `vai_150` (thuộc tính ô
//! `nen_o::O_TAM_THEO_CHA`; điều phối rút phạm vi).
//! - `o_ngoai_pham_vi_trung_bit`: cổng (mặc định mới, P, LBS, k = 6): 65 ô ngoài phạm vi có MỌI chỉ số trùng từng bit thước cũ
//!   (`do_mot_o`); 2 ô `vai_150` lồi/lõm khác thước cũ (in trước/sau).
//! - `nen_v6_ngoai_pham_vi_khong_doi`: bảng nền v6 (`nen_o_k6_v6.rs`) = golden `nen_antonia_phu18_k6_v6b` (bản trước lượt 3)
//!   ở 65 ô, từng số.
//! - `pha_thu_phong`: cấy phồng thật 3 mm và 5 mm (đẩy mọi đỉnh xét lồi/lõm của ô `vai_150` ra xa tâm đo) → lồi tăng đúng
//!   3 / 5 mm và ô trượt N (nền v6).
//! - `de_xuat_o_khac` (ignored, chỉ in): nếu áp luật cho MỌI ô — bảng lồi/lõm cũ/mới ô bị ảnh hưởng (đề xuất, KHÔNG áp).
//! Chạy: `cargo test -p xuong-do-da --release --test tam_cha -- --include-ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, ch_cong, lbs, nap_nen, vrm_cua_ten};
use xuong_do_da::cong::tam_cha::tam_tung_dinh;
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, do_mot_o, do_mot_o_voi, gan_tu_the};
use xuong_do_da::kieu::CapCong;
use xuong_do_da::nen_o::{la_tam_theo_cha, la_vung_ke, nen_o_voi, BoNen, BANG};
use xuong_do_da::nguong::{kiem, nguong_n};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

fn nv_cong() -> NhanVat {
    cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap(), 6)
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn o_ngoai_pham_vi_trung_bit() {
    let goc = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let kq = chay_cong_k(&goc, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &ch_cong());
    let nv = cat_nhan_vat(&goc, 6);
    let (g, phu) = (lbs(&nv), xuong_phu::chuoi::mac_dinh());
    let (mut so, mut trong) = (0, 0);
    for t in bo_17(&nv).unwrap() {
        let (p, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
        for v in &t.vung {
            let ten = &nv.khung.xuong[v.xuong].ten;
            let vr = vrm_cua_ten(&nv.khung, ten);
            let cu = do_mot_o(&nv, &chuan_bi_vung(&nv, v), &m, &tg, &p);
            let o = kq.o.iter().find(|o| o.tu_the == t.ten && &o.vung == ten).unwrap();
            let bit = |c: &xuong_do_da::kieu::ChiSo| [c.v_v0, c.r_r0, c.canh_max, c.canh_min, c.loi_mm, c.lom_mm].map(f32::to_bits);
            if la_tam_theo_cha(&t.ten, &vr) {
                trong += 1;
                println!("TRONG {} {vr}: lồi/lõm thước cũ {:.3}/{:.3} → cổng {:.3}/{:.3}", t.ten, cu.loi_mm, cu.lom_mm, o.chi_so.loi_mm, o.chi_so.lom_mm);
                assert!(o.chi_so.loi_mm != cu.loi_mm, "ô vai 150° phải dùng thước mới");
            } else if la_vung_ke(&t.ten, &vr) {
                // đợt 14: 2 ô gốc nhẫn đổi lồi/lõm theo `vung_ke` (kiểm ở tests/vung_ke.rs)
            } else {
                so += 1;
                assert_eq!(bit(&o.chi_so), bit(&cu), "{} {vr}: ô ngoài phạm vi khác thước cũ", t.ten);
                assert_eq!((o.chi_so.lat, o.chi_so.xuyen_them, o.chi_so.nep_moi, o.chi_so.gian2, o.chi_so.bep05),
                           (cu.lat, cu.xuyen_them, cu.nep_moi, cu.gian2, cu.bep05));
            }
        }
    }
    println!("DO tam_cha_ngoai_pham_vi_trung_bit={so} trong_pham_vi={trong}");
    assert_eq!((so, trong), (63, 2)); // 65 ô ngoài vai 150° − 2 ô gốc nhẫn (đợt 14)
}

#[test]
fn nen_v6_ngoai_pham_vi_khong_doi() {
    let (b, _, _) = nap_nen("nen_antonia_phu18_k6_v6b");
    let mut n = 0;
    for o in BANG.iter().filter(|o| !la_tam_theo_cha(o.tu_the, o.vung) && !la_vung_ke(o.tu_the, o.vung)) {
        let g = b.iter().find(|g| g.tu_the == o.tu_the && g.vung == o.vung).unwrap();
        let x = o.nen;
        let f = |a: Option<f32>, b: f64| a.map(f32::to_bits) == Some((b as f32).to_bits());
        assert!(f(x.v, g.v) && f(x.r, g.r) && f(x.canh_max, g.canh_max) && f(x.loi, g.loi) && f(x.lom, g.lom), "{} {}", o.tu_the, o.vung);
        assert_eq!([x.lat, x.xuyen, x.nep, x.gian2, x.bep05].map(|c| c.map(|c| c as i64)), g.dem.map(Some), "{} {}", o.tu_the, o.vung);
        n += 1;
    }
    assert_eq!(n, 63); // trừ 2 ô gốc nhẫn (đợt 14)
}

/// Đề xuất (KHÔNG áp): lồi/lõm cũ → luật tâm theo cha ở MỌI ô có đỉnh trọng số ngoài cây con của cha (mặc định mới).
#[test]
#[ignore = "đề xuất, chỉ in: --release -- --ignored --nocapture"]
fn de_xuat_o_khac() {
    let nv = nv_cong();
    let (g, phu) = (lbs(&nv), xuong_phu::chuoi::mac_dinh());
    for t in bo_17(&nv).unwrap() {
        let (p, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
        for v in &t.vung {
            let vd = chuan_bi_vung(&nv, v);
            let (a, b) = (do_mot_o(&nv, &vd, &m, &tg, &p), do_mot_o_voi(&nv, &vd, &m, &tg, &p, true));
            if a.loi_mm.to_bits() != b.loi_mm.to_bits() || a.lom_mm.to_bits() != b.lom_mm.to_bits() {
                println!("DE_XUAT | {} | {} | {:.3} / {:.3} | {:.3} / {:.3} |", t.ten, vrm_cua_ten(&nv.khung, &nv.khung.xuong[v.xuong].ten),
                         a.loi_mm, a.lom_mm, b.loi_mm, b.lom_mm);
            }
        }
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn pha_thu_phong() {
    let nv = nv_cong();
    let (g, phu) = (lbs(&nv), xuong_phu::chuoi::mac_dinh());
    let t = bo_17(&nv).unwrap().into_iter().find(|t| t.ten == "vai_150").unwrap();
    let (p, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
    for v in &t.vung {
        let vd = chuan_bi_vung(&nv, v);
        let c1 = tg[v.xuong].w_axis.truncate();
        let tam = tam_tung_dinh(&nv, &vd, &m, c1).expect("vai 150°: luật phải kích hoạt");
        let goc = do_mot_o_voi(&nv, &vd, &m, &tg, &p, true);
        let vr = vrm_cua_ten(&nv.khung, &nv.khung.xuong[v.xuong].ten);
        let nen = nen_o_voi(BoNen::V6, "vai_150", &vr).unwrap();
        println!("{vr}: gốc lồi {:.3} lõm {:.3} mm; nền v6 lồi {:?}; trượt N gốc {:?}", goc.loi_mm, goc.lom_mm, nen.loi, kiem(&goc, &nguong_n(&nen)));
        for mm in [3.0f64, 5.0] {
            let mut q = p.clone();
            for (&i, c) in vd.dinh_mom.iter().zip(&tam) {
                let x = q[i as usize].as_dvec3();
                q[i as usize] = (x + (x - *c).normalize() * mm * 1e-3).as_vec3();
            }
            let cs = do_mot_o_voi(&nv, &vd, &m, &tg, &q, true);
            let tr = kiem(&cs, &nguong_n(&nen));
            println!("  phồng {mm} mm: lồi {:.3} (+{:.3}) lõm {:.3}; trượt N {tr:?}", cs.loi_mm, cs.loi_mm - goc.loi_mm, cs.lom_mm);
            assert!(((cs.loi_mm - goc.loi_mm) as f64 - mm).abs() < 0.01, "lồi phải tăng đúng {mm} mm");
            assert!(tr.iter().any(|x| x == "loi"), "phồng {mm} mm phải trượt N (lồi)");
        }
    }
}

/// Chẩn đoán (chỉ in): 4 đỉnh lồi nhất / lõm nhất của ô `vai_150` theo thước mới — xương chủ, ngoài/trong cây con cha, trọng số.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn chan_doan_vai_150() {
    let nv = nv_cong();
    let (g, phu) = (lbs(&nv), xuong_phu::chuoi::mac_dinh());
    let chinh = xuong_do_da::cong::xuong_chu::bang_chinh(&nv);
    let t = bo_17(&nv).unwrap().into_iter().find(|t| t.ten == "vai_150").unwrap();
    let (p, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
    let da = nv.da.as_ref().unwrap();
    for v in &t.vung {
        let vd = chuan_bi_vung(&nv, v);
        let tam = tam_tung_dinh(&nv, &vd, &m, tg[v.xuong].w_axis.truncate()).unwrap();
        let mut ds: Vec<(f64, u32, DVec3)> = vd.dinh_mom.iter().zip(&tam).filter_map(|(&i, c)| {
            let r0 = (nv.dinh[i as usize] - vd.tam_nghi).as_dvec3().length();
            (r0 < vd.ban_kinh_mom as f64).then(|| (((p[i as usize].as_dvec3() - *c).length() - r0) * 1e3, i, *c))
        }).collect();
        ds.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = ds.len();
        for (d, i, c) in ds[..4].iter().chain(&ds[n - 4..]) {
            let b = xuong_do_da::cong::xuong_chu::xuong_chu(&nv, &chinh, &[*i]).unwrap();
            let (xs, ws) = da.hang(*i as usize);
            let w: Vec<String> = xs.iter().zip(ws).map(|(x, w)| format!("{}:{w:.2}", nv.khung.xuong[chinh[*x as usize]].ten)).collect();
            println!("{} đỉnh {i}: d {d:+.2} mm, chủ {}, tâm dời {:.1} mm, w {w:?}", nv.khung.xuong[v.xuong].ten, nv.khung.xuong[b].ten,
                     (*c - vd.tam_nghi.as_dvec3()).length() * 1e3);
        }
    }
}
