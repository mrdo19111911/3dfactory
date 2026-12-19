//! MAT-5.8 trên dữ liệu thật (Antonia, dáng gốc): dựng vùng lưỡi qua `VungMat::dung`, lấy dời lưỡi qua
//! `xuong_mat::tron` (đúng đường trộn), cộng trường hàm THẬT (`ham::truong_ham`, MAT-5.7 — vùng lưỡi không tự cộng hàm), đo
//! ĐỘC LẬP (`do_luoi`): đầu lưỡi qua môi (jawOpen ≥ 0,3) ≥ 15 mm; khép hàm: lưỡi ra ≤ 2 mm và 0 cặp xuyên răng
//! mới > 0,1 mm ở tongueOut 0,25/0,5/0,75/1; rò ra đỉnh ngoài lưỡi ≤ 0,05 mm; 5 đốt; hữu hạn. In thêm (không
//! khẳng định): xuyên răng/môi khi há (so lưới chỉ có hàm; cột "xé" = cặp sâu mà tam giác răng bị hàm
//! kéo rách — có đỉnh theo hàm lẫn đỉnh đứng yên), đối xứng.
//! Bảng: `cargo test -p xuong-mat-vung --release --test luoi_that -- --nocapture`.

#[allow(dead_code)]
mod do_vung;
#[path = "nap_moi/mod.rs"]
mod nap_moi;
mod do_luoi;

use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{DOI_XUNG_MAX_MM, DOI_XUNG_P95_MM, RO_NGOAI_VUNG_MM};
use xuong_mat::doi_xung::p95_max;
use xuong_mat::kieu::{Muc, NutArkit, RaVung, VaoVung, VungMat};
use xuong_mat::tron::tron;
use xuong_mat_vung::luoi::VungLuoi;

/// Dời do vùng lưỡi (m) ở (tongueOut, jawOpen).
fn doi_luoi(ra: &RaVung, nen: &[Vec3], to: f32, jo: f32) -> Vec<Vec3> {
    let mut w = [0.0f32; 52];
    w[NutArkit::TongueOut.chi_so()] = to;
    w[NutArkit::JawOpen.chi_so()] = jo;
    let mut out = vec![Vec3::ZERO; nen.len()];
    tron(&[&VungLuoi], std::slice::from_ref(ra), &w, nen, &mut out);
    out.iter().zip(nen).map(|(a, b)| *a - *b).collect()
}

#[test]
fn luoi_that() {
    let Some(du) = do_luoi::nap() else { return };
    let nen = du.du.nv.dinh.clone();
    let n = nen.len();
    let vao = VaoVung { luoi: &du.du.nv, nen_goc: &nen, l3: &[], nhom: &du.du.nhom, khop: &du.du.khop, muc: Muc::Phim };
    let t0 = std::time::Instant::now();
    let ra = VungLuoi.dung(&vao).expect("dựng vùng lưỡi");
    println!("dựng lưỡi: {:.1} ms; {} xương: {:?}", t0.elapsed().as_secs_f64() * 1e3, ra.xuong.len(), ra.xuong.iter().map(|x| x.ten.as_str()).collect::<Vec<_>>());
    let so_dot = ra.xuong.iter().filter(|x| x.ten.starts_with("luoi.") && x.ten != "luoi.goc").count();
    let (_, dich) = xuong_mat_vung::luoi::dung_luoi(&vao, &Default::default()).expect("dựng lưỡi");
    println!("cổng: bắt đầu jawOpen {:.3}, đủ {:.2}, khép g0 = {:.4} (quãng đầu lưỡi {:.1} mm)", dich.jo_bat_dau, dich.jo_du, dich.g0, dich.du.t[4].length() * 1e3);
    println!("tam giác: lưỡi {}, răng {}, da quanh môi {}", du.tam_luoi.len(), du.tam_rang.len(), du.tam_da.len());
    let la_luoi: Vec<bool> = du.loai_dinh.iter().map(|&l| l == 3).collect();
    let cap = do_vung::guong(&nen, 5e-4);
    let mut hong: Vec<String> = Vec::new();
    let (mut o_ra, mut o_da, mut o_rang, mut o_moi) = (0.0f32, 0.0f32, 0.0f32, 0usize);
    let (mut o_p95, mut o_mx) = (0.0f32, 0.0f32);
    if so_dot != 5 {
        hong.push(format!("số đốt {so_dot}"));
    }
    println!("{:>5} {:>5} | {:>9} {:>8} | {:>8} {:>8} | {:>21} {:>16} | {:>14}", "jo", "to", "qua môi", "lưỡi ra", "rò da", "rò răng", "răng mới/>0,1/sâu/xé", "môi mới/>0,1/sâu", "đx p95/max");
    for jo in [0.0f32, 0.3, 0.5, 1.0] {
        let x0 = do_luoi::ham(&du.du, jo);
        let zm = do_luoi::z_moi(&du, &x0);
        for to in [0.25f32, 0.5, 0.75, 1.0] {
            let d = doi_luoi(&ra, &nen, to, jo);
            let x: Vec<Vec3> = (0..n).map(|i| x0[i] + d[i]).collect();
            let qua = ((0..n).filter(|&i| la_luoi[i]).map(|i| x[i].z).fold(f32::MIN, f32::max) - zm) * 1e3;
            let ra_mm = (0..n).filter(|&i| la_luoi[i]).map(|i| d[i].length()).fold(0.0f32, f32::max) * 1e3;
            let ro = |l: u8| (0..n).filter(|&i| du.loai_dinh[i] == l).map(|i| d[i].length()).fold(0.0f32, f32::max) * 1e3;
            let (ro_da, ro_rang) = (ro(0).max(ro(1)), ro(2));
            let dong: Vec<bool> = d.iter().map(|v| v.length() > 1e-7).collect();
            let r = do_luoi::xuyen(&x, &x0, &nen, &du.tam_luoi, &du.tam_rang, &dong);
            let m = do_luoi::xuyen(&x, &x0, &nen, &du.tam_luoi, &du.tam_da, &dong);
            let lat = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
            let mut e: Vec<f32> = (0..n).filter(|&i| la_luoi[i]).filter_map(|i| cap[i].map(|j| d[i].distance(lat(d[j])) * 1e3)).collect();
            let (p95, mx) = p95_max(&mut e);
            if jo == 0.0 {
                o_ra = o_ra.max(ra_mm);
            }
            (o_da, o_rang, o_moi) = (o_da.max(ro_da), o_rang.max(ro_rang), o_moi.max(r.0 as usize));
            (o_p95, o_mx) = (o_p95.max(p95), o_mx.max(mx));
            println!("{jo:>5.2} {to:>5.2} | {qua:>9.2} {ra_mm:>8.2} | {ro_da:>8.4} {ro_rang:>8.4} | {:>5}/{:>4}/{:>5.2}/{:>4} {:>5}/{:>4}/{:>5.2} | {p95:>6.3}/{mx:>6.3}", r.0, r.1, r.2, r.3, m.0, m.1, m.2);
            if !d.iter().all(|v| v.is_finite()) || ro_da > RO_NGOAI_VUNG_MM || ro_rang > RO_NGOAI_VUNG_MM {
                hong.push(format!("jo {jo} to {to}: rò/NaN"));
            }
            if jo == 0.0 && (ra_mm > 2.0 || r.1 > 0) {
                hong.push(format!("khép, to {to}: ra {ra_mm:.2} mm, xuyên răng {}", r.1));
            }
            if jo >= 0.3 && to == 1.0 && qua < 15.0 {
                hong.push(format!("jo {jo}: qua môi {qua:.2} mm < 15"));
            }
            if p95 > DOI_XUNG_P95_MM || mx > DOI_XUNG_MAX_MM {
                println!("  (đối xứng vượt ngưỡng tham khảo {DOI_XUNG_P95_MM}/{DOI_XUNG_MAX_MM})");
            }
        }
    }
    println!("DO luoi_ra_mm={o_ra:.4} mm");
    println!("DO luoi_ro_da_mm={o_da:.4} mm");
    println!("DO luoi_ro_rang_mm={o_rang:.4} mm");
    println!("DO luoi_rang_moi_cap={o_moi}");
    println!("DO luoi_dx_p95_mm={o_p95:.4} mm");
    println!("DO luoi_dx_max_mm={o_mx:.4} mm");
    assert!(hong.is_empty(), "chưa đạt MAT-5.8: {hong:?}");
}
