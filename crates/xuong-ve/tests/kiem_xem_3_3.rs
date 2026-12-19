//! KIỂM ĐỘC LẬP XEM-3.3 (vật liệu da). Test của người kiểm. Phần "so ảnh chuẩn ≤ 0,5 %" CHƯA chấm (chờ duyệt ảnh).
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::thiet_bi::so_loi_gpu;

const R: f32 = 0.1;
const N: u32 = 192;

fn hop() -> (Vec3, Vec3) {
    (Vec3::splat(-R), Vec3::splat(R))
}

fn da(uv: bool, anh: Vec<AnhRgba8>, vl: impl Fn(&[Option<IdAnh>]) -> VlDa + 'static) -> Dong {
    let mut d = Dong::moi(cau(R, uv), hop(), move |ids| VatLieu::Da(vl(ids)));
    d.anh = anh;
    d
}

fn ve(d: Dong) -> AnhRgba8 {
    ve1(d, N, N, &may_cho(hop(), N, N))
}

fn mau0(v: VlDa) -> impl Fn(&[Option<IdAnh>]) -> VlDa {
    move |_| v.clone()
}

fn tuyen_tinh(c: u8) -> f32 {
    let x = c as f32 / 255.0;
    if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

#[test]
fn thong_so_xau_ra_nhu_thong_so_sach_va_cuc_tri_khong_panic() {
    if !co_gpu() {
        return;
    }
    let goc = VlDa::default();
    let tat = VlDa { ban_kinh_tan_xa: 0.0, ..goc.clone() };
    let nan = f32::NAN;
    let cap: Vec<(&str, VlDa, VlDa)> = vec![
        ("nhám NaN", VlDa { nham: nan, ..goc.clone() }, VlDa { nham: 0.5, ..goc.clone() }),
        ("nhám 5", VlDa { nham: 5.0, ..goc.clone() }, VlDa { nham: 1.0, ..goc.clone() }),
        ("nhám -1", VlDa { nham: -1.0, ..goc.clone() }, VlDa { nham: 0.03, ..goc.clone() }),
        ("màu gốc NaN/âm", VlDa { mau_goc: [nan, -1.0, 0.7], ..goc.clone() }, VlDa { mau_goc: [0.0, 0.0, 0.7], ..goc.clone() }),
        ("tán xạ âm", VlDa { tan_xa: [-1.0; 3], ..goc.clone() }, tat.clone()),
        ("tán xạ NaN", VlDa { tan_xa: [nan; 3], ..goc.clone() }, tat.clone()),
        ("bán kính NaN", VlDa { ban_kinh_tan_xa: nan, ..goc.clone() }, tat.clone()),
        ("bán kính -∞", VlDa { ban_kinh_tan_xa: f32::NEG_INFINITY, ..goc.clone() }, tat.clone()),
        ("bán kính +∞", VlDa { ban_kinh_tan_xa: f32::INFINITY, ..goc.clone() }, tat.clone()),
    ];
    for (ten, xau, sach) in cap {
        let (a, b) = (ve(da(true, vec![], mau0(xau))), ve(da(true, vec![], mau0(sach))));
        let (n, _) = lech(&a, &b, 0);
        println!("[3.3] {ten}: {n} điểm lệch so với bản sạch");
        assert_eq!(n, 0, "{ten}");
    }
    // cực trị HỮU HẠN (không bị làm sạch): chỉ cần có vật, không panic, không toàn đen/toàn trắng
    for (ten, v) in [
        ("bán kính 1e30", VlDa { ban_kinh_tan_xa: 1e30, ..goc.clone() }),
        ("bán kính 1e-30", VlDa { ban_kinh_tan_xa: 1e-30, ..goc.clone() }),
        ("tán xạ 1e30", VlDa { tan_xa: [1e30, 0.0, 0.0], ..goc.clone() }),
        ("màu gốc 1e30", VlDa { mau_goc: [1e30; 3], ..goc.clone() }),
    ] {
        let a = ve(da(true, vec![], mau0(v)));
        let k = so_khac_nen(&a, 3);
        println!("[3.3] QUAN SÁT {ten}: {k} điểm khác nền, giữa {:?}", giua(&a));
        if k <= 500 {
            println!("[3.3] LỖI NHẸ XÁC NHẬN: {ten} → mất vật (NaN do tràn f32)");
        }
    }
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn anh_mau_dung_khong_gian_mau_va_nhan_voi_mau_goc() {
    if !co_gpu() {
        return;
    }
    let tat = VlDa { ban_kinh_tan_xa: 0.0, mau_goc: [1.0; 3], ..VlDa::default() };
    let c = [200u8, 100, 50, 255];
    let mong = [tuyen_tinh(200), tuyen_tinh(100), tuyen_tinh(50)];
    // đối chứng: albedo là hằng, không ảnh
    let tham_chieu = ve(da(true, vec![], mau0(VlDa { mau_goc: mong, ..tat.clone() })));
    // ảnh phẳng sRGB (đúng) và ảnh phẳng 1×1
    for (ten, anh) in [("sRGB 8×8", anh_phang(8, c, true)), ("sRGB 1×1", anh_phang(1, c, true))] {
        let t = tat.clone();
        let a = ve(da(true, vec![anh], move |ids| VlDa { mau: ids[0], ..t.clone() }));
        let (n, p) = lech(&a, &tham_chieu, 3);
        println!("[3.3] ảnh màu {ten} vs albedo hằng tuyến tính: {n} điểm lệch > 3/255 ({p:.3} %)");
        assert!(n < 30, "{ten}: ảnh sRGB phải được giải mã đúng (lệch {n})");
    }
    // cờ srgb = false: byte coi là tuyến tính → albedo = c/255
    let tuyen = [200.0 / 255.0, 100.0 / 255.0, 50.0 / 255.0];
    let thc2 = ve(da(true, vec![], mau0(VlDa { mau_goc: tuyen, ..tat.clone() })));
    let t = tat.clone();
    let a2 = ve(da(true, vec![anh_phang(8, c, false)], move |ids| VlDa { mau: ids[0], ..t.clone() }));
    let (n2, _) = lech(&a2, &thc2, 3);
    println!("[3.3] ảnh srgb=false vs albedo c/255: {n2} điểm lệch");
    assert!(n2 < 30);
    assert!(lech(&a2, &tham_chieu, 8).0 > 500, "cờ srgb phải đổi kết quả");
    // ảnh trắng × mau_goc = mau_goc
    let k = VlDa { mau_goc: [0.3, 0.5, 0.8], ban_kinh_tan_xa: 0.0, ..VlDa::default() };
    let (k1, k2) = (k.clone(), k.clone());
    let a3 = ve(da(true, vec![anh_phang(4, [255; 4], true)], move |ids| VlDa { mau: ids[0], ..k1.clone() }));
    let b3 = ve(da(true, vec![], mau0(k2)));
    assert!(lech(&a3, &b3, 2).0 < 30, "ảnh trắng không được đổi màu gốc");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn anh_phap_phang_khong_doi_anh_uv_suy_bien_khong_nan_anh_le_cuc_doan() {
    if !co_gpu() {
        return;
    }
    let goc = VlDa { ban_kinh_tan_xa: 0.01, ..VlDa::default() };
    let khong = ve(da(true, vec![], mau0(goc.clone())));
    // pháp tuyến phẳng (128,128,255) ≈ không ảnh (sai ≤ 3/255 ở 99 % điểm)
    let g = goc.clone();
    let phang = ve(da(true, vec![anh_phang(8, [128, 128, 255, 255], false)], move |ids| VlDa { phap: ids[0], ..g.clone() }));
    let (n, p) = lech(&phang, &khong, 3);
    println!("[3.3] pháp tuyến phẳng vs không ảnh: {n} điểm lệch > 3/255 ({p:.3} %)");
    assert!(p < 1.0, "ảnh pháp tuyến phẳng đổi {p:.2} % ảnh");
    // pháp tuyến nghiêng mạnh (255,128,128) phải đổi
    let g = goc.clone();
    let nghieng = ve(da(true, vec![anh_phang(8, [255, 128, 128, 255], false)], move |ids| VlDa { phap: ids[0], ..g.clone() }));
    assert!(lech(&nghieng, &khong, 8).1 > 1.0, "pháp tuyến nghiêng phải đổi ảnh");
    // uv suy biến (mọi uv bằng nhau) + ảnh pháp tuyến: không NaN, vật vẫn như không ảnh pháp
    let mut l = cau(R, true);
    l.uv = Some(vec![Vec2::new(0.3, 0.3); l.vi_tri.len()]);
    let g = goc.clone();
    let mut d = Dong::moi(l, hop(), move |ids| VatLieu::Da(VlDa { phap: ids[0], ..g.clone() }));
    d.anh = vec![anh_phang(8, [255, 128, 128, 255], false)];
    let suy_bien = ve(d);
    let k = so_khac_nen(&suy_bien, 3);
    println!("[3.3] uv suy biến + ảnh pháp: {k} điểm khác nền, lệch so với không ảnh {:?}", lech(&suy_bien, &khong, 8));
    assert!(k > 500, "uv suy biến làm mất vật");
    if lech(&suy_bien, &khong, 8).1 > 5.0 {
        println!("[3.3] LỖI NHẸ XÁC NHẬN: uv suy biến + ảnh pháp tuyến → pháp tuyến bị nghiêng theo nhiễu số (ngưỡng m > 1e-30 tuyệt đối trong da.wgsl:75)");
    }
    // ảnh lẻ: 3×5, 1×1, rất hẹp 1×64 + lưới uv ngoài [0,1] (lặp)
    for (ten, a) in [
        ("3×5", AnhRgba8 { rong: 3, cao: 5, dl: (0..15).flat_map(|i| [i * 16, 255 - i * 16, 90, 255]).collect(), srgb: true }),
        ("1×64", AnhRgba8 { rong: 1, cao: 64, dl: (0..64).flat_map(|i| [(i * 4) as u8, 128, 0, 255]).collect(), srgb: true }),
    ] {
        let g = goc.clone();
        let r = ve(da(true, vec![a], move |ids| VlDa { mau: ids[0], ..g.clone() }));
        println!("[3.3] ảnh {ten}: {} điểm khác nền", so_khac_nen(&r, 3));
        assert!(so_khac_nen(&r, 3) > 500, "ảnh {ten} làm mất vật");
    }
    let mut l = cau(R, true);
    l.uv.as_mut().unwrap().iter_mut().for_each(|t| *t = *t * 7.0 - Vec2::splat(3.0));
    let g = goc.clone();
    let mut d = Dong::moi(l, hop(), move |ids| VatLieu::Da(VlDa { mau: ids[0], ..g.clone() }));
    d.anh = vec![anh_o(16, [255, 255, 255, 255], [60, 30, 20, 255], true)];
    assert!(so_khac_nen(&ve(d), 3) > 500, "uv ngoài [0,1] phải lặp, không mất vật");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn id_la_va_anh_nap_muon() {
    if !co_gpu() {
        return;
    }
    let goc = VlDa { ban_kinh_tan_xa: 0.01, ..VlDa::default() };
    let khong = ve(da(true, vec![], mau0(goc.clone())));
    for id in [0u32, u32::MAX, 1] {
        // id 1 = chính lưới (không phải ảnh): không được dùng như ảnh
        let g = goc.clone();
        let a = ve(da(true, vec![], move |_| VlDa { mau: Some(id), phap: Some(id), ..g.clone() }));
        assert_eq!(lech(&a, &khong, 0).0, 0, "id ảnh {id} phải như không ảnh");
    }
    // ảnh nạp SAU khi nhóm 1 đã dựng với cùng id (tác giả ghi: chưa được dùng)
    let g = goc.clone();
    let mk = move || {
        let g = g.clone();
        let mut d = da(true, vec![anh_phang(8, [255, 40, 40, 255], true)], move |ids| VlDa { mau: ids[0], ..g.clone() });
        d.du_doan = true;
        d
    };
    let (muon, ngay, dau) = thu_nap_muon(mk, N, N, &may_cho(hop(), N, N));
    let (n_ngay, _) = lech(&ngay, &dau, 8);
    let (n_muon_ngay, _) = lech(&muon, &ngay, 8);
    let (n_muon_dau, _) = lech(&muon, &dau, 0);
    println!("[3.3] nạp muộn: ảnh có tác dụng khi nạp ngay = {n_ngay} điểm; khung cuối nạp muộn lệch bản nạp ngay {n_muon_ngay} điểm, lệch khung chưa có ảnh {n_muon_dau} điểm");
    assert!(n_ngay > 1000, "đối chứng: ảnh nạp ngay phải đổi màu");
    if n_muon_ngay > 100 {
        println!("[3.3] LỖI XÁC NHẬN: ảnh nạp sau khi nhóm đã dựng KHÔNG được dùng (giống khung chưa có ảnh: {})", n_muon_dau == 0);
    }
}
