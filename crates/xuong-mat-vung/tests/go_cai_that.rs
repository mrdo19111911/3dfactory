//! Gỡ cặp môi cài sẵn (`go_cai`) trên Antonia: số cặp trước/sau (lõi + hai bộ đo độc lập `do_cat` có nhãn / không
//! nhãn), dời lớn nhất/p95 và vùng bị dời, đối xứng, lật, cặp với răng/lưỡi, thời gian; cặp tự cắt toàn da (583 có
//! sẵn) chia trong/ngoài vùng môi (ngoài vùng môi chỉ đếm, không thuộc việc này). Ảnh/OBJ trước–sau: `anh_moi`.
//!
//! Bảng: `cargo test -p xuong-mat-vung --release --test go_cai_that -- --nocapture --test-threads 1`.

mod do_cat;
mod nap_moi;

use do_cat::DoCat;
use std::collections::HashMap;
use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::XUYEN_MOI_MM;
use xuong_mat_vung::go_cai_cap::{canh_cua, cat_cap};
use xuong_mat_vung::go_cai_moi::{go_cai_nhan_vat, nhan_moi, tam_theo_loai};
use xuong_mat_vung::moi_dung::moc_tu_khop;
use xuong_kieu::kieu::LoaiBe;

/// Đỉnh da gần `p` nhất.
fn gan(dinh: &[Vec3], tam: &[[u32; 3]], p: Vec3) -> u32 {
    let mut da = vec![false; dinh.len()];
    tam.iter().flatten().for_each(|&i| da[i as usize] = true);
    (0..dinh.len()).filter(|&i| da[i]).min_by(|&a, &b| dinh[a].distance(p).total_cmp(&dinh[b].distance(p))).unwrap() as u32
}

/// (số cặp, số cặp sâu > ngưỡng, sâu nhất mm).
fn tom(m: &HashMap<do_cat::Cap, f32>) -> (usize, usize, f32) {
    (m.len(), m.values().filter(|&&d| d * 1e3 > XUYEN_MOI_MM).count(), m.values().fold(0.0f32, |a, &b| a.max(b)) * 1e3)
}

#[test]
fn go_cai_luoi_nghi() {
    let (Some(du), Some(chan)) = (nap_moi::nap_tho(), nap_moi::tam_rang_luoi()) else { return };
    let nen = &du.nv.dinh;
    let mut ms = f64::INFINITY;
    let mut g = None;
    for _ in 0..3 {
        let t0 = Instant::now();
        g = Some(go_cai_nhan_vat(&du.nv, &du.khop, &chan).expect("gỡ cài"));
        ms = ms.min(t0.elapsed().as_secs_f64() * 1e3);
    }
    let g = g.unwrap();
    let sau: Vec<Vec3> = nen.iter().zip(&g.delta).map(|(a, b)| *a + *b).collect();
    println!(
        "lõi: cặp cắt vùng môi {} → {} (sâu {:.3} → {:.3} mm); {} vòng; dời max {:.3} mm, p95 {:.3} mm, {} đỉnh; lật {}, góc pháp tuyến max {:.1}°; lệch gương {:.1e} m; cặp với răng/lưỡi {} → {}; thời gian {ms:.1} ms (gồm nhãn môi)",
        g.so_cap_truoc, g.so_cap_sau, g.sau_truoc * 1e3, g.sau_sau * 1e3, g.so_vong, g.dich_max * 1e3, g.dich_p95 * 1e3, g.so_dinh_dich, g.lat, g.goc_max, g.lech_guong, g.cap_chan_truoc, g.cap_chan_sau
    );
    // Vùng bị dời trong khung miệng.
    let tam = tam_theo_loai(&du.nv, &[LoaiBe::Da]);
    let moc = moc_tu_khop(&du.khop, nen).expect("mốc");
    let t0 = Instant::now();
    let nm = nhan_moi(nen, &tam, &moc).expect("nhãn");
    println!("riêng phần nhãn hai môi: {:.1} ms", t0.elapsed().as_secs_f64() * 1e3);
    let (c, nua) = ((moc.khoe[0] + moc.khoe[1]) * 0.5, 0.5 * nm.rong);
    let ex = (moc.khoe[0] - moc.khoe[1]).normalize();
    let dich: Vec<usize> = (0..nen.len()).filter(|&i| g.delta[i].length() > 1e-6).collect();
    let mien = |f: &dyn Fn(Vec3) -> f32| dich.iter().map(|&i| f(nen[i] - c)).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let (u, y) = (mien(&|q| q.dot(ex) / nua), mien(&|q| q.dot(nm.len) * 1e3));
    let ngoai = dich.iter().filter(|&&i| nm.nhan[i] == 0).count();
    println!("vùng dời: u [{:+.2}, {:+.2}], cao [{:+.1}, {:+.1}] mm so tâm miệng; đỉnh dời ngoài vùng môi: {ngoai}; rộng miệng {:.1} mm", u.0, u.1, y.0, y.1, nm.rong * 1e3);
    // Hai bộ đo độc lập (nhãn trắc địa riêng của `do_cat`, dựng trên lưới gốc).
    let khoe = [gan(nen, &tam, moc.khoe[0]), gan(nen, &tam, moc.khoe[1])];
    let giua = [gan(nen, &tam, moc.giua_tren), gan(nen, &tam, moc.giua_duoi)];
    let dc = DoCat::moi(nen, &tam, khoe, giua);
    let (a0, b0, a1, b1) = (tom(&dc.cat(nen)), tom(&dc.tu_cat(nen)), tom(&dc.cat(&sau)), tom(&dc.tu_cat(&sau)));
    println!("do_cat có nhãn: {} cặp ({} > 0,1 mm, sâu {:.3}) → {} ({} , {:.3}); không nhãn (< 45 mm quanh miệng): {} ({} , {:.3}) → {} ({} , {:.3})", a0.0, a0.1, a0.2, a1.0, a1.1, a1.2, b0.0, b0.1, b0.2, b1.0, b1.1, b1.2);
    // Cặp tự cắt toàn da: trong / ngoài vùng môi.
    let canh = canh_cua(&tam);
    let chia = |p: &[Vec3]| {
        let ds = cat_cap(p, &canh, &tam);
        let trong = ds.iter().filter(|x| { let (a, b) = canh[x.0]; nm.nhan[a as usize] > 0 || nm.nhan[b as usize] > 0 || tam[x.1].iter().any(|&i| nm.nhan[i as usize] > 0) }).count();
        (ds.len(), trong)
    };
    let (t0, t1) = (chia(nen), chia(&sau));
    if let Ok(cot) = std::env::var("CHAN_COT").map(|x| x.parse::<i32>().unwrap_or(-16)) {
        let dc1 = DoCat::moi(&sau, &tam, khoe, giua);
        for i in (0..nen.len()).filter(|&i| dc1.nhan[i] > 0 && ((sau[i] - dc1.tam).dot(dc1.truc[0]) * 1e3).floor() as i32 == cot) {
            let khac = |d: &DoCat, p: &[Vec3]| { let k = 3 - d.nhan[i]; let t: Vec<[u32; 3]> = tam.iter().filter(|t| t.iter().all(|&j| d.nhan[j as usize] == k)).copied().collect(); do_cat::gan_mat(p[i], &t, p) };
            let (a, b) = (khac(&dc, nen), khac(&dc1, &sau));
            if a < 3e-3 || b < 3e-3 {
                let q = nen[i] - c;
                println!("  cột {cot}: đỉnh nhãn {} cao {:+.2} trước {:+.2} mm | kc môi kia {:.3} → {:.3} mm | dời {:.3} mm", dc1.nhan[i], q.dot(nm.len) * 1e3, q.dot(ex.cross(nm.len)) * 1e3, a * 1e3, b * 1e3, g.delta[i].length() * 1e3);
            }
        }
    }
    if std::env::var("CHAN_DOAN").is_ok() {
        let tron: Vec<String> = tam.iter().filter(|t| t.iter().any(|&i| nm.nhan[i as usize] == 1) && t.iter().any(|&i| nm.nhan[i as usize] == 2)).map(|t| {
            let p = (nen[t[0] as usize] + nen[t[1] as usize] + nen[t[2] as usize]) / 3.0 - c;
            format!("u{:+.2}/y{:+.1}/z{:+.1}", p.dot(ex) / nua, p.dot(nm.len) * 1e3, p.dot(ex.cross(nm.len)) * 1e3)
        }).collect();
        println!("tam giác hai nhãn: {}", tron.len());
        let pt = |p: &[Vec3], t: &[u32; 3]| (p[t[1] as usize] - p[t[0] as usize]).cross(p[t[2] as usize] - p[t[0] as usize]);
        for t in tam.iter().filter(|t| pt(nen, t).dot(pt(&sau, t)) <= 0.0) {
            let q = (nen[t[0] as usize] - c).dot(ex) / nua;
            let l: Vec<f32> = (0..3).map(|k| nen[t[k] as usize].distance(nen[t[(k + 1) % 3] as usize]) * 1e3).collect();
            println!("  LẬT: nhãn {:?}, u {q:+.2}, cạnh {l:.3?} mm, diện tích {:.2e} mm², dời {:?}", t.map(|i| nm.nhan[i as usize]), pt(nen, t).length() * 0.5e6, t.map(|i| (g.delta[i as usize] * 1e4).round() / 10.0));
        }
        for x in cat_cap(&sau, &canh, &tam) {
            let (a, b) = canh[x.0];
            let t = tam[x.1];
            if [a, b, t[0], t[1], t[2]].iter().all(|&i| nm.nhan[i as usize] == 0) {
                continue;
            }
            let q = (nen[a as usize] - c).dot(ex) / nua;
            println!("  sau gỡ: cạnh nhãn {}{} × tam {:?}, u {q:+.2}, sâu {:.3} mm, có ở nghỉ {}", nm.nhan[a as usize], nm.nhan[b as usize], t.map(|i| nm.nhan[i as usize]), x.2 * 1e3, cat_cap(nen, &[(a, b)], &[t]).len());
        }
    }
    println!("tự cắt toàn da (cạnh × tam giác không chung đỉnh): {} (vùng môi {}, ngoài {}) → {} (vùng môi {}, ngoài {})", t0.0, t0.1, t0.0 - t0.1, t1.0, t1.1, t1.0 - t1.1);
    println!("DO go_cai_cap_truoc={}", g.so_cap_truoc);
    println!("DO go_cai_cap_sau={}", g.so_cap_sau);
    println!("DO go_cai_doi_max_mm={:.4} mm", g.dich_max * 1e3);
    println!("DO go_cai_doi_p95_mm={:.4} mm", g.dich_p95 * 1e3);
    println!("DO go_cai_ms={ms:.2} ms");
    assert_eq!(g.so_cap_sau, 0, "còn cặp môi cài");
    assert!(a1.1 == 0 && b1.1 == 0, "bộ đo độc lập còn cặp > 0,1 mm");
    assert!(g.dich_max <= 7e-4 && g.lat == 0 && ngoai == 0, "dời {:.3} mm, lật {}, ngoài vùng {ngoai}", g.dich_max * 1e3, g.lat);
    assert!(g.cap_chan_sau <= g.cap_chan_truoc, "tạo cặp mới với răng/lưỡi");
    assert!(g.lech_guong < 1e-6);
}

/// Đường dựng mặt của thư viện (`dung_mat`): gỡ ĐÚNG MỘT LẦN — gọi lại trên lưới đã gỡ ra delta 0; 8 vùng dựng được
/// trên lưới đã gỡ; lớp nền `cong_nen_go` đưa lưới gốc về đúng lưới đã gỡ.
#[test]
fn duong_dung_mat() {
    use xuong_mat_vung::dung_mat::{chuan_bi_luoi, cong_nen_go, dung_vung};
    let (Some(du), Some(chan)) = (nap_moi::nap_tho(), nap_moi::tam_rang_luoi()) else { return };
    let ln = chuan_bi_luoi(&du.nv, &du.khop, &chan).expect("chuẩn bị lưới");
    let lai = chuan_bi_luoi(&ln.nv, &du.khop, &chan).expect("chuẩn bị lại");
    let d2 = lai.go.delta.iter().map(|d| d.length()).fold(0.0f32, f32::max);
    let mut p = ln.goc.clone();
    cong_nen_go(&mut p, &ln.go);
    let lech = p.iter().zip(&ln.nv.dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    // Lưới nạp ở đây chưa chia nhóm vật liệu (mắt/răng) nên 8 vùng có thể thiếu dữ liệu: chỉ in.
    let ra = dung_vung(&ln, &du.nhom, &du.khop, xuong_mat::kieu::Muc::Phim).map_or_else(|e| format!("lỗi {e:?}"), |r| format!("{} vùng", r.len()));
    println!("gỡ lần 1: {} → {} cặp, dời max {:.3} mm; gọi lại: {} cặp, dời max {:.1e} m; nền gỡ lệch {lech:.1e} m; dựng: {ra}", ln.go.so_cap_truoc, ln.go.so_cap_sau, ln.go.dich_max * 1e3, lai.go.so_cap_truoc, d2);
    println!("DO go_cai_lan1_cap_truoc={}", ln.go.so_cap_truoc);
    println!("DO go_cai_lan1_cap_sau={}", ln.go.so_cap_sau);
    println!("DO go_cai_lan1_doi_max_mm={:.4} mm", ln.go.dich_max * 1e3);
    println!("DO go_cai_lan2_doi_max_mm={:.4} mm", d2 * 1e3);
    assert!(d2 == 0.0 && lai.go.so_cap_truoc == 0 && lech < 1e-7);
}
