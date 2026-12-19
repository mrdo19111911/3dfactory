//! Test của `va_cham` trên dữ liệu giả `gia_hai_tam`.

use super::*;

fn ke(tam: &[[u32; 3]], n: usize) -> Ke {
    let (con_tro, ke) = xuong_kieu::kieu::ke_dinh(tam, n);
    Ke { con_tro, ke }
}

fn chay(ch: &CauHinhVaCham) -> (Vec<Vec3>, Vec<[u32; 3]>, KetQuaVaCham) {
    let (nghi, tam, x) = gia_hai_tam();
    let mn: Vec<(u32, f32)> = (0..x.len() as u32).map(|v| (v, 1.0)).collect();
    let k = ke(&tam, x.len());
    let kq = giai_va_cham(&DauVaoVaCham { nghi: &nghi, tam: &tam, x: &x, mat_na: &mn, ke: &k, co: 1.0 }, ch);
    (x, tam, kq)
}

#[test]
fn gia_co_xuyen_luc_tu_the_khong_xuyen_luc_nghi() {
    let (nghi, tam, x) = gia_hai_tam();
    let mn: Vec<(u32, f32)> = (0..x.len() as u32).map(|v| (v, 1.0)).collect();
    assert_eq!(nghi.len(), 32);
    assert_eq!(tam.len(), 36);
    assert!(cap_xuyen_mat_na(&nghi, &tam, &mn).is_empty());
    assert!(!cap_xuyen_mat_na(&x, &tam, &mn).is_empty());
}

#[test]
fn mat_na_rong_khong_dem_cap() {
    let (_, tam, x) = gia_hai_tam();
    assert!(cap_xuyen_mat_na(&x, &tam, &[]).is_empty());
}

#[test]
fn mat_na_rong_giu_nguyen_luoi() {
    let (nghi, tam, x) = gia_hai_tam();
    let k = ke(&tam, x.len());
    let kq = giai_va_cham(&DauVaoVaCham { nghi: &nghi, tam: &tam, x: &x, mat_na: &[], ke: &k, co: 1.0 }, &CauHinhVaCham::default());
    assert_eq!(kq.y, x);
    assert_eq!((kq.cap_truoc, kq.dinh_doi), (0, 0));
}

#[test]
fn khong_xuyen_giu_nguyen_luoi() {
    let (nghi, tam, _) = gia_hai_tam();
    let mn: Vec<(u32, f32)> = (0..nghi.len() as u32).map(|v| (v, 1.0)).collect();
    let k = ke(&tam, nghi.len());
    let kq = giai_va_cham(&DauVaoVaCham { nghi: &nghi, tam: &tam, x: &nghi, mat_na: &mn, ke: &k, co: 1.0 }, &CauHinhVaCham::default());
    assert_eq!(kq.y, nghi);
    assert_eq!((kq.cap_truoc, kq.cap_sau, kq.so_vong, kq.dinh_doi), (0, 0, 0, 0));
}

#[test]
fn tat_dinh_va_chi_doi_trong_mat_na() {
    let (a, b) = (chay(&CauHinhVaCham::default()).2, chay(&CauHinhVaCham::default()).2);
    assert_eq!(a, b);
    let (nghi, tam, x) = gia_hai_tam();
    // Chỉ tấm B (đỉnh 16..32) được dời: tấm A đứng yên từng bit, B vẫn gỡ được xuyên một mình.
    let mn: Vec<(u32, f32)> = (16..32u32).map(|v| (v, 1.0)).collect();
    let k = ke(&tam, x.len());
    let kq = giai_va_cham(&DauVaoVaCham { nghi: &nghi, tam: &tam, x: &x, mat_na: &mn, ke: &k, co: 1.0 }, &CauHinhVaCham::default());
    assert_eq!(&kq.y[..16], &x[..16]);
    assert!(kq.cap_sau < kq.cap_truoc);
}

/// Hành vi ĐÍCH: sau giải không còn cặp xuyên, có đỉnh dời, độ dời có chặn,
/// cạnh không co/giãn quá 15 %.
#[test]
fn sau_giai_khong_con_xuyen() {
    let (x, tam, kq) = chay(&CauHinhVaCham::default());
    assert!(kq.cap_truoc > 0);
    assert_eq!(kq.cap_sau, 0);
    assert!(kq.dinh_doi > 0 && kq.doi_max < 0.2);
    for t in &tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let r = kq.y[a].distance(kq.y[b]) / x[a].distance(x[b]);
            assert!((0.85..=1.15).contains(&r), "cạnh {a}-{b} tỉ lệ {r}");
        }
    }
}

/// Cờ nguồn "vc" mặc định TẮT: `dung_dich` không gọi `giai_va_cham` ⇒ kết quả trùng từng bit với trước khi có nguồn.
#[test]
fn co_vc_mac_dinh_tat() {
    assert_eq!(crate::dich::CauHinhDich::default().va_cham, None);
}
