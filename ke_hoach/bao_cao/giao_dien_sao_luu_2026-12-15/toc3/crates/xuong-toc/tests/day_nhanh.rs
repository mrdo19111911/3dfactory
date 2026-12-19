//! TOC-3.6 đường trong app — đẩy đỉnh tóc NHANH (`day_nhanh`) trên ca GIẢ có hạt giống: đầu cầu + "nhãn cầu"
//! lồng trong (thành phần nhỏ, phải bị `vung_than` bỏ), lớp tóc quay theo đầu nhưng lún vào tới 15 mm rồi trồi
//! ra. Đo ĐỘC LẬP bằng `KcHop` dựng riêng mỗi khung (không dùng cấu trúc của đường đẩy). Lặp lại từng bit.

use xuong_kieu::kieu::bam_f32;
use xuong_toc::kieu::*;
use xuong_toc::vung_than::{ke_canh, vung_than};
use xuong_va_cham::gia::{luoi_cau_gia, luoi_tron_xoay, XorShift};
use xuong_va_cham::kc_hop::KcHop;

const R: f32 = 0.09;
const TOI: f32 = 1e-3;
const SO_KHUNG: usize = 60;

/// Đầu cầu + khối nhỏ lồng trong (ít tam giác hơn).
fn than_gia() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut d, mut t) = luoi_cau_gia(R, Vec3::new(0.0, 1.6, 0.0));
    let (d2, t2) = luoi_tron_xoay(Vec3::new(0.03, 1.62, 0.05), &[(-0.01, 0.012), (0.0, 0.015), (0.01, 0.012)], 8, -0.015, 0.015);
    let n = d.len() as u32;
    d.extend(d2);
    t.extend(t2.iter().map(|x| x.map(|i| i + n)));
    (d, t)
}

/// Biến đổi cứng của đầu ở khung f: quay quanh trục nghiêng qua gốc cổ, góc tăng mượt 0 → 1,2 rad.
fn bien_doi(f: usize, tre: f32) -> Mat4 {
    let s = (f as f32 / SO_KHUNG as f32).clamp(0.0, 1.0);
    let g = 1.2 * (s * s * (3.0 - 2.0 * s)) - tre;
    let truc = Vec3::new(1.0, 0.2, 0.3).normalize();
    let tru = Vec3::new(0.0, 1.5, 0.0);
    Mat4::from_translation(tru) * Mat4::from_axis_angle(truc, g) * Mat4::from_translation(-tru)
}

/// Chạy cả chuỗi khung; trả (bit mọi khung, số đỉnh xuyên/thiếu khoảng hở sau đẩy, max lún trước đẩy mm, đếm cộng dồn).
fn chay(seed: u64, so_luong: usize) -> (u64, u32, f32, DemDay) {
    let (dinh, tam) = than_gia();
    let tam_dau = Vec3::new(0.0, 1.6, 0.0);
    let mut ng = XorShift::moi(seed);
    // Tóc: hướng ngẫu nhiên ở nửa trên/sau, độ cao 1–20 mm trên da.
    let toc0: Vec<(Vec3, f32)> = (0..4000)
        .map(|_| {
            let v = ng.vec3(Vec3::new(-1.0, -0.3, -1.0), Vec3::new(1.0, 1.0, 0.4)).normalize_or(Vec3::Y);
            (v, ng.khoang(0.001, 0.02))
        })
        .collect();
    let lun = |f: usize| 0.015 * (std::f32::consts::PI * f as f32 / SO_KHUNG as f32).sin();
    let toc_khung = |f: usize| -> Vec<Vec3> {
        let m = bien_doi(f, 0.04 * (std::f32::consts::PI * f as f32 / SO_KHUNG as f32).sin());
        toc0.iter().map(|&(v, h)| m.transform_point3(tam_dau + v * (R + h - lun(f)))).collect()
    };
    let vung = vung_than(&dinh, &tam, &vec![true; tam.len()]);
    assert_eq!(vung.tam.len(), luoi_cau_gia(R, Vec3::ZERO).1.len(), "chỉ giữ thành phần lớn nhất");
    let mut day = DayTocNhanh::moi(vung, &dinh, &toc_khung(0));
    day.so_luong = so_luong;
    let (mut bit, mut xau, mut lun_max, mut tong) = (Vec::new(), 0u32, 0.0f32, DemDay::default());
    for f in 0..=SO_KHUNG {
        let m = bien_doi(f, 0.0);
        let than: Vec<Vec3> = dinh.iter().map(|&p| m.transform_point3(p)).collect();
        let mut toc = toc_khung(f);
        let kc = KcHop::moi(&than, &tam, 1e-6);
        lun_max = toc.iter().map(|&p| -kc.kc(p).0).fold(lun_max, f32::max);
        let d = day.day(&mut toc, &than, TOI);
        tong.so_xet += d.so_xet;
        tong.so_day += d.so_day;
        tong.so_bo_sau += d.so_bo_sau;
        tong.khong_huu_han += d.khong_huu_han;
        xau += toc.iter().filter(|&&p| !(kc.kc(p).0 >= TOI - 2e-5)).count() as u32;
        bit.extend(toc.iter().flat_map(|p| p.to_array()));
    }
    (bam_f32(&bit), xau, lun_max * 1e3, tong)
}

#[test]
fn gia_day_nhanh_doc_lap_va_lap_lai() {
    let (b1, xau, lun, dem) = chay(0x70C3_6D, 1);
    println!("giả: lún trước đẩy max {lun:.1} mm, sau đẩy thiếu hở {xau}, đếm {dem:?}");
    assert!(lun > 10.0, "ca thử phải có lún thật");
    assert!(dem.so_day > 1000);
    assert_eq!((xau, dem.so_bo_sau, dem.khong_huu_han), (0, 0, 0));
    let (b2, ..) = chay(0x70C3_6D, 1);
    assert_eq!(b1, b2, "lặp lại từng bit");
    // 4000 đỉnh / 2048 → 2 luồng: cùng bit với tuần tự.
    let (b3, ..) = chay(0x70C3_6D, 4);
    assert_eq!(b1, b3, "không phụ thuộc số luồng");
}

#[test]
fn ke_canh_cau_kin() {
    let (_, t) = luoi_cau_gia(1.0, Vec3::ZERO);
    let ke = ke_canh(&t);
    // Cầu kín: mọi cạnh có kề, và kề đối xứng.
    for (i, k) in ke.iter().enumerate() {
        for &j in k {
            assert!(j != u32::MAX && ke[j as usize].contains(&(i as u32)));
        }
    }
}

#[test]
fn khong_huu_han_dem_khong_che() {
    let (dinh, tam) = luoi_cau_gia(R, Vec3::ZERO);
    let vung = vung_than(&dinh, &tam, &vec![true; tam.len()]);
    let mut toc = vec![Vec3::new(0.0, R * 0.95, 0.0), Vec3::splat(f32::NAN), Vec3::new(0.0, 0.0, R + 0.05)];
    let mut day = DayTocNhanh::moi(vung, &dinh, &toc);
    let d = day.day(&mut toc, &dinh, TOI);
    assert_eq!((d.khong_huu_han, d.so_day), (1, 1));
    assert!(toc[1].x.is_nan() && (toc[0].length() - (R + TOI)).abs() < 2e-3);
    assert_eq!(toc[2], Vec3::new(0.0, 0.0, R + 0.05));
}
