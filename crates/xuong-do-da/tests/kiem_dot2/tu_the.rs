//! DA-3.13 (tu_the_chuan.rs + phần thêm ở kieu.rs/gia.rs): góc đo lại từ ma trận thế giới TỰ TÍNH (FK riêng),
//! trục khuỷu, đáp án `lbs_antonia`, gương, lỗi, bộ 6.

use super::chung::*;
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::*;
use xuong_kieu::kieu::*;
use TenVrm as V;

fn antonia() -> (BoKhung, xuong_vang::kieu::Vang) {
    let g = mo("lbs_antonia");
    (khung_tu(&g, "vao.khung"), g)
}

/// FK riêng: w[i] = w[cha]·T·R·S của cuc_bo (f64).
fn fk(k: &BoKhung, t: &TuTheChuan) -> Vec<DMat4> {
    let mut w: Vec<DMat4> = Vec::new();
    for i in 0..k.so_xuong() {
        let l = t.tu_the.cuc_bo[i].ma_tran().as_dmat4();
        w.push(match k.xuong[i].cha { Some(c) => w[c] * l, None => l });
    }
    w
}

fn dau(w: &[DMat4], k: &BoKhung, v: V) -> DVec3 {
    w[k.vrm_xuong(v).unwrap()].w_axis.truncate()
}

fn dau_nghi(k: &BoKhung, v: V) -> DVec3 {
    k.xuong[k.vrm_xuong(v).unwrap()].nghi.w_axis.truncate().as_dvec3()
}

/// Xoay thế giới so với nghỉ của xương `v` (ma trận 3×3 thô, không ép dấu).
fn delta_m(w: &[DMat4], k: &BoKhung, v: V) -> DMat3 {
    let b = k.vrm_xuong(v).unwrap();
    DMat3::from_mat4(w[b] * k.xuong[b].nghi.as_dmat4().inverse())
}

/// Xoay thế giới so với nghỉ của xương `v` (quaternion, w ≥ 0).
fn delta(w: &[DMat4], k: &BoKhung, v: V) -> DQuat {
    let b = k.vrm_xuong(v).unwrap();
    let q = DQuat::from_mat3(&DMat3::from_mat4(w[b] * k.xuong[b].nghi.as_dmat4().inverse())).normalize();
    if q.w < 0.0 { -q } else { q }
}

fn do_goc(q: DQuat) -> f64 {
    q.to_axis_angle().1.to_degrees()
}

fn ba(w: &[DMat4], k: &BoKhung, a: V, b: V, c: V) -> f64 {
    (dau(w, k, b) - dau(w, k, a)).angle_between(dau(w, k, c) - dau(w, k, b)).to_degrees()
}

fn ben(v: V, phai: bool) -> V {
    if phai { v.doi_ben() } else { v }
}

#[test]
fn goc_do_lai_tu_ma_tran_the_gioi() {
    let (k, _) = antonia();
    let mut lech = 0.0f64;
    let mut ghi = |ten: &str, khai: f64, do_: f64| {
        let l = (khai - do_).abs();
        if l > 0.5 { println!("  !! {ten}: khai {khai} đo {do_:.4}"); }
        lech = lech.max(l);
    };
    for p in [false, true] {
        for g in [45.0, 70.0, 90.0, 120.0, 140.0] {
            let w = fk(&k, &tu_the(&k, &format!("khuyu_{g}"), CachVai::KhongChiaDon).unwrap());
            ghi(&format!("khuyu_{g}"), g, ba(&w, &k, ben(V::LeftUpperArm, p), ben(V::LeftLowerArm, p), ben(V::LeftHand, p)));
        }
        let t = |n: &str| fk(&k, &tu_the(&k, n, CachVai::KhongChiaDon).unwrap());
        let (u, l, f) = (ben(V::LeftUpperLeg, p), ben(V::LeftLowerLeg, p), ben(V::LeftFoot, p));
        ghi("goi_120", 120.0, ba(&t("goi_120"), &k, u, l, f));
        for (n, h, g) in [("hang_90", 90.0, f64::NAN), ("ngoi_xom", 120.0, 140.0), ("squat", 120.0, 140.0), ("ngoi", 90.0, 90.0)] {
            let w = t(n);
            let thang = (dau(&w, &k, l) - dau(&w, &k, u)).angle_between(dau_nghi(&k, l) - dau_nghi(&k, u)).to_degrees();
            ghi(&format!("{n} háng"), h, thang);
            if g.is_finite() { ghi(&format!("{n} gối"), g, ba(&w, &k, u, l, f)); }
        }
        for (n, g) in [("vai_90", 90.0), ("vai_150", 150.0), ("vai_90_chia_don", 90.0), ("vai_150_chia_don", 150.0), ("A", 45.0), ("T", 90.0), ("gio_tay_160", 160.0)] {
            let w = t(n);
            ghi(n, g, (dau(&w, &k, ben(V::LeftLowerArm, p)) - dau(&w, &k, ben(V::LeftUpperArm, p))).angle_between(-DVec3::Y).to_degrees());
        }
        let (w, h) = (t("van_cang_tay_90"), ben(V::LeftHand, p));
        ghi("van_cang_tay_90", 90.0, do_goc(delta(&w, &k, h)));
    }
    let t = |n: &str| fk(&k, &tu_the(&k, n, CachVai::KhongChiaDon).unwrap());
    for (n, truc) in [("co_cui_40", DVec3::X), ("co_ngua_40", -DVec3::X), ("co_xoay_40", DVec3::Y), ("co_nghieng_40", DVec3::Z)] {
        let w = t(n);
        let q = delta(&w, &k, V::Head);
        let (a, g) = q.to_axis_angle();
        ghi(n, 40.0, g.to_degrees());
        ghi(&format!("{n} trục"), 0.0, a.angle_between(truc).to_degrees().min(a.angle_between(-truc).to_degrees()) * 1.0);
        ghi(&format!("{n} cổ"), 20.0, do_goc(delta(&w, &k, V::Neck)));
    }
    let q = |n: &str| { let w = t(n); delta(&w, &k, V::Neck).to_axis_angle() };
    for (n, dau_goc) in [("van_than_45", 45.0), ("van_than_am_45", -45.0)] {
        let (a, g) = q(n);
        ghi(n, dau_goc, g.to_degrees() * a.dot(DVec3::Y).signum());
    }
    let (w, mong) = (t("cui_40_quay_70"), DQuat::from_rotation_y(70f64.to_radians()) * DQuat::from_rotation_x(40f64.to_radians()));
    ghi("cui_40_quay_70", 0.0, do_goc(delta(&w, &k, V::Head) * mong.inverse()));
    // nắm tay: góc cục bộ từng đốt so với cha
    // nắm tay: kiểm theo tư thế CŨ (20/35/45° ngón cái); tư thế mới của cổng (đợt 13) kiểm ở `kiem_doi_cong`
    let w = voi_nam_tay_cu(|| t("nam_tay"));
    for p in [false, true] {
        for (ngon, goc) in [([V::LeftIndexProximal, V::LeftIndexIntermediate, V::LeftIndexDistal], [80.0, 95.0, 65.0]), ([V::LeftLittleProximal, V::LeftLittleIntermediate, V::LeftLittleDistal], [80.0, 95.0, 65.0]), ([V::LeftThumbMetacarpal, V::LeftThumbProximal, V::LeftThumbDistal], [20.0, 35.0, 45.0])] {
            for i in 0..3 {
                let b = ben(ngon[i], p);
                let rel = if i == 0 { delta_m(&w, &k, b) } else { delta_m(&w, &k, ben(ngon[i - 1], p)).inverse() * delta_m(&w, &k, b) };
                let q = DQuat::from_mat3(&rel).normalize();
                ghi(&format!("nam_tay {} đốt {i}", ngon[0].ten()), goc[i], do_goc(if q.w < 0.0 { -q } else { q }));
            }
        }
    }
    println!("DA-3.13: lệch góc lớn nhất đo lại từ ma trận thế giới = {lech:.4}°");
    assert!(lech <= 0.5, "{lech}");
}

#[test]
fn truc_khuyu_va_goi_lech_truc_tu_nhien() {
    let (k, _) = antonia();
    let mut max = 0.0f64;
    for p in [false, true] {
        for (cha, b, con, ten) in [(V::LeftUpperArm, V::LeftLowerArm, V::LeftHand, "khuyu_90"), (V::LeftUpperLeg, V::LeftLowerLeg, V::LeftFoot, "goi_120")] {
            let (cha, b, con) = (ben(cha, p), ben(b, p), ben(con, p));
            let (u, v) = (dau_nghi(&k, b) - dau_nghi(&k, cha), dau_nghi(&k, con) - dau_nghi(&k, b));
            let n = u.cross(v).normalize();
            let w = fk(&k, &tu_the(&k, ten, CachVai::KhongChiaDon).unwrap());
            let (a, g) = delta(&w, &k, b).to_axis_angle();
            assert!(g.to_degrees() > 1.0);
            let sai = a.angle_between(n).to_degrees().min(a.angle_between(-n).to_degrees());
            let tn = xuong_kieu::khop_tn::truc_ban_le_tu_nhien(&k, k.vrm_xuong(b).unwrap()).as_dvec3();
            let sai2 = n.angle_between(tn).to_degrees();
            println!("{ten} {}: trục thật lệch cross(trên, dưới) {sai:.4}°; khop_tn lệch cross {sai2:.4}°", if p { "phải" } else { "trái" });
            max = max.max(sai).max(sai2);
        }
    }
    assert!(max <= 1.0, "{max}");
}

#[test]
fn doi_chieu_dap_an_lbs_antonia_17_tu_the() {
    let (k, g) = antonia();
    let ten: Vec<String> = g.chuoi("vao.tu_the.ten").unwrap();
    assert_eq!(ten.len(), 17);
    let mut tat_ca = Vec::new();
    for n in &ten {
        let vang = mat4s(&g, &format!("ra.the_gioi.{n}"));
        // golden Python = tư thế cũ (nắm tay, vai_150): dựng bằng `voi_tu_the_cu` (đợt 13)
        let w = fk(&k, &voi_tu_the_cu(|| tu_the(&k, n, CachVai::KhongChiaDon).unwrap()));
        let (mut dv, mut gx) = (0.0f64, 0.0f64);
        for i in 0..k.so_xuong() {
            dv = dv.max((w[i].w_axis.truncate() - vang[i].w_axis.truncate()).length());
            let r = DQuat::from_mat3(&DMat3::from_mat4(w[i])).normalize() * DQuat::from_mat3(&DMat3::from_mat4(vang[i])).normalize().inverse();
            gx = gx.max(do_goc(if r.w < 0.0 { -r } else { r }));
        }
        println!("{n:<18} lệch vị trí xương max {dv:.2e} m, lệch xoay max {gx:.4}°");
        tat_ca.push((n.clone(), dv, gx));
    }
    for (n, dv, gx) in &tat_ca {
        if n.starts_with("vai_") {
            assert!(*dv <= 1e-4 && *gx <= 0.01, "{n}: {dv} m {gx}°");
        }
    }
    let ngoai: Vec<_> = tat_ca.iter().filter(|(_, dv, gx)| *dv > 1e-4 || *gx > 0.05).map(|x| x.0.clone()).collect();
    println!("tư thế lệch golden > 1e-4 m hoặc 0,05°: {ngoai:?}");
    assert!(ngoai.is_empty(), "{ngoai:?}");
}

#[test]
fn doi_xung_tren_khung_guong_va_loi() {
    let (k, _) = antonia();
    let s = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    let mut xs = k.xuong.clone();
    for l in V::TAT_CA.iter().copied().filter(|t| t.ten().starts_with("left")) {
        if let (Some(bl), Some(br)) = (k.vrm_xuong(l), k.vrm_xuong(l.doi_ben())) {
            xs[br].nghi = s * k.xuong[bl].nghi * s;
            xs[br].dai = k.xuong[bl].dai;
        }
    }
    let km = BoKhung::moi(xs, k.ten_vrm.clone()).unwrap();
    let (mut n_doi, mut max) = (0, 0.0f64);
    for n in TEN_17.iter().chain(&TEN_6_TOC).chain(&TEN_BIEN_THE) {
        let t = tu_the(&km, n, CachVai::KhongChiaDon).unwrap();
        let w = fk(&km, &t);
        if !t.doi_xung { continue; }
        n_doi += 1;
        for l in V::TAT_CA.iter().copied().filter(|t| t.ten().starts_with("left")) {
            if km.vrm_xuong(l).is_none() || km.vrm_xuong(l.doi_ben()).is_none() { continue; }
            let (a, b) = (dau(&w, &km, l), dau(&w, &km, l.doi_ben()));
            max = max.max((DVec3::new(-a.x, a.y, a.z) - b).length());
        }
    }
    println!("{n_doi} tư thế đối xứng trên khung gương: lệch vị trí trái/phải max {max:.2e} m");
    assert!(n_doi >= 10 && max < 1e-5);
    // lỗi: tên lạ, thiếu xương VRM, xương bản lề không có cha; tất định
    assert!(matches!(tu_the(&k, "khong_co", CachVai::KhongChiaDon), Err(LoiTuThe::TenLa(_))));
    let thieu: Vec<_> = k.ten_vrm.iter().copied().filter(|(t, _)| *t != V::Neck).collect();
    let kt = BoKhung::moi(k.xuong.clone(), thieu).unwrap();
    assert!(matches!(tu_the(&kt, "co_cui_40", CachVai::KhongChiaDon), Err(LoiTuThe::ThieuXuong { .. })));
    assert!(tu_the(&kt, "khuyu_90", CachVai::KhongChiaDon).is_ok());
    let mut xs = k.xuong.clone();
    xs[k.vrm_xuong(V::LeftLowerArm).unwrap()].cha = None;
    let kc = BoKhung::moi(xs, k.ten_vrm.clone()).unwrap();
    assert!(matches!(tu_the(&kc, "khuyu_90", CachVai::KhongChiaDon), Err(LoiTuThe::KhongCoCha { .. })));
    assert_eq!(tu_the(&k, "ngoi_xom", CachVai::KhongChiaDon).unwrap(), tu_the(&k, "ngoi_xom", CachVai::KhongChiaDon).unwrap());
}

#[test]
fn bo_17_bo_6_va_kieu_them() {
    let (k, _) = antonia();
    let nv = NhanVat { khung: k, ..Default::default() };
    let (b17, b6) = (bo_17(&nv).unwrap(), bo_6_toc(&nv).unwrap());
    assert_eq!(b17.iter().map(|t| t.ten.as_str()).collect::<Vec<_>>(), TEN_17.to_vec());
    assert_eq!(b6.iter().map(|t| t.ten.as_str()).collect::<Vec<_>>(), TEN_6_TOC.to_vec());
    assert!(b17.iter().chain(&b6).all(|t| t.tu_the.cuc_bo.len() == 54 && t.tu_the.hinh.is_empty() && t.xoay.len() == 54 && !t.vung.is_empty()));
    // vai chia đòn: xương đòn xoay khác 0, không chia thì đòn đứng yên
    let a = tu_the(&nv.khung, "vai_90", CachVai::KhongChiaDon).unwrap();
    let b = tu_the(&nv.khung, "vai_90", CachVai::ChiaDon).unwrap();
    let don = nv.khung.vrm_xuong(V::LeftShoulder).unwrap();
    assert!(a.xoay[don].angle_between(Quat::IDENTITY) < 1e-6 && b.xoay[don].angle_between(Quat::IDENTITY) > 0.1);
    // kiểu thêm ở kieu.rs dùng được và Default hợp lý
    let q = KetQuaChung::default();
    assert!(q.truot.is_empty() && q.cat_k.is_none() && q.nguong == NguongChung::default());
    assert_eq!(KetQuaCatK::default().k, 0);
    assert_eq!(CapCong::default(), CapCong::N);
}
