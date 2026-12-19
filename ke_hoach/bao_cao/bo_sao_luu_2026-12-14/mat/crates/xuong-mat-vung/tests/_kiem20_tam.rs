//! FILE TẠM của người kiểm đợt 20 (bản chép `ham_that.rs` với lưới w nhỏ) — ĐÃ TẮT bằng `cfg(any())` để không
//! chạy trong `cargo test`/cổng; chờ người dùng cho phép xoá.
#![cfg(any())]
//! MAT-5.7 trên dữ liệu thật (Antonia, dáng gốc, có răng + lưỡi): dựng `VungHam`, trộn bằng `xuong_mat::tron`, đo
//! ĐỘC LẬP (`do_ham`, `do_vung`).
//! - `ham_that` (lời tiêu chuẩn MAT-5.7): khe răng cửa, góc, tâm quay so bản lề Beyron từ mốc tragus, dời trước,
//!   xoay ngang, giới hạn 25°, răng dưới cứng / răng trên đứng yên ở w ∈ {0,25; 0,5; 0,75; 1}, đối xứng.
//! - `ham_xuyen_that` (ngưỡng chung các vùng): rò ngoài vùng ≤ 0,05 mm, xuyên MỚI (cạnh–tam giác, so lưới nghỉ, da +
//!   răng + lưỡi) sâu > 0,1 mm = 0 cặp ở cùng 4 hệ số; in thêm giãn cạnh da (tham khảo cho MAT-6.3).
//!
//! Bảng: `cargo test -p xuong-mat-vung --release --test ham_that -- --nocapture --test-threads 1`.

mod do_ham;
#[allow(dead_code)]
mod do_vung;
mod nap_ham;
#[path = "nap_moi/mod.rs"]
mod nap_moi;

use do_ham::{ban_le_beyron, cung, kc_yz, mep};
use std::collections::HashSet;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{DOI_XUNG_MAX_MM, DOI_XUNG_P95_MM, RO_NGOAI_VUNG_MM, XUYEN_MOI_MM};
use xuong_mat::doi_xung::p95_max;
use xuong_mat::kieu::{Muc, NutArkit, RaVung, VaoVung};
use xuong_mat::tron::tron;
use xuong_mat_vung::ham::{dung_ham, VungHam};
use xuong_mat_vung::ham_kieu::{HinhHam, ThamSoHam};
use NutArkit::*;

struct Bo<'a> {
    nen: &'a [Vec3],
    ra: &'a RaVung,
}

impl Bo<'_> {
    fn delta(&self, nut: &[(NutArkit, f32)]) -> Vec<Vec3> {
        let mut w = [0.0f32; 52];
        nut.iter().for_each(|(n, k)| w[n.chi_so()] = *k);
        let mut out = vec![Vec3::ZERO; self.nen.len()];
        tron(&[&VungHam], std::slice::from_ref(self.ra), &w, self.nen, &mut out);
        out.iter().zip(self.nen).map(|(a, b)| *a - *b).collect()
    }
}

/// Loại tam giác theo mảnh nguồn: da, răng dưới, răng trên, lưỡi, nối (đỉnh thuộc nhiều mảnh).
const LOAI: [&str; 5] = ["da", "dưới", "trên", "lưỡi", "nối"];

/// Xuyên mới so lưới nghỉ: (số cặp, số cặp da–da, độ sâu lớn nhất mm, số cặp sâu > ngưỡng, đếm cặp sâu theo loại),
/// KHÔNG tính cặp miễn (tam giác nối hai hàm `noi` × tam giác răng trên; 2026-12-12, người dùng: 'Có, miễn đếm + in
/// số riêng'); cặp miễn trả riêng: (số cặp, số cặp sâu > ngưỡng, sâu nhất mm).
type Mien = (usize, usize, f32);
fn xuyen(bien: &[Vec3], tam: &[[u32; 3]], d: &[Vec3], nghi: &HashSet<(usize, usize)>, loai: &[u8], noi: &[bool]) -> (usize, usize, f32, usize, String, Mien) {
    let dong: Vec<bool> = d.iter().map(|v| v.length() > 1e-7).collect();
    let tat: Vec<(usize, usize)> = do_vung::cap_cat(bien, tam, &dong).difference(nghi).copied().collect();
    let la_mien = |&(a, b): &(usize, usize)| (noi[a] && loai[b] == 2) || (noi[b] && loai[a] == 2);
    let sau_mien: Vec<f32> = tat.iter().filter(|c| la_mien(c)).map(|&(a, b)| do_vung::do_sau(bien, tam[a], tam[b]) * 1e3).collect();
    let mien = (sau_mien.len(), sau_mien.iter().filter(|&&s| s > XUYEN_MOI_MM).count(), sau_mien.iter().copied().fold(0.0, f32::max));
    let moi: Vec<(usize, usize)> = tat.into_iter().filter(|c| !la_mien(c)).collect();
    let sau: Vec<f32> = moi.iter().map(|&(a, b)| do_vung::do_sau(bien, tam[a], tam[b]) * 1e3).collect();
    let da_da = moi.iter().filter(|&&(a, b)| loai[a] == 0 && loai[b] == 0).count();
    let mut dem = std::collections::BTreeMap::<String, usize>::new();
    for (&(a, b), _) in moi.iter().zip(&sau).filter(|x| *x.1 > XUYEN_MOI_MM) {
        let (x, y) = (loai[a].min(loai[b]) as usize, loai[a].max(loai[b]) as usize);
        *dem.entry(format!("{}–{}", LOAI[x], LOAI[y])).or_default() += 1;
    }
    let mut chuoi = dem.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ");
    let sau_da = moi.iter().zip(&sau).filter(|(c, _)| loai[c.0] == 0 && loai[c.1] == 0).max_by(|a, b| a.1.total_cmp(b.1));
    if let Some((c, s)) = sau_da.filter(|x| *x.1 > XUYEN_MOI_MM) {
        chuoi += &format!("; da–da sâu nhất {s:.3} mm ở {:.1?} mm (nghỉ)", (bien[tam[c.0][0] as usize] - d[tam[c.0][0] as usize]) * 1e3);
    }
    (moi.len(), da_da, sau.iter().copied().fold(0.0, f32::max), sau.iter().filter(|&&s| s > XUYEN_MOI_MM).count(), chuoi, mien)
}

/// Tỉ số giãn cạnh da lớn nhất và số cạnh giãn > 2×.
fn gian_canh(nen: &[Vec3], d: &[Vec3], tam: &[[u32; 3]]) -> (f32, usize) {
    let canh: HashSet<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    let r: Vec<f32> = canh.iter().map(|&(a, b)| {
        let (a, b) = (a as usize, b as usize);
        (nen[a] + d[a]).distance(nen[b] + d[b]) / nen[a].distance(nen[b]).max(1e-9)
    }).collect();
    (r.iter().copied().fold(0.0, f32::max), r.iter().filter(|&&x| x > 2.0).count())
}

struct Chuan {
    dl: nap_ham::DuLieuHam,
    nen: Vec<Vec3>,
    ra: RaVung,
    h: HinhHam,
}

fn chuan_bi() -> Option<Chuan> {
    let dl = nap_ham::nap()?;
    let nen = dl.du.nv.dinh.clone();
    let vao = VaoVung { luoi: &dl.du.nv, nen_goc: &nen, l3: &[], nhom: &dl.du.nhom, khop: &dl.du.khop, muc: Muc::Phim };
    let t0 = std::time::Instant::now();
    let (ra, h) = dung_ham(&vao, &ThamSoHam::default()).expect("dựng vùng hàm");
    println!("dựng vùng hàm: {:.1} ms", t0.elapsed().as_secs_f64() * 1e3);
    Some(Chuan { dl, nen, ra, h })
}

const W4: [f32; 12] = [0.0125, 0.025, 0.0325, 0.04, 0.0475, 0.05, 0.055, 0.06, 0.07, 0.08, 0.09, 0.095];
/// Vùng chạm của lưỡi (mm): đỉnh lưỡi ở dáng cứng cách điểm chạm gần nhất (đỉnh răng trên; khi trượt ngang thêm
/// đỉnh tam giác nối hai hàm ở dáng hiện tại) ≤ `VUNG_CHAM_MM`.
const VUNG_CHAM_MM: f32 = 5.0;
/// Trần lệch lưỡi trong vùng chạm (mm): jawForward 2 (người dùng: 'Có, 2 mm, lượt cuối'), jawLeft/Right 1
/// ('Cho lưỡi biến dạng ≤ 1 mm'), 2026-12-12.
const TRAN_LUOI_TRUOC_MM: f32 = 2.0;
const TRAN_LUOI_NGANG_MM: f32 = 1.0;

/// Lệch lưỡi khỏi chuyển động cứng `c` (mm): (max trong vùng chạm, max ngoài vùng).
fn lech_vung(nen: &[Vec3], bien: &[Vec3], luoi: &[u32], cham: &[Vec3], c: &do_ham::Cung) -> (f32, f32) {
    let (mut trong, mut ngoai) = (0.0f32, 0.0f32);
    for &i in luoi {
        let cung = (c.r * nen[i as usize].as_dvec3() + c.t).as_vec3();
        let l = cung.distance(bien[i as usize]) * 1e3;
        let gan = cham.iter().map(|q| q.distance(cung)).fold(f32::MAX, f32::min) * 1e3;
        if gan <= VUNG_CHAM_MM { trong = trong.max(l) } else { ngoai = ngoai.max(l) }
    }
    (trong, ngoai)
}
const NUM: [NutArkit; 4] = [JawOpen, JawForward, JawLeft, JawRight];

#[test]
fn ham_that() {
    let Some(Chuan { dl, nen, ra, h }) = chuan_bi() else { return };
    let (n, bo) = (nen.len(), Bo { nen: &nen, ra: &ra });
    let mut hong: Vec<String> = Vec::new();
    let mut kiem = |ok: bool, ten: String| if !ok { hong.push(ten) };
    let tham_chieu = ban_le_beyron([dl.moc("tragus_t"), dl.moc("tragus_p")], [dl.moc("khoe_mat_ngoai_t"), dl.moc("khoe_mat_ngoai_p")]);
    println!("bản lề {:.1?} mm; tham chiếu Beyron {:.1?} mm; lệch (y,z) {:.2} mm; góc há dựng {:.2}°",
        h.ban_le * 1e3, tham_chieu * 1e3, kc_yz(h.ban_le, tham_chieu) * 1e3, h.goc_mo.to_degrees());
    let bang_nhau = |a: &[u32], b: &[u32]| a == b;
    println!("phân răng: dưới {} (nguồn {}), trên {} (nguồn {}), lưỡi {} (nguồn {})", h.rang.duoi.len(), dl.duoi.len(), h.rang.tren.len(), dl.tren.len(), h.rang.luoi.len(), dl.luoi.len());
    kiem(bang_nhau(&h.rang.duoi, &dl.duoi) && bang_nhau(&h.rang.tren, &dl.tren) && bang_nhau(&h.rang.luoi, &dl.luoi), "phân răng khác mảnh nguồn".into());
    let (u_tren, u_duoi) = (mep(&nen, &dl.tren, true) as usize, mep(&nen, &dl.duoi, false) as usize);
    println!("{:<11} {:>5} | {:>8} {:>20} {:>9} | {:>9} {:>9} {:>9}", "núm", "w", "góc °", "trục", "dời mép", "dưới cứng", "lưỡi cứng", "trên dời");
    let mut d1 = std::collections::HashMap::new();
    let (mut la_tren, mut la_duoi) = (vec![false; n], vec![false; n]);
    dl.tren.iter().for_each(|&i| la_tren[i as usize] = true);
    dl.duoi.iter().for_each(|&i| la_duoi[i as usize] = true);
    let mut dinh_noi: Vec<u32> = dl.du.nv.tam[dl.so_da..].iter().filter(|t| t.iter().any(|&i| la_tren[i as usize]) && t.iter().any(|&i| la_duoi[i as usize])).flatten().copied().collect();
    dinh_noi.sort_unstable();
    dinh_noi.dedup();
    for nut in NUM {
        for w in W4 {
            let d = bo.delta(&[(nut, w)]);
            let bien: Vec<Vec3> = (0..n).map(|i| nen[i] + d[i]).collect();
            let c = cung(&nen, &bien, &dl.duoi);
            let (truc, goc) = c.truc_goc();
            let (lech, lech_l) = (c.lech(&nen, &bien, &dl.duoi) * 1e3, c.lech(&nen, &bien, &dl.luoi) * 1e3);
            let tren = dl.tren.iter().map(|&i| d[i as usize].length()).fold(0.0, f32::max) * 1e3;
            println!("{:<11} {:>5.2} | {:>8.3} {:>20} {:>9.2} | {:>9.1e} {:>9.1e} {:>9.1e}", nut.ten(), w, goc,
                format!("{:.3},{:.3},{:.3}", truc.x, truc.y, truc.z), d[u_duoi].length() * 1e3, lech, lech_l, tren);
            // Lưỡi (A, 2026-12-12, người dùng: 'Có, áp A + B'): "lưỡi cứng theo hàm" chỉ còn chấm khi TRƯỢT; khi há
            // lưỡi mềm dần về gốc nên không chấm. Cũ: chấm ở mọi núm.
            let lech_l = if nut == JawOpen { 0.0 } else { lech_l };
            // Trượt (2026-12-12, người dùng): lưỡi lệch khỏi cứng ≤ trần CHỈ trong VÙNG CHẠM (`VUNG_CHAM_MM`); ngoài vùng
            // ≤ 0,001 mm. jawForward ≤ 2 mm (cũ 1 mm), jawLeft/Right ≤ 1 mm (cũ: cứng 0,001 mm).
            let lech_l = if nut != JawOpen {
                let mut cham: Vec<Vec3> = dl.tren.iter().map(|&j| nen[j as usize]).collect();
                if nut != JawForward {
                    cham.extend(dinh_noi.iter().map(|&j| bien[j as usize]));
                }
                let tran = if nut == JawForward { TRAN_LUOI_TRUOC_MM } else { TRAN_LUOI_NGANG_MM };
                let (trong, ngoai) = lech_vung(&nen, &bien, &dl.luoi, &cham, &c);
                println!("    lưỡi {} w={w}: lệch max trong vùng chạm {trong:.3} mm (trần {tran}), ngoài vùng {ngoai:.1e} mm", nut.ten());
                kiem(trong <= tran, format!("{} w={w}: lưỡi lệch {trong:.3} mm > {tran} mm trong vùng chạm", nut.ten()));
                ngoai as f64
            } else {
                lech_l
            };
            kiem(lech <= 1e-3 && lech_l <= 1e-3 && tren <= 1e-3, format!("{} w={w}: răng dưới lệch cứng {lech:.1e} / lưỡi {lech_l:.1e} / răng trên dời {tren:.1e} mm", nut.ten()));
            kiem(goc <= 25.0 + 1e-3, format!("{} w={w}: góc {goc:.2}° > 25°", nut.ten()));
            if w == 1.0 {
                d1.insert(nut, (d, c));
            }
        }
    }
    let (d_mo, c_mo) = &d1[&JawOpen];
    let khe = nen[u_tren].y - (nen[u_duoi] + d_mo[u_duoi]).y;
    let khe3 = nen[u_tren].distance(nen[u_duoi] + d_mo[u_duoi]);
    let tam_q = c_mo.tam_quay(h.ban_le.as_dvec3()).as_vec3();
    println!("jawOpen: khe răng cửa đứng {:.2} mm (3D {:.2}; nghỉ {:.2}); góc {:.2}°; tâm quay {:.1?} mm: lệch bản lề khai {:.3} mm, lệch Beyron {:.2} mm",
        khe * 1e3, khe3 * 1e3, (nen[u_tren].y - nen[u_duoi].y) * 1e3, c_mo.truc_goc().1, tam_q * 1e3, kc_yz(tam_q, h.ban_le) * 1e3, kc_yz(tam_q, tham_chieu) * 1e3);
    println!("DO ham_khe_rang_cua_mm={:.4} mm", khe * 1e3);
    println!("DO ham_goc_do={:.4} do", c_mo.truc_goc().1);
    println!("DO ham_lech_ban_le_mm={:.4} mm", kc_yz(tam_q, h.ban_le) * 1e3);
    kiem((0.022..=0.030).contains(&khe), format!("khe răng cửa {:.2} mm", khe * 1e3));
    // Tham khảo MAT-O / MAT-7.3: đỉnh da cằm (|x| < 30 mm, từ menton tới rãnh dưới môi, mặt trước) lệch khỏi chuyển động cứng của hàm.
    let (me, sl) = (dl.moc("menton").y, dl.moc("sublabiale").y);
    let da = do_vung::la_da(n, &dl.du.nv.tam[..dl.so_da]);
    let mut cam: Vec<f32> = (0..n).filter(|&i| da[i] && nen[i].x.abs() < 0.03 && (me..=sl).contains(&nen[i].y) && nen[i].z > 0.03)
        .map(|i| ((c_mo.r * nen[i].as_dvec3() + c_mo.t).as_vec3().distance(nen[i] + d_mo[i])) * 1e3).collect();
    let so_cam = cam.len();
    let (p95, max) = p95_max(&mut cam);
    println!("cằm ({so_cam} đỉnh da) lệch khỏi hàm cứng ở jawOpen = 1: p95 {p95:.2} mm, max {max:.2} mm (tham khảo MAT-O/7.3)");
    kiem(kc_yz(tam_q, tham_chieu) <= 0.003, format!("tâm quay lệch lồi cầu {:.2} mm", kc_yz(tam_q, tham_chieu) * 1e3));
    let c_tr = &d1[&JawForward].1;
    println!("jawForward: dời {:.3?} mm, quay {:.4}°", c_tr.t * 1e3, c_tr.truc_goc().1);
    kiem(c_tr.t.z >= 0.006 - 1e-6 && c_tr.truc_goc().1 < 0.01, format!("jawForward dời z {:.3} mm", c_tr.t.z * 1e3));
    for (nut, dau) in [(JawLeft, 1.0), (JawRight, -1.0)] {
        let (d, c) = &d1[&nut];
        let (truc, g) = c.truc_goc();
        let x = (d[u_duoi].x) * 1e3;
        println!("{}: quay {g:.3}° quanh {:.3?}, mép răng cửa dưới dời ngang {x:.2} mm", nut.ten(), truc);
        kiem(g >= 7.0 - 1e-3 && truc.y * dau > 0.999 && x as f64 * dau > 0.0, format!("{} góc {g:.3}°", nut.ten()));
    }
    for ds in [vec![(JawOpen, 1.0), (JawLeft, 1.0), (JawForward, 1.0)], vec![(JawOpen, 4.0), (JawRight, 4.0)]] {
        let d = bo.delta(&ds);
        let bien: Vec<Vec3> = (0..n).map(|i| nen[i] + d[i]).collect();
        let g = cung(&nen, &bien, &dl.duoi).truc_goc().1;
        println!("tổ hợp {ds:?}: góc hàm {g:.3}°");
        kiem(g <= 25.0 + 1e-3, format!("tổ hợp {ds:?} góc {g:.2}°"));
    }
    let cap = do_vung::guong(&nen, 5e-4);
    let lat = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
    let (mut dx_p95, mut dx_max) = (0.0f32, 0.0f32);
    for (l, r) in [(JawOpen, JawOpen), (JawForward, JawForward), (JawLeft, JawRight)] {
        let (a, b) = (&d1[&l].0, &d1[&r].0);
        let mut e: Vec<f32> = (0..n).filter_map(|i| cap[i].map(|j| a[i].distance(lat(b[j])) * 1e3)).collect();
        let (p95, max) = p95_max(&mut e);
        (dx_p95, dx_max) = (dx_p95.max(p95), dx_max.max(max));
        println!("DO ham_dx_p95_mm={dx_p95:.4} mm");
        println!("DO ham_dx_max_mm={dx_max:.4} mm");
        println!("đối xứng {}/{}: {} cặp, p95 {p95:.4} mm, max {max:.4} mm", l.ten(), r.ten(), e.len());
        kiem(p95 <= DOI_XUNG_P95_MM && max <= DOI_XUNG_MAX_MM, format!("đối xứng {} p95 {p95:.3} max {max:.3}", l.ten()));
    }
    assert!(hong.is_empty(), "MAT-5.7 chưa đạt:\n{}", hong.join("\n"));
}

#[test]
fn ham_xuyen_that() {
    let Some(Chuan { dl, nen, ra, .. }) = chuan_bi() else { return };
    let (n, bo, tam) = (nen.len(), Bo { nen: &nen, ra: &ra }, &dl.du.nv.tam);
    let nghi = do_vung::cap_cat(&nen, tam, &vec![true; n]);
    let la_da = do_vung::la_da(n, &tam[..dl.so_da]);
    let mut manh = vec![0u8; n];
    for (k, ds) in [(1u8, &dl.duoi), (2, &dl.tren), (3, &dl.luoi)] {
        ds.iter().for_each(|&i| manh[i as usize] = k);
    }
    let loai: Vec<u8> = tam.iter().enumerate().map(|(k, t)| if k < dl.so_da { 0 } else if t.iter().all(|&i| manh[i as usize] == manh[t[0] as usize]) { manh[t[0] as usize] } else { 4 }).collect();
    // Tam giác NỐI hai hàm: ngoài da, mọi đỉnh thuộc răng, có đỉnh ở cả mảnh răng dưới (1) lẫn răng trên (2).
    let noi: Vec<bool> = tam.iter().enumerate().map(|(k, t)| k >= dl.so_da && t.iter().all(|&i| matches!(manh[i as usize], 1 | 2)) && t.iter().any(|&i| manh[i as usize] == 1) && t.iter().any(|&i| manh[i as usize] == 2)).collect();
    // Vùng hàm = da từ dưới menton 60 mm tới mí dưới, trước mép sau tai (mốc `sau_tai`); ngoài đó là "ngoài vùng".
    let (mi, sau_tai, tg, me) = (dl.moc("mi_duoi_giua_t").y, dl.moc("sau_tai_t").z, dl.moc("tragus_t").z, dl.moc("menton").y);
    let ngoai = |i: usize, sau: f32| la_da[i] && (nen[i].y > mi || nen[i].z < sau || nen[i].y < me - 0.06);
    println!("lưới nghỉ: {} cặp tam giác cắt nhau sẵn", nghi.len());
    println!("{:<11} {:>5} | {:>8} {:>8} | {:>6} {:>5} {:>8} {:>5} | {:>6} {:>5}", "núm", "w", "rò mm", "rò* mm", "xuyên", "da-da", "sâu mm", ">0,1", "giãn×", ">2×");
    let mut hong: Vec<String> = Vec::new();
    let mut sau_tong = 0.0f32;
    for nut in NUM {
        let (mut cap_max, mut sau_nut, mut mien_nut) = (0usize, 0.0f32, (0usize, 0usize, 0.0f32));
        for w in W4 {
            let d = bo.delta(&[(nut, w)]);
            let bien: Vec<Vec3> = (0..n).map(|i| nen[i] + d[i]).collect();
            let ro = |sau: f32| (0..n).filter(|&i| ngoai(i, sau)).map(|i| d[i].length()).fold(0.0, f32::max) * 1e3;
            let (ro, ro_chat) = (ro(sau_tai), ro(tg - 0.01));
            if w == 1.0 {
                let i = (0..n).filter(|&i| ngoai(i, sau_tai)).max_by(|&a, &b| d[a].length().total_cmp(&d[b].length())).unwrap_or(0);
                println!("    rò lớn nhất ở đỉnh {:.1?} mm", nen[i] * 1e3);
            }
            let (x, xd, sau, sau_qua, loai_xuyen, mien) = xuyen(&bien, tam, &d, &nghi, &loai, &noi);
            mien_nut = (mien_nut.0.max(mien.0), mien_nut.1.max(mien.1), mien_nut.2.max(mien.2));
            if mien.0 > 0 {
                println!("    MIỄN (nối hai hàm × răng trên): {} cặp, {} sâu > 0,1 mm, sâu nhất {:.3} mm", mien.0, mien.1, mien.2);
            }
            let (gian, gian2) = gian_canh(&nen, &d, &tam[..dl.so_da]);
            (cap_max, sau_nut) = (cap_max.max(x), sau_nut.max(sau));
            println!("{:<11} {:>5.2} | {:>8.4} {:>8.4} | {:>6} {:>5} {:>8.3} {:>5} | {:>6.2} {:>5}", nut.ten(), w, ro, ro_chat, x, xd, sau, sau_qua, gian, gian2);
            if sau_qua > 0 {
                println!("    cặp sâu > 0,1 mm theo loại: {loai_xuyen}");
                hong.push(format!("{} w={w}: {sau_qua} cặp xuyên mới sâu > 0,1 mm (sâu nhất {sau:.3}; {loai_xuyen})", nut.ten()));
            }
            if ro > RO_NGOAI_VUNG_MM {
                hong.push(format!("{} w={w}: rò {ro:.4} mm", nut.ten()));
            }
        }
        sau_tong = sau_tong.max(sau_nut);
        println!("DO ham_xuyen_{}_cap={cap_max}", nut.ten());
        println!("DO ham_xuyen_{}_sau_mm={sau_nut:.4} mm", nut.ten());
        println!("DO ham_noi_mien_{}_cap={}", nut.ten(), mien_nut.0);
        println!("DO ham_noi_mien_{}_cap_sau={}", nut.ten(), mien_nut.1);
        println!("DO ham_noi_mien_{}_sau_mm={:.4} mm", nut.ten(), mien_nut.2);
    }
    println!("DO ham_sau_mm={sau_tong:.4} mm");
    println!("rò* = vùng chặt hơn: sau tragus 10 mm đã là ngoài vùng (tham khảo)");
    assert!(hong.is_empty(), "MAT-5.7 (ngưỡng chung) chưa đạt:\n{}", hong.join("\n"));
}
