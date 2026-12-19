//! TOC-3.7: KetQuaToc → ChuoiLoXo/BoVaCham của lõi (chỉ VRMC_springBone 1.0). Tiêu chí: mọi joint/collider
//! trỏ đúng xương; khứ hồi kiểu lõi bằng nhau; tham số trong miền giá trị VRMC_springBone 1.0.
//! Giả: tóc giả trên thân giả. Thật: 2 tệp tóc đã chốt trên thân A (thiếu tệp → ĐỎ; bỏ qua có chủ ý: XUONG_CHO_THIEU_THAN_A=1).

mod chung_than;
use chung_than::*;
use xuong_kieu::kieu::HinhVaCham;
use xuong_toc::dung_toc::dung_toc;
use xuong_toc::gia::*;
use xuong_toc::kieu::*;
use xuong_toc::va_cham_toc::cau_hinh_toc_that;
use xuong_toc::xuat_lo_xo::*;
use xuong_va_cham::gia::XorShift;
use xuong_va_cham::kc_hop::KcHop;

fn xuong_hinh(h: &HinhVaCham) -> u32 {
    match h {
        HinhVaCham::Cau(c) => c.xuong,
        HinhVaCham::VienNang(v) => v.xuong,
    }
}

/// Kiểm đủ tiêu chí trên một kết quả + khung thân.
fn kiem_du(kq: &KetQuaToc, khung_than: &BoKhung) {
    let x = xuat(kq, khung_than).expect("xuất hợp lệ");
    let n0 = khung_than.so_xuong();
    assert_eq!(x.khung.so_xuong(), n0 + kq.xuong_moi.len());
    // Joint: xương tóc, dây cha → con, gốc chuỗi là con của Head.
    let head = khung_than.vrm_xuong(TenVrm::Head).unwrap_or(0);
    for c in &x.chuoi {
        assert_eq!(x.khung.xuong[c.khop[0].xuong].cha, Some(head));
        assert!(x.khung.xuong[c.khop[0].xuong].ten.starts_with("toc_"));
        for w in c.khop.windows(2) {
            assert_eq!(x.khung.xuong[w[1].xuong].cha, Some(w[0].xuong));
        }
        assert!(c.khop.iter().all(trong_mien), "tham số ngoài miền");
        assert!(c.nhom_va_cham.iter().all(|&g| (g as usize) < x.va_cham.nhom.len()));
    }
    // Collider: trỏ xương thân, đúng xương của nhóm (nhóm = tên xương).
    for (ten, ds) in &x.va_cham.nhom {
        for &i in ds {
            let b = xuong_hinh(&x.va_cham.hinh[i as usize]) as usize;
            assert!(b < n0);
            assert_eq!(&x.khung.xuong[b].ten, ten);
        }
    }
    // Khứ hồi kiểu lõi; ten_vrm thân giữ nguyên.
    assert_eq!(nhap(&x, n0, kq.da.clone()), *kq);
    assert_eq!(x.khung.ten_vrm, khung_than.ten_vrm);
    assert_eq!(x.khung.xuong[..n0], khung_than.xuong[..]);
}

#[test]
fn gia_xuat_dung_va_khu_hoi() {
    let (g, than) = (toc_gia(), than_toc_gia());
    let kq = dung_toc(&g.luoi, &than.xem(), &cau_hinh_gia());
    assert!(!kq.chuoi.is_empty() && !kq.va_cham.hinh.is_empty());
    kiem_du(&kq, &than.khung);
}

#[test]
fn kiem_mien_bat_loi() {
    let (g, than) = (toc_gia(), than_toc_gia());
    let kq = dung_toc(&g.luoi, &than.xem(), &cau_hinh_gia());
    let n = than.khung.so_xuong() + kq.xuong_moi.len();
    assert!(kiem_mien(&kq.chuoi, &kq.va_cham, n).is_ok());
    let hong = |f: &dyn Fn(&mut KetQuaToc)| {
        let mut k = kq.clone();
        f(&mut k);
        assert!(kiem_mien(&k.chuoi, &k.va_cham, n).is_err() || xuat(&k, &than.khung).is_err());
    };
    hong(&|k| k.chuoi[0].khop[0].xuong = n);
    hong(&|k| k.chuoi[0].khop[1].can = 1.5);
    hong(&|k| k.chuoi[0].khop[1].cung = f32::NAN);
    hong(&|k| k.chuoi[0].khop[1].r_cham = -0.01);
    hong(&|k| k.chuoi[0].khop[1].huong_trong = Vec3::new(0.0, -2.0, 0.0));
    hong(&|k| k.chuoi[0].khop.clear());
    hong(&|k| k.chuoi[0].nhom_va_cham.push(99));
    hong(&|k| k.va_cham.nhom[0].1.push(9999));
    hong(&|k| k.chuoi[0].khop.swap(0, 1));
    hong(&|k| {
        let b = k.chuoi[0].khop[0];
        k.chuoi[1].khop.push(b)
    });
    hong(&|k| {
        if let HinhVaCham::Cau(c) = &mut k.va_cham.hinh[0] { c.r = f32::NAN } else if let HinhVaCham::VienNang(v) = &mut k.va_cham.hinh[0] { v.r = -1.0 }
    });
    // Collider trỏ xương tóc → sai (collider chỉ trên thân).
    hong(&|k| match &mut k.va_cham.hinh[0] {
        HinhVaCham::Cau(c) => c.xuong = (n - 1) as u32,
        HinhVaCham::VienNang(v) => v.xuong = (n - 1) as u32,
    });
}

#[test]
fn kep_mien_ngau_nhien() {
    let mut ng = XorShift::moi(0x70C3_7);
    let bat = |ng: &mut XorShift, a: f32, b: f32| match ng.chi_so(6) {
        0 => f32::NAN,
        1 => f32::INFINITY,
        2 => f32::NEG_INFINITY,
        _ => ng.khoang(a, b),
    };
    for _ in 0..10_000 {
        let k = KhopLoXo {
            xuong: ng.chi_so(100),
            r_cham: bat(&mut ng, -0.1, 0.1),
            cung: bat(&mut ng, -2.0, 4.0),
            luc_trong: bat(&mut ng, -1.0, 2.0),
            huong_trong: Vec3::new(bat(&mut ng, -2.0, 2.0), bat(&mut ng, -2.0, 2.0), bat(&mut ng, -2.0, 2.0)),
            can: bat(&mut ng, -0.5, 1.5),
        };
        let m = kep_mien(&k);
        assert!(trong_mien(&m), "{k:?} → {m:?}");
        assert_eq!(kep_mien(&m), m, "kẹp phải lũy đẳng");
        assert_eq!(m.xuong, k.xuong);
        assert!(m.r_cham >= 0.0 && m.cung >= 0.0 && m.luc_trong >= 0.0 && (0.0..=1.0).contains(&m.can));
        assert!((m.huong_trong.length() - 1.0).abs() <= 1e-5);
        if trong_mien(&k) {
            assert_eq!(m, k);
        }
    }
}

#[test]
fn that_hai_toc_xuat_dung() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)") else { return };
    let da = nv.da.clone().expect("da");
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    for nguon in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(nguon, &nv, &kc), &format!("thiếu tệp tóc {}", nguon.tep)) else { continue };
        let than = ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: &da, moc: &[] };
        let kq = dung_toc(&toc, &than, &cau_hinh_toc_that());
        kiem_du(&kq, &nv.khung);
        let so_khop: usize = kq.chuoi.iter().map(|c| c.khop.len()).sum();
        println!("{}: {} chuỗi, {so_khop} khớp, {} collider / {} nhóm — xuất hợp lệ, khứ hồi bằng", nguon.ten, kq.chuoi.len(), kq.va_cham.hinh.len(), kq.va_cham.nhom.len());
    }
}
