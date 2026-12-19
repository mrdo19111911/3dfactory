//! KIỂM ĐỘC LẬP đếm MỘT LẦN theo ô, VÒNG 2 (luật D, `cong::{gan_lat, xuong_chu}`): Antonia, LBS, k = 6, 5 cấu hình.
//! (a/b/c) viết lại luật D độc lập, so từng ô × 5 chỉ số × 17 tư thế; bảo toàn; tắt = đường cũ; bật ≤ tắt; ngưỡng không đổi.
//! (d) phá thử bằng biến dạng lưới thật. (e) tìm phản ví dụ "mất khả năng bắt lỗi". (f) ô đổi trạng thái. (g) nền N lỏng.
//! Chỉ ĐO/in; assert ở bất biến cứng. Chạy: `cargo test -p xuong-do-da --release --test kiem_dem_mot_o -- --nocapture --test-threads=1`.
mod chung_cong;
#[path = "kiem_dem_mot_o/che.rs"]
mod che;
#[path = "kiem_dem_mot_o/co_so.rs"]
mod co_so;
#[path = "kiem_dem_mot_o/luat_d.rs"]
mod luat_d;
#[path = "kiem_dem_mot_o/pha.rs"]
mod pha;

use chung_cong::lbs;
use co_so::*;
use xuong_do_da::cong::gan_lat::dem_mot_o;
use xuong_do_da::cong::xuong_chu::bang_chinh;
use xuong_do_da::cong::chay_cong;
use xuong_do_da::kieu::*;

const CA5: [bool; 5] = [true; 5];

fn khong_dem(c: &ChiSo) -> ChiSo {
    ChiSo { lat: 0, xuyen_them: 0, nep_moi: 0, gian2: 0, bep05: 0, ..c.clone() }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn abc_luat_d_doc_lap_bao_toan_va_tat() {
    let phu = xuong_phu::chuoi::mac_dinh();
    for cfg in cac_cfg().iter().take(3) {
        let (nvk, ch_tac_gia) = (&cfg.nvk, bang_chinh(&cfg.nvk));
        let (ch, trung) = luat_d::chinh(nvk);
        println!("===== {}: bảng xương→chính tự viết {} tác giả; xương phụ nằm trong >1 ghi: {trung}", cfg.ten, if ch == ch_tac_gia { "TRÙNG" } else { "KHÁC" });
        assert_eq!(ch, ch_tac_gia);
        let g = lbs(nvk);
        let (mut so, mut khac_tg, mut khac_cong, mut khac_tat, mut bat_lon, mut tong_o) = (0, 0, 0, 0, 0, 0);
        let mut vd: Vec<String> = Vec::new();
        for t in &cfg.tts {
            let tap = tap_cu(nvk, &t.m, &t.vds, &t.moi);
            let tg = dem_mot_o(nvk, &ch_tac_gia, &t.vds, &t.m, &t.moi, CA5);
            for c in 0..5 {
                let cot: Vec<Vec<Pt>> = tap.iter().map(|r| r[c].clone()).collect();
                let (d, _) = luat_d::chia(nvk, &ch, &t.vds, &cot);
                let mut hop: Vec<&Pt> = cot.iter().flatten().collect();
                hop.sort_unstable();
                hop.dedup();
                assert_eq!(d.iter().sum::<u32>() as usize, hop.len(), "{} {}: Σ bật ≠ hợp", t.ten, TEN[c]);
                for j in 0..t.vds.len() {
                    let (cu, bat) = (dem(&cfg.kq[0].o[t.pos + j].chi_so)[c], dem(&cfg.kq[1].o[t.pos + j].chi_so)[c]);
                    so += 1;
                    khac_tg += (d[j] != tg[j][c]) as u32;
                    khac_cong += (d[j] != bat) as u32;
                    khac_tat += (tap[j][c].len() as u32 != cu) as u32;
                    bat_lon += (d[j] > cu) as u32;
                    if d[j] != tg[j][c] || d[j] != bat || tap[j][c].len() as u32 != cu {
                        vd.push(format!("{} {} {}: tôi {} · tác giả {} · cổng bật {} · |tập| {} vs tắt {}", t.ten, luat_d::ten_o(nvk, &t.vds, j), TEN[c], d[j], tg[j][c], bat, tap[j][c].len(), cu));
                    }
                }
            }
            tong_o += t.vds.len();
        }
        println!("  {so} so sánh (ô × chỉ số × tư thế, {tong_o} ô): ≠ tác giả {khac_tg}; ≠ cổng bật {khac_cong}; |tập tôi| ≠ số tắt {khac_tat}; bật > tắt {bat_lon}");
        vd.iter().take(12).for_each(|s| println!("    {s}"));
        assert_eq!((khac_tg, khac_cong, khac_tat, bat_lon), (0, 0, 0, 0), "{}", cfg.ten);
        for (ci, cap) in [CapCong::P, CapCong::N].iter().enumerate() {
            let (tat, bat) = (&cfg.kq[ci * 2], &cfg.kq[ci * 2 + 1]);
            assert_eq!(tat.o, chay_cong(nvk, g.as_ref(), &phu, *cap).o, "{} {cap:?}: tắt ≠ đường cũ", cfg.ten);
            assert_eq!(tat.chung, bat.chung, "chung đổi");
            for (a, b) in tat.o.iter().zip(&bat.o) {
                assert_eq!((khong_dem(&a.chi_so), &a.nguong), (khong_dem(&b.chi_so), &b.nguong), "{}/{}: chỉ số/ngưỡng khác đổi", a.tu_the, a.vung);
            }
        }
        println!("  tắt = đường cũ từng bit (P, N); chỉ số khác + ngưỡng + chung không đổi");
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn f_o_doi_trang_thai() {
    for cfg in cac_cfg() {
        for (ci, cap) in ["P", "N"].iter().enumerate() {
            let (tat, bat) = (&cfg.kq[ci * 2], &cfg.kq[ci * 2 + 1]);
            let doi = tat.o.iter().zip(&bat.o).filter(|(a, b)| a.truot.is_empty() != b.truot.is_empty()).count();
            let dat = |k: &KetQuaCong| k.o.iter().filter(|o| o.truot.is_empty()).count();
            println!("DO f {} {cap}: ô ĐỔI ĐẠT/TRƯỢT {doi}; đạt tắt {} bật {}", cfg.ten, dat(tat), dat(bat));
            for (a, b) in tat.o.iter().zip(&bat.o).filter(|(a, b)| a.truot != b.truot) {
                println!("    đổi DANH SÁCH trượt (vẫn {}): {}/{} {:?} → {:?}; đếm {:?} → {:?}", if a.truot.is_empty() { "đạt" } else { "trượt" }, a.tu_the, a.vung, a.truot, b.truot, dem(&a.chi_so), dem(&b.chi_so));
            }
            assert_eq!(doi, 0);
        }
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn g_nen_lo() {
    for cfg in cac_cfg() {
        for (ci, cap) in ["P", "N"].iter().enumerate() {
            let mut s = [[0i64; 5]; 2]; // [tắt/bật][chỉ số] Σ khe = ngưỡng − số đếm (ô đạt, có ngưỡng)
            let mut cham = [[0u32; 5]; 2]; // số ô có khe 0 (đúng sát ngưỡng)
            let mut co = [0u32; 5];
            for (m, k) in [&cfg.kq[ci * 2], &cfg.kq[ci * 2 + 1]].iter().enumerate() {
                for o in &k.o {
                    for (c, (n, d)) in nguong(&o.nguong).iter().zip(dem(&o.chi_so)).enumerate() {
                        if let Some(n) = n.filter(|n| d <= *n) {
                            s[m][c] += (n - d) as i64;
                            cham[m][c] += (n == d) as u32;
                            co[c] += (m == 0) as u32;
                        }
                    }
                }
            }
            println!("DO g {} {cap} [lật,xuyên,nếp,giãn2,bẹp]: ô có ngưỡng & đạt {co:?}; Σ khe tắt {:?} → bật {:?}; ô sát ngưỡng (khe 0) tắt {:?} → bật {:?}", cfg.ten, s[0], s[1], cham[0], cham[1]);
        }
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn d_pha_luoi_that() {
    pha::chay_tat_ca();
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn e_che_phan_vi_du() {
    che::chay_tat_ca();
}
