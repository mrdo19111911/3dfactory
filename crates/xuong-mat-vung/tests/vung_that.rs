//! MAT-5.1 / 5.4 / 5.5 trên dữ liệu thật (Antonia, dáng gốc): dựng ba vùng qua `VungMat::dung`, lấy lưới qua
//! `xuong_mat::tron` (đúng đường trộn), đo ĐỘC LẬP (`do_vung`) và khẳng định: biên độ ≥ ngưỡng `bien_do.rs`,
//! đối xứng p95 ≤ 0,1 / max ≤ 0,3 mm, rò ngoài vùng ≤ 0,05 mm trên MỌI đỉnh, không NaN, w = 0,5 ra nửa,
//! 0 cặp tam giác da cắt nhau MỚI (so lưới nghỉ) ở từng núm và tổ hợp, phồng má không dời môi.
//! Bảng: `cargo test -p xuong-mat-vung --release --test vung_that -- --nocapture`.

mod do_vung;
#[path = "nap_moi/mod.rs"]
mod nap_moi;

use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{bang_nguong, combo_20_chi_tiet, dat_tieu_chi, DOI_XUNG_MAX_MM, DOI_XUNG_P95_MM, RO_NGOAI_VUNG_MM, XUYEN_MOI_MM};
use xuong_mat::doi_xung::p95_max;
use xuong_mat::kieu::{Muc, NutArkit, RaVung, VaoVung, VungMat};
use xuong_mat::tron::tron;
use xuong_mat_vung::{ma::VungMa, may::VungMay, mui::VungMui};
use NutArkit::*;

/// Độ dời tối đa (mm) của đỉnh gờ môi khi cheekPuff: coi như không dời (sai số f32).
const MOI_DUNG_YEN_MM: f32 = 1e-3;

/// Cách đo biên độ tại mốc: độ dài dời, thành phần lên (+y), thành phần theo pháp tuyến ra ngoài (`Phap`), độ LÕM
/// = thành phần ngược pháp tuyến đỉnh thô tại mốc (`Lom`).
#[derive(Clone, Copy)]
enum Cach { DoDai, Len, Phap, Lom }

/// (núm, tên khớp mốc, cách đo, bán kính vùng mm quanh mốc — ngoài đó là "ngoài vùng").
fn bang_ca() -> Vec<(NutArkit, Vec<String>, Cach, f32)> {
    let may = |b: &str| ["joint_brow.T.{B}_tail", "joint_brow.T.{B}.001_tail", "joint_brow.T.{B}.002_tail"].map(|m| m.replace("{B}", b)).to_vec();
    let v = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    vec![
        (BrowDownLeft, may("L"), Cach::DoDai, 40.0),
        (BrowDownRight, may("R"), Cach::DoDai, 40.0),
        (BrowInnerUp, v(&["joint_brow.T.L.002_tail", "joint_brow.T.R.002_tail"]), Cach::DoDai, 40.0),
        (BrowOuterUpLeft, v(&["joint_brow.T.L_tail"]), Cach::DoDai, 40.0),
        (BrowOuterUpRight, v(&["joint_brow.T.R_tail"]), Cach::DoDai, 40.0),
        (NoseSneerLeft, v(&["joint_nose.L_tail"]), Cach::Len, 30.0),
        (NoseSneerRight, v(&["joint_nose.R_tail"]), Cach::Len, 30.0),
        (CheekSquintLeft, v(&["joint_cheek.T.L_tail"]), Cach::Len, 40.0),
        (CheekSquintRight, v(&["joint_cheek.T.R_tail"]), Cach::Len, 40.0),
        (CheekPuff, v(&["joint_cheek.B.L_tail", "joint_cheek.B.R_tail"]), Cach::Phap, 45.0),
        (MouthDimpleLeft, v(&["joint_lip.T.L.001_tail"]), Cach::Lom, 35.0),
        (MouthDimpleRight, v(&["joint_lip.T.R.001_tail"]), Cach::Lom, 35.0),
        (MouthStretchLeft, v(&["joint_lip.T.L.001_tail"]), Cach::DoDai, 35.0),
        (MouthStretchRight, v(&["joint_lip.T.R.001_tail"]), Cach::DoDai, 35.0),
    ]
}

struct Bo<'a> {
    nen: &'a [Vec3],
    vung: [&'a dyn VungMat; 3],
    ra: &'a [RaVung],
}

impl Bo<'_> {
    /// Delta (m) toàn lưới với các núm `w`.
    fn delta(&self, nut: &[(NutArkit, f32)]) -> Vec<Vec3> {
        let mut w = [0.0f32; 52];
        nut.iter().for_each(|(n, k)| w[n.chi_so()] = *k);
        let mut out = vec![Vec3::ZERO; self.nen.len()];
        tron(&self.vung, self.ra, &w, self.nen, &mut out);
        out.iter().zip(self.nen).map(|(a, b)| *a - *b).collect()
    }
}

#[test]
fn may_mui_ma_that() {
    let Some(du) = nap_moi::nap() else { return };
    let nen = du.nv.dinh.clone();
    let (n, tam) = (nen.len(), du.nv.tam.clone());
    let vao = VaoVung { luoi: &du.nv, nen_goc: &nen, l3: &[], nhom: &du.nhom, khop: &du.khop, muc: Muc::Phim };
    let vung: [&dyn VungMat; 3] = [&VungMay, &VungMui, &VungMa];
    let ra: Vec<RaVung> = vung.iter().map(|v| {
        let t0 = std::time::Instant::now();
        let r = v.dung(&vao).expect("dựng vùng");
        println!("dựng {:?}: {:.0} ms, {} hình sửa", v.ten(), t0.elapsed().as_secs_f64() * 1e3, r.sua.len());
        r
    }).collect();
    let bo = Bo { nen: &nen, vung, ra: &ra };
    let da = do_vung::la_da(n, &tam);
    let phap = do_vung::phap(&nen, &tam);
    let nghi = do_vung::cap_cat(&nen, &tam, &vec![true; n]);
    println!("lưới nghỉ: {} cặp tam giác da cắt nhau sẵn", nghi.len());
    let cap = do_vung::guong(&nen, 5e-4);
    let bang = bang_nguong();
    let mut hong = Vec::new();
    let mut truong = std::collections::HashMap::new();
    println!("{:<18} {:<26} {:>8} {:>7} {:>5} | {:>8} {:>6} | {:>9} {:>5}", "núm", "đại lượng", "ngưỡng", "đo mm", "đạt", "rò mm", "đỉnh", "lệch 0,5", "cắt+ / sâu mm");
    for (nut, ten, cach, r_vung) in bang_ca() {
        let moc: Vec<u32> = ten.iter().map(|t| do_vung::moc(&du.khop, &nen, &da, t)).collect();
        let d = bo.delta(&[(nut, 1.0)]);
        let nua = bo.delta(&[(nut, 0.5)]);
        let lech_nua = (0..n).map(|i| nua[i].distance(d[i] * 0.5)).fold(0.0f32, f32::max) * 1e3;
        let huu_han = d.iter().chain(&nua).all(|v| v.is_finite());
        // Chiều "ra ngoài" của pháp tuyến: xa trung điểm các mốc (hai giữa má → trong khoang miệng). Bản đầu lấy tâm
        // MỌI đỉnh da: lưới Antonia cả người nên tâm ở bụng (y ≈ 1,10 m) → chiều lật, che mất má hóp (MAT-7.2).
        let giua = moc.iter().map(|&i| nen[i as usize]).sum::<Vec3>() / moc.len() as f32;
        let so: f32 = moc.iter().map(|&i| {
            let (i, v) = (i as usize, d[i as usize]);
            match cach {
                Cach::DoDai => v.length(),
                Cach::Len => v.y,
                // Pháp tuyến đỉnh THÔ (chiều quấn tam giác, không làm mượt): cùng thước với cheekPuff.
                Cach::Lom => -v.dot(phap[i]),
                Cach::Phap => v.dot(if phap[i].dot(nen[i] - giua) < 0.0 { -phap[i] } else { phap[i] }),
            }
        }).fold(f32::MAX, f32::min) * 1e3;
        let ngoai = |i: usize| moc.iter().all(|&m| nen[m as usize].distance(nen[i]) * 1e3 > r_vung);
        let ro = (0..n).filter(|&i| ngoai(i)).map(|i| d[i].length()).fold(0.0f32, f32::max) * 1e3;
        let dong_dinh: Vec<bool> = d.iter().map(|v| v.length() > 1e-6).collect();
        let bien: Vec<Vec3> = (0..n).map(|i| nen[i] + d[i]).collect();
        let (cat_moi, sau) = xuyen_moi(&bien, &tam, &dong_dinh, &nghi);
        let dong = &bang[nut.chi_so()];
        let dat = dat_tieu_chi(&dong.chinh, so) == Some(true);
        if matches!(cach, Cach::Lom) {
            println!("DO vung_lum_{}_mm={so:.4} mm", nut.ten());
            println!("lúm {}: lõm theo pháp tuyến đỉnh thô {so:.3} mm (ngưỡng 3 mm, dư {:.1} %)", nut.ten(), (so / 3.0 - 1.0) * 100.0);
        }
        println!("DO vung_do_{}_mm={so:.4} mm", nut.ten());
        println!("DO vung_ro_{}_mm={ro:.4} mm", nut.ten());
        println!("{:<18} {:<26} {:>8} {:>7.2} {:>5} | {:>8.4} {:>6} | {:>9.1e} {:>5} / {:.3}", nut.ten(), dong.chinh.do_gi, format!("{:?}", dong.chinh.nguong), so,
            if dat { "đạt" } else { "HỎNG" }, ro, dong_dinh.iter().filter(|&&x| x).count(), lech_nua, cat_moi, sau);
        if !dat || ro > RO_NGOAI_VUNG_MM || !huu_han || lech_nua > 1e-3 || sau > XUYEN_MOI_MM {
            hong.push(nut);
        }
        truong.insert(nut, d);
    }
    hong.extend(kiem_doi_xung(&cap, &truong));
    hong.extend(kiem_moi_mim(&bo, &du.khop, &nen, &da));
    hong.extend(kiem_to_hop(&bo, &nen, &tam, &nghi));
    assert!(hong.is_empty(), "chưa đạt: {hong:?}");
}

/// Đối xứng: cặp L/R so d_L(i) với gương d_R(gương i); núm giữa so với chính nó.
fn kiem_doi_xung(cap: &[Option<usize>], t: &std::collections::HashMap<NutArkit, Vec<Vec3>>) -> Vec<NutArkit> {
    let lat = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
    let cac = [(BrowDownLeft, BrowDownRight), (BrowOuterUpLeft, BrowOuterUpRight), (BrowInnerUp, BrowInnerUp), (NoseSneerLeft, NoseSneerRight),
        (CheekSquintLeft, CheekSquintRight), (CheekPuff, CheekPuff), (MouthDimpleLeft, MouthDimpleRight), (MouthStretchLeft, MouthStretchRight)];
    let mut hong = Vec::new();
    let (mut dx_p95, mut dx_max) = (0.0f32, 0.0f32);
    for (l, r) in cac {
        let (dl, dr) = (&t[&l], &t[&r]);
        let mut e: Vec<f32> = (0..dl.len()).filter_map(|i| {
            let j = cap[i]?;
            (dl[i].length() + dr[j].length() > 1e-7).then(|| dl[i].distance(lat(dr[j])) * 1e3)
        }).collect();
        let so = e.len();
        let (p95, max) = p95_max(&mut e);
        (dx_p95, dx_max) = (dx_p95.max(p95), dx_max.max(max));
        println!("đối xứng {l:?}/{r:?}: {so} đỉnh, p95 {p95:.4} mm, max {max:.4} mm");
        if p95 > DOI_XUNG_P95_MM || max > DOI_XUNG_MAX_MM {
            hong.push(l);
        }
    }
    println!("DO vung_dx_p95_mm={dx_p95:.4} mm");
    println!("DO vung_dx_max_mm={dx_max:.4} mm");
    let bo_cap = cap.iter().filter(|c| c.is_none()).count();
    println!("đỉnh không có cặp gương (0,5 mm): {bo_cap}/{}", cap.len());
    hong
}

/// Phồng má "môi mím": đỉnh gần gờ môi (≤ 4 mm quanh chuỗi mốc môi) không được dời (≤ 0,05 mm).
fn kiem_moi_mim(bo: &Bo, khop: &xuong_mat::kieu::KhopRigify, nen: &[Vec3], da: &[bool]) -> Vec<NutArkit> {
    let ten = ["joint_lip.T.R.001_tail", "joint_lip.T.R_tail", "joint_lip.T.L_head", "joint_lip.T.L_tail", "joint_lip.T.L.001_tail", "joint_lip.B.L_tail", "joint_lip.B.L_head", "joint_lip.B.R_tail"];
    let p: Vec<Vec3> = ten.iter().map(|t| khop.tim(t).expect("khớp môi").vi_tri(nen)).collect();
    let doan = |q: Vec3, a: Vec3, b: Vec3| {
        let t = ((q - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
        q.distance(a + (b - a) * t)
    };
    let gan_moi = |q: Vec3| (0..p.len()).any(|k| doan(q, p[k], p[(k + 1) % p.len()]) < 0.004);
    let d = bo.delta(&[(CheekPuff, 1.0)]);
    let moi: Vec<usize> = (0..nen.len()).filter(|&i| da[i] && gan_moi(nen[i])).collect();
    let lon = moi.iter().map(|&i| d[i].length()).fold(0.0f32, f32::max) * 1e3;
    println!("cheekPuff, môi mím: {} đỉnh gờ môi dời lớn nhất {lon:.6} mm (≤ {RO_NGOAI_VUNG_MM}; môi không dời: ≤ {MOI_DUNG_YEN_MM})", moi.len());
    // "Môi mím" = môi đứng yên (quyết 2026-12-11): mặt nạ né môi phải cho dời ≈ 0 (không chỉ ≤ rò 0,05 mm).
    if lon > RO_NGOAI_VUNG_MM || lon > MOI_DUNG_YEN_MM { vec![CheekPuff] } else { vec![] }
}

/// Tổ hợp: combo 20 chỉ gồm núm của ba vùng này, thêm vài tổ hợp chéo; 0 cặp cắt mới, hữu hạn.
fn kiem_to_hop(bo: &Bo, nen: &[Vec3], tam: &[[u32; 3]], nghi: &std::collections::HashSet<(usize, usize)>) -> Vec<NutArkit> {
    let cua_ta = |n: NutArkit| bang_ca().iter().any(|c| c.0 == n);
    let mut ds: Vec<(String, Vec<(NutArkit, f32)>)> = combo_20_chi_tiet().into_iter().filter(|c| c.nut.iter().all(|x| cua_ta(x.0))).map(|c| (c.ten.to_string(), c.nut)).collect();
    ds.push(("phồng + lúm + kéo hai bên".into(), vec![(CheekPuff, 1.0), (MouthDimpleLeft, 1.0), (MouthDimpleRight, 1.0), (MouthStretchLeft, 1.0), (MouthStretchRight, 1.0)]));
    ds.push(("nheo + nhăn mũi + hạ mày (trái)".into(), vec![(CheekSquintLeft, 1.0), (NoseSneerLeft, 1.0), (BrowDownLeft, 1.0)]));
    ds.push(("cả 14 núm".into(), bang_ca().iter().map(|c| (c.0, 1.0)).collect()));
    let mut hong = Vec::new();
    let mut sau_max = 0.0f32;
    for (ten, nut) in ds {
        let d = bo.delta(&nut);
        let dong: Vec<bool> = d.iter().map(|v| v.length() > 1e-6).collect();
        let bien: Vec<Vec3> = (0..nen.len()).map(|i| nen[i] + d[i]).collect();
        let (moi, sau) = xuyen_moi(&bien, tam, &dong, nghi);
        sau_max = sau_max.max(sau);
        println!("DO vung_to_hop_sau_mm={sau_max:.4} mm");
        println!("tổ hợp {ten}: {moi} cặp cắt mới, sâu nhất {sau:.3} mm");
        if sau > XUYEN_MOI_MM || !d.iter().all(|v| v.is_finite()) {
            hong.push(nut[0].0);
        }
    }
    hong
}


/// Xuyên THÊM (cách người dùng chốt cho MAT-5.6, dùng lại ở đây): các cặp tam giác da cắt nhau mới so với lưới
/// nghỉ, đo kiểu cạnh–tam giác; trả (số cặp mới, độ sâu lớn nhất mm).
fn xuyen_moi(bien: &[Vec3], tam: &[[u32; 3]], dong: &[bool], nghi: &std::collections::HashSet<(usize, usize)>) -> (usize, f32) {
    let moi: Vec<(usize, usize)> = do_vung::cap_cat(bien, tam, dong).difference(nghi).copied().collect();
    let sau = moi.iter().map(|&(a, b)| do_vung::do_sau(bien, tam[a], tam[b])).fold(0.0f32, f32::max) * 1e3;
    (moi.len(), sau)
}
