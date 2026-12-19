//! Chẩn đoán (`#[ignore]`, CHỈ IN SỐ, không ngưỡng): vì sao `ba_bo` đổi số sau căn cứng (2026-12-15). Ba bộ chuẩn
//! trên thân A, hai đường mặc: `cu` (bản trước `can_cung`, `chung_xg::mac_cu`) và `moi` (`mac_nghi` thật). Mỗi
//! đường chạy dáng nghỉ + 6 tư thế qua đúng bước của `ba_bo` (`chung_xg::chay_bo`), rồi mỗi mảnh × giai đoạn ghi:
//! |kc| p50/p95, kc min, số đỉnh kc < 0 (thô, KcHop của thân giai đoạn), số đo chính thức (xuyên đỉnh/max sau mặt
//! nạ ẩn, giãn), vùng thân của đỉnh xuyên (xương chính của đỉnh thân gần nhất), cạnh giãn thô lớn nhất (vùng thân
//! hai đầu, xương da mảnh hai đầu, cao % thân). Ghi `xuong/_thu/vai/lech_ao/xuyen_gian.csv`. Chạy:
//! `bash xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_xuyen_gian -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;
mod chung_xg;

use chung_that::bo::ThanThat;
use chung_that::kho::KhoThat;
use chung_vua::mac;
use chung_xg::{canh_gian_max, chay_bo, dem_top, mac_cu, ngan, phan_vi, ten_xuong, vung, xuong_chinh, KqManh};
use std::fmt::Write as _;
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::kieu::{BoDo, TruongKc};
use xuong_vai::mac_nghi::mac_nghi;

const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];

/// Một dòng CSV + in cho mảnh `k` (đỉnh nghỉ/tam giác lấy từ `bo` đã mặc theo tên).
#[allow(clippy::too_many_arguments)]
fn dong(t: &ThanThat, duong: &str, bo: &BoDo, tt: &str, than: &[xuong_vai::kieu::Vec3], kc: &dyn TruongKc, k: &KqManh, csv: &mut String) {
    let Some(m) = bo.manh.iter().find(|m| m.ten == k.ten) else { return };
    let (p50, p95, mn, am) = phan_vi(&k.dinh, kc);
    let xuyen: Vec<usize> = (0..k.dinh.len()).filter(|&i| kc.kc(k.dinh[i]).0 < 0.0).collect();
    let vx = dem_top(xuyen.iter().map(|&i| vung(t, than, k.dinh[i])), 4);
    let (ylo, yhi) = than.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, p| (a.0.min(p.y), a.1.max(p.y)));
    let yx = if xuyen.is_empty() { f32::NAN } else { xuyen.iter().map(|&i| (k.dinh[i].y - ylo) / (yhi - ylo) * 100.0).sum::<f32>() / xuyen.len() as f32 };
    let canh = canh_gian_max(&k.dinh, &m.dinh, &m.tam).map(|(a, b, l0, g)| {
        let da = |i: usize| k.da_ao.as_ref().and_then(|d| xuong_chinh(d, i)).map_or(String::from("-"), |x| ten_xuong(t, x));
        let y = (k.dinh[a].y + k.dinh[b].y) * 0.5;
        format!("{:.1},{:.1},{:.1},{},{},{},{},{:.1}", g * 100.0, l0 * 1e3, k.dinh[a].distance(k.dinh[b]) * 1e3, vung(t, than, k.dinh[a]), vung(t, than, k.dinh[b]),
            da(a), da(b), (y - ylo) / (yhi - ylo) * 100.0)
    }).unwrap_or_else(|| String::from(",,,,,,,"));
    let s = &k.so;
    println!("  {duong:<3} {tt:<15} {:<11} {:<4} n={:<5} |kc| p50 {p50:.1} p95 {p95:.1} min {mn:.1} mm, kc<0 {am} (cao TB {yx:.0} %) [{vx}] | chính thức xuyên {} max {:.2} giãn {:.1} % | cạnh {canh}",
        ngan(&k.ten), k.loai.ten(), k.dinh.len(), s.dinh_xuyen, s.xuyen_max_mm, s.gian * 100.0);
    let _ = writeln!(csv, "{duong},{},{tt},{},{},{},{p50:.1},{p95:.1},{mn:.1},{am},{yx:.1},\"{vx}\",{},{:.2},{:.2},{canh}", bo.ten, ngan(&k.ten), k.loai.ten(), k.dinh.len(),
        s.dinh_xuyen, s.xuyen_max_mm, s.gian * 100.0);
}

#[test]
#[ignore = "chẩn đoán xuyên/giãn sau căn cứng"]
fn chan_doan_xuyen_gian() {
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    let mut csv = String::from("duong,bo,giai_doan,manh,loai,so_dinh,p50_mm,p95_mm,kc_min_mm,so_kc_am,cao_tb_xuyen_pct,vung_xuyen,xuyen_chinh_thuc,xuyen_max_mm,gian_pct,canh_gian_pct,canh_l0_mm,canh_l1_mm,canh_vung_a,canh_vung_b,canh_da_a,canh_da_b,canh_cao_pct\n");
    for b in BA_BO {
        let (mut bo, cao) = kho.nap(b).expect("nạp bộ");
        bo.ten = b.into();
        println!("\n== {b}");
        for (duong, (moi, hong)) in [("cu", mac_cu(bo.clone(), &than, &t.kc, cao)), ("moi", mac_nghi(bo.clone(), &than, &t.kc, cao))] {
            println!(" [{duong}] loại {} mảnh: {:?}", hong.len(), hong.iter().map(|h| ngan(&h.0).to_string()).collect::<Vec<_>>());
            let kq = chay_bo(&t, &than, &moi);
            let mut tong = (0u32, 0f32, 0f32);
            for g in &kq {
                let kch;
                let kc: &dyn TruongKc = if g.ten == "nghi" { &t.kc } else { kch = KcHop::moi(&g.than, &t.nv.tam, 1e-6); &kch };
                let mut x = 0;
                for k in &g.manh {
                    dong(&t, duong, &moi, &g.ten, &g.than, kc, k, &mut csv);
                    x += k.so.dinh_xuyen;
                    if g.ten != "nghi" {
                        tong.1 = tong.1.max(k.so.xuyen_max_mm);
                        tong.2 = tong.2.max(k.so.gian);
                    }
                }
                if g.ten != "nghi" {
                    tong.0 = tong.0.max(x);
                }
            }
            println!(" [{duong}] {b} TỔNG 6 tư thế (như ba_bo): xuyên {} đỉnh, max {:.2} mm, giãn {:.1} %", tong.0, tong.1, tong.2 * 100.0);
        }
    }
    let ra = chung_that::thu_muc_ra().join("lech_ao");
    std::fs::create_dir_all(&ra).expect("tạo lech_ao");
    std::fs::write(ra.join("xuyen_gian.csv"), csv).expect("ghi xuyen_gian.csv");
    println!("\nĐã ghi {}", ra.join("xuyen_gian.csv").display());
}
