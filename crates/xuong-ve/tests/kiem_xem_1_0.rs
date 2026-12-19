//! Phép kiểm độc lập mục XEM-1.0 (agent kiểm, không phải tác giả). Chỉ dùng API công khai của crate.
//! In số đo bằng `println!` (chạy với `--nocapture` để xem).

use xuong_ve::gia::{anh_gia, luoi_gia, BoVeGia, UngDungGia};
use xuong_ve::kieu::*;

/// Hướng "ra ngoài" mong đợi của vật thứ `k` tại điểm `p` (theo mô tả trong gia.rs).
fn huong_ngoai(k: usize, p: Vec3) -> Vec3 {
    match k {
        0 => Vec3::new(p.x + 0.6, 0.0, p.z),        // ống trục đứng x = −0,6, z = 0
        1 => p - Vec3::new(0.0, 0.3, 0.0),          // cầu da
        2 | 3 => Vec3::Z,                           // dải tóc, tấm vải: mặt trước +z
        _ => p - Vec3::new(0.0, 0.38, 0.24),        // mắt cầu
    }
}

#[test]
fn kiem_luoi_gia() {
    let ds = luoi_gia();
    assert_eq!(ds.len(), 5, "phải 5 vật");
    let mut loai = [false; 5];
    for (_, v) in &ds {
        let k = match v {
            VatLieu::Don(_) => 0,
            VatLieu::Da(_) => 1,
            VatLieu::Toc(_) => 2,
            VatLieu::Vai(_) => 3,
            VatLieu::Mat(_) => 4,
        };
        assert!(!loai[k], "trùng loại vật liệu {k}");
        loai[k] = true;
    }
    assert!(loai.iter().all(|&b| b));
    assert_eq!(ds, luoi_gia(), "không tất định");
    for (k, (l, _)) in ds.iter().enumerate() {
        let n = l.vi_tri.len();
        assert_eq!(l.phap.len(), n);
        let uv = l.uv.as_ref().expect("thiếu uv");
        assert_eq!(uv.len(), n, "vật {k}: uv lệch độ dài");
        assert!(uv.iter().all(|t| (0.0..=1.0).contains(&t.x) && (0.0..=1.0).contains(&t.y)), "vật {k}: uv ngoài [0,1]");
        let lech_max = l.phap.iter().map(|p| (p.length() - 1.0).abs()).fold(0.0f32, f32::max);
        assert!(lech_max <= 1e-4, "vật {k}: |pháp| lệch {lech_max}");
        assert!(l.vi_tri.iter().chain(&l.phap).all(|v| v.is_finite()));
        // pháp tuyến mặt cộng dồn về đỉnh
        let mut tong_mat = vec![Vec3::ZERO; n];
        let mut dien_tich_min = f32::INFINITY;
        let mut tam_cung_phia = 0;
        for t in &l.tam {
            assert!(t.iter().all(|&i| (i as usize) < n), "vật {k}: chỉ số tràn {t:?}");
            assert!(t[0] != t[1] && t[1] != t[2] && t[0] != t[2], "vật {k}: chỉ số lặp {t:?}");
            let [a, b, c] = t.map(|i| l.vi_tri[i as usize]);
            let e = (b - a).cross(c - a);
            dien_tich_min = dien_tich_min.min(0.5 * e.length());
            let tb = (a + b + c) / 3.0;
            if e.dot(huong_ngoai(k, tb)) > 0.0 {
                tam_cung_phia += 1;
            }
            for &i in t {
                tong_mat[i as usize] += e;
            }
        }
        assert!(dien_tich_min > 1e-9, "vật {k}: tam giác suy biến (diện tích {dien_tich_min})");
        let dung_dinh = (0..n).filter(|&i| tong_mat[i] == Vec3::ZERO || tong_mat[i].dot(l.phap[i]) > 0.0).count();
        let ra_ngoai = (0..n).filter(|&i| l.phap[i].dot(huong_ngoai(k, l.vi_tri[i])) > 0.0).count();
        let pt = |x: usize, m: usize| 100.0 * x as f64 / m as f64;
        println!(
            "vat {k}: {n} dinh, {} tam, dt_min {dien_tich_min:.2e}, |phap| lech max {lech_max:.1e}, phap dinh cung phia mat {:.1}%, phap dinh ra ngoai {:.1}%, tam ra ngoai {:.1}%",
            l.tam.len(),
            pt(dung_dinh, n),
            pt(ra_ngoai, n),
            pt(tam_cung_phia, l.tam.len())
        );
        assert_eq!(dung_dinh, n, "vật {k}: pháp tuyến đỉnh ngược pháp tuyến mặt");
        assert_eq!(ra_ngoai, n, "vật {k}: pháp tuyến đỉnh không hướng ra ngoài");
        assert_eq!(tam_cung_phia, l.tam.len(), "vật {k}: tam giác quay vào trong");
    }
}

#[test]
fn kiem_bo_ve_gia_dem() {
    let mut bv = BoVeGia::default();
    let ds = luoi_gia();
    let mut byte = 0u64;
    let mut id = Vec::new();
    for (l, _) in &ds {
        id.push(bv.tai_luoi(l));
        byte += (l.vi_tri.len() * 32 + l.tam.len() * 12) as u64;
    }
    let a = anh_gia(20, 10);
    let ia = bv.tai_anh(&a);
    byte += 20 * 10 * 4;
    assert_eq!(bv.byte_tai, byte);
    assert_eq!((bv.so_tai_luoi, bv.so_tai_anh), (5, 1));
    let mut ds_id = id.clone();
    ds_id.push(ia);
    ds_id.sort();
    ds_id.dedup();
    assert_eq!(ds_id.len(), 6, "id phải khác nhau");
    assert!(ds_id.iter().all(|&i| i >= 1));
    // ghi 7 đỉnh từ đầu 3 vào lưới 0 → 7·24 byte
    let n0 = ds[0].0.vi_tri.len() as u32;
    bv.ghi_dinh(id[0], 3, &[Vec3::ONE; 7], &[Vec3::Y; 7]);
    bv.ghi_dinh(id[0], n0 - 1, &[Vec3::ONE; 2], &[Vec3::Y; 2]); // tràn 1 đỉnh → bỏ qua
    bv.ghi_dinh(id[0], n0 - 2, &[Vec3::ONE; 2], &[Vec3::Y; 2]); // vừa khít
    assert_eq!(bv.so_ghi_dinh, 3);
    assert_eq!(bv.byte_ghi, 9 * 24);
    assert_eq!(bv.loi.len(), 1);
    bv.bo(id[1]);
    bv.bo_anh(ia);
    assert_eq!((bv.so_bo, bv.so_bo_anh, bv.luoi.len(), bv.anh.len()), (1, 1, 4, 0));
    println!("bo_ve_gia: byte_tai {} byte_ghi {}", bv.byte_tai, bv.byte_ghi);
}

#[test]
fn kiem_ung_dung_gia_100_khung() {
    let mut u = UngDungGia::moi();
    let mut bv = BoVeGia::default();
    let n0 = luoi_gia()[0].0.vi_tri.len() as u64;
    let mut hop0 = None;
    for k in 0..100u64 {
        let ghi_truoc = bv.so_ghi_dinh;
        let c = u.khung(1.0 / 30.0, &mut bv);
        assert_eq!(c.vat.len(), 5, "khung {k}");
        assert!(c.den.iter().filter(|d| d.bong).count() >= 1);
        let (nho, lon) = c.hop;
        assert!(nho.cmplt(lon).all(), "hộp bao sai");
        hop0.get_or_insert(c.hop);
        assert_eq!(bv.so_ghi_dinh, ghi_truoc + 1, "khung {k} không ghi_dinh");
        assert!(c.vat.iter().all(|v| bv.luoi.contains_key(&v.luoi)));
        assert!(c.vat[0].luoi != 0);
    }
    assert_eq!(bv.so_tai_luoi, 5, "chỉ tải lưới một lần");
    assert_eq!(bv.byte_ghi, 100 * n0 * 24);
    assert!(bv.loi.is_empty(), "{:?}", bv.loi);
    assert!((u.gio - 100.0 / 30.0).abs() < 1e-3);
    assert_eq!(u.so_khung, 100);
    println!("ung_dung_gia: 100 khung, so_ghi_dinh {}, byte_ghi {}", bv.so_ghi_dinh, bv.byte_ghi);
}

#[test]
fn kiem_chay_ve_ngoai_tra_err() {
    // `chay` gọi từ luồng test (không phải luồng chính) → Err, không mở cửa sổ, không panic.
    let r = std::panic::catch_unwind(|| chay(Box::new(UngDungGia::moi())));
    assert!(matches!(r, Ok(Err(_))), "chay phải trả Err không panic");
    // `ve_ngoai` bản thật (XEM-2.1): không panic; có GPU → ảnh đúng cỡ; không có GPU → Err.
    let r = std::panic::catch_unwind(|| ve_ngoai(&mut UngDungGia::moi(), 32, 24, &MayQuay::default(), 0.0));
    match r {
        Ok(Ok(a)) => assert_eq!((a.rong, a.cao, a.dl.len()), (32, 24, 32 * 24 * 4), "ảnh sai cỡ"),
        Ok(Err(e)) => println!("BỎ QUA: ve_ngoai Err (không có GPU?): {e}"),
        Err(_) => panic!("ve_ngoai panic"),
    }
}
