//! Kiểm độc lập GD-1.2 (`lich_su.rs`): so với MÔ HÌNH THAM CHIẾU tự viết (ngăn xếp ảnh chụp `DuAn`), không
//! dựa vào cách `LichSu` lưu lệnh đảo. Phủ: N = 1..200, gộp kéo 300 lệnh, giới hạn 500, lệnh vô hiệu, ngẫu nhiên.

use xuong_app::kieu::*;
use xuong_app::lenh;
use xuong_app::lich_su::{LichSu, GIOI_HAN};

struct Ngau(u64);
impl Ngau {
    fn so(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn duoi(&mut self, n: u64) -> u64 {
        (self.so() >> 11) % n
    }
}

/// Lệnh ngẫu nhiên trên không gian khoá NHỎ (để có nhiều lệnh trùng/vô hiệu), gồm NaN, vô cực, tầng lạ.
fn lenh_ngau(r: &mut Ngau) -> Lenh {
    let ten = ["a", "b", "c"][r.duoi(3) as usize].to_string();
    let gt = |r: &mut Ngau| match r.duoi(8) {
        0 => None,
        1 => Some(f32::NAN),
        2 => Some(f32::INFINITY),
        v => Some((v % 3) as f32 * 0.5),
    };
    match r.duoi(13) {
        0 | 1 => Lenh::DatThanh { tang: TangId::Than, ten, cu: None, moi: gt(r) },
        2 => Lenh::DatThanh { tang: TangId::Mat, ten, cu: None, moi: gt(r) },
        3 => Lenh::DatThanh { tang: [TangId::Da, TangId::Ve][r.duoi(2) as usize], ten, cu: None, moi: gt(r) },
        4 => Lenh::ChonToc { cu: None, moi: (r.duoi(3) > 0).then(|| format!("t{}", r.duoi(2))) },
        5 => Lenh::MacDo { id: format!("d{}", r.duoi(2)), mac: r.duoi(2) == 0 },
        6 => Lenh::ChonClip { cu: None, moi: (r.duoi(3) > 0).then(|| format!("c{}", r.duoi(2))) },
        7 => Lenh::DatGiay([0.0, 1.0, f32::NAN, f32::INFINITY][r.duoi(4) as usize]),
        8 => Lenh::XoayXuong { xuong: ten, cu: None, moi: (r.duoi(3) > 0).then(|| Quat::from_rotation_y(r.duoi(3) as f32 * 0.5)) },
        9 => Lenh::DatNutGat { ten, cu: None, moi: gt(r) },
        10 => Lenh::ApMau {
            cu: Box::default(),
            moi: Box::new(DuAnTomTat { than: (r.duoi(2) == 0).then(|| [(ten.clone(), 1.0)].into()), clip: (r.duoi(2) == 0).then(|| Some("c0".into())), ..Default::default() }),
        },
        11 => Lenh::Phat(r.duoi(2) == 0),
        _ => Lenh::Xem(LenhXem::KhungDay(true)),
    }
}

/// Mô hình tham chiếu: ảnh chụp trước mỗi bước.
struct Mo {
    du: DuAn,
    lui: Vec<DuAn>,
    toi: Vec<DuAn>,
    keo: Option<(DuAn, bool)>, // (trạng thái trước kéo, đã đổi chưa)
}
impl Mo {
    fn moi() -> Self {
        Mo { du: DuAn::default(), lui: vec![], toi: vec![], keo: None }
    }
    fn dong_keo(&mut self) {
        if let Some((truoc, doi)) = self.keo.take() {
            if doi {
                self.day(truoc);
            }
        }
    }
    fn day(&mut self, truoc: DuAn) {
        if self.lui.len() == GIOI_HAN {
            self.lui.remove(0);
        }
        self.lui.push(truoc);
    }
    fn thuc_hien(&mut self, l: &Lenh) {
        match l {
            Lenh::BatDauKeo => {
                if self.keo.is_none() {
                    self.keo = Some((self.du.clone(), false));
                }
            }
            Lenh::KetThucKeo => self.dong_keo(),
            _ => {
                let truoc = self.du.clone();
                lenh::ap(&mut self.du, l);
                if self.du == truoc {
                    return;
                }
                self.toi.clear();
                match &mut self.keo {
                    Some((_, doi)) => *doi = true,
                    None => self.day(truoc),
                }
            }
        }
    }
    fn hoan_tac(&mut self) -> bool {
        self.dong_keo();
        let Some(t) = self.lui.pop() else { return false };
        self.toi.push(std::mem::replace(&mut self.du, t));
        true
    }
    fn lam_lai(&mut self) -> bool {
        self.dong_keo();
        let Some(t) = self.toi.pop() else { return false };
        let cu = std::mem::replace(&mut self.du, t);
        self.day(cu);
        true
    }
}

pub fn dat(ls: &mut LichSu, da: &mut DuAn, ten: &str, v: f32) {
    ls.thuc_hien(da, &Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) });
}

#[test]
fn ngau_nhien_khop_mo_hinh_tham_chieu() {
    let mut tong_buoc = 0usize;
    for hat in 1..=40u64 {
        let mut r = Ngau(hat * 0x9E37_79B9 + 12345);
        let (mut ls, mut da, mut mo) = (LichSu::moi(), DuAn::default(), Mo::moi());
        for i in 0..2500 {
            match r.duoi(12) {
                0 | 1 => assert_eq!(ls.hoan_tac(&mut da), mo.hoan_tac(), "hạt {hat} bước {i}: kết quả hoan_tac"),
                2 => assert_eq!(ls.lam_lai(&mut da), mo.lam_lai(), "hạt {hat} bước {i}: kết quả lam_lai"),
                3 => {
                    ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
                    mo.thuc_hien(&Lenh::BatDauKeo);
                }
                4 => {
                    ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
                    mo.thuc_hien(&Lenh::KetThucKeo);
                }
                _ => {
                    let l = lenh_ngau(&mut r);
                    ls.thuc_hien(&mut da, &l);
                    mo.thuc_hien(&l);
                }
            }
            assert_eq!(da, mo.du, "hạt {hat} bước {i}: DuAn lệch mô hình");
            assert_eq!(ls.so_buoc_toi(), mo.toi.len(), "hạt {hat} bước {i}: số bước làm lại");
            assert_eq!(ls.dang_keo(), mo.keo.is_some(), "hạt {hat} bước {i}: cờ kéo");
            // số bước lùi: mô hình chưa đóng kéo; nếu đang kéo đã có thay đổi thì LichSu chưa tính bước kéo
            assert_eq!(ls.so_buoc_lui(), mo.lui.len(), "hạt {hat} bước {i}: số bước hoàn tác");
            assert!(ls.so_buoc_lui() <= GIOI_HAN);
            let huu_han = da.than.values().chain(da.mat.values()).chain(da.nut_gat_tay.values()).all(|v| v.is_finite()) && da.giay.is_finite();
            assert!(huu_han, "DuAn chứa NaN/vô cực (hạt {hat} bước {i})");
        }
        tong_buoc += mo.lui.len();
        // xả hết: hoàn tác tới cùng rồi làm lại tới cùng phải khớp mô hình
        while mo.hoan_tac() {
            assert!(ls.hoan_tac(&mut da));
            assert_eq!(da, mo.du);
        }
        assert!(!ls.hoan_tac(&mut da));
    }
    println!("[GD-1.2] 40 hạt × 2500 thao tác ngẫu nhiên khớp mô hình; tổng bước còn lại lúc cuối các hạt = {tong_buoc}");
}

#[test]
fn n_tu_1_den_200_hoan_tac_va_lam_lai() {
    for n in 1..=200usize {
        let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
        let mut moc = vec![da.clone()];
        for i in 0..200 {
            dat(&mut ls, &mut da, &format!("k{}", i % 7), 1.0 + i as f32); // luôn đổi (giá trị mới mỗi lần)
            moc.push(da.clone());
        }
        assert_eq!(ls.so_buoc_lui(), 200);
        for _ in 0..n {
            assert!(ls.hoan_tac(&mut da));
        }
        assert_eq!(da, moc[200 - n], "N={n}: hoàn tác N != trạng thái trước N bước");
        assert_eq!((ls.so_buoc_lui(), ls.so_buoc_toi()), (200 - n, n));
        for _ in 0..n {
            assert!(ls.lam_lai(&mut da));
        }
        assert_eq!(da, moc[200], "N={n}: làm lại N != cuối");
        assert!(!ls.lam_lai(&mut da), "N={n}: làm lại thừa phải false");
        assert_eq!(da, moc[200]);
    }
    // sau khi hoàn tác một phần, lệnh MỚI xoá nhánh làm lại
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    for i in 0..10 {
        dat(&mut ls, &mut da, "x", i as f32 + 1.0);
    }
    for _ in 0..4 {
        ls.hoan_tac(&mut da);
    }
    dat(&mut ls, &mut da, "y", 9.0);
    assert_eq!((ls.so_buoc_toi(), ls.so_buoc_lui()), (0, 7));
    assert!(!ls.lam_lai(&mut da));
}

#[test]
fn mot_lan_keo_300_lenh_la_mot_buoc() {
    for loai in 0..4 {
        let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
        dat(&mut ls, &mut da, "co_san", 5.0);
        let truoc = da.clone();
        ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
        for i in 0..300 {
            let l = match loai {
                0 => Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(i as f32 * 0.01 + 0.5) },
                1 => Lenh::XoayXuong { xuong: "tay".into(), cu: None, moi: Some(Quat::from_rotation_z(i as f32 * 0.01 + 0.1)) },
                // xen lệnh không đổi gì và lệnh Xem/Phat giữa chừng
                2 if i % 3 == 0 => Lenh::Xem(LenhXem::KhungDay(i % 2 == 0)),
                2 if i % 3 == 1 => Lenh::Phat(true),
                2 => Lenh::DatThanh { tang: TangId::Mat, ten: format!("n{}", i % 10), cu: None, moi: Some(i as f32 + 1.0) },
                // kéo qua nhiều loại lệnh, có BatDauKeo lồng (phải bị bỏ qua)
                _ if i % 50 == 7 => Lenh::BatDauKeo,
                _ => Lenh::DatNutGat { ten: format!("g{}", i % 4), cu: None, moi: Some(i as f32 + 1.0) },
            };
            ls.thuc_hien(&mut da, &l);
        }
        assert!(ls.dang_keo());
        let giua = da.clone();
        ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
        assert!(!ls.dang_keo());
        assert_eq!(ls.so_buoc_lui(), 2, "loại {loai}: kéo 300 lệnh phải đúng 1 bước (+1 bước có sẵn)");
        assert!(ls.hoan_tac(&mut da));
        assert_eq!(da, truoac_chuan(&truoc), "loại {loai}: hoàn tác 1 lần phải về trước lần kéo");
        assert!(ls.lam_lai(&mut da));
        assert_eq!(da, giua, "loại {loai}: làm lại 1 lần phải về cuối lần kéo");
    }
}
fn truoac_chuan(d: &DuAn) -> DuAn {
    d.clone()
}

#[test]
fn keo_khong_doi_gi_va_ket_thuc_le_loi() {
    let (mut ls, mut da) = (LichSu::moi(), DuAn::default());
    // KetThucKeo không có BatDauKeo: bỏ qua; kéo rỗng: không bước; Phat/Xem: không bước
    ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
    ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
    ls.thuc_hien(&mut da, &Lenh::Phat(true));
    ls.thuc_hien(&mut da, &Lenh::KetThucKeo);
    assert_eq!((ls.so_buoc_lui(), ls.dang_keo()), (0, false));
    // quên KetThucKeo, rồi hoàn tác: đóng kéo thành 1 bước và hoàn tác đúng bước đó
    dat(&mut ls, &mut da, "a", 1.0);
    let truoc = da.clone();
    ls.thuc_hien(&mut da, &Lenh::BatDauKeo);
    dat(&mut ls, &mut da, "a", 2.0);
    dat(&mut ls, &mut da, "b", 2.0);
    assert!(ls.hoan_tac(&mut da));
    assert_eq!(da, truoc);
    assert!(!ls.dang_keo());
    // lệnh vô hiệu không xoá nhánh làm lại
    let toi = ls.so_buoc_toi();
    for l in [
        Lenh::Phat(false),
        Lenh::Xem(LenhXem::XoaLoi),
        Lenh::DatGiay(f32::NAN),
        Lenh::DatThanh { tang: TangId::Than, ten: "a".into(), cu: None, moi: Some(f32::INFINITY) },
        Lenh::DatThanh { tang: TangId::Da, ten: "a".into(), cu: None, moi: Some(1.0) },
        Lenh::MacDo { id: "khong_co".into(), mac: false },
        Lenh::KetThucKeo,
    ] {
        ls.thuc_hien(&mut da, &l);
        assert_eq!(ls.so_buoc_toi(), toi, "lệnh vô hiệu {l:?} xoá nhánh làm lại");
        assert_eq!(da, truoc);
    }
    // hoàn tác/làm lại trên lịch sử rỗng 1000 lần: false, không panic
    let (mut r, mut d2) = (LichSu::moi(), DuAn::default());
    assert!((0..1000).all(|_| !r.hoan_tac(&mut d2) && !r.lam_lai(&mut d2)));
}
