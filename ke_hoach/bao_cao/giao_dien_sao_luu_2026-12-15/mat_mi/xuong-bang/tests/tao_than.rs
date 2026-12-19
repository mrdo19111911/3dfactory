//! GD-3.2: bảng Tạo thân — kéo "Chiều cao" (RawInput) → BatDauKeo, ≥ 1 DatThanh, KetThucKeo; lọc; "Về mặc định"
//! từng nhóm; thời gian vẽ 60 thanh.
mod chung;
use chung::*;
use xuong_bang::kieu::*;
use xuong_bang::{gia, tao_than::BangTaoThan};

fn vi_tri(xem: &XemTaoThan, ten: &str) -> usize {
    xem.thanh.iter().position(|t| t.ten == ten).unwrap()
}

#[test]
fn keo_chieu_cao_phat_mot_lan_keo() {
    let xem = gia::tao_than();
    for (rong, trong_dai) in [(1280.0, false), (1280.0, true)] {
        let mut p = Phien::moi(rong, 800.0);
        let mut b = TrongDai(BangTaoThan::default());
        let mut tran = BangTaoThan::default();
        let (o, l) = if trong_dai {
            assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
            let o = b.0.ds.o_hang(vi_tri(&xem, "Chiều cao")).unwrap();
            let (tu, toi) = diem_keo(o);
            (o, p.keo(&mut b, &xem, tu, toi))
        } else {
            assert!(p.khung(&mut tran, &xem, vec![]).lenh.is_empty());
            let o = tran.ds.o_hang(vi_tri(&xem, "Chiều cao")).unwrap();
            let (tu, toi) = diem_keo(o);
            (o, p.keo(&mut tran, &xem, tu, toi))
        };
        let dung = |l: &Lenh| {
            matches!(l, Lenh::DatThanh { tang: TangId::Than, ten, cu: Some(c), moi: Some(v) }
                if ten == "Chiều cao" && *c == xem.thanh[0].gia_tri && (-1.0..=1.0).contains(v))
        };
        println!("hàng Chiều cao {o:?} (trong dải: {trong_dai}): {} lệnh", l.len());
        assert!(dung_mot_lan_keo(&l, dung), "{l:?}");
        // kéo sang phải → giá trị cuối lớn hơn giá trị đầu
        let v: Vec<f32> = l.iter().filter_map(|l| if let Lenh::DatThanh { moi, .. } = l { *moi } else { None }).collect();
        assert!(v.last() > v.first() || v.len() == 1, "{v:?}");
    }
}

#[test]
fn loc_va_ve_mac_dinh_nhom() {
    let mut xem = gia::tao_than();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangTaoThan::default();
    p.khung(&mut b, &xem, vec![]);
    assert_eq!((b.ds.so_nhom(), b.ds.nut_mac_dinh.len()), (6, 6));
    // gõ "chân" (có dấu, gõ chữ thường) → chỉ còn thanh chứa "chân" (không phân biệt hoa thường)
    let o = b.loc.o;
    assert!(p.go(&mut b, &xem, o, "chân").is_empty());
    let ten: Vec<&str> = b.ds.da_ve.iter().map(|(i, _)| xem.thanh[*i as usize].ten.as_str()).collect();
    assert!(!ten.is_empty() && ten.iter().all(|t| t.to_lowercase().contains("chân")), "{ten:?}");
    assert_eq!(ten.len(), xem.thanh.iter().filter(|t| t.ten.to_lowercase().contains("chân")).count());
    b.loc.dat("");
    // nhóm "Tổng thể": đặt đúng 2 thanh lệch mặc định → "Về mặc định" phát 1 bước gộp 2 lệnh moi None
    for t in xem.thanh.iter_mut() {
        t.gia_tri = t.mac_dinh;
    }
    xem.thanh[0].gia_tri = 0.4;
    xem.thanh[3].gia_tri = -0.2;
    p.khung(&mut b, &xem, vec![]);
    let (_, o) = b.ds.nut_mac_dinh[0];
    let l = p.bam(&mut b, &xem, o.center());
    let mong = vec![
        Lenh::BatDauKeo,
        Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: Some(0.4), moi: None },
        Lenh::DatThanh { tang: TangId::Than, ten: "Tuổi".into(), cu: Some(-0.2), moi: None },
        Lenh::KetThucKeo,
    ];
    assert_eq!(l, mong);
    // nhóm không lệch: nút tắt, bấm không phát gì
    let (_, o) = b.ds.nut_mac_dinh[1];
    assert!(p.bam(&mut b, &xem, o.center()).is_empty());
}

/// 60 thanh (6 nhóm mở hết, màn hình đủ cao để mọi hàng đều thấy và được vẽ): ms trung bình mỗi khung.
fn do_ms(so: usize) -> f64 {
    let xem = gia::tao_than();
    let mut p = Phien::moi(1280.0, 2000.0);
    let mut b = BangTaoThan::default();
    for _ in 0..5 {
        p.khung(&mut b, &xem, vec![]);
    }
    assert_eq!(b.ds.da_ve.len(), 60, "phải vẽ đủ 60 thanh");
    let t0 = std::time::Instant::now();
    for _ in 0..so {
        assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    }
    t0.elapsed().as_secs_f64() * 1e3 / so as f64
}

#[test]
fn ve_60_thanh_do_thoi_gian() {
    let ms = do_ms(50);
    println!("tao_than 60 thanh: {ms:.3} ms/khung ({})", if cfg!(debug_assertions) { "debug" } else { "tối ưu" });
    // Ngưỡng 2 ms là cho bản tối ưu (xem `ve_60_thanh_duoi_2ms`); bản debug chỉ chặn hồi quy thô.
    assert!(ms < 40.0, "{ms} ms");
}

/// Tiêu chí GD-3.2: 60 thanh vẽ ≤ 2 ms. Chỉ đạt được ở bản tối ưu → `#[ignore]`;
/// chạy: `cargo test -p xuong-bang --release --test tao_than -- --ignored`.
#[test]
#[ignore]
fn ve_60_thanh_duoi_2ms() {
    let ms = do_ms(200);
    println!("tao_than 60 thanh: {ms:.3} ms/khung");
    assert!(ms <= 2.0, "{ms} ms > 2 ms");
}

/// "Về mặc định" khi đang lọc: chỉ đặt lại thanh đang HIỆN; thanh lệch bị bộ lọc ẩn giữ nguyên.
#[test]
fn ve_mac_dinh_chi_thanh_dang_hien() {
    let mut xem = gia::tao_than();
    for t in xem.thanh.iter_mut() {
        t.gia_tri = t.mac_dinh;
    }
    let (cao, tuoi) = (vi_tri(&xem, "Chiều cao"), vi_tri(&xem, "Tuổi"));
    xem.thanh[cao].gia_tri = 0.4;
    xem.thanh[tuoi].gia_tri = -0.2;
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangTaoThan::default();
    b.loc.dat("chiều cao");
    p.khung(&mut b, &xem, vec![]);
    let (_, o) = b.ds.nut_mac_dinh[0];
    let mong = vec![
        Lenh::BatDauKeo,
        Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: Some(0.4), moi: None },
        Lenh::KetThucKeo,
    ];
    assert_eq!(p.bam(&mut b, &xem, o.center()), mong);
    // chỉ thanh ẩn còn lệch → nút tắt, không phát gì
    xem.thanh[cao].gia_tri = xem.thanh[cao].mac_dinh;
    p.khung(&mut b, &xem, vec![]);
    let (_, o) = b.ds.nut_mac_dinh[0];
    assert!(p.bam(&mut b, &xem, o.center()).is_empty());
}
