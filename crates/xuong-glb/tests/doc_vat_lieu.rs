//! XUAT-8.2: đọc UV0, vật liệu PBR, ảnh nhúng, mảnh theo primitive (`doc_bo`) so với GLB dựng bằng phần GHI.
mod chung_doc;
use chung_doc::anh::{diem, doc_diem, jpeg_gia, png_4x4};
use chung_doc::vl::*;
use glam::{Vec2, Vec3};
use xuong_glb::kieu::{doc, doc_bo, doc_manh, Anh, CheDoAlpha};

fn gan(a: Vec3, b: Vec3) -> bool {
    a.abs_diff_eq(b, 1e-5)
}

#[test]
fn manh_thu_tu_ten_dinh_tam_uv() {
    let (png, jpg) = (png_4x4(10), jpeg_gia());
    let bo = doc_bo(&glb(&png, &jpg)).expect("đọc được");
    let ten: Vec<&str> = bo.manh.iter().map(|m| m.ten.as_str()).collect();
    assert_eq!(ten, ["a|do", "a|xanh", "b|do", "c|"], "thứ tự: cha trước con, nút ngoài scene bị bỏ");
    let (ma, mb) = the_gioi_ab();
    let (a, a2, b, c) = (&bo.manh[0], &bo.manh[1], &bo.manh[2], &bo.manh[3]);
    // Đỉnh nhân ma trận thế giới (a: tay phải, b: scale âm).
    for (m, du, w) in [(a, &DINH_A[..], ma), (a2, &DINH_A2[..], ma), (b, &DINH_B[..], mb)] {
        let mong: Vec<Vec3> = du.chunks(3).map(|p| w.transform_point3(Vec3::from_slice(p))).collect();
        assert_eq!(m.dinh.len(), mong.len());
        assert!(m.dinh.iter().zip(&mong).all(|(x, y)| gan(*x, *y)), "{}", m.ten);
    }
    assert!(c.dinh.iter().zip(DINH_C.chunks(3)).all(|(x, y)| gan(*x, Vec3::from_slice(y) + Vec3::new(5., 0., 0.))));
    // Tam: cục bộ; a2 đủ 2 tam; b định thức âm → đảo quấn; c giữ tam giác suy biến (không bỏ).
    assert_eq!((a.tam.clone(), a2.tam.clone()), (vec![[0, 1, 2]], vec![[0, 1, 2], [2, 1, 3]]));
    assert_eq!(b.tam, vec![[0, 2, 1]], "scale âm phải đảo chiều quấn");
    assert_eq!(c.tam, vec![[0, 1, 2], [0, 0, 0]]);
    // Pháp tuyến hình học sau khi đảo quấn phải cùng hướng với (M⁻¹)ᵀ·pháp tuyến cục bộ (a: không đảo, b: đảo).
    let phap = |m: &xuong_glb::kieu::ManhDoc| {
        let t = m.tam[0];
        (m.dinh[t[1] as usize] - m.dinh[t[0] as usize]).cross(m.dinh[t[2] as usize] - m.dinh[t[0] as usize])
    };
    let mong = |w: glam::Mat4, du: &[f32]| {
        let p: Vec<Vec3> = du.chunks(3).take(3).map(Vec3::from_slice).collect();
        w.inverse().transpose().transform_vector3((p[1] - p[0]).cross(p[2] - p[0]))
    };
    for (m, w, du) in [(a, ma, &DINH_A[..]), (b, mb, &DINH_B[..])] {
        let cos = phap(m).normalize().dot(mong(w, du).normalize());
        assert!(cos > 0.9999, "{}: cos pháp tuyến = {cos}", m.ten);
    }
    // UV đúng 100 %, rỗng khi không có.
    let uv = |d: &[f32]| -> Vec<Vec2> { d.chunks(2).map(Vec2::from_slice).collect() };
    assert_eq!((a.uv.clone(), a2.uv.clone(), b.uv.clone()), (uv(&UV_A), uv(&UV_A2), uv(&UV_B)));
    assert!(c.uv.is_empty());
    // Chỉ số vật liệu; không skin → không da.
    assert_eq!([a.vat_lieu, a2.vat_lieu, b.vat_lieu, c.vat_lieu], [Some(0), Some(1), Some(0), None]);
    assert!(bo.manh.iter().all(|m| m.da.is_none()) && bo.khung.so_xuong() == 0);
    println!("DO manh={} tam={}", bo.manh.len(), bo.manh.iter().map(|m| m.tam.len()).sum::<usize>());
}

#[test]
fn vat_lieu_va_anh() {
    let (png, jpg) = (png_4x4(10), jpeg_gia());
    let bo = doc_bo(&glb(&png, &jpg)).unwrap();
    assert_eq!(bo.vat_lieu.len(), 2);
    let (v0, v1) = (&bo.vat_lieu[0], &bo.vat_lieu[1]);
    assert_eq!(v0.ten, "do");
    assert_eq!((v0.mau_goc, v0.kim_loai, v0.nham), ([0.5, 0.25, 0.125, 0.75], 0.25, 0.75));
    assert_eq!((v0.alpha, v0.hai_mat), (CheDoAlpha::Cat(0.4), true));
    assert_eq!((v0.anh_mau, v0.anh_phap, v0.anh_kim_nham), (Some(0), None, None));
    assert_eq!((v1.ten.as_str(), v1.alpha, v1.hai_mat, v1.mau_goc), ("xanh", CheDoAlpha::Tron, false, [1.0; 4]));
    assert_eq!((v1.anh_mau, v1.anh_phap, v1.anh_kim_nham), (None, Some(0), Some(1)));
    assert_eq!(bo.anh.len(), 2);
    let (Anh::Ma { byte: b0, mime: m0 }, Anh::Ma { byte: b1, mime: m1 }) = (&bo.anh[0], &bo.anh[1]) else { panic!("ảnh phải là Anh::Ma") };
    assert_eq!((b0, m0.as_str(), b1, m1.as_str()), (&png, "image/png", &jpg, "image/jpeg"));
    // Điểm ảnh 4×4 đọc ra từ byte giữ nguyên: 16/16 đúng.
    let px = doc_diem(b0).expect("giải được PNG tự dựng");
    let dung = (0..16).filter(|&k| px[k] == diem(10, (k % 4) as u8, (k / 4) as u8)).count();
    println!("DO diem_anh_dung={dung}/16 uv_dung=3/3 vat_lieu={}", bo.vat_lieu.len());
    assert_eq!(dung, 16);
}

#[test]
fn nhan_vat_gop_co_uv_vat_lieu_mac_dinh() {
    let kq = doc(&glb(&png_4x4(1), &jpeg_gia())).unwrap();
    // Mảnh "c" không UV → mảng UV gộp bị bỏ (quy ước cũ); primitive không vật liệu trỏ vật liệu mặc định thêm cuối.
    assert!(kq.nhan_vat.uv.is_none());
    assert_eq!(kq.vat_lieu.len(), 3);
    assert_eq!(kq.vat_lieu[2].ten, "mac_dinh");
    let vl: Vec<u32> = kq.nhan_vat.nhom.iter().map(|g| g.vat_lieu).collect();
    // `doc` gộp MỌI nút có lưới theo chỉ số nút (kể cả nút ngoài scene) — khác `doc_bo` (chỉ scene).
    assert_eq!(vl, vec![0, 1, 0, 2, 0, 1]);
    assert_eq!(kq.anh.len(), 2);
}

#[test]
fn doc_hai_lan_trung_bit() {
    let byte = glb(&png_4x4(3), &jpeg_gia());
    let (x, y) = (doc_manh(&byte).unwrap(), doc_manh(&byte).unwrap());
    let bit = |m: &[xuong_glb::kieu::ManhDoc]| -> Vec<u32> {
        m.iter()
            .flat_map(|m| {
                let d = m.dinh.iter().flat_map(|v| v.to_array()).chain(m.uv.iter().flat_map(|u| u.to_array()));
                d.map(f32::to_bits).chain(m.tam.iter().flatten().copied()).collect::<Vec<_>>()
            })
            .collect()
    };
    assert_eq!(bit(&x), bit(&y));
    assert_eq!(x.iter().map(|m| m.ten.clone()).collect::<Vec<_>>(), y.iter().map(|m| m.ten.clone()).collect::<Vec<_>>());
    println!("DO doc_hai_lan_trung_bit=1 ({} giá trị)", bit(&x).len());
}

#[test]
fn manh_co_da_theo_skin_dau() {
    let bo = doc_bo(&xuong_glb::gia::glb_da_hai_xuong()).unwrap();
    assert_eq!((bo.manh.len(), bo.khung.so_xuong()), (1, 2));
    let da = bo.manh[0].da.as_ref().expect("primitive có skin phải có da");
    assert_eq!(da.so_dinh(), 4);
    let nv = doc(&xuong_glb::gia::glb_da_hai_xuong()).unwrap().nhan_vat;
    assert_eq!(Some(da), nv.da.as_ref(), "da theo mảnh = da của bộ đọc gộp (một primitive)");
    assert_eq!(bo.manh[0].ten, "luoi|");
}
