//! DONG-2.6 trên clip đi bộ golden (Python `bo_xuong`, vang/dong/di_bo_*.npz): bám sàn với khoảng chạm tự dò
//! không được làm hỏng clip vốn đã sạch — trượt (trên khoảng tự dò) ≤ 2 mm, chìm ≥ −0,5 mm, gai ≤ max(4, 1,05 ×
//! gai trước) (clip Python vốn có gai ≈ 6), gia tốc max không tăng quá 5 %.

use xuong_dong::gia::khung_tu_nghi;
use xuong_dong_do::gia_toc::do_gia_toc_chi_tiet;
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_ik::kieu::*;

fn nap_di(ca: &str) -> Option<(BoKhung, ChuyenDong)> {
    let v = xuong_vang::nap::nap("dong", ca).ok()??;
    let g = |s: &str| format!("vao.khung.{s}");
    let ten = v.chuoi(&g("ten")).ok()?;
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).ok()?.iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).ok()?;
    let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64(&g("dai")).ok()?;
    let vt = v.chuoi(&g("vrm_ten")).ok()?;
    let vx = v.i64(&g("vrm_xuong")).ok()?;
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    let k = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).ok()?;
    let f = v.i64("ra.so_khung").ok()?[0] as usize;
    let mut cd = ChuyenDong::nghi(&k, f, v.f64("ra.fps").ok()?[0] as f32, "di_bo");
    cd.xoay = v.quat("ra.cd.xoay").ok()?;
    cd.tinh_tien = v.vec3("ra.cd.tinh_tien").ok()?;
    cd.lap = true;
    for khoa in ["toc_do", "quang_duong_chu_ky"] {
        cd.meta.insert(khoa.into(), format!("{}", v.f64(&format!("ra.meta.{khoa}")).ok()?[0]));
    }
    cd.meta.insert("tai_cho".into(), ca.contains("tai_cho").to_string());
    Some((k, cd))
}

#[test]
fn di_bo_golden_khong_hong() {
    let mut so_ca = 0;
    for ca in ["di_bo_p1_tien_chot_sau", "di_bo_p1_tai_cho_chot_sau", "di_bo_p2_tien_chot_sau", "di_bo_p3_tai_cho_chot_sau"] {
        let Some((k, cd)) = nap_di(ca) else { continue };
        so_ca += 1;
        let cham = do_khoang_cham(&k, &cd);
        let truoc = DongTacRa { cd: cd.clone(), cham: cham.clone(), moc: vec![] };
        let (t0, c0, g0) = (do_truot(&k, &truoc), do_chim(&k, &cd), do_gia_toc_chi_tiet(&k, &cd));
        let mut sua = cd.clone();
        let dung = bam_san(&k, &mut sua, None);
        let sau = DongTacRa { cd: sua.clone(), cham: dung, moc: vec![] };
        let (t1, c1, g1) = (do_truot(&k, &sau), do_chim(&k, &sua), do_gia_toc_chi_tiet(&k, &sua));
        println!(
            "{ca}: {} khoảng chạm; trượt {t0:.3} → {t1:.3} mm; chìm {c0:.3} → {c1:.3} mm; gia tốc max {:.2} → {:.2} m/s²; gai {:.3} → {:.3}",
            cham.len(), g0.max, g1.max, g0.gai, g1.gai
        );
        assert!(cham.len() >= 4, "{ca}: phải dò được chạm của cả hai chân");
        // Clip Python vốn có gai ≈ 6 (> 4): tiêu chuẩn ở đây là bám sàn KHÔNG thêm gai (≤ max(4, 1,05 × trước)).
        assert!(t1 <= 2.0 && c1 >= -0.5 && g1.gai <= 4f64.max(1.05 * g0.gai), "{ca}");
        assert!(g1.max <= 1.05 * g0.max && g1.gai <= 1.05 * g0.gai.max(1.0), "{ca}: bám sàn làm tăng gia tốc");
    }
    assert!(so_ca > 0, "thiếu golden di_bo_*.npz");
}
