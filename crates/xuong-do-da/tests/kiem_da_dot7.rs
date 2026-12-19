//! KIỂM ĐỘC LẬP đợt 7 (DA-2.10 vòng 2): thước lồi khớp ngón v4 + xương sửa đốt ngón. Chạy từng phần (release, tuần tự):
//! `cargo test -p xuong-do-da --release --test kiem_da_dot7 -- --ignored --nocapture --test-threads=1 <tên>`.

mod chung_cong;
#[allow(dead_code)]
#[path = "kiem_dot6/mod.rs"]
mod kd6;

use chung_cong::{antonia, lbs, lech_o, nap_nen, vrm_cua_ten};
use kd6::{chay, co_phu};
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::{chay_cong_k, chuan_bi_vung, dinh_xa_hon, do_mot_o as do_o, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::NEN_K;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

fn nam(kq: &KetQuaCong) -> Vec<&KetQuaTuThe> {
    kq.o.iter().filter(|o| o.tu_the == "nam_tay").collect()
}

/// (A) Rust cổng N = golden Python v4 67/67; 37 ô ngoài nắm tay trùng v3 từng bit; golden v3 còn (mtime).
#[test]
#[ignore = "nặng"]
fn a_thuoc_v4_golden() {
    let nvp = co_phu(&antonia());
    let kq = chay(&nvp, CapCong::N);
    let (v4, ..) = nap_nen("nen_antonia_phu_k6_v4");
    let (v3, ..) = nap_nen("nen_antonia_phu_k6");
    let mut lech = 0;
    for o in &kq.o {
        let g = v4.iter().find(|g| g.tu_the == o.tu_the && g.vung == vrm_cua_ten(&nvp.khung, &o.vung)).expect("ô golden");
        let s = lech_o(&o.chi_so, g);
        if !s.is_empty() {
            lech += 1;
            println!("LỆCH {} {}:{s}", o.tu_the, o.vung);
        }
    }
    let b = |x: f64, y: f64| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan());
    let (mut doi_nam, mut doi_khac, mut loi3, mut loi4) = (0, 0, 0, 0);
    for (a, c) in v3.iter().zip(&v4) {
        assert_eq!((&a.tu_the, &a.vung), (&c.tu_the, &c.vung));
        let tr = b(a.v, c.v) && b(a.r, c.r) && b(a.canh_max, c.canh_max) && a.dem == c.dem;
        assert!(tr, "{} {}: V/r/cạnh/đếm đổi", a.tu_the, a.vung);
        let giong_mom = b(a.loi, c.loi) && b(a.lom, c.lom);
        if a.tu_the == "nam_tay" {
            doi_nam += !giong_mom as u32;
            loi3 += (a.loi > 2.0) as u32;
            loi4 += (c.loi > 2.0) as u32;
        } else {
            doi_khac += !giong_mom as u32;
        }
    }
    println!("A: cổng N Rust lệch golden v4 {lech}/67 ô, dat={}; v3→v4: ô nắm tay đổi lồi/lõm {doi_nam}/30, ô khác đổi {doi_khac}/37; \
              nền lồi > 2 mm nắm tay v3 {loi3}/30 → v4 {loi4}/30", kq.dat);
    let dir = format!("{}/../../vang/da", env!("CARGO_MANIFEST_DIR"));
    for f in ["nen_antonia_phu_k6.npz", "nen_antonia_lbs_k0_v3.npz", "nen_tong_k6.json", "nen_antonia_phu_k6_v4.npz", "nen_antonia_lbs_k0_v4.npz", "nen_tong_k6_v4.json"] {
        let t = std::fs::metadata(format!("{dir}/{f}")).and_then(|m| m.modified()).ok();
        println!("  mtime {f}: {:?}", t.map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()));
    }
    assert_eq!((lech, doi_khac), (0, 0));
    assert_eq!(doi_nam, 30);
}

/// (B) Thử phá: đặt 5 đỉnh của vùng mỏm quanh mỗi khớp ngón lồi ra đúng 3 mm so với nghỉ (nắm tay, bật phụ): thước phải thấy đúng
/// max(lồi cũ, d_đỉnh + 3 mm) (tự tính độc lập) và vượt 2 mm. Đối chứng: đẩy đỉnh BỊ LOẠI (xương xa hơn đốt) → không thấy.
#[test]
#[ignore = "nặng"]
fn b_thu_pha_loi_3mm() {
    let nvk = cat_nhan_vat(&co_phu(&antonia()), NEN_K);
    let gan = lbs(&nvk);
    let t = bo_17(&nvk).unwrap().into_iter().find(|t| t.ten == "nam_tay").unwrap();
    let (dinh, tg, mtd) = gan_tu_the(&nvk, gan.as_ref(), &xuong_phu::chuoi::mac_dinh(), &t).unwrap();
    let (mut bat, mut tong, mut sai_so, mut ngoai_thay) = (0, 0, 0f32, 0);
    for vg in &t.vung {
        let vd = chuan_bi_vung(&nvk, vg);
        let (c0, c1) = (vd.tam_nghi, tg[vg.xuong].w_axis.truncate());
        let d_v = |d: &[Vec3], v: usize| (d[v] - c1).length() - (nvk.dinh[v] - c0).length();
        let r0 = |v: u32| (nvk.dinh[v as usize] - c0).length();
        let mut chon: Vec<u32> = vd.dinh_mom.iter().copied().filter(|&v| r0(v) < vd.ban_kinh_mom).collect();
        chon.sort_by(|&a, &b| (dinh[a as usize] - c1).length().total_cmp(&(dinh[b as usize] - c1).length()));
        chon.truncate(5);
        let (co, mut moi) = (do_o(&nvk, &vd, &mtd, &tg, &dinh), dinh.clone());
        for &v in &chon {
            // đặt đỉnh cách tâm mới đúng r0 + 3 mm (d_đỉnh = +3 mm)
            moi[v as usize] = c1 + (moi[v as usize] - c1).normalize() * (r0(v) + 0.003);
        }
        let mong = chon.iter().map(|&v| d_v(&moi, v as usize) * 1000.0).fold(co.loi_mm, f32::max);
        assert!(mong >= 2.99, "đẩy 3 mm phải cho d ≥ 3 mm");
        let sau = do_o(&nvk, &vd, &mtd, &tg, &moi);
        tong += 1;
        bat += (sau.loi_mm > 2.0 && sau.loi_mm - mong < 0.01) as u32;
        sai_so = sai_so.max((sau.loi_mm - mong).abs());
        // đối chứng: đỉnh bị loại (xa hơn đốt) trong bán kính cũ 0,07·s: đẩy 3 mm, lồi không đổi
        let xa = dinh_xa_hon(&nvk, vg.xuong);
        let mut m2 = dinh.clone();
        (0..nvk.dinh.len()).filter(|&v| xa[v] && r0(v as u32) < 0.07).take(5).for_each(|v| {
            m2[v] = c1 + (m2[v] - c1).normalize() * (r0(v as u32) + 0.003);
        });
        ngoai_thay += (do_o(&nvk, &vd, &mtd, &tg, &m2).loi_mm != co.loi_mm) as u32;
    }
    println!("B: {bat}/{tong} khớp: thước thấy lồi > 2 mm đúng giá trị mong đợi (sai lệch lớn nhất {sai_so:.5} mm); đẩy đỉnh bị loại: {ngoai_thay}/{tong} khớp đổi lồi");
    assert_eq!(bat, tong);
}

/// (C) Da cứng k = 1 (không trộn): bao nhiêu ô nắm tay lồi > 2 mm (v3: 18/30).
#[test]
#[ignore = "nặng"]
fn c_da_cung_loi() {
    let ds = xuong_phu::chuoi::mac_dinh();
    let nvp = co_phu(&antonia());
    let kq = chay_cong_k(&nvp, &lbs, &ds, CapCong::P, &CauHinhCong { k: 1, ..CauHinhCong::v1() });
    let loi: Vec<f32> = nam(&kq).iter().map(|o| o.chi_so.loi_mm).collect();
    println!("C: da cứng k=1: {}/{} ô lồi > 2 mm; max {:.2}", loi.iter().filter(|l| **l > 2.0).count(), loi.len(), loi.iter().cloned().fold(f32::MIN, f32::max));
    assert!(loi.iter().filter(|l| **l > 2.0).count() <= 2);
}

fn te(x: &ChiSo) -> bool {
    !(x.v_v0.is_finite() && x.r_r0.is_finite() && x.canh_max.is_finite() && x.canh_min.is_finite()) || x.loi_mm.is_infinite() || x.lom_mm.is_infinite()
}

/// (D) Tắt trùng từng bit; đo lại tắt→bật; phân loại ô N mất theo tập chỉ số trượt; không NaN (Antonia + 2 cực trị).
#[test]
#[ignore = "nặng"]
fn d_ngon_tat_bat() {
    let nvp = co_phu(&antonia());
    assert_eq!(them_vao(&nvp, &CauHinhNgon::default()).unwrap(), nvp, "tắt phải trùng bản không ngón");
    assert_eq!(them_vao(&nvp, &CauHinhNgon { so_vong: 0, ..CauHinhNgon::KHUYEN_DUNG }).unwrap(), nvp);
    let nvb = them_vao(&nvp, &CauHinhNgon::KHUYEN_DUNG).unwrap();
    let (p0, n0, p1, n1) = (chay(&nvp, CapCong::P), chay(&nvp, CapCong::N), chay(&nvb, CapCong::P), chay(&nvb, CapCong::N));
    let s = |kq: &KetQuaCong, f: fn(&ChiSo) -> u32| nam(kq).iter().map(|o| f(&o.chi_so)).sum::<u32>();
    for (ten, kq) in [("tắt", &p0), ("bật", &p1)] {
        let v = nam(kq).iter().map(|o| o.chi_so.v_v0).fold(f32::INFINITY, f32::min);
        println!("D {ten}: P nắm đạt {}/30 · giãn2 Σ {} · lật Σ {} · xuyên Σ {} · V min {v:.3} · P tổng {}/67 · N tổng {}", nam(kq).iter().filter(|o| o.truot.is_empty()).count(),
                 s(kq, |c| c.gian2), s(kq, |c| c.lat), s(kq, |c| c.xuyen_them), kq.o.iter().filter(|o| o.truot.is_empty()).count(),
                 if ten == "tắt" { &n0 } else { &n1 }.o.iter().filter(|o| o.truot.is_empty()).count());
    }
    println!("D xương {} → {}", nvp.khung.so_xuong(), nvb.khung.so_xuong());
    println!("D các ô nắm tay còn trượt P (bật):");
    for o in nam(&p1).iter().filter(|o| !o.truot.is_empty()) {
        println!("   {:<26} V {:.3} lat {} xuyen {} gian2 {} loi {:.2}  {:?}", o.vung, o.chi_so.v_v0, o.chi_so.lat, o.chi_so.xuyen_them, o.chi_so.gian2, o.chi_so.loi_mm, o.truot);
    }
    let nv_nen = nap_nen("nen_antonia_phu_k6_v4").0;
    let (mut chi_nen, mut that) = (0, 0);
    for ((a, b), p) in n0.o.iter().zip(&n1.o).zip(&p1.o) {
        if !a.truot.is_empty() || b.truot.is_empty() {
            continue;
        }
        let chi_mom = b.truot.iter().all(|t| t == "loi" || t == "lom");
        let g = nv_nen.iter().find(|g| g.tu_the == b.tu_the && g.vung == vrm_cua_ten(&nvb.khung, &b.vung)).unwrap();
        println!("   N mất {} {}: {:?} nền lồi/lõm {:+.2}/{:+.2} → bật {:+.2}/{:+.2}; V {:.3}→{:.3} lật {}→{}; P {:?}", b.tu_the, b.vung, b.truot, g.loi, g.lom,
                 b.chi_so.loi_mm, b.chi_so.lom_mm, a.chi_so.v_v0, b.chi_so.v_v0, a.chi_so.lat, b.chi_so.lat, p.truot);
        if chi_mom { chi_nen += 1 } else { that += 1 }
    }
    println!("D: N mất {} ô = {that} có chỉ số khác lồi/lõm trượt + {chi_nen} chỉ trượt lồi/lõm", that + chi_nen);
    assert!(!n1.o.iter().chain(&p1.o).any(|o| te(&o.chi_so)), "Antonia bật: NaN/vô cực");
    for ca in ["dang_cuc_tri_1", "dang_cuc_tri_2"] {
        let nv = co_phu(&chung_cong::nap_nv(ca, ca).unwrap().expect("golden"));
        let kq = chay(&them_vao(&nv, &CauHinhNgon::KHUYEN_DUNG).unwrap(), CapCong::P);
        let nan = kq.o.iter().filter(|o| te(&o.chi_so)).count();
        println!("D {ca}: ô NaN/vô cực {nan}; P nắm đạt {} → {}", nam(&chay(&nv, CapCong::P)).iter().filter(|o| o.truot.is_empty()).count(),
                 nam(&kq).iter().filter(|o| o.truot.is_empty()).count());
        assert_eq!(nan, 0);
    }
}
