//! Test GD-1.1: `lenh::ap` trả lệnh đảo đúng (khứ hồi `==`), ca biên theo quy ước ghi ở `src/lenh.rs`.
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use xuong_app::kieu::*;
use xuong_app::lenh::{ap, sua_du_an};

/// Bộ sinh giả ngẫu nhiên xorshift64* (hạt cố định, không phụ thuộc ngoài).
struct Ngau(u64);
impl Ngau {
    fn u(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() % k as u64) as usize
    }
    fn ten(&mut self) -> String {
        ["a", "b", "c", "d"][self.n(4)].to_string()
    }
    fn tuy_chon(&mut self) -> Option<String> {
        if self.n(3) == 0 { None } else { Some(self.ten()) }
    }
    /// Số f32: phần lớn hữu hạn, đôi khi NaN / ±vô cực / -0.0.
    fn so(&mut self) -> f32 {
        match self.n(12) {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => f32::NEG_INFINITY,
            3 => -0.0,
            _ => (self.u() % 2001) as f32 / 1000.0 - 1.0,
        }
    }
    fn quat(&mut self) -> Quat {
        Quat::from_xyzw(self.so(), self.so(), self.so(), self.so())
    }
    /// Số tuỳ chọn: đôi khi `None` (xoá khoá), còn lại `Some` (có thể NaN/vô cực → bị từ chối).
    fn so_tc(&mut self) -> Option<f32> {
        if self.n(5) == 0 { None } else { Some(self.so()) }
    }
    fn quat_tc(&mut self) -> Option<Quat> {
        if self.n(5) == 0 { None } else { Some(self.quat()) }
    }
    fn bang(&mut self) -> BTreeMap<String, f32> {
        (0..self.n(4)).map(|_| (self.ten(), self.so())).collect()
    }
    fn tom_tat(&mut self) -> DuAnTomTat {
        DuAnTomTat {
            than: (self.n(2) == 0).then(|| self.bang()),
            mat: (self.n(2) == 0).then(|| self.bang()),
            toc: (self.n(2) == 0).then(|| self.tuy_chon()),
            do_mac: (self.n(2) == 0).then(|| (0..self.n(4)).map(|_| self.ten()).collect::<BTreeSet<_>>()),
            clip: (self.n(2) == 0).then(|| self.tuy_chon()),
        }
    }
    fn lenh(&mut self) -> Lenh {
        match self.n(20) {
            0 | 1 => {
                let tang = [TangId::Than, TangId::Mat, TangId::Than, TangId::Mat, TangId::Da][self.n(5)];
                Lenh::DatThanh { tang, ten: self.ten(), cu: self.so_tc(), moi: self.so_tc() }
            }
            2 => Lenh::ChonToc { cu: self.tuy_chon(), moi: self.tuy_chon() },
            3 => Lenh::MacDo { id: self.ten(), mac: self.n(2) == 0 },
            4 => Lenh::ChonClip { cu: self.tuy_chon(), moi: self.tuy_chon() },
            5 => Lenh::DatGiay(self.so()),
            6 => Lenh::Phat(self.n(2) == 0),
            7 => Lenh::XoayXuong { xuong: self.ten(), cu: self.quat_tc(), moi: self.quat_tc() },
            8 => {
                let mut tc = || if self.n(3) == 0 { None } else { Some(self.so()) };
                Lenh::DatNutGat { ten: "x".into(), cu: tc(), moi: tc() }
            }
            9 => Lenh::ApMau { cu: Box::new(self.tom_tat()), moi: Box::new(self.tom_tat()) },
            10 => Lenh::Xem([LenhXem::Goc(GocNhin::Ben), LenhXem::XoaLoi, LenhXem::TocDo(f32::NAN)][self.n(3)].clone()),
            11 => Lenh::BatDauKeo,
            13 => Lenh::DatCachGanDa([CachGanDa::Lbs, CachGanDa::Dqs, CachGanDa::Cor][self.n(3)]),
            14 => Lenh::BatMoPhongVai(self.n(2) == 0),
            15 => Lenh::DatCoNguoi { cu: self.so(), moi: self.so() },
            17 => Lenh::DatDoLot(DoLot { mac: self.n(2) == 0, mau: [self.so(); 3] }),
            18 => Lenh::DatThamSo { khoa: self.ten(), cu: self.so_tc(), moi: self.so_tc() },
            19 => {
                let mut ng = || self.n(3).ne(&0).then(|| NguongTach { canh_mm: self.so().abs() * 30.0, goc_do: self.so().abs() * 30.0 });
                Lenh::DatTach { cu: ng(), moi: ng() }
            }
            16 => Lenh::DatNgoaiHinh(NgoaiHinh { mau_mat: [self.so(); 3], ..NgoaiHinh::default() }),
            _ => Lenh::KetThucKeo,
        }
    }
}

/// Bảng trong dự án không bao giờ chứa NaN/vô cực.
fn huu_han(d: &DuAn) -> bool {
    d.than.values().chain(d.mat.values()).chain(d.nut_gat_tay.values()).all(|v| v.is_finite())
        && d.xoay_tay.values().all(|q| q.is_finite())
        && d.giay.is_finite()
}

fn du_an_khac_mac_dinh() -> DuAn {
    let mut d = DuAn::moi();
    d.than.insert("a".into(), 0.25);
    d.than.insert("z".into(), -0.0);
    d.mat.insert("c".into(), 0.75);
    d.toc = Some("b".into());
    d.do_mac.insert("d".into());
    d.clip = Some("a".into());
    d.giay = 1.5;
    d.xoay_tay.insert("b".into(), Quat::from_rotation_y(0.3));
    d.nut_gat_tay.insert("x".into(), 0.1);
    d.may_quay = Some([0.0, 1.0, 0.0, 0.5, 0.2, 3.0]);
    d
}

#[test]
fn muoi_nghin_lenh_khu_hoi() {
    for (hat, dau) in [(1u64, DuAn::moi()), (0xDEAD_BEEF, DuAn::moi()), (42, du_an_khac_mac_dinh()), (7, du_an_khac_mac_dinh())] {
        let mut r = Ngau(hat);
        let ds: Vec<Lenh> = (0..10_000).map(|_| r.lenh()).collect();
        let mut d = dau.clone();
        let t0 = Instant::now();
        let dao: Vec<Lenh> = ds.iter().map(|l| ap(&mut d, l)).collect();
        let t_ap = t0.elapsed();
        assert!(huu_han(&d));
        let sau = d.clone();
        let khac = sau != dau;
        for l in dao.iter().rev() {
            ap(&mut d, l);
        }
        println!(
            "hạt {hat:#x}: 10000 lệnh áp {:.2} ms, đảo cả dãy {:.2} ms; cuối khác đầu: {khac}; than {} khoá, xoay {} khoá",
            t_ap.as_secs_f64() * 1e3,
            t0.elapsed().as_secs_f64() * 1e3 - t_ap.as_secs_f64() * 1e3,
            sau.than.len(),
            sau.xoay_tay.len()
        );
        assert_eq!(d, dau, "hạt {hat}: đảo ngược không về ban đầu");
    }
}

#[test]
fn tung_lenh_dao_va_lam_lai() {
    let mut r = Ngau(99);
    let mut d = du_an_khac_mac_dinh();
    let mut dem = [0usize; 20];
    for _ in 0..5000 {
        let l = r.lenh();
        let truoc = d.clone();
        let dao = ap(&mut d, &l);
        let sau = d.clone();
        let dao2 = ap(&mut d, &dao);
        assert_eq!(d, truoc, "đảo sai: {l:?}");
        ap(&mut d, &dao2);
        assert_eq!(d, sau, "làm lại sai: {l:?}");
        dem[chi_so(&l)] += 1;
    }
    println!("số lệnh từng biến thể: {dem:?}");
    assert!(dem.iter().all(|&n| n > 0));
}

fn chi_so(l: &Lenh) -> usize {
    let goc = match l {
        Lenh::DatThanh { .. } => 0,
        Lenh::ChonToc { .. } => 2,
        Lenh::MacDo { .. } => 3,
        Lenh::ChonClip { .. } => 4,
        Lenh::DatGiay(_) => 5,
        Lenh::Phat(_) => 6,
        Lenh::XoayXuong { .. } => 7,
        Lenh::DatNutGat { .. } => 8,
        Lenh::ApMau { .. } => 9,
        Lenh::Xem(_) => 10,
        Lenh::BatDauKeo => 11,
        Lenh::KetThucKeo => 12,
        Lenh::DatCachGanDa(_) => 13,
        Lenh::BatMoPhongVai(_) => 14,
        Lenh::DatCoNguoi { .. } => 15,
        Lenh::DatNgoaiHinh(_) => 16,
        Lenh::DatDoLot(_) => 17,
        Lenh::DatThamSo { .. } => 18,
        Lenh::DatTach { .. } => 19,
    };
    goc + usize::from(matches!(l, Lenh::DatThanh { tang: TangId::Mat, .. }))
}

#[test]
fn ca_bien() {
    let goc = du_an_khac_mac_dinh();
    let mut d = goc.clone();
    // Mặc món đã mặc / cởi món chưa mặc: không đổi, lệnh đảo cũng không đổi gì.
    for l in [Lenh::MacDo { id: "d".into(), mac: true }, Lenh::MacDo { id: "q".into(), mac: false }] {
        let dao = ap(&mut d, &l);
        assert_eq!(d, goc);
        assert_eq!(dao, l);
        ap(&mut d, &dao);
        assert_eq!(d, goc);
    }
    // Thanh chưa có khoá, `cu` bảng điền lệch: lệnh đảo xoá khoá (moi = None).
    let dao = ap(&mut d, &Lenh::DatThanh { tang: TangId::Than, ten: "moi".into(), cu: Some(0.3), moi: Some(0.5) });
    assert_eq!(d.than.get("moi"), Some(&0.5));
    assert!(matches!(dao, Lenh::DatThanh { moi: None, cu: Some(c), .. } if c == 0.5));
    ap(&mut d, &dao);
    assert_eq!(d, goc);
    assert!(!d.than.contains_key("moi"));
    // Xoay xương chưa có khoá: lệnh đảo `moi: None`.
    let dao = ap(&mut d, &Lenh::XoayXuong { xuong: "moi".into(), cu: None, moi: Some(Quat::IDENTITY) });
    assert!(matches!(dao, Lenh::XoayXuong { moi: None, .. }));
    ap(&mut d, &dao);
    assert_eq!(d, goc);
    // None = xoá khoá; NaN/vô cực trong Some = từ chối.
    ap(&mut d, &Lenh::DatThanh { tang: TangId::Mat, ten: "c".into(), cu: None, moi: None });
    assert!(!d.mat.contains_key("c"));
    ap(&mut d, &Lenh::XoayXuong { xuong: "b".into(), cu: None, moi: None });
    assert!(!d.xoay_tay.contains_key("b"));
    d = goc.clone();
    for l in [
        Lenh::DatThanh { tang: TangId::Than, ten: "a".into(), cu: None, moi: Some(f32::INFINITY) },
        Lenh::DatThanh { tang: TangId::Than, ten: "a".into(), cu: None, moi: Some(f32::NAN) },
        Lenh::DatThanh { tang: TangId::Mat, ten: "c".into(), cu: None, moi: Some(f32::NAN) },
        Lenh::DatThanh { tang: TangId::Vai, ten: "a".into(), cu: None, moi: Some(1.0) },
        Lenh::DatGiay(f32::NAN),
        Lenh::DatGiay(f32::NEG_INFINITY),
        Lenh::DatNutGat { ten: "x".into(), cu: None, moi: Some(f32::INFINITY) },
        Lenh::XoayXuong { xuong: "b".into(), cu: None, moi: Some(Quat::from_xyzw(0.0, f32::INFINITY, 0.0, 1.0)) },
        Lenh::XoayXuong { xuong: "b".into(), cu: None, moi: Some(Quat::from_xyzw(0.0, f32::NAN, 0.0, 1.0)) },
        Lenh::Phat(true),
        Lenh::Xem(LenhXem::TocDo(f32::NAN)),
        Lenh::BatDauKeo,
        Lenh::KetThucKeo,
    ] {
        let dao = ap(&mut d, &l);
        assert_eq!(d, goc, "phải không đổi: {l:?}");
        ap(&mut d, &dao);
        assert_eq!(d, goc);
    }
    // Nút gạt: None = bỏ chỉnh tay, lệnh đảo trả lại giá trị cũ; Some(NaN) bị từ chối như DatThanh.
    let dao = ap(&mut d, &Lenh::DatNutGat { ten: "x".into(), cu: None, moi: None });
    assert!(!d.nut_gat_tay.contains_key("x"));
    assert_eq!(dao, Lenh::DatNutGat { ten: "x".into(), cu: None, moi: Some(0.1) });
    ap(&mut d, &dao);
    assert_eq!(d, goc);
    ap(&mut d, &Lenh::DatNutGat { ten: "x".into(), cu: None, moi: Some(f32::NAN) });
    assert_eq!(d, goc, "Some(NaN) phải bị từ chối, khoá cũ giữ nguyên");
    assert!(!sua_du_an(&Lenh::Phat(true)) && sua_du_an(&Lenh::DatGiay(0.0)));
}

#[test]
fn ap_mau_thay_ca_phan_va_dao_duoc() {
    let goc = du_an_khac_mac_dinh();
    let mut d = goc.clone();
    let mut than = BTreeMap::new();
    than.insert("k".to_string(), 0.9);
    than.insert("nan".to_string(), f32::NAN);
    let mau = DuAnTomTat { than: Some(than), toc: Some(None), ..Default::default() };
    let dao = ap(&mut d, &Lenh::ApMau { cu: Box::default(), moi: Box::new(mau) });
    assert_eq!(d.than.len(), 1, "thay cả bảng, bỏ mục NaN");
    assert_eq!(d.toc, None);
    assert_eq!((&d.mat, &d.do_mac, &d.clip), (&goc.mat, &goc.do_mac, &goc.clip));
    ap(&mut d, &dao);
    assert_eq!(d, goc);
    // tom_tat giữ nguyên mẫu Some/None.
    let tt = goc.tom_tat(&DuAnTomTat { mat: Some(BTreeMap::new()), ..Default::default() });
    assert_eq!(tt, DuAnTomTat { mat: Some(goc.mat.clone()), ..Default::default() });
}
