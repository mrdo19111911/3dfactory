//! DA-3.4: thể tích toàn thân. Giả: trụ kín (πr²h, ≤ 0,5 %) + thành phần nhỏ bị bỏ; Antonia nghỉ: ghi số nền,
//! thành phần < 2 % số đỉnh bị loại, ≥ 2 % giữ. Antonia CHƯA có đáp án Python cho thể tích toàn thân → kiểm bằng
//! hình giải tích + tính chất (bất biến cứng, cộng tính theo thành phần, tự so 1,0 lúc nghỉ).

use xuong_do_da::gia;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::the_tich_than::*;
use xuong_kieu::kieu::*;

/// Ghép lưới `b` (dời `d`) vào `a`.
fn ghep(a: &mut (Vec<Vec3>, Vec<[u32; 3]>), b: &(Vec<Vec3>, Vec<[u32; 3]>), d: Vec3) {
    let o = a.0.len() as u32;
    a.0.extend(b.0.iter().map(|p| *p + d));
    a.1.extend(b.1.iter().map(|t| [t[0] + o, t[1] + o, t[2] + o]));
}

fn nv(l: (Vec<Vec3>, Vec<[u32; 3]>)) -> NhanVat {
    NhanVat { dinh: l.0, tam: l.1, ..Default::default() }
}

#[test]
fn tru_gia_dung_pi_r2_h_va_bo_thanh_phan_nho() {
    let (r, h, n) = (0.1f32, 0.5f32, 256usize);
    let mut l = gia::tru_kin(r, h, n); // 514 đỉnh
    ghep(&mut l, &gia::tru_kin(0.01, 0.01, 3), Vec3::new(1.0, 0.0, 0.0)); // 8 đỉnh = 1,53 % < 2 % → bỏ
    let x = nv(l);
    let (nhan, so) = thanh_phan(x.dinh.len(), &x.tam);
    assert_eq!(so, 2);
    assert!(nhan[..514].iter().all(|&k| k == 0) && nhan[514..].iter().all(|&k| k == 1));
    let v = the_tich_than(&x, &x.dinh, TI_LE_BO_MAC_DINH);
    let dung = gia::the_tich_tru(r, h);
    let lech = (v / dung - 1.0).abs();
    println!("trụ + mảnh nhỏ: V = {v:.6e}, πr²h = {dung:.6e}, lệch {:.4} %", lech * 100.0);
    assert!(lech <= 0.005, "lệch {lech}");
    // ngưỡng 1,5 %: mảnh (1,53 %) được giữ → V cộng thêm đúng thể tích mảnh; ngưỡng 50 %: vẫn chỉ bỏ mảnh
    let v_bo = the_tich_than(&x, &x.dinh, 0.5);
    let v_giu = the_tich_than(&x, &x.dinh, 0.015);
    let manh = the_tich_kin(&x.dinh, &x.tam[4 * n..]);
    assert!((v_bo - v).abs() < 1e-12 && (v_giu - v - manh).abs() < 1e-12, "{v_bo} {v_giu} {v} {manh}");
}

#[test]
fn thanh_phan_dinh_le_va_tam_ngoai() {
    // đỉnh 3 không thuộc tam giác nào; tam giác trỏ ngoài bị bỏ qua
    let (nhan, so) = thanh_phan(5, &[[0, 1, 2], [2, 4, 4], [0, 9, 1]]);
    assert_eq!((nhan, so), (vec![0, 0, 0, 1, 0], 2));
    assert_eq!(thanh_phan(0, &[]), (vec![], 0));
}

#[test]
fn bat_bien_cung_va_ti_le_nghi() {
    let mut l = gia::tru_kin(0.05, 0.3, 32);
    ghep(&mut l, &gia::tru_kin(0.08, 0.2, 48), Vec3::new(0.5, 0.0, 0.0));
    let x = nv(l);
    assert!((ti_le_the_tich_than(&x, &x.dinh) - 1.0).abs() < 1e-6);
    let m = Mat4::from_rotation_translation(Quat::from_axis_angle(Vec3::new(0.3, 1.1, -0.7).normalize(), 1.3), Vec3::new(3.0, -2.0, 5.0));
    let moi: Vec<Vec3> = x.dinh.iter().map(|p| m.transform_point3(*p)).collect();
    assert!((ti_le_the_tich_than(&x, &moi) - 1.0).abs() < 1e-5);
    // cộng tính: hai trụ (cả hai ≥ 2 %) = tổng từng trụ đa giác
    let dung = gia::the_tich_tru_da_giac(0.05, 0.3, 32) + gia::the_tich_tru_da_giac(0.08, 0.2, 48);
    assert!((the_tich_than(&x, &x.dinh, TI_LE_BO_MAC_DINH) / dung - 1.0).abs() < 1e-6);
    // phồng đều 1 % theo mỗi trục → V × 1,01³
    let to: Vec<Vec3> = x.dinh.iter().map(|p| *p * 1.01).collect();
    assert!((ti_le_the_tich_than(&x, &to) as f64 - 1.01f64.powi(3)).abs() < 1e-5);
}

/// Antonia (golden `da/lbs_antonia`, chỉ dùng lưới nghỉ + tư thế LBS đã gắn sẵn).
fn antonia() -> (NhanVat, xuong_vang::kieu::Vang) {
    let g = xuong_vang::nap::nap("da", "lbs_antonia").expect("đọc golden").expect("thiếu xuong/vang/da/lbs_antonia");
    let tam = g.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    (NhanVat { dinh: g.vec3("vao.dinh").unwrap(), tam, ..Default::default() }, g)
}

#[test]
fn antonia_nghi_so_nen_va_loai_thanh_phan() {
    let (x, _) = antonia();
    let n = x.dinh.len();
    let (nhan, so) = thanh_phan(n, &x.tam);
    let mut dem = vec![0usize; so];
    nhan.iter().for_each(|&k| dem[k as usize] += 1);
    let san = TI_LE_BO_MAC_DINH as f64 * n as f64;
    let (giu, bo): (Vec<usize>, Vec<usize>) = (0..so).partition(|&k| dem[k] as f64 >= san);
    let tam = tam_than_chinh(&x, TI_LE_BO_MAC_DINH);
    // tam giác giữ = đúng các tam giác có đỉnh thuộc thành phần giữ
    let mong: Vec<[u32; 3]> = x.tam.iter().filter(|t| giu.contains(&(nhan[t[0] as usize] as usize))).copied().collect();
    assert_eq!(tam, mong);
    let v0 = the_tich_than(&x, &x.dinh, TI_LE_BO_MAC_DINH);
    let v_tat_ca = the_tich_kin(&x.dinh, &x.tam);
    let mut kc: Vec<usize> = bo.iter().map(|&k| dem[k]).collect();
    kc.sort_unstable();
    println!(
        "NỀN Antonia nghỉ: {n} đỉnh, {so} thành phần; giữ {} ({:?} đỉnh), bỏ {} (đỉnh: {kc:?}); V thân = {v0:.6} m³ \
         ({} tam giác); V mọi thành phần = {v_tat_ca:.6} m³",
        giu.len(),
        giu.iter().map(|&k| dem[k]).collect::<Vec<_>>(),
        bo.len(),
        tam.len()
    );
    assert!(!giu.is_empty() && bo.iter().all(|&k| (dem[k] as f64) < san) && giu.iter().all(|&k| dem[k] as f64 >= san));
    // thân người nữ trưởng thành: 0,03–0,12 m³ (khoảng hợp lý, không phải đáp án)
    assert!((0.03..0.12).contains(&v0), "V0 = {v0}");
    assert!((ti_le_the_tich_than(&x, &x.dinh) - 1.0).abs() < 1e-6);
}

#[test]
fn antonia_17_tu_the_lbs_so_nen() {
    let (x, g) = antonia();
    let mut dong = Vec::new();
    for ten in xuong_do_da::tu_the_chuan::TEN_17 {
        let ca = format!("lbs_antonia_{ten}");
        let Some(p) = xuong_vang::nap::nap("da", &ca).expect("đọc golden") else { panic!("thiếu {ca}") };
        let moi = p.vec3(&format!("ra.dinh.{ten}")).unwrap();
        let t = ti_le_the_tich_than(&x, &moi);
        assert!(t.is_finite() && (t - 1.0).abs() < 0.15, "{ten}: {t}"); // khoảng hợp lý (LBS ngồi xổm mất ~7,6 %)
        dong.push(format!("{ten} {:+.3} %", (t - 1.0) * 100.0));
    }
    let _ = g;
    println!("NỀN V thân LBS (tắt phụ), V/V0−1: {}", dong.join(" · "));
}
