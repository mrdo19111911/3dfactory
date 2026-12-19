//! (1) tư thế vai_150 so công thức `xuong-dong/src/xuong_don.rs` TỰ CHÉP (đọc file gốc) · (5) |V thân − 1| 17 tư thế.
use super::chung::{nvk, tu_the_gan};
use xuong_do_da::tu_the_chuan::vai_nhip::{do_goc_vai, vai_nhip_muc};
use xuong_do_da::tu_the_chuan::*;
use xuong_kieu::kieu::*;
use TenVrm as V;

const D: f64 = std::f64::consts::PI / 180.0;
fn mem(x: f64) -> f64 { let x = x.max(0.0); if x < 30.0 * D { x * x / (60.0 * D) } else { x - 15.0 * D } }
fn phan(g: f64, g0: f64, ng: f64, tl: f64, tran: f64) -> f64 { (tl * (mem(g - ng * D) - mem(g0 - ng * D))).min(tran * D) }

fn r0(k: &BoKhung, b: usize) -> DMat3 {
    let m = k.xuong[b].nghi.as_dmat4();
    let y = m.y_axis.truncate().normalize();
    let z0 = m.z_axis.truncate();
    let z = (z0 - z0.dot(y) * y).normalize();
    DMat3::from_cols(y.cross(z), y, z)
}
fn loc(r: DMat3, q: DQuat) -> Quat { let v = r.transpose() * DVec3::new(q.x, q.y, q.z); Quat::from_xyzw(v.x as f32, v.y as f32, v.z as f32, q.w as f32) }
fn glo(r: DMat3, l: Quat) -> DQuat { let v = r * DVec3::new(l.x as f64, l.y as f64, l.z as f64); DQuat::from_xyzw(v.x, v.y, v.z, l.w as f64) }
fn goc_nang(d: DVec3) -> f64 { (-d.y).clamp(-1.0, 1.0).acos() }

/// Theo `xuong_don.rs`: (xương đòn, xoay cục bộ), (cánh tay, xoay cục bộ), nâng đòn rad, lăn rad. q_tg lấy từ tư thế cũ (= golden).
pub fn tu_chep(k: &BoKhung, cu: &TuTheChuan, phai: bool, lan_bat: bool) -> ([(usize, Quat); 2], f64, f64) {
    let t = |x: V| if phai { x.doi_ben() } else { x };
    let (dn, ct, cg) = (k.vrm_xuong(t(V::LeftShoulder)).unwrap(), k.vrm_xuong(t(V::LeftUpperArm)).unwrap(), k.vrm_xuong(t(V::LeftLowerArm)).unwrap());
    let h = |b: usize| k.dau(b).as_dvec3();
    let d0 = (h(cg) - h(ct)).normalize();
    let e0 = goc_nang(d0);
    let q_tg = glo(r0(k, ct), cu.xoay[ct]);
    let g = goc_nang(q_tg * d0);
    let don = (h(ct) - h(dn)).normalize();
    let lan = if don.dot(DVec3::Y.cross(-DVec3::Z)) >= 0.0 { don } else { -don };
    let (gd, gl) = (phan(g, e0, 45.0, 0.15, 35.0), if lan_bat { phan(g, e0, 120.0, 0.17, 40.0) } else { 0.0 });
    let qd = DQuat::from_axis_angle(don.cross(DVec3::Y).normalize(), gd) * DQuat::from_axis_angle(lan, gl);
    ([(dn, loc(r0(k, dn), qd)), (ct, loc(r0(k, ct), qd.conjugate() * q_tg))], gd, gl)
}

/// Bản sao `t` với xoay các xương đã cho đổi (cập nhật cả TRS cục bộ).
pub fn thay(k: &BoKhung, t: &TuTheChuan, doi: &[(usize, Quat)]) -> TuTheChuan {
    let nghi = xuong_kieu::dong_hoc::nghi_cuc_bo(k);
    let mut o = t.clone();
    for &(b, q) in doi {
        o.xoay[b] = q;
        o.tu_the.cuc_bo[b].r = (nghi[b].r * q).normalize();
    }
    o
}

fn goc(a: Quat, b: Quat) -> f64 { 2.0 * (a.as_dquat().dot(b.as_dquat()).abs().min(1.0)).acos().to_degrees() }

#[test]
fn tu_the_vai_150_dung_xuong_don_tu_chep() {
    let nv = nvk();
    let k = &nv.khung;
    let moi = tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap();
    let cu = voi_vai_150_cu(|| tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap());
    let mut w = Vec::new();
    xuong_kieu::dong_hoc::the_gioi(k, &moi.tu_the, &mut w);
    for phai in [false, true] {
        let (doi, gd, gl) = tu_chep(k, &cu, phai, true);
        let lech: Vec<f64> = doi.iter().map(|&(b, q)| goc(q, moi.xoay[b])).collect();
        let (ct, cg) = (doi[1].0, k.vrm_xuong(if phai { V::RightLowerArm } else { V::LeftLowerArm }).unwrap());
        let nang = (w[cg].w_axis - w[ct].w_axis).truncate().as_dvec3().angle_between(-DVec3::Y).to_degrees();
        let g = do_goc_vai(k, &moi, phai).unwrap();
        println!("DO k3_tu_the {} nâng_đòn {:.4}° lăn {:.4}° | lệch tư thế cổng vs tự chép: đòn {:.5}° tay {:.5}° | tổng nâng {nang:.5}° | bảng đòn {:+.3?} tay {:+.3?} vượt {:.5}",
            if phai { "P" } else { "T" }, gd.to_degrees(), gl.to_degrees(), lech[0], lech[1], g.don, g.tay, g.vuot_do(phai));
        assert!(lech.iter().all(|&l| l < 1e-3), "lệch xuong_don {lech:?}");
        assert!((nang - 150.0).abs() < 1e-3);
        assert!(g.vuot_do(phai) < 1e-6);
        // thiếu goc_lan phải lệch rõ (phép thử cho chính test)
        let (doi0, _, _) = tu_chep(k, &cu, phai, false);
        println!("DO k3_tu_the_khong_lan lệch {:.3}°", goc(doi0[0].1, moi.xoay[doi0[0].0]));
        assert!(goc(doi0[0].1, moi.xoay[doi0[0].0]) > 1.0);
    }
    // gương: xoay THẾ GIỚI của cặp xương trái/phải đối xứng qua mặt x=0 (q=(x,y,z,w)→(x,−y,−z,w))
    let dq = |b: usize| DQuat::from_mat3(&DMat3::from_mat4(w[b].as_dmat4() * k.xuong[b].nghi.as_dmat4().inverse())).normalize();
    for (a, b) in [(V::LeftShoulder, V::RightShoulder), (V::LeftUpperArm, V::RightUpperArm)] {
        let (p, q) = (dq(k.vrm_xuong(a).unwrap()), dq(k.vrm_xuong(b).unwrap()));
        let guong = DQuat::from_xyzw(p.x, -p.y, -p.z, p.w);
        let l = 2.0 * guong.dot(q).abs().min(1.0).acos().to_degrees();
        println!("DO k3_guong {a:?} lệch {l:.4}°");
        assert!(l < 0.02, "gương {l}");
    }
}

/// (5) |V thân − 1| từng tư thế (đo trên da gắn của cổng); `tap` = tập tam giác.
fn v_than(nv: &NhanVat, tap: &[[u32; 3]], t: &TuTheChuan) -> f64 {
    let (d, _, _) = tu_the_gan(nv, t);
    (xuong_do_da::the_tich::the_tich_kin(&d, tap) / xuong_do_da::the_tich::the_tich_kin(&nv.dinh, tap) - 1.0).abs()
}

#[test]
fn v_than_17_tu_the_va_phuong_an_loai_don_vai() {
    let nv = nvk();
    let k = &nv.khung;
    let tam = xuong_do_da::the_tich_than::tam_than_chinh(&nv, xuong_do_da::the_tich_than::TI_LE_BO_MAC_DINH);
    let bo = bo_17(&nv).unwrap();
    let (mut max_khac, mut ten_khac, mut vai) = (0f64, "", 0f64);
    for t in &bo {
        let v = v_than(&nv, &tam, t);
        println!("DO k3_v_than {:<16} {v:.5}", t.ten);
        if t.ten == "vai_150" { vai = v } else if v > max_khac { (max_khac, ten_khac) = (v, TEN_17.iter().find(|n| **n == t.ten).unwrap()) }
    }
    println!("DO k3_v_than vai_150={vai:.6} | max 16 tư thế còn lại={max_khac:.6} ({ten_khac}) | nền cũ v5 0.004634 (x1.05={:.6})", 0.004634 * 1.05);
    // gate thật
    let kq = xuong_do_da::cong::chay_cong_k(&xuong_phu::cau_hinh::them_mac_dinh(&crate::chung_cong::antonia()).unwrap(), &crate::chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), xuong_do_da::kieu::CapCong::N, &Default::default());
    println!("DO k3_v_than cổng thật the_tich_than={:.6} nguong={:?} truot={:?}", kq.the_tich_than, kq.chung.nguong.the_tich_than, kq.chung.truot);
    assert!((kq.the_tich_than as f64 - vai).abs() < 2e-6);
    // vì sao 0,00958 → 0,01047: tách trục (arm×LEN vs don×LEN) và goc_lan
    let cu = voi_vai_150_cu(|| tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap());
    let moi = tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap();
    let mut b_khong_lan = moi.clone();
    for phai in [false, true] {
        let (d, _, _) = tu_chep(k, &cu, phai, false);
        b_khong_lan = thay(k, &b_khong_lan, &d);
    }
    let lech: f64 = b_khong_lan.xoay.iter().zip(&moi.xoay).map(|(a, b)| goc(*a, *b)).fold(0.0, f64::max);
    let c = vai_nhip_muc(k, 150.0, 13.5).unwrap();
    println!("DO k3_v_than_tach cũ(chỉ tay)={:.5} đòn-lệch-trục-cũ D=13.5={:.5} đúng-trục-không-lăn={:.5} đầy đủ(cổng)={vai:.5} (lệch xoay moi↔không_lăn {lech:.2}°)", v_than(&nv, &tam, &cu), v_than(&nv, &tam, &c), v_than(&nv, &tam, &b_khong_lan));
    // loại đỉnh có trọng số xương đòn/vai
    let da = nv.da.as_ref().unwrap();
    for (nhan, ds) in [("đòn", vec![V::LeftShoulder, V::RightShoulder]), ("đòn+cánh tay", vec![V::LeftShoulder, V::RightShoulder, V::LeftUpperArm, V::RightUpperArm])] {
        let bs: Vec<usize> = ds.iter().map(|&t| k.vrm_xuong(t).unwrap()).collect();
        let co = |v: u32| { let (xs, ws) = da.hang(v as usize); xs.iter().zip(ws).any(|(x, w)| *w > 0.0 && bs.contains(&(*x as usize))) };
        let tap: Vec<[u32; 3]> = tam.iter().filter(|t| !t.iter().any(|&v| co(v))).copied().collect();
        let (mut mx, mut mv, mut vv) = (0f64, "", 0f64);
        for t in &bo {
            let v = v_than(&nv, &tap, t);
            if t.ten == "vai_150" { vv = v } else if v > mx { (mx, mv) = (v, TEN_17.iter().find(|n| **n == t.ten).unwrap()) }
        }
        println!("DO k3_v_than_loai_{nhan}: tam giác còn {}/{} | vai_150 {vv:.5} | max còn lại {mx:.5} ({mv}) [lưới hở ở chỗ cắt: chỉ tham khảo]", tap.len(), tam.len());
    }
    assert!(max_khac <= 0.004634 * 1.05 + 1e-6, "16 tư thế khác vượt nền cũ");
}
