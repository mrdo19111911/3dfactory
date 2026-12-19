//! DA-3.13: góc đo lại từ ma trận thế giới, trục khuỷu, đối chiếu golden `da/lbs_antonia`, gương, tất định.
//! Kèm đếm lại lật/xuyên của `gia::ong_gap_90` (việc B, `tu_the_chuan/ong_gap.rs`).

use xuong_do_da::gia;
use xuong_do_da::tu_the_chuan::*;
use xuong_kieu::kieu::*;
use TenVrm as V;

#[path = "tu_the_chuan/ong_gap.rs"]
mod ong_gap;

/// Khung Antonia nạp từ golden; thiếu file hoặc thiếu khoá → panic (không cho test qua rỗng).
fn antonia() -> (BoKhung, xuong_vang::kieu::Vang) {
    nap_antonia().expect("thiếu golden xuong/vang/da/lbs_antonia (hoặc thiếu khoá vao.khung.*): test DA-3.13 không được bỏ qua")
}

fn nap_antonia() -> Option<(BoKhung, xuong_vang::kieu::Vang)> {
    let g = xuong_vang::nap::nap("da", "lbs_antonia").expect("đọc golden")?;
    let (ten, cha, nghi) = (g.chuoi("vao.khung.ten").ok()?, g.i64("vao.khung.cha").ok()?, g.mat4("vao.khung.nghi").ok()?);
    let dai = g.f64("vao.khung.dai").ok()?;
    let xuong = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then(|| cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let (vt, vx) = (g.chuoi("vao.khung.vrm_ten").ok()?, g.i64("vao.khung.vrm_xuong").ok()?);
    let ten_vrm = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).expect("tên VRM"), i as usize)).collect();
    Some((BoKhung::moi(xuong, ten_vrm).expect("khung"), g))
}

/// Khung đối xứng tuyệt đối: xương `.R` = gương của `.L` (S·M·S, S = lật x).
fn doi_xung(k: &BoKhung) -> BoKhung {
    let s = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    let mut x = k.xuong.clone();
    for i in 0..x.len() {
        if let Some(goc) = x[i].ten.strip_suffix(".R").and_then(|g| k.vi_tri(&format!("{g}.L"))) {
            x[i].nghi = s * k.xuong[goc].nghi * s;
            x[i].dai = k.xuong[goc].dai;
        }
    }
    BoKhung::moi(x, k.ten_vrm.clone()).expect("khung gương")
}

fn tg(k: &BoKhung, t: &TuTheChuan) -> Vec<Mat4> {
    let mut w = Vec::new();
    the_gioi(k, &t.tu_the, &mut w);
    w
}

/// Biến đổi so nghỉ của xương b (thế giới): W·nghi⁻¹.
fn lech(k: &BoKhung, w: &[Mat4], b: usize) -> DMat4 {
    w[b].as_dmat4() * k.xuong[b].nghi.as_dmat4().inverse()
}

fn goc_xoay(m: DMat4) -> (DVec3, f64) {
    let q = DQuat::from_mat3(&DMat3::from_mat4(m)).normalize();
    (if q.w < 0.0 { -q } else { q }).to_axis_angle()
}

/// Mọi tên + kết quả dựng trên khung `k`.
fn tat_ca(k: &BoKhung) -> Vec<TuTheChuan> {
    let ten = TEN_17.iter().chain(&TEN_6_TOC).chain(&TEN_BIEN_THE);
    ten.map(|t| tu_the(k, t, CachVai::KhongChiaDon).unwrap_or_else(|e| panic!("{e}"))).collect()
}

/// (1) Mỗi phép xoay đã khai đo lại từ `the_gioi` (so với cha) + góc ngữ nghĩa theo đầu khớp. Trả lệch max (°).
fn do_goc(k: &BoKhung, in_bang: bool) -> f64 {
    let mut max = 0.0f64;
    let dau = |w: &[Mat4], t: V| w[k.vrm_xuong(t).unwrap()].w_axis.truncate().as_dvec3();
    for t in tat_ca(k) {
        let w = tg(k, &t);
        let mut tong: std::collections::BTreeMap<usize, DMat4> = Default::default();
        for g in &t.ghi {
            let r = DMat4::from_axis_angle(g.truc.as_dvec3(), g.goc as f64);
            tong.entry(g.xuong).and_modify(|m| *m = r * *m).or_insert(r);
        }
        for (&b, &khai) in &tong {
            let cha = k.xuong[b].cha.map(|c| lech(k, &w, c)).unwrap_or(DMat4::IDENTITY);
            let (_, sai) = goc_xoay(cha.inverse() * lech(k, &w, b) * khai.inverse());
            max = max.max(sai.to_degrees());
        }
        // góc ngữ nghĩa (độ): khuỷu/gối tuyệt đối theo đầu 3 khớp, vai so với buông, háng so với nghỉ
        let mut ngu = Vec::new();
        let ba = |w: &[Mat4], a, b, c| (dau(w, b) - dau(w, a)).angle_between(dau(w, c) - dau(w, b)).to_degrees();
        let so = |s: &str| s.rsplit('_').next().and_then(|x| x.parse::<f64>().ok());
        for p in [false, true] {
            let v = |x: V| if p { x.doi_ben() } else { x };
            if t.ten.starts_with("khuyu_") {
                ngu.push((so(&t.ten).unwrap(), ba(&w, v(V::LeftUpperArm), v(V::LeftLowerArm), v(V::LeftHand))));
            }
            if ["goi_120", "ngoi_xom", "squat", "ngoi"].contains(&t.ten.as_str()) {
                let g = if t.ten == "goi_120" { 120.0 } else if t.ten == "ngoi" { 90.0 } else { 140.0 };
                ngu.push((g, ba(&w, v(V::LeftUpperLeg), v(V::LeftLowerLeg), v(V::LeftFoot))));
            }
            if t.ten.starts_with("vai_") || ["A", "T", "gio_tay_160"].contains(&t.ten.as_str()) {
                let g = match t.ten.as_str() { "A" => 45.0, "T" => 90.0, "gio_tay_160" => 160.0, x => so(&x.replace("_chia_don", "").replace("_cu", "")).unwrap() };
                ngu.push((g, (dau(&w, v(V::LeftLowerArm)) - dau(&w, v(V::LeftUpperArm))).angle_between(-DVec3::Y).to_degrees()));
            }
            if ["hang_90", "ngoi_xom", "squat", "ngoi"].contains(&t.ten.as_str()) {
                let g = if t.ten == "hang_90" || t.ten == "ngoi" { 90.0 } else { 120.0 };
                let (a, b) = (v(V::LeftUpperLeg), v(V::LeftLowerLeg));
                let nghi = k.dau(k.vrm_xuong(b).unwrap()) - k.dau(k.vrm_xuong(a).unwrap());
                ngu.push((g, (dau(&w, b) - dau(&w, a)).angle_between(nghi.as_dvec3()).to_degrees()));
            }
        }
        if t.ten.starts_with("co_") || t.ten.starts_with("van_than") || t.ten == "cui_40_quay_70" {
            let b = k.vrm_xuong(if t.ten.starts_with("van") { V::UpperChest } else { V::Head }).unwrap();
            // cúi 40° rồi quay 70°: góc tổng hợp = góc của R(y,70°)·R(x,40°)
            let q = DQuat::from_rotation_y(70f64.to_radians()) * DQuat::from_rotation_x(40f64.to_radians());
            let g = match t.ten.as_str() { "cui_40_quay_70" => q.to_axis_angle().1.to_degrees(), x if x.starts_with("van") => 45.0, _ => 40.0 };
            ngu.push((g, goc_xoay(lech(k, &w, b)).1.to_degrees()));
        }
        for &(khai, dd) in &ngu {
            max = max.max((khai - dd).abs());
        }
        if in_bang {
            println!("{:<18} khai/đo (°): {:?}", t.ten, ngu.iter().map(|(a, b)| format!("{a:.1}/{b:.4}")).collect::<Vec<_>>());
        }
    }
    max
}

#[test]
fn a_goc_do_lai_antonia_va_khung_gia() {
    let (k, _) = antonia();
    let m = do_goc(&k, true);
    println!("Antonia: lệch góc max = {m:.2e}°");
    assert!(m <= 0.5, "{m}");
    let m2 = do_goc(&doi_xung(&k), false);
    assert!(m2 <= 0.5, "{m2}");
    // khung giả của lõi: chỉ có tay trái → bộ 17 báo lỗi rõ ràng, khớp lẻ vẫn đúng góc
    let nv = xuong_kieu::kieu::gia::nhan_vat_gia(12, 25);
    let loi = bo_17(&nv).unwrap_err();
    println!("khung giả: {loi}");
    assert!(matches!(loi, LoiTuThe::ThieuXuong { .. }));
    for g in [45.0f32, 70.0, 90.0, 120.0, 140.0] {
        let t = gap_ban_le(&nv.khung, V::LeftLowerArm, g).unwrap();
        let b = nv.khung.vrm_xuong(V::LeftLowerArm).unwrap();
        let dd = goc_gap(&nv.khung, &tg(&nv.khung, &t), b).to_degrees();
        println!("khung giả khuỷu {g}: đo {dd:.4}");
        assert!((dd - g).abs() <= 0.5);
    }
    assert!(tu_the(&k, "la", CachVai::KhongChiaDon).is_err());
}

#[test]
fn b_truc_khuyu_lech_truc_tu_nhien() {
    let (k, _) = antonia();
    let mut max = 0.0f32;
    for ten in &TEN_17[..5] {
        let t = tu_the(&k, ten, CachVai::KhongChiaDon).unwrap();
        let w = tg(&k, &t);
        for v in [V::LeftLowerArm, V::RightLowerArm] {
            let (b, c) = (k.vrm_xuong(v).unwrap(), k.vrm_xuong(v).and_then(|b| k.xuong[b].cha).unwrap());
            let n = (w[b].w_axis - w[c].w_axis).truncate().cross(w[b].y_axis.truncate());
            max = max.max(n.angle_between(truc_ban_le_tu_nhien(&k, b)).to_degrees());
        }
    }
    println!("trục khuỷu lệch trục tự nhiên max = {max:.2e}°");
    assert!(max <= 1.0);
}

#[test]
fn c_doi_chieu_dap_an_python() {
    let (k, g) = antonia();
    let (mut vt, mut hg) = (0.0f32, 0.0f64);
    for ten in TEN_17 {
        // golden Python `nam_tay` = tư thế CŨ (đợt 13 cổng đổi ngón cái) → so bằng `nam_tay_cu`, tên ô vẫn `nam_tay`
        let t = voi_tu_the_cu(|| tu_the(&k, ten, CachVai::KhongChiaDon)).unwrap();
        let (w, vang) = (tg(&k, &t), g.mat4(&format!("ra.the_gioi.{ten}")).unwrap());
        let q = g.quat(&format!("vao.xoay.{ten}")).unwrap();
        let (mut v1, mut h1, mut q1) = (0.0f32, 0.0f64, 0.0f32);
        for b in 0..k.so_xuong() {
            v1 = v1.max((w[b].w_axis - vang[b].w_axis).truncate().length());
            h1 = h1.max(goc_xoay(w[b].as_dmat4() * vang[b].as_dmat4().inverse()).1.to_degrees());
            q1 = q1.max(t.xoay[b].angle_between(q[b]).to_degrees());
        }
        println!("{ten:<16} vị trí {v1:.2e} m, hướng {h1:.2e}°, xoay cục bộ {q1:.2e}°");
        (vt, hg) = (vt.max(v1), hg.max(h1));
    }
    assert!(vt <= 1e-4 && hg <= 0.1, "{vt} {hg}");
}

#[test]
fn d_doi_xung_guong() {
    let (k0, _) = antonia();
    let k = doi_xung(&k0);
    let s = DMat4::from_scale(DVec3::new(-1.0, 1.0, 1.0));
    let mut max = 0.0f64;
    for t in tat_ca(&k).into_iter().filter(|t| t.doi_xung) {
        let w = tg(&k, &t);
        for (i, x) in k.xuong.iter().enumerate() {
            let Some(r) = x.ten.strip_suffix(".L").and_then(|g| k.vi_tri(&format!("{g}.R"))) else { continue };
            let d = s * lech(&k, &w, i) * s - lech(&k, &w, r);
            max = max.max(d.to_cols_array().iter().fold(0.0f64, |a, v| a.max(v.abs())));
        }
    }
    println!("gương trái/phải lệch max = {max:.2e}");
    assert!(max <= 1e-5);
}

#[test]
fn e_tat_dinh() {
    let (k, _) = antonia();
    assert_eq!(tat_ca(&k), tat_ca(&k));
}
