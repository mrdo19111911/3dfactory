//! Test GD-1.2: lịch sử hoàn tác / làm lại, gộp một lần kéo, giới hạn 500 bước, lệnh vô hiệu không tạo bước.
use xuong_app::kieu::*;
use xuong_app::lich_su::{LichSu, GIOI_HAN};

/// splitmix64: bộ sinh số giả ngẫu nhiên cố định hạt (không thêm crate).
struct Ngau(u64);

impl Ngau {
    fn so(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn duoi(&mut self, n: u64) -> u64 {
        self.so() % n
    }
    fn thuc(&mut self) -> f32 {
        (self.duoi(2001) as f32 - 1000.0) / 1000.0
    }
}

const TEN: [&str; 4] = ["Chiều cao", "vai", "jawOpen", "eyeBlink_L"];

/// Một lệnh ngẫu nhiên (đủ loại, kể cả lệnh không đổi dự án).
fn lenh_ngau(r: &mut Ngau) -> Lenh {
    let ten = TEN[r.duoi(4) as usize].to_string();
    let so = |r: &mut Ngau| if r.duoi(5) == 0 { None } else { Some(r.thuc()) };
    match r.duoi(10) {
        0 | 1 => Lenh::DatThanh { tang: TangId::Than, ten, cu: None, moi: so(r) },
        2 => Lenh::DatThanh { tang: TangId::Mat, ten, cu: None, moi: so(r) },
        3 => Lenh::ChonToc { cu: None, moi: (r.duoi(3) > 0).then(|| format!("toc{}", r.duoi(4))) },
        4 => Lenh::MacDo { id: format!("do{}", r.duoi(3)), mac: r.duoi(2) == 0 },
        5 => Lenh::DatGiay(r.thuc() * 3.0),
        6 => {
            let q = Quat::from_rotation_y(r.thuc()) * Quat::from_rotation_x(r.thuc());
            Lenh::XoayXuong { xuong: ten, cu: None, moi: (r.duoi(4) > 0).then_some(q) }
        }
        7 => Lenh::DatNutGat { ten, cu: None, moi: so(r) },
        8 => Lenh::Phat(r.duoi(2) == 0),
        _ => Lenh::Xem(LenhXem::KhungDay(r.duoi(2) == 0)),
    }
}

/// Chạy cho tới khi có `so_buoc` bước; ~1/5 bước là một lần kéo 1..20 lệnh.
/// Trả (lịch sử, dự án cuối, trạng thái sau từng bước — phần tử 0 = ban đầu).
fn tao_buoc(r: &mut Ngau, so_buoc: usize) -> (LichSu, DuAn, Vec<DuAn>) {
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    let mut moc = vec![da.clone()];
    while ls.so_buoc_lui() < so_buoc {
        let truoc = ls.so_buoc_lui();
        if r.duoi(5) == 0 {
            ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
            for _ in 0..1 + r.duoi(20) {
                ls.thuc_hien(&mut da, &lenh_ngau(r));
            }
            ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
        } else {
            ls.thuc_hien(&mut da, &lenh_ngau(r));
        }
        match ls.so_buoc_lui() - truoc {
            0 => assert_eq!(&da, moc.last().unwrap(), "không có bước mới thì dự án không được đổi"),
            1 => moc.push(da.clone()),
            k => panic!("một lệnh/lần kéo tạo {k} bước"),
        }
    }
    (ls, da, moc)
}

#[test]
fn hoan_tac_lam_lai_n_buoc() {
    let mut r = Ngau(0x6D12_2026_1210);
    let (ls, cuoi, moc) = tao_buoc(&mut r, 200);
    assert_eq!(moc.len(), 201);
    for n in 1..=200 {
        let (mut l, mut d) = (ls.clone(), cuoi.clone());
        for _ in 0..n {
            assert!(l.hoan_tac(&mut d));
        }
        assert_eq!(d, moc[200 - n], "hoàn tác {n} bước");
        assert_eq!((l.so_buoc_lui(), l.so_buoc_toi()), (200 - n, n));
        for _ in 0..n {
            assert!(l.lam_lai(&mut d));
        }
        assert_eq!(d, cuoi, "làm lại {n} bước");
        assert!(!l.lam_lai(&mut d));
    }
    // hoàn tác hết rồi thêm nữa: false, dự án ban đầu
    let (mut l, mut d) = (ls, cuoi);
    while l.hoan_tac(&mut d) {}
    assert_eq!(d, DuAn::default());
    assert!(!l.hoan_tac(&mut d));
}

fn thanh(v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(v) }
}

#[test]
fn mot_lan_keo_300_lenh_la_mot_buoc() {
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    ls.thuc_hien(&mut da, &thanh(0.1));
    let truoc = da.clone();
    ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
    ls.thuc_hien(&mut da, &Lenh::BatDauKeo); // lồng: bỏ qua
    assert!(ls.dang_keo());
    for i in 0..300 {
        ls.thuc_hien(&mut da, &thanh(i as f32 / 300.0));
        if i % 50 == 0 {
            ls.thuc_hien(&mut da, &Lenh::Xem(LenhXem::HienXuong(true)));
        }
    }
    ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
    let sau = da.clone();
    assert!(!ls.dang_keo());
    assert_eq!(ls.so_buoc_lui(), 2, "1 lệnh lẻ + 1 lần kéo");
    assert!(ls.hoan_tac(&mut da));
    assert_eq!(da, truoc);
    assert!(ls.lam_lai(&mut da));
    assert_eq!(da, sau);
    // kéo không đổi gì (hoặc chỉ lệnh xem) → không có bước; KetThucKeo lẻ bị bỏ qua
    for l in [Lenh::BatDauKeo, Lenh::Phat(true), Lenh::KetThucKeo, Lenh::KetThucKeo] {
        ls.thuc_hien(&mut da, &l);
    }
    assert_eq!(ls.so_buoc_lui(), 2);
    // hoàn tác giữa lúc kéo: đóng lần kéo thành một bước rồi hoàn tác nó
    ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
    ls.thuc_hien(&mut da, &thanh(0.9));
    assert!(ls.hoan_tac(&mut da));
    assert!(!ls.dang_keo());
    assert_eq!(da, sau);
}

#[test]
fn lenh_vo_hieu_khong_tao_buoc() {
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    ls.thuc_hien(&mut da, &thanh(0.5));
    ls.thuc_hien(&mut da, &Lenh::MacDo { id: "ao".into(), mac: true });
    assert!(ls.hoan_tac(&mut da));
    assert_eq!((ls.so_buoc_lui(), ls.so_buoc_toi()), (1, 1));
    let vo_hieu = [
        Lenh::Phat(true),
        Lenh::Xem(LenhXem::Goc(GocNhin::Ben)),
        Lenh::DatThanh { tang: TangId::Da, ten: "x".into(), cu: None, moi: Some(1.0) },
        thanh(0.5),
        Lenh::DatThanh { tang: TangId::Than, ten: "y".into(), cu: None, moi: Some(f32::INFINITY) },
        Lenh::DatThanh { tang: TangId::Than, ten: "khong_co".into(), cu: None, moi: None },
        Lenh::MacDo { id: "ao".into(), mac: false },
        Lenh::DatGiay(f32::NAN),
        Lenh::DatGiay(0.0),
        Lenh::ChonToc { cu: None, moi: None },
    ];
    let truoc = da.clone();
    for l in &vo_hieu {
        ls.thuc_hien(&mut da, l);
    }
    assert_eq!(da, truoc);
    assert_eq!((ls.so_buoc_lui(), ls.so_buoc_toi()), (1, 1), "lệnh vô hiệu: không bước, giữ nhánh làm lại");
    // lệnh có đổi → xoá nhánh làm lại
    ls.thuc_hien(&mut da, &thanh(0.7));
    assert_eq!((ls.so_buoc_lui(), ls.so_buoc_toi()), (2, 0));
    assert!(!ls.lam_lai(&mut da));
}

#[test]
fn gioi_han_500_buoc_bo_buoc_cu_nhat() {
    assert_eq!(GIOI_HAN, 500);
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    let mut moc = vec![da.clone()];
    for i in 1..=600 {
        ls.thuc_hien(&mut da, &thanh(i as f32));
        moc.push(da.clone());
    }
    assert_eq!(ls.so_buoc_lui(), 500);
    let mut dem = 0;
    while ls.hoan_tac(&mut da) {
        dem += 1;
    }
    assert_eq!(dem, 500);
    assert_eq!(da, moc[100], "100 bước cũ nhất đã bị bỏ");
    while ls.lam_lai(&mut da) {}
    assert_eq!(da, moc[600]);
    assert_eq!(ls.so_buoc_lui(), 500);
}
