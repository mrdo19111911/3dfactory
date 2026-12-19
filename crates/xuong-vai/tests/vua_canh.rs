//! Đo GIÃN CẠNH của bước vừa dáng (tư thế nghỉ) trên áo thật: tỉ số dài cạnh sau / trước vừa dáng (trước = áo gốc
//! đã co giãn theo chiều cao), mẫu mặt (trọng tâm + trung điểm cạnh) dưới da, xuyên đỉnh, diện tích, thời gian.
//! Chạy: `cargo test --release --offline -p xuong-vai --test vua_canh -- --ignored --nocapture`.
#![allow(dead_code)]
mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use std::time::Instant;
use xuong_vai::kieu::{LoaiManh, TruongKc, Vec3};
use xuong_vai::mau_mat::dien_tich;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

fn phan_vi(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f32 * q).round() as usize]
}

/// In một dòng số đo cho một mảnh; trả (tỉ số cạnh max, sâu mẫu max mm).
fn do_manh(ten: &str, kc: &dyn TruongKc, truoc: &[Vec3], sau: &[Vec3], tam: &[[u32; 3]]) -> (f32, f32) {
    let mut ti = Vec::new();
    let mut xau: Vec<(f32, Vec3, f32, f32, f32)> = Vec::new();
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            if a > b {
                continue;
            }
            let l0 = truoc[a].distance(truoc[b]);
            if l0 < 1e-4 {
                continue;
            }
            let r = sau[a].distance(sau[b]) / l0;
            ti.push(r);
            if r > 1.5 {
                xau.push((r, (sau[a] + sau[b]) * 0.5, l0 * 1e3, kc.kc(truoc[a]).0 * 1e3, kc.kc(truoc[b]).0 * 1e3));
            }
        }
    }
    let (mut lun, mut sau_max) = (0u32, 0.0f32);
    for t in tam {
        let [a, b, c] = t.map(|i| sau[i as usize]);
        for m in [(a + b + c) / 3.0, (a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5] {
            let d = kc.kc(m).0;
            if d < 0.0 {
                lun += 1;
                sau_max = sau_max.max(-d * 1000.0);
            }
        }
    }
    let xuyen = sau.iter().map(|&p| -kc.kc(p).0 * 1000.0).fold(0.0f32, f32::max);
    let n15 = xau.len();
    let (p50, p99, mx) = (phan_vi(&mut ti.clone(), 0.5), phan_vi(&mut ti.clone(), 0.99), phan_vi(&mut ti, 1.0));
    let dt = dien_tich(sau, tam) / dien_tich(truoc, tam).max(1e-12) - 1.0;
    let mut ak: Vec<f32> = sau.iter().map(|&p| kc.kc(p).0.abs() * 1000.0).collect();
    let tv = phan_vi(&mut ak, 0.5);
    println!("   {ten:<28} cạnh p50 {p50:.3} p99 {p99:.3} max {mx:.2} (>1,5: {n15}) | mẫu dưới da {lun} sâu max {sau_max:.1} mm | xuyên đỉnh {xuyen:.2} mm | diện tích {:+.1} % | |kc| tv {tv:.1} mm",
        dt * 100.0);
    xau.sort_by(|a, b| b.0.total_cmp(&a.0));
    let ngan = xau.iter().filter(|x| x.2 < 2.0).count();
    let sau_ca = xau.iter().filter(|x| x.3 < -10.0 && x.4 < -10.0).count();
    println!("      >1,5: {ngan} cạnh gốc < 2 mm; {sau_ca} cạnh có hai đầu gốc sâu > 10 mm");
    for (r, p, l0, da, db) in xau.iter().take(4) {
        println!("      cạnh ×{r:.2} (gốc {l0:.1} mm, kc gốc hai đầu {da:.1}/{db:.1} mm) tại ({:.3},{:.3},{:.3})", p.x, p.y, p.z);
    }
    (mx, sau_max)
}

/// Chẩn đoán: tỉ số cạnh sau từng bước của `vua_manh` (mảnh Om), dựng lại từ các hàm công khai.
#[test]
#[ignore = "GLB thật"]
fn gian_canh_tung_buoc() {
    use xuong_vai::day_ao::day_ao_dem;
    use xuong_vai::thoat_khe::thoat_khe;
    use xuong_vai::vua_dang::mot_luot;
    use xuong_vai::bam_mat_than::ThanBam;
    use xuong_vai::vua_dang_chon::{cap_trung, kc_lien_tuc, ke_lan};
    use xuong_vai::vua_dang_tron::{canh_trung_binh, tham_so_tron, KeDinh};
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let ts = ThamSoVua::default();
    let (hd, ht, _) = xuong_va_cham::han_dinh::han_dinh(&t.nv.dinh, &t.nv.tam, 1e-6);
    let tb = ThanBam::moi(&hd, &ht);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) {
            continue;
        }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        println!("== {ten}");
        for m in bo.manh.iter().filter(|m| m.loai == LoaiManh::Om) {
            let truoc: Vec<Vec3> = m.dinh.iter().map(|&p| p * s).collect();
            let mut d = truoc.clone();
            let ke = KeDinh::moi(d.len(), &m.tam);
            let kl = ke_lan(d.len(), &m.tam, &cap_trung(&d));
            let bac = ke.ke.len() as f32 / d.len().max(1) as f32;
            for k in 0..ts.so_luot {
                let (a, b) = tham_so_tron(canh_trung_binh(&d, &ke), ts.ban_kinh_tron, bac, ts.buoc_tron_max);
                let kcs = kc_lien_tuc(&d, &kl, &tb, &t.kc, f32::INFINITY);
                mot_luot(&mut d, m.loai, &ke, &kcs, &ts, a, b);
                do_manh(&format!("luot {k}"), &t.kc, &truoc, &d, &m.tam);
            }
            day_ao_dem(&mut d, &t.kc, ts.khoang);
            do_manh("day", &t.kc, &truoc, &d, &m.tam);
            thoat_khe(&mut d, &t.kc, ts.khoang);
            do_manh("thoat khe", &t.kc, &truoc, &d, &m.tam);
        }
    }
}

/// Chẩn đoán: tỉ số cạnh sau từng bước của đường THỔI DẦN (`vua_dang_thoi`) trên mảnh Om.
#[test]
#[ignore = "GLB thật"]
fn gian_canh_thoi_tung_buoc() {
    use xuong_vai::bam_mat_than::ThanBam;
    use xuong_vai::day_ao::day_ao_dem;
    use xuong_vai::mau_mat::{mau_mat, ThamSoMau};
    use xuong_vai::thoat_khe::thoat_khe;
    use xuong_vai::vua_dang_chon::{cap_trung, ke_lan};
    use xuong_vai::vua_dang_thoi::{thoi_dan, ThamSoThoi};
    use xuong_vai::vua_dang_tron::KeDinh;
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let ts = ThamSoVua::default();
    let (hd, ht, _) = xuong_va_cham::han_dinh::han_dinh(&t.nv.dinh, &t.nv.tam, 1e-6);
    let _tb = ThanBam::moi(&hd, &ht);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) && !["do_chien", "bo_cong_so"].contains(&ten.as_str()) {
            continue;
        }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        println!("== {ten}");
        for m in bo.manh.iter().filter(|m| m.loai == LoaiManh::Om) {
            let truoc: Vec<Vec3> = m.dinh.iter().map(|&p| p * s).collect();
            let mut d = truoc.clone();
            let ke = KeDinh::moi(d.len(), &m.tam);
            let _ = (ke_lan, cap_trung);
            let t0 = Instant::now();
            let so = thoi_dan(&mut d, &truoc, &ke, &t.kc, ts.khoang, &ThamSoThoi::default());
            println!(" {} ({} đỉnh) {so:?} {:.0} ms", m.ten, d.len(), t0.elapsed().as_secs_f64() * 1e3);
            do_manh("thoi", &t.kc, &truoc, &d, &m.tam);
            day_ao_dem(&mut d, &t.kc, ts.khoang);
            do_manh("day", &t.kc, &truoc, &d, &m.tam);
            thoat_khe(&mut d, &t.kc, ts.khoang);
            do_manh("thoat khe", &t.kc, &truoc, &d, &m.tam);
            mau_mat(&mut d, &m.tam, &ke, &t.kc, ts.khoang, &ThamSoMau::default());
            do_manh("mau mat", &t.kc, &truoc, &d, &m.tam);
        }
    }
}

#[test]
#[ignore = "GLB thật"]
fn gian_canh_vua_dang() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        let chon = ["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k))
            || ["vay_xanh_mu", "do_chien", "bo_cong_so"].contains(&ten.as_str());
        if !chon {
            continue;
        }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        let t0 = Instant::now();
        let (moi, so) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        println!("== {ten} ({glb}): vừa dáng {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
        for ((m0, m1), sd) in bo.manh.iter().zip(&moi.manh).zip(&so) {
            if m0.loai != LoaiManh::Om {
                continue;
            }
            println!("   [{}]", if sd.thoi { "thổi dần" } else { "đường cũ" });
            let truoc: Vec<Vec3> = m0.dinh.iter().map(|&p| p * s).collect();
            do_manh(&m0.ten, &t.kc, &truoc, &m1.dinh, &m0.tam);
        }
    }
}

/// Chẩn đoán: cạnh giãn nhất sau lượt co/nở đầu — chọn tam giác hai đầu.
#[test]
#[ignore = "GLB thật"]
fn soi_canh_xau() {
    use xuong_vai::bam_mat_than::ThanBam;
    use xuong_vai::vua_dang::mot_luot;
    use xuong_vai::vua_dang_chon::{cap_trung, chon_lien_tuc, ke_lan};
    use xuong_vai::vua_dang_tron::{canh_trung_binh, tham_so_tron, KeDinh};
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let ts = ThamSoVua::default();
    let (hd, ht, _) = xuong_va_cham::han_dinh::han_dinh(&t.nv.dinh, &t.nv.tam, 1e-6);
    let tb = ThanBam::moi(&hd, &ht);
    for ten in kho.ten() {
        if !kho.glb(&ten).contains("jean_ao") { continue; }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let s = ti_le_cao(&than, cao);
        for m in bo.manh.iter().filter(|m| m.loai == LoaiManh::Om) {
            let truoc: Vec<Vec3> = m.dinh.iter().map(|&p| p * s).collect();
            let mut d = truoc.clone();
            let ke = KeDinh::moi(d.len(), &m.tam);
            let kl = ke_lan(d.len(), &m.tam, &cap_trung(&d));
            let bac = ke.ke.len() as f32 / d.len() as f32;
            let (a, b) = tham_so_tron(canh_trung_binh(&d, &ke), ts.ban_kinh_tron, bac, ts.buoc_tron_max);
            let (kcs, chon) = chon_lien_tuc(&d, &kl, &tb, &t.kc, f32::INFINITY);
            mot_luot(&mut d, m.loai, &ke, &kcs, &ts, a, b);
            let mut xau: Vec<(f32, usize, usize)> = vec![];
            for i in 0..d.len() { for &j in ke.cua(i) { let j = j as usize; if j > i {
                let l0 = truoc[i].distance(truoc[j]); if l0 > 1e-3 { xau.push((d[i].distance(d[j]) / l0, i, j)); } } } }
            xau.sort_by(|x, y| y.0.total_cmp(&x.0));
            println!("== {} ({} đỉnh)", m.ten, d.len());
            for &(r, i, j) in xau.iter().take(3) {
                println!("  ×{r:.1}:");
                for k in [i, j] {
                    let (dh, nh) = t.kc.kc(truoc[k]);
                    println!("    đỉnh {k}: gốc {:?} KcHop {:.1} mm n {:?} | chọn tam {:?} kc {:?} | sau {:?} | kề lan {:?}",
                        truoc[k], dh * 1e3, nh, chon[k], kcs[k], d[k], kl.cua(k));
                }
            }
        }
    }
}
