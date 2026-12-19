//! DONG-8.2 (công cụ, không phải tiêu chuẩn): sinh BVH đi bộ từ golden Python `di_bo_p1_tai_cho_chot_sau`
//! (khung phóng 1,15×, tên xương VRM) để làm đầu vào vòng kín FBX qua Blender. Ghi ra đường dẫn ở biến môi
//! trường `DONG_8_2_BVH_GOC`. Không đặt biến thì bỏ qua (`#[ignore]`).

use xuong_dong::gia::khung_tu_nghi;
use xuong_dong_nhap::kieu::*;

/// Golden đi bộ → (khung phóng `s` lần, tên xương = tên VRM; clip; quãng đường chu kỳ; tại chỗ?).
fn nap_di(ca: &str, s: f64) -> Option<(BoKhung, ChuyenDong, f64)> {
    let v = xuong_vang::nap::nap("dong", ca).ok()??;
    let g = |x: &str| format!("vao.khung.{x}");
    let mut ten = v.chuoi(&g("ten")).ok()?;
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).ok()?.iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).ok()?;
    let nghi: Vec<M4> = (0..cha.len())
        .map(|i| {
            let mut m = M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose();
            m.w_axis = (m.w_axis.truncate() * s).extend(1.0);
            m
        })
        .collect();
    let dai: Vec<f64> = v.f64(&g("dai")).ok()?.iter().map(|d| d * s).collect();
    let vt = v.chuoi(&g("vrm_ten")).ok()?;
    let vx = v.i64(&g("vrm_xuong")).ok()?;
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    for &(t, i) in &tv {
        ten[i] = t.ten().to_string();
    }
    let k = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).ok()?;
    let f = v.i64("ra.so_khung").ok()?[0] as usize;
    let mut cd = ChuyenDong::nghi(&k, f, v.f64("ra.fps").ok()?[0] as f32, "di_bo");
    cd.xoay = v.quat("ra.cd.xoay").ok()?;
    cd.tinh_tien = v.vec3("ra.cd.tinh_tien").ok()?.iter().map(|t| *t * s as f32).collect();
    Some((k, cd, v.f64("ra.meta.quang_duong_chu_ky").ok()?[0] * s))
}

#[test]
#[ignore = "công cụ sinh BVH; đặt DONG_8_2_BVH_GOC"]
fn sinh_bvh_di_bo_goc() {
    let ra = std::env::var("DONG_8_2_BVH_GOC").expect("đặt DONG_8_2_BVH_GOC");
    let (k, cd, qd) = nap_di("di_bo_p1_tai_cho_chot_sau", 1.15).expect("thiếu golden");
    std::fs::write(&ra, ghi_bvh(&k, &cd, 1.0)).unwrap();
    println!("QUANG_DUONG_CHU_KY={qd} (mét, trên khung nguồn; đặt DONG_8_2_QD khi đọc lại)");
    println!("đã ghi {ra}: {} khung, {} xương, {} fps", cd.so_khung, k.so_xuong(), cd.fps);
}
