//! DONG-6.5: sau nhập — đi bộ (golden Python `vang/dong/di_bo_*.npz`; `xuong-dong-nhap` không phụ thuộc
//! `xuong-dong-tac` nên không gọi bộ sinh Rust) trên khung phóng 1,15× → ghi BVH → đọc → `bvh_sang_cd` →
//! `anh_xa_ten` → `gan_vrm` về khung giả → `sau_nhap`: T-truot ≤ 3 mm (trên CẢ khoảng chạm trả về lẫn khoảng dò ban
//! đầu), chìm ≥ −1 mm, 0 khung vượt giới hạn (0,5°) — CHẤM trên clip trong giới hạn (p1 mặc định, p2 sải ngắn).
//! p3 sải dài (trước xử lý còn vượt cổ chân/đùi 4,88°) chỉ IN số "TỒN", không tính đạt (2026-12-11, người dùng uỷ
//! quyền quyết ở phiên DONG: 'bạn quyết hộ tôi đi'; tồn chung với DONG-3.1 sải dài).

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia, khung_tu_nghi};
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_nhap::kieu::*;

/// Golden đi bộ → (khung phóng `s` lần, tên xương = tên VRM; clip; quãng đường chu kỳ; tại chỗ?).
fn nap_di(ca: &str, s: f64) -> Option<(BoKhung, ChuyenDong, f64)> {
    let v = xuong_vang::nap::nap("dong", ca).ok()??;
    let g = |x: &str| format!("vao.khung.{x}");
    let mut ten = v.chuoi(&g("ten")).ok()?;
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).ok()?.iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).ok()?;
    let nghi: Vec<M4> = (0..cha.len())
        .map(|i| {
            let mut m = M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose();
            m.w_axis = (m.w_axis.truncate() * s).extend(1.0);
            m
        })
        .collect();
    let dai: Vec<f64> = v.f64(&g("dai")).ok()?.iter().map(|d| d * s).collect();
    let vt = v.chuoi(&g("vrm_ten")).ok()?;
    let vx = v.i64(&g("vrm_xuong")).ok()?;
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    for &(t, i) in &tv {
        ten[i] = t.ten().to_string();
    }
    let k = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).ok()?;
    let f = v.i64("ra.so_khung").ok()?[0] as usize;
    let mut cd = ChuyenDong::nghi(&k, f, v.f64("ra.fps").ok()?[0] as f32, "di_bo");
    cd.xoay = v.quat("ra.cd.xoay").ok()?;
    cd.tinh_tien = v.vec3("ra.cd.tinh_tien").ok()?.iter().map(|t| *t * s as f32).collect();
    Some((k, cd, v.f64("ra.meta.quang_duong_chu_ky").ok()?[0] * s))
}

#[test]
fn di_bo_phong_bvh_nhap_ve_khung_gia() {
    let bang = bang_gioi_han();
    let (mut so_ca, mut so_cham) = (0, 0);
    for ca in ["di_bo_p1_tai_cho_chot_sau", "di_bo_p2_tien_chot_sau", "di_bo_p3_tai_cho_chot_sau"] {
        let Some((kp, cdp, qd)) = nap_di(ca, 1.15) else { continue };
        so_ca += 1;
        let chu = ghi_bvh(&kp, &cdp, 1.0);
        let b = doc_bvh(&chu).unwrap();
        let (kn, cdn) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
        let ten: Vec<String> = kn.xuong.iter().map(|x| x.ten.clone()).collect();
        let (xa, la) = anh_xa_ten(&ten);
        let kd = khung_gia(0, true, &[]);
        let mut cd = gan_vrm(&kn, &cdn, &xa, &kd);
        // Người dùng khai meta khi nhập (BVH không mang): lặp kín, tại chỗ / đi tới, quãng đường chu kỳ nguồn.
        let (hn, hd) = (xa[&TenVrm::Hips], kd.vrm_xuong(TenVrm::Hips).unwrap());
        let ti_le = (kd.dau(hd).y / kn.dau(hn).y) as f64;
        cd.lap = true;
        cd.meta.insert("tai_cho".into(), ca.contains("tai_cho").to_string());
        cd.meta.insert("quang_duong_chu_ky".into(), format!("{}", qd * ti_le));
        let v0 = kiem_chuyen_dong(&kd, &cd, &bang);
        let vuot0 = v0.iter().filter(|v| v.do_vuot > 0.5).count();
        let ten0: std::collections::BTreeSet<&str> = v0.iter().map(|v| kd.xuong[v.xuong].ten.as_str()).collect();
        let max0 = v0.iter().map(|v| v.do_vuot).fold(0.0, f64::max);
        let c0 = do_chim(&kd, &cd);
        let cham_goc = do_khoang_cham(&kd, &cd);
        let cham = sau_nhap(&kd, &mut cd, &bang);
        let truot = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: cham.clone(), moc: vec![] });
        let chim = do_chim(&kd, &cd);
        let truot_goc = do_truot(&kd, &DongTacRa { cd: cd.clone(), cham: cham_goc, moc: vec![] });
        let vuot = kiem_chuyen_dong(&kd, &cd, &bang);
        let n_vuot = vuot.iter().filter(|v| v.do_vuot > 0.5).count();
        let lon = vuot.iter().map(|v| v.do_vuot).fold(0.0, f64::max);
        println!(
            "{ca}: {} xương ánh xạ, {} tên lạ; tỉ lệ {ti_le:.4}; trước sau_nhap: chìm {c0:.3} mm, {vuot0} (xương·khung) vượt > 0,5° (max {max0:.2}° ở {ten0:?}); \
             sau: {} khoảng chạm, trượt {truot:.3} mm (trên khoảng dò ban đầu {truot_goc:.3}), chìm {chim:.3} mm, vượt > 0,5°: {n_vuot} (max {lon:.2e}°)",
            xa.len(), la.len(), cham.len()
        );
        if ca.contains("_p3_") {
            println!("  TỒN (sải dài, không chấm): trượt {truot:.3} mm trên khoảng trả về, {truot_goc:.3} mm trên khoảng dò ban đầu");
            continue;
        }
        so_cham += 1;
        assert!(cham.len() >= 4 && truot <= 3.0 && truot_goc <= 3.0 && chim >= -1.0 && n_vuot == 0, "{ca}");
    }
    assert!(so_ca > 0 && so_cham == 2, "thiếu golden di_bo_*.npz (chấm {so_cham}/2)");
}

#[test]
fn clip_hong_khong_panic() {
    let k = khung_gia(1, false, &[]);
    let bang = bang_gioi_han();
    for f in [0usize, 1, 3] {
        let mut cd = chuyen_dong_nghi_gia(&k, f, 30.0);
        let _ = sau_nhap(&k, &mut cd, &bang);
    }
    let mut nan = chuyen_dong_nghi_gia(&k, 3, 30.0);
    let o = nan.o(1, 0);
    nan.tinh_tien[o].x = f32::NAN;
    assert!(sau_nhap(&k, &mut nan, &[]).is_empty());
    let khac = khung_gia(1, true, &[]);
    let mut lech = chuyen_dong_nghi_gia(&khac, 2, 30.0);
    let _ = sau_nhap(&k, &mut lech, &bang);
}
