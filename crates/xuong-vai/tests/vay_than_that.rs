//! VAI-3.4 trên THÂN A THẬT (người dùng chốt 2026-12-11): váy nón thử dựng quanh thân A (`chung_vay`),
//! 12 và 16 chuỗi lò xo, bộ 6 tư thế thật DA-3.13 (cùng nguồn với test tóc TOC-3.6): 0 đỉnh váy xuyên chân
//! > 5 mm sau chuyển 1 s + lắng 2 s. Đo xuyên ĐỘC LẬP (`KcHop` trên thân LBS khung cuối), không dùng collider
//! lò xo. CHẤM theo số THÔ (tiêu chí VAI-3.4): 0 đỉnh váy sâu > 5 mm trong thân (chân + vùng khác), mọi tư thế,
//! trên ĐƯỜNG SẢN PHẨM `gan_da_vay_than` (gắn da + đẩy viên nang chân + đẩy khỏi hợp lưới thân). Số "VƯỢT thân
//! neo" (trừ phần bụng/háng thân A tự lọt vào lưới đùi khi squat) và số khi CHỈ gắn da (trước vòng 5) in kèm để
//! so, không chấm. Giãn cạnh váy trước/sau bước đẩy thân in kèm. Độ dời lúc nghỉ (tư thế A) ≤ `DOI_NGHI_MAX`;
//! lặp lại bit (chạy squat hai lần).
//! Chậm ở debug (~phút) → `#[ignore]`; chạy:
//! `cargo test --offline -p xuong-vai --release --test vay_than_that -- --ignored --nocapture`.

mod chung_vay;
use chung_vay::*;
use xuong_kieu::kieu::bam_f32;
use xuong_toc::kieu::ThamSoLoXoToc;
use xuong_vai::vay_lo_xo::vay_thanh_lo_xo;

/// Độ dời lớn nhất cho phép của đỉnh váy ở tư thế A (chân như nghỉ) so với váy gốc (m): võng do lò xo +
/// trọng lực, không do collider (đo không collider: 30 mm).
const DOI_NGHI_MAX: f32 = 0.04;

#[test]
#[ignore = "thân A thật, chậm ở debug: chạy --release -- --ignored"]
fn than_that_6_tu_the_khong_xuyen_chan() {
    let Some(nv) = nap_than_a() else {
        // Chạy --ignored để CHẤM: thiếu thân A là ĐỎ (lệ `chung_that::than_bat_buoc` / `mat_na_that`); bỏ qua có chủ ý: XUONG_CHO_THIEU_THAN_A=1.
        assert!(std::env::var("XUONG_CHO_THIEU_THAN_A").is_ok_and(|v| v == "1"), "THIẾU DỮ LIỆU: không nạp được thân A (nap_than_a); VAI-3.4 chưa chấm được");
        println!("BỎ QUA: thiếu thân A (XUONG_CHO_THIEU_THAN_A=1)");
        return;
    };
    let bo6 = xuong_do_da::tu_the_chuan::bo_6_toc(&nv).expect("6 tư thế");
    let vay = vay_quanh_than(&nv);
    let neo = neo(&nv, &vay.dinh);
    let (mut tong_tho, mut tong_vuot, mut tong_cu) = (0usize, 0usize, 0usize);
    for so in [12u32, 16] {
        let kq = vay_thanh_lo_xo(&vay, &mac(&nv), so, 4, &ThamSoLoXoToc::default());
        for t in &bo6 {
            let (ra, than, cu, nang) = chay(&nv, &vay, &kq, &t.tu_the);
            let doi: Vec<bool> = ra.iter().zip(&nang).map(|(a, b)| a != b).collect();
            let doi_day = ra.iter().zip(&nang).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
            let (x, khac) = do_xuyen_chan(&ra, &than, &nv, &neo);
            let (xc, khac_c) = do_xuyen_chan(&cu, &than, &nv, &neo);
            let (xn, khac_n) = do_xuyen_chan(&nang, &than, &nv, &neo);
            if !xc.is_empty() {
                let (a, b) = xc.iter().fold((usize::MAX, 0), |(a, b), v| (a.min(v.0 / SO_VONG), b.max(v.0 / SO_VONG)));
                println!("  chỉ gắn da: tầng {a}..{b} (eo = {}); + đẩy viên nang: {} (max {:.1} mm) + {khac_n}", SO_TANG - 1, xn.len(), xn.iter().map(|v| v.1).fold(0.0f32, f32::max) * 1e3);
            }
            let pc = |x: (f32, f32)| format!("{:.1}/{:.1}%", x.0 * 100.0, x.1 * 100.0);
            let max = |x: &[Xuyen]| x.iter().map(|v| v.1).fold(0.0f32, f32::max) * 1e3;
            let vuot = x.iter().filter(|v| v.2 > NGUONG).count();
            println!("{so} chuỗi {:16}: THÔ {:3} đỉnh (max {:4.1} mm) + vùng khác {khac} | chỉ gắn da: {:3} (max {:4.1} mm) + {khac_c} | VƯỢT thân neo {vuot} | đẩy thân {} đỉnh, dời max {:.1} mm, giãn max/p99 mọi cạnh {} → {}, cạnh bị đẩy {} → {} | dời gốc max {:.1} mm",
                t.ten, x.len(), max(&x), xc.len(), max(&xc), doi.iter().filter(|&&d| d).count(), doi_day * 1e3,
                pc(gian(&nang, &vay, None)), pc(gian(&ra, &vay, None)), pc(gian(&nang, &vay, Some(&doi))), pc(gian(&ra, &vay, Some(&doi))), doi_max(&ra, &vay.dinh) * 1e3);
            if t.ten == "A" {
                assert!(doi_max(&ra, &vay.dinh) <= DOI_NGHI_MAX, "{so} chuỗi: váy lệch lúc nghỉ {:.1} mm", doi_max(&ra, &vay.dinh) * 1e3);
            }
            if t.ten == "squat" {
                let bit = |v: &[xuong_toc::kieu::Vec3]| bam_f32(&v.iter().flat_map(|p| p.to_array()).collect::<Vec<f32>>());
                assert_eq!(bit(&ra), bit(&chay(&nv, &vay, &kq, &t.tu_the).0), "{so} chuỗi: lặp lại bit");
            }
            tong_tho += x.len() + khac as usize;
            tong_vuot += vuot;
            tong_cu += xc.len() + khac_c as usize;
        }
    }
    println!("tổng: THÔ {tong_tho} (chỉ gắn da: {tong_cu}), vượt thân neo {tong_vuot}");
    assert_eq!(tong_tho, 0, "đỉnh váy xuyên thân > 5 mm (số THÔ) trên thân A thật");
}
