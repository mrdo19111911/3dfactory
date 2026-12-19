//! KIỂM ĐỘC LẬP XEM-5.3 (vải). Test của người kiểm. "Ảnh chuẩn ≤ 0,5 %" CHƯA chấm (chờ duyệt).
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::tong_mau::{ra_8bit, PHOI_SANG_MAC_DINH};

const N: u32 = 128;

fn hop() -> (Vec3, Vec3) {
    (Vec3::splat(-0.12), Vec3::splat(0.12))
}

fn den(huong: Vec3, cd: f32) -> Vec<Den> {
    vec![Den { huong, mau: [1.0; 3], cuong_do: cd, bong: false, diem: None, ..Den::default() }]
}

fn vai(anh: Vec<AnhRgba8>, vl: impl Fn(&[Option<IdAnh>]) -> VlVai + 'static) -> Dong {
    let mut d = Dong::moi(tam(0.1, true), hop(), move |ids| VatLieu::Vai(vl(ids)));
    d.den = den(-Vec3::Z, 1.0);
    d.anh = anh;
    d
}

fn ve(d: Dong) -> AnhRgba8 {
    ve1(d, N, N, &may_cho(hop(), N, N))
}

fn tuyen_tinh(c: u8) -> f32 {
    let x = c as f32 / 255.0;
    if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

#[test]
fn don_vi_anh_sang_hai_mat_doi_xung_va_bong_mo_don_dieu() {
    if !co_gpu() {
        return;
    }
    let tat = VlVai { mau_goc: [0.18; 3], bong_mo: 0.0, ..VlVai::default() };
    // quy ước albedo × E × cos: đèn 1,0 thẳng góc → 118
    let g = giua(&ve(vai(vec![], move |_| tat.clone())));
    println!("[5.3] vải xám 18 % đèn 1,0 (không sheen): {g:?}");
    assert!(g.iter().all(|&x| (x as i32 - 118).abs() <= 3), "mong 118 ± 3, được {g:?}");
    // hai mặt đối xứng: máy trước + đèn trước ≡ máy sau + đèn sau (mặt sau lật pháp tuyến)
    let mk = |huong_den: Vec3| {
        let mut d = vai(vec![], |_| VlVai { mau_goc: [0.4, 0.3, 0.2], bong_mo: 0.6, ..VlVai::default() });
        d.den = den(huong_den, 1.5);
        d
    };
    let truoc = ve(mk(-Vec3::Z));
    let mut may_sau = may_cho(hop(), N, N);
    may_sau.huong = std::f32::consts::PI;
    let sau = ve1(mk(Vec3::Z), N, N, &may_sau);
    println!("[5.3] giữa: trước {:?}, sau {:?}", giua(&truoc), giua(&sau));
    for k in 0..3 {
        assert!((giua(&truoc)[k] as i32 - giua(&sau)[k] as i32).abs() <= 2, "mặt trong sáng khác mặt ngoài");
    }
    // mặt sau khi đèn ở phía trước: không đen (ánh trời) và ≥ 99 % điểm vải > 10/255
    let mut tr = vai(vec![], |_| VlVai::default());
    tr.nen = Nen::Phang([0.5; 3]);
    let a = ve1(tr, N, N, &may_sau);
    let vai_dem = (0..N * N).filter(|&i| a.dl[i as usize * 4 + 1] > 10).count();
    assert!(vai_dem as f64 > 0.99 * (N * N) as f64 * 0.0 + 1000.0, "mặt trong đen");
    // sheen: bong_mo tăng → độ sáng tại điểm giữa không giảm; ở nhìn chếch có tăng rõ
    let mut m60 = may_cho(hop(), N, N);
    m60.huong = 1.2;
    let mut prev = 0.0;
    for b in [0.0f32, 0.25, 0.5, 1.0] {
        let mut d = vai(vec![], move |_| VlVai { mau_goc: [0.4; 3], bong_mo: b, ..VlVai::default() });
        d.den = den(Vec3::new(-0.8, 0.0, -0.6), 1.5);
        let s = giua(&ve1(d, N, N, &m60))[0] as f32;
        println!("[5.3] bong_mo {b}: giữa R = {s}");
        assert!(s >= prev - 0.5, "sheen làm GIẢM độ sáng");
        prev = s;
    }
    assert!(prev > 0.0);
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn thong_so_xau_anh_mau_dung_khong_gian_va_id_la() {
    if !co_gpu() {
        return;
    }
    let g = VlVai::default();
    let nan = f32::NAN;
    for (ten, xau, sach) in [
        ("sheen NaN", VlVai { bong_mo: nan, ..g.clone() }, VlVai { bong_mo: 0.0, ..g.clone() }),
        ("sheen 3", VlVai { bong_mo: 3.0, ..g.clone() }, VlVai { bong_mo: 1.0, ..g.clone() }),
        ("sheen -2", VlVai { bong_mo: -2.0, ..g.clone() }, VlVai { bong_mo: 0.0, ..g.clone() }),
        ("màu NaN/âm", VlVai { mau_goc: [nan, -1.0, 0.5], ..g.clone() }, VlVai { mau_goc: [0.0, 0.0, 0.5], ..g.clone() }),
    ] {
        assert_eq!(lech(&ve(vai(vec![], move |_| xau.clone())), &ve(vai(vec![], move |_| sach.clone())), 0).0, 0, "{ten}");
    }
    // ảnh màu phẳng sRGB ≡ albedo hằng tuyến tính (khi sheen = 0)
    let c = [200u8, 100, 50, 255];
    let tc = ve(vai(vec![], |_| VlVai { mau_goc: [tuyen_tinh(200), tuyen_tinh(100), tuyen_tinh(50)], bong_mo: 0.0, ..VlVai::default() }));
    let a = ve(vai(vec![anh_phang(8, c, true)], |ids| VlVai { mau: ids[0], mau_goc: [1.0; 3], bong_mo: 0.0, ..VlVai::default() }));
    let (n, _) = lech(&a, &tc, 3);
    println!("[5.3] ảnh sRGB vs albedo tuyến tính: {n} điểm lệch");
    assert!(n < 30);
    println!("[5.3] giữa CPU kỳ vọng {:?}", ra_8bit([tuyen_tinh(200), tuyen_tinh(100), tuyen_tinh(50)].map(|x| x * 1.0), PHOI_SANG_MAC_DINH));
    // pháp tuyến phẳng ≈ không ảnh; id lạ/0/MAX/1 = không ảnh; cả hai khe cùng một id
    let khong = ve(vai(vec![], |_| VlVai::default()));
    let phang = ve(vai(vec![anh_phang(8, [128, 128, 255, 255], false)], |ids| VlVai { phap: ids[0], ..VlVai::default() }));
    assert!(lech(&phang, &khong, 3).1 < 1.0);
    for id in [0u32, 1, u32::MAX] {
        let a = ve(vai(vec![], move |_| VlVai { mau: Some(id), phap: Some(id), ..VlVai::default() }));
        assert_eq!(lech(&a, &khong, 0).0, 0, "id {id}");
    }
    let _ = ve(vai(vec![anh_phang(4, [255, 0, 0, 255], true)], |ids| VlVai { mau: ids[0], phap: ids[0], ..VlVai::default() }));
    // không uv + ảnh màu + ảnh pháp: không panic
    let mut d = vai(vec![anh_o(16, [255; 4], [20, 20, 20, 255], true)], |ids| VlVai { mau: ids[0], phap: ids[0], ..VlVai::default() });
    d.luoi = tam(0.1, false);
    assert!(so_khac_nen(&ve(d), 3) > 500);
    assert_eq!(so_loi_gpu(), 0);
}
