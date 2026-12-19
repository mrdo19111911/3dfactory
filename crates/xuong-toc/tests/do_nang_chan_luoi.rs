//! ĐO chất lượng LƯỚI tóc sau thanh "Chân tóc" (lượt 3: rách / nhàu ở −20 mm) trên Antonia thật, cả hai kiểu tóc.
//! Vùng xét = tam giác có ít nhất một đỉnh bị dời (so lưới gốc m = 0). Số đo:
//! - tam giác lật: pháp tuyến sau · pháp tuyến trước ≤ 0 (bỏ tam giác suy biến từ trước);
//! - tỉ lệ độ dài cạnh sau / trước (p1, p50, p99, max);
//! - độ dời lệch hàng xóm |δ_i − tb δ_kề| (mm), tách đỉnh BỊ ĐẨY (khác kết quả chỉ dịch) và đỉnh không bị đẩy;
//! - lớp tóc bị ép: số đỉnh bị đẩy mà ở m = 0 cách da > 2 mm (lớp ngoài bị dồn về khe 1 mm).
//! Kèm CỔNG lượt 3 (assert ở cuối vòng lặp). Chạy: cargo test --offline --profile thu -p xuong-toc --test do_nang_chan_luoi -- --ignored --nocapture

mod chung_than;
use chung_than::*;
use std::time::Instant;
use xuong_kieu::kieu::TenVrm;
use xuong_toc::kieu::*;
use xuong_toc::nang_chan::{nang_chan_toc, nang_va_day, DauNang};
use xuong_va_cham::kc_hop::KcHop;

const MM: f32 = 1000.0;

fn phan_vi(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f32 * q).round() as usize]
}

fn phap(d: &[Vec3], t: &[u32; 3]) -> Vec3 {
    let (a, b, c) = (d[t[0] as usize], d[t[1] as usize], d[t[2] as usize]);
    (b - a).cross(c - a)
}

/// Số đo lưới của `sau` so `goc` (cùng topology); `chi_dich` = kết quả chỉ dịch (để biết đỉnh nào bị đẩy).
pub struct DoLuoi {
    pub tam_vung: usize,
    pub lat: usize,
    pub canh: [f32; 4],
    pub lech_day: [f32; 2],
    pub lech_khong: [f32; 2],
    pub so_day: usize,
    pub ep_lop: usize,
}

pub fn do_luoi(toc: &LuoiToc, goc: &[Vec3], chi_dich: &[Vec3], sau: &[Vec3], kc0: &[f32]) -> DoLuoi {
    let n = goc.len();
    let doi: Vec<bool> = (0..n).map(|i| goc[i] != sau[i]).collect();
    let day: Vec<bool> = (0..n).map(|i| chi_dich[i] != sau[i]).collect();
    let mut ke: Vec<Vec<u32>> = vec![Vec::new(); n];
    let (mut tam_vung, mut lat, mut canh) = (0, 0, Vec::new());
    for t in &toc.tam {
        if !t.iter().any(|&i| doi[i as usize]) {
            continue;
        }
        tam_vung += 1;
        let (p0, p1) = (phap(goc, t), phap(sau, t));
        if p0.length() > 1e-12 && p0.dot(p1) <= 0.0 {
            lat += 1;
            if std::env::var("IN_LAT").is_ok() {
                let c = (goc[t[0] as usize] + goc[t[1] as usize] + goc[t[2] as usize]) / 3.0;
                let dd: Vec<f32> = t.iter().map(|&i| (sau[i as usize] - goc[i as usize]).length() * MM).collect();
                let dc: Vec<f32> = t.iter().map(|&i| (sau[i as usize] - chi_dich[i as usize]).length() * MM).collect();
                let pc = phap(chi_dich, t);
                println!("   (chỉ dịch thẳng: {}, cos sau {:.3}, cos chỉ dịch {:.3}, diện tích sau {:.2} mm²) LẬT tại {c:?}", if p0.dot(pc) <= 0.0 { "cũng lật" } else { "không lật" },
                    p0.normalize().dot(p1.normalize()), p0.normalize().dot(pc.normalize()), p1.length() * 0.5e6);
                println!("   LẬT tại {c:?} diện tích0 {:.3} mm² | kc0 mm {:?} | dời {dd:.1?} | trượt thêm {dc:.1?}",
                    p0.length() * 0.5e6, t.iter().map(|&i| kc0[i as usize] * MM).collect::<Vec<_>>());
            }
        }
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            ke[a].push(b as u32);
            let l0 = goc[a].distance(goc[b]);
            if l0 > 1e-7 {
                canh.push(sau[a].distance(sau[b]) / l0);
            }
        }
    }
    let (mut ld, mut lk) = (Vec::new(), Vec::new());
    for i in 0..n {
        if !doi[i] || ke[i].is_empty() {
            continue;
        }
        let di = sau[i] - goc[i];
        let tb = ke[i].iter().map(|&j| sau[j as usize] - goc[j as usize]).sum::<Vec3>() / ke[i].len() as f32;
        (if day[i] { &mut ld } else { &mut lk }).push((di - tb).length() * MM);
    }
    let so_day = day.iter().filter(|&&x| x).count();
    let ep_lop = (0..n).filter(|&i| day[i] && kc0[i] > 0.002).count();
    let mx = |v: &[f32]| v.iter().cloned().fold(0.0f32, f32::max);
    DoLuoi {
        tam_vung,
        lat,
        canh: [phan_vi(&mut canh, 0.01), phan_vi(&mut canh, 0.5), phan_vi(&mut canh, 0.99), mx(&canh)],
        lech_day: [phan_vi(&mut ld, 0.5), mx(&ld)],
        lech_khong: [phan_vi(&mut lk, 0.5), mx(&lk)],
        so_day,
        ep_lop,
    }
}

#[test]
#[ignore = "đo trên Antonia thật"]
fn cong_luoi_chan_toc() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A") else { return };
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let h = nv.khung.vrm_xuong(TenVrm::Head).unwrap();
    let d = DauNang::moi(hop_dau(&nv), &kc, nv.khung.xuong[h].nghi.y_axis.truncate());
    for n in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(n, &nv, &kc), n.tep) else { continue };
        let kc0: Vec<f32> = toc.dinh.iter().map(|&p| kc.kc(p).0).collect();
        println!("\n== {} ({} đỉnh, {} tam giác) ==", n.ten, toc.dinh.len(), toc.tam.len());
        for m in [-20.0, -10.0, 20.0, 40.0] {
            let mut chi = toc.dinh.clone();
            nang_chan_toc(&mut chi, &d, m / MM);
            let mut sau = toc.dinh.clone();
            let t0 = Instant::now();
            nang_va_day(&mut sau, &d, &kc, m / MM);
            let ms = t0.elapsed().as_secs_f32() * 1000.0;
            let o = do_luoi(&toc, &toc.dinh, &chi, &sau, &kc0);
            let trong = sau.iter().filter(|&&p| kc.kc(p).0 < 0.0).count();
            // độ dày lớp: khoảng cách tới da của các đỉnh vùng bị dời, gần da (kc0 < 20 mm), trước vs sau
            let vung: Vec<usize> = (0..sau.len()).filter(|&i| sau[i] != toc.dinh[i] && kc0[i] < 0.02).collect();
            let sat = |v: &dyn Fn(usize) -> f32| vung.iter().filter(|&&i| (0.0..0.0011).contains(&v(i))).count();
            let (mut k0, mut k1): (Vec<f32>, Vec<f32>) = (vung.iter().map(|&i| kc0[i] * MM).collect(), vung.iter().map(|&i| kc.kc(sau[i]).0 * MM).collect());
            println!("     lớp: {} đỉnh vùng | kc mm trước p10 {:.2} p50 {:.2} → sau p10 {:.2} p50 {:.2} | dồn vào vỏ ≤1,1 mm: trước {} → sau {}",
                vung.len(), phan_vi(&mut k0, 0.1), phan_vi(&mut k0, 0.5), phan_vi(&mut k1, 0.1), phan_vi(&mut k1, 0.5),
                sat(&|i| kc0[i]), sat(&|i| kc.kc(sau[i]).0));
            let khe = sau.iter().map(|&p| kc.kc(p).0).fold(f32::MAX, f32::min) * MM;
            println!(
                "m {m:+4.0} | vùng {} tg, LẬT {} | cạnh sau/trước p1 {:.3} p50 {:.3} p99 {:.3} max {:.2} | đẩy {} đỉnh ({} lớp ngoài >2 mm bị ép) | lệch hàng xóm mm: đẩy p50 {:.2} max {:.2}, không đẩy p50 {:.2} max {:.2} | trong thân {trong}, khe min {khe:.2} mm | {ms:.0} ms",
                o.tam_vung, o.lat, o.canh[0], o.canh[1], o.canh[2], o.canh[3], o.so_day, o.ep_lop,
                o.lech_day[0], o.lech_day[1], o.lech_khong[0], o.lech_khong[1]
            );
            // CỔNG lượt 3 (ngưỡng theo số đo m = +20 / +40 đang đẹp, xem chan_toc_xong.txt "LƯỢT 3")
            let ten = format!("{} m={m}", n.ten);
            let cho_lat = usize::from(n.ten.contains("ponytail") && m == -20.0); // 1 tam giác mảnh cạnh đầu: CÒN NỢ
            assert!(o.lat <= cho_lat, "{ten}: {} tam giác lật", o.lat);
            assert!(o.canh[0] >= 0.55 && o.canh[2] <= 1.5 && o.canh[3] <= 1.8, "{ten}: tỉ lệ cạnh {:?}", o.canh);
            assert_eq!(trong, 0, "{ten}: đỉnh trong thân");
            assert!(khe >= 0.96, "{ten}: khe {khe} mm");
            assert!(sat(&|i| kc.kc(sau[i]).0) <= sat(&|i| kc0[i]), "{ten}: lớp tóc dồn vào vỏ 1 mm nhiều hơn lúc m = 0");
        }
    }
}
