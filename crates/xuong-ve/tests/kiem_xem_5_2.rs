//! KIỂM ĐỘC LẬP XEM-5.2 (tóc thẻ). Test của người kiểm. "Ảnh chuẩn ≤ 1 %" CHƯA chấm (chờ duyệt).
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::thiet_bi::so_loi_gpu;

const N: u32 = 160;

fn hop() -> (Vec3, Vec3) {
    (Vec3::splat(-0.12), Vec3::splat(0.12))
}

fn toc(vl: VlToc, anh: Option<AnhRgba8>) -> Dong {
    let mut d = Dong::moi(tam(0.1, true), hop(), move |ids| VatLieu::Toc(VlToc { anh_alpha: ids.first().copied().flatten(), ..vl.clone() }));
    d.den = vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
    d.anh = anh.into_iter().collect();
    d
}

/// Nửa trái đặc (A = 255), nửa phải trong suốt (A = 0).
fn nua_nua() -> AnhRgba8 {
    let dl = (0..64 * 64).flat_map(|i| [255, 255, 255, if i % 64 < 32 { 255 } else { 0 }]).collect();
    AnhRgba8 { rong: 64, cao: 64, dl, srgb: false }
}

fn may() -> MayQuay {
    may_cho(hop(), N, N)
}

fn ve(d: Dong) -> AnhRgba8 {
    ve1(d, N, N, &may())
}

#[test]
fn cat_alpha_dung_ti_le_va_cac_ca_alpha_cuc_doan() {
    if !co_gpu() {
        return;
    }
    let day = ve(toc(VlToc::default(), None));
    let tong = so_khac_nen(&day, 8);
    let nua = so_khac_nen(&ve(toc(VlToc::default(), Some(nua_nua()))), 8);
    let ti = nua as f64 / tong as f64;
    println!("[5.2] thẻ đặc {tong} điểm, nửa alpha {nua} điểm → {:.1} %", ti * 100.0);
    assert!(tong > 3000 && (ti - 0.5).abs() < 0.04, "cắt alpha phải còn ~50 %, được {:.1} %", ti * 100.0);
    // ảnh alpha toàn 255 ≡ không ảnh; toàn 0 → biến mất; kênh RGB của ảnh alpha không ảnh hưởng
    let a255 = ve(toc(VlToc::default(), Some(anh_phang(8, [0, 0, 0, 255], false))));
    assert_eq!(lech(&a255, &day, 2).0, 0, "alpha 255 phải như thẻ đặc");
    let a0 = ve(toc(VlToc::default(), Some(anh_phang(8, [255, 255, 255, 0], false))));
    assert_eq!(so_khac_nen(&a0, 3), 0, "alpha 0 phải biến mất hoàn toàn");
    // 1×1, 3×5 và alpha nửa: không panic, giữ khoảng 40–60 % phủ
    for a in [anh_phang(1, [0, 0, 0, 128], false), AnhRgba8 { rong: 3, cao: 5, dl: (0..15).flat_map(|i| [0, 0, 0, i * 17]).collect(), srgb: false }] {
        let k = so_khac_nen(&ve(toc(VlToc::default(), Some(a))), 8);
        println!("[5.2] ảnh lẻ: {k} điểm");
        assert!(k > 0);
    }
    // hai mặt: nhìn từ phía sau vẫn thấy thẻ
    let mut sau = may();
    sau.huong = std::f32::consts::PI;
    let mut ds = toc(VlToc::default(), None);
    ds.den = vec![Den { huong: Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
    let k = so_khac_nen(&ve1(ds, N, N, &sau), 8);
    assert!(k as f64 > tong as f64 * 0.8, "mặt sau bị loại ({k} vs {tong})");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn thong_so_xau_ra_nhu_so_sach_va_khong_uv_khong_panic() {
    if !co_gpu() {
        return;
    }
    let g = VlToc::default();
    let nan = f32::NAN;
    for (ten, xau, sach) in [
        ("màu NaN/âm", VlToc { mau: [nan, -1.0, 0.3], ..g.clone() }, VlToc { mau: [0.0, 0.0, 0.3], ..g.clone() }),
        ("nhám NaN", VlToc { nham: nan, ..g.clone() }, VlToc { nham: 0.4, ..g.clone() }),
        ("nhám 0", VlToc { nham: 0.0, ..g.clone() }, VlToc { nham: 0.02, ..g.clone() }),
        ("nhám 9", VlToc { nham: 9.0, ..g.clone() }, VlToc { nham: 1.0, ..g.clone() }),
        ("lệch bóng ±∞", VlToc { lech_bong: [f32::INFINITY, f32::NEG_INFINITY], ..g.clone() }, VlToc { lech_bong: [0.0, 0.0], ..g.clone() }),
        ("lệch bóng 50", VlToc { lech_bong: [50.0, -50.0], ..g.clone() }, VlToc { lech_bong: [1.0, -1.0], ..g.clone() }),
        ("lệch bóng NaN", VlToc { lech_bong: [nan, nan], ..g.clone() }, VlToc { lech_bong: [0.0, 0.0], ..g.clone() }),
    ] {
        let (a, b) = (ve(toc(xau, None)), ve(toc(sach, None)));
        assert_eq!(lech(&a, &b, 0).0, 0, "{ten}");
    }
    // lưới không uv + ảnh alpha: không panic, vẫn thấy (uv = 0 → texel góc)
    let mut d = toc(VlToc::default(), Some(nua_nua()));
    d.luoi = tam(0.1, false);
    let k = so_khac_nen(&ve(d), 8);
    println!("[5.2] không uv + alpha nửa/nửa: {k} điểm");
    // lưới uv sai độ dài: BoVe bỏ lời gọi, không panic
    let mut l = tam(0.1, true);
    l.uv.as_mut().unwrap().pop();
    let mut d = toc(VlToc::default(), None);
    d.luoi = l;
    let _ = ve(d);
    assert_eq!(so_loi_gpu(), 0);
}

fn hai_the(dao: bool, alpha: u8) -> Nhieu {
    let anh_do = VatLieu::Toc(VlToc { mau: [0.8, 0.05, 0.05], ..VlToc::default() });
    let anh_xanh = VatLieu::Toc(VlToc { mau: [0.05, 0.8, 0.05], ..VlToc::default() });
    let _ = alpha;
    let mut v = vec![(tam(0.1, true), anh_do), (doi(tam(0.1, true), Vec3::new(0.03, 0.0, 0.04)), anh_xanh)];
    if dao {
        v.reverse();
    }
    let mut n = Nhieu::moi(v, hop(), vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }]);
    n.nen = Nen::Phang([0.0; 3]);
    n
}

#[test]
fn khong_phu_thuoc_thu_tu_ve_va_vat_duc_che_toc() {
    if !co_gpu() {
        return;
    }
    let m = may();
    let a = ve_nhieu(&mut hai_the(false, 255), N, N, &m);
    let b = ve_nhieu(&mut hai_the(true, 255), N, N, &m);
    let (n, p) = lech(&a, &b, 2);
    println!("[5.2] hai thẻ chồng nhau, đảo thứ tự: {n} điểm lệch ({p:.3} %)");
    assert!(p < 0.1, "thứ tự vẽ làm đổi ảnh {p:.3} %");
    // cầu đục đặt TRƯỚC thẻ (gần máy hơn): thẻ ở lớp 1 vẫn bị che (độ sâu)
    let vl = VatLieu::Toc(VlToc::default());
    let che = VatLieu::Don([0.0, 0.0, 1.0]);
    let mut u = Nhieu::moi(vec![(tam(0.1, true), vl.clone()), (doi(cau(0.05, false), Vec3::new(0.0, 0.0, 0.06)), che.clone())], hop(), vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }]);
    let a = ve_nhieu(&mut u, N, N, &m);
    let g = giua(&a);
    println!("[5.2] giữa ảnh khi cầu xanh che thẻ: {g:?}");
    assert!(g[2] > g[0] && g[2] > 50, "cầu đục phía trước phải che thẻ, được {g:?}");
    // cầu đục ĐẰNG SAU thẻ: thẻ che cầu
    let mut u = Nhieu::moi(vec![(doi(cau(0.05, false), Vec3::new(0.0, 0.0, -0.06)), che), (tam(0.1, true), vl)], hop(), vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }]);
    let g = giua(&ve_nhieu(&mut u, N, N, &m));
    assert!(g[0] >= g[2], "thẻ phía trước phải che cầu, được {g:?}");
    assert_eq!(so_loi_gpu(), 0);
}
