//! GD-3.3: bảng Tạo mặt — kéo một núm ARKit (RawInput) → BatDauKeo, ≥ 1 DatThanh (tầng Mat), KetThucKeo;
//! kéo thanh hình mặt cũng vậy; lọc "jaw" chỉ còn hàng chứa "jaw"; đủ 52 núm với dữ liệu giả; "Về mặc định".
mod chung;
use chung::*;
use xuong_bang::kieu::*;
use xuong_bang::{gia, tao_mat::BangTaoMat};

fn so(ds: &[ThanhXem], ten: &str) -> usize {
    ds.iter().position(|t| t.ten == ten).unwrap()
}

/// Lệnh giữa của một lần kéo phải là DatThanh tầng Mat đúng tên, `cu` = giá trị đang hiện, `moi` trong khoảng.
fn dung_keo(l: &[Lenh], t: &ThanhXem) -> bool {
    dung_mot_lan_keo(l, |x| {
        matches!(x, Lenh::DatThanh { tang: TangId::Mat, ten, cu: Some(c), moi: Some(v) }
            if *ten == t.ten && *c == t.gia_tri && (t.min..=t.max).contains(v))
    })
}

#[test]
fn du_52_num_va_4_vung() {
    let xem = gia::tao_mat();
    let mut p = Phien::moi(1280.0, 2400.0);
    let mut b = BangTaoMat::default();
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    assert_eq!(b.num.da_ve.len(), 52, "phải vẽ đủ 52 núm ARKit");
    assert_eq!(b.num.so_nhom(), 1);
    assert_eq!((b.hinh.da_ve.len(), b.hinh.so_nhom()), (12, 4));
    for (k, (i, _)) in b.num.da_ve.iter().enumerate() {
        assert_eq!(xem.num[*i as usize].ten, gia::ARKIT[k], "thứ tự núm giữ nguyên");
    }
}

#[test]
fn keo_num_jaw_open_phat_mot_lan_keo() {
    let xem = gia::tao_mat();
    for trong_dai in [false, true] {
        let mut p = Phien::moi(1280.0, 1600.0);
        let i = so(&xem.num, "jawOpen");
        let l = if trong_dai {
            let mut b = TrongDai(BangTaoMat::default());
            p.khung(&mut b, &xem, vec![]);
            let (tu, toi) = diem_keo(b.0.num.o_hang(i).unwrap());
            p.keo(&mut b, &xem, tu, toi)
        } else {
            let mut b = BangTaoMat::default();
            p.khung(&mut b, &xem, vec![]);
            let (tu, toi) = diem_keo(b.num.o_hang(i).unwrap());
            p.keo(&mut b, &xem, tu, toi)
        };
        println!("jawOpen (trong dải: {trong_dai}): {} lệnh", l.len());
        assert!(dung_keo(&l, &xem.num[i]), "{l:?}");
    }
}

#[test]
fn keo_thanh_hinh_mat_tang_mat() {
    let xem = gia::tao_mat();
    let mut p = Phien::moi(1280.0, 2400.0);
    let mut b = BangTaoMat::default();
    p.khung(&mut b, &xem, vec![]);
    let i = so(&xem.hinh, "Mũi cao");
    let (tu, toi) = diem_keo(b.hinh.o_hang(i).unwrap());
    let l = p.keo(&mut b, &xem, tu, toi);
    assert!(dung_keo(&l, &xem.hinh[i]), "{l:?}");
}

#[test]
fn loc_jaw_chi_con_hang_jaw() {
    let xem = gia::tao_mat();
    let mut p = Phien::moi(1280.0, 2400.0);
    let mut b = BangTaoMat::default();
    p.khung(&mut b, &xem, vec![]);
    let o = b.loc.o;
    assert!(p.go(&mut b, &xem, o, "jaw").is_empty());
    assert_eq!(b.loc.chu(), "jaw");
    let ten: Vec<&str> = b.num.da_ve.iter().map(|(i, _)| xem.num[*i as usize].ten.as_str()).collect();
    assert_eq!(ten, ["jawForward", "jawLeft", "jawOpen", "jawRight"]);
    assert!(b.hinh.da_ve.is_empty(), "không thanh hình mặt nào chứa 'jaw'");
    // chữ hoa cũng khớp; xoá lọc → hiện lại đủ
    b.loc.dat("JAW");
    p.khung(&mut b, &xem, vec![]);
    assert_eq!(b.num.da_ve.len(), 4);
    b.loc.dat("");
    p.khung(&mut b, &xem, vec![]);
    assert_eq!((b.num.da_ve.len(), b.hinh.da_ve.len()), (52, 12));
}

#[test]
fn ve_mac_dinh_mot_vung() {
    let mut xem = gia::tao_mat();
    let i = so(&xem.hinh, "Miệng sâu");
    xem.hinh[i].gia_tri = 0.7;
    let mut p = Phien::moi(1280.0, 2400.0);
    let mut b = BangTaoMat::default();
    p.khung(&mut b, &xem, vec![]);
    // vùng thứ 3 = "Miệng" (Mắt, Mũi, Miệng, Cằm)
    let (_, o) = b.hinh.nut_mac_dinh[2];
    let l = p.bam(&mut b, &xem, o.center());
    let mong = vec![
        Lenh::BatDauKeo,
        Lenh::DatThanh { tang: TangId::Mat, ten: "Miệng sâu".into(), cu: Some(0.7), moi: None },
        Lenh::KetThucKeo,
    ];
    assert_eq!(l, mong);
    let (_, o) = b.hinh.nut_mac_dinh[0];
    assert!(p.bam(&mut b, &xem, o.center()).is_empty(), "vùng không lệch: nút tắt");
}
