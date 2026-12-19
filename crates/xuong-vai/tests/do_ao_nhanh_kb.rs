//! Đo `AoNhanh::buoc` (đúng lời gọi của app: bật mô phỏng mảnh Rộng) TỪNG KHUNG trên 3 bộ chuẩn + thân A, 3 kịch bản:
//! đứng yên (60 khung), 6 tư thế (mỗi tư thế: 30 khung từ nghỉ tới, giữ 30, 30 khung về nghỉ), đi bộ (120 khung, chu kỳ
//! 1 s, đùi ±26°, cẳng gập, tay đung đưa, hông tiến 1,2 m/s + nhún — chuyển động GIẢ: bộ sinh `di_bo` của app nằm ở crate
//! khác, không phải phụ thuộc của `xuong-vai`). In p50/tb/p95/max, số khung > 8 ms, 3 khung chậm nhất kèm từng pha
//! (`RongNhanh::pha`), và đỉnh lệch xa nhất so với LBS `manh.da` (khung, đỉnh, khoảng cách đỉnh nghỉ tới thân).
//! Chỉ số báo cáo. `cargo test --release --offline -p xuong-vai --test do_ao_nhanh_kb -- --ignored --nocapture`

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_that::than_bat_buoc;
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_vua::mac;
use std::time::Instant;
use xuong_kieu::kieu::{NhanVat, Quat, TenVrm, TuThe};
use xuong_kieu::lbs::lbs_dinh;
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::kieu::{TruongKc, Vec3};
use xuong_vai::mac_khung::DT;
use xuong_vai::mac_nghi::mac_nghi_co_da;

const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];

/// Tư thế đi bộ giả ở khung f (60 khung/s): xoay quanh trục x THẾ GIỚI của xương lúc nghỉ, hông tiến theo +z.
pub fn di_bo(nv: &NhanVat, nghi: &TuThe, f: usize) -> TuThe {
    let k = &nv.khung;
    let t = f as f32 / 60.0;
    let (ph, vao) = (std::f32::consts::TAU * t, (f as f32 / 20.0).min(1.0));
    let mut tt = nghi.clone();
    let mut xoay = |v: TenVrm, goc: f32| {
        let Some(b) = k.vrm_xuong(v) else { return };
        let cha = k.xuong[b].cha.map_or(Quat::IDENTITY, |c| Quat::from_mat4(&k.xuong[c].nghi).normalize());
        tt.cuc_bo[b].r = (cha.inverse() * Quat::from_rotation_x(goc * vao) * cha * tt.cuc_bo[b].r).normalize();
    };
    xoay(TenVrm::LeftUpperLeg, -0.45 * ph.sin());
    xoay(TenVrm::RightUpperLeg, 0.45 * ph.sin());
    xoay(TenVrm::LeftLowerLeg, 0.6 * (ph + 1.6).sin().max(0.0));
    xoay(TenVrm::RightLowerLeg, 0.6 * (ph + 1.6 + std::f32::consts::PI).sin().max(0.0));
    xoay(TenVrm::LeftUpperArm, 0.35 * ph.sin());
    xoay(TenVrm::RightUpperArm, -0.35 * ph.sin());
    if let Some(h) = k.vrm_xuong(TenVrm::Hips) {
        tt.cuc_bo[h].t += Vec3::new(0.0, 0.02 * (2.0 * ph).cos() * vao, 1.2 * t * vao);
    }
    tt
}

/// Chuỗi tư thế của một kịch bản.
fn kich_ban(t: &chung_that::bo::ThanThat, ten: &str) -> Vec<TuThe> {
    match ten {
        "dung_yen" => vec![t.nghi.clone(); 60],
        "6_tu_the" => t.tu_the.iter().flat_map(|(_, d)| {
            (1..=30).map(|f| khung_chuyen(&t.nghi, d, f, 30)).chain((0..30).map(|_| d.clone())).chain((1..=30).map(|f| khung_chuyen(d, &t.nghi, f, 30)))
        }).collect(),
        _ => (1..=120).map(|f| di_bo(&t.nv, &t.nghi, f)).collect(),
    }
}

fn tk(v: &[f64]) -> String {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let q = |p: f64| s[((s.len() - 1) as f64 * p).round() as usize];
    let tb = s.iter().sum::<f64>() / s.len() as f64;
    format!("p50 {:.2} | tb {:.2} | p95 {:.2} | max {:.2} | >8ms {}", q(0.5), tb, q(0.95), s[s.len() - 1], s.iter().filter(|&&x| x > 8.0).count())
}

#[test]
#[ignore = "đo từng khung đường app, 3 bộ thật × 3 kịch bản"]
fn ao_nhanh_tung_khung() {
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    for ten in BA_BO {
        let (bo, cao) = kho.nap(ten).unwrap_or_else(|e| panic!("nạp {ten}: {e}"));
        let (bo, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        for (kb, tre) in ["dung_yen", "6_tu_the", "di_bo"].into_iter().flat_map(|k| [(k, false), (k, true)]) {
            let mut ao = AoNhanh::moi(&bo, &than);
            ao.bat_mo_phong(BoRong::moi(&bo, &than));
            let (mut tm, mut mt, mut lbs) = (Vec::new(), Vec::new(), Vec::new());
            let (mut ms, mut cham, mut lech) = (Vec::new(), Vec::<(f64, usize, String)>::new(), (0.0f32, String::new()));
            for (f, tt) in kich_ban(&t, kb).iter().enumerate() {
                than_va_ma_tran(&t.nv, tt, &mut tm, &mut mt);
                let c = Instant::now();
                let ra: Vec<(usize, Vec<Vec3>)> = if tre { ao.buoc_tre(&mt, DT) } else { ao.buoc(&mt, DT) }.into_iter().map(|(i, d)| (i, d.to_vec())).collect();
                if tre {
                    ms.push(c.elapsed().as_secs_f64() * 1e3);
                    continue;
                }
                let e = c.elapsed().as_secs_f64() * 1e3;
                ms.push(e);
                if let Some(br) = &ao.mo_phong {
                    let pha: Vec<String> = br.manh.iter().map(|(_, r)| {
                        let (p, th) = r.pha();
                        let d = r.pha_day;
                        let tr = r.so_truot().map(|t| format!(" [đẩy: thoát {:.1} khối {:.1} trượt {:.1} dự phòng {:.1} ms; trượt {} vòng, {} truy vấn, chọn dự phòng {}]",
                            d[0], d[1], d[2], d[3], t.vong, t.truy_van, t.chon_gioi_han)).unwrap_or_default();
                        format!("{:.1}/{:.1}/{:.1}/{:.1}/{:.1}/{:.1}{}{tr}", p[0], p[1], p[2], p[3], p[4], p[5], if th { " THẢ" } else { "" })
                    }).collect();
                    cham.push((e, f, pha.join(" ; ")));
                }
                for (i, d) in &ra {
                    let m = &bo.manh[*i];
                    let Some(da) = &m.da else { continue };
                    lbs_dinh(&m.dinh, da, &mt, &mut lbs);
                    if let Some((j, l)) = d.iter().zip(&lbs).map(|(a, b)| a.distance(*b)).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)) {
                        if !(l <= lech.0) {
                            lech = (l, format!("khung {f} mảnh '{}' đỉnh {j}: lệch {:.1} cm, đỉnh nghỉ cách thân {:.1} cm", m.ten, l * 100.0, t.kc.kc(m.dinh[j]).0 * 100.0));
                        }
                    }
                }
            }
            cham.sort_by(|a, b| b.0.total_cmp(&a.0));
            if tre {
                println!("[{ten}] {kb} SONG SONG buoc_tre ({} khung): {}", ms.len(), tk(&ms));
                continue;
            }
            println!("[{ten}] {kb} ({} khung): {}", ms.len(), tk(&ms));
            for (e, f, p) in cham.iter().take(3) {
                println!("    chậm: khung {f} {e:.1} ms — pha [tổng giải/chuẩn bị/gói/giải/giới hạn/đẩy] {p}");
            }
            if lech.0 > 0.0 {
                println!("    lệch LBS max: {}", lech.1);
            }
            if kb == "6_tu_the" && ao.mo_phong.as_ref().is_some_and(|b| !b.manh.is_empty()) {
                let c = Instant::now();
                ao.dat_lai(&mt);
                println!("    dat_lai về tư thế khung cuối: {:.1} ms", c.elapsed().as_secs_f64() * 1e3);
            }
        }
    }
}
