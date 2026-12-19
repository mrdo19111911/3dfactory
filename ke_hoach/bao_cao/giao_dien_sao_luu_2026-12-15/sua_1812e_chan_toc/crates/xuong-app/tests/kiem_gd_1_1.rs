//! Kiểm ĐỘC LẬP mục GD-1.1 (không dựa vào `tests/lenh.rs` của tác giả): khứ hồi, làm lại, ô `cu` sai,
//! bất biến lưu tệp (không NaN/vô cực, JSON khứ hồi `==`), `sua_du_an`, tên lạ.
use std::collections::{BTreeMap, BTreeSet};
use xuong_app::kieu::*;
use xuong_app::lenh::{ap, sua_du_an};

/// splitmix64 (khác bộ sinh của tác giả).
struct Sinh(u64);
impl Sinh {
    fn u(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() % k as u64) as usize
    }
    fn ten(&mut self) -> String {
        match self.n(7) {
            0 => String::new(),
            1 => "x".repeat(10_000),
            2 => "Đầu gối trái ✓".into(),
            k => ["a", "tay_trai", "nguc", "ga"][k - 3].into(),
        }
    }
    fn tuy(&mut self) -> Option<String> {
        if self.n(3) == 0 { None } else { Some(self.ten()) }
    }
    /// f32 đủ loại: NaN, ±vô cực, ±0, cực lớn, dưới chuẩn, bit ngẫu nhiên.
    fn so(&mut self) -> f32 {
        match self.n(14) {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => f32::NEG_INFINITY,
            3 => -0.0,
            4 => f32::MAX,
            5 => f32::from_bits(1 + (self.u() % 0x7F_FFFF) as u32), // dưới chuẩn
            6 | 7 => f32::from_bits(self.u() as u32), // bit ngẫu nhiên (có thể NaN/vô cực)
            _ => (self.u() % 20_001) as f32 / 10_000.0 - 1.0,
        }
    }
    fn quat(&mut self) -> Quat {
        match self.n(4) {
            0 => Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0),
            1 => Quat::from_rotation_z(self.n(628) as f32 / 100.0),
            _ => Quat::from_xyzw(self.so(), self.so(), self.so(), self.so()),
        }
    }
    fn bang(&mut self) -> BTreeMap<String, f32> {
        (0..self.n(5)).map(|_| (self.ten(), self.so())).collect()
    }
    fn tom_tat(&mut self) -> DuAnTomTat {
        let m = self.n(32); // đủ 32 tổ hợp Some/None
        DuAnTomTat {
            than: (m & 1 != 0).then(|| self.bang()),
            mat: (m & 2 != 0).then(|| self.bang()),
            toc: (m & 4 != 0).then(|| self.tuy()),
            do_mac: (m & 8 != 0).then(|| (0..self.n(4)).map(|_| self.ten()).collect::<BTreeSet<_>>()),
            clip: (m & 16 != 0).then(|| self.tuy()),
        }
    }
    fn lenh(&mut self) -> Lenh {
        match self.n(21) {
            0..=2 => Lenh::DatThanh { tang: TangId::TAT_CA[self.n(9)], ten: self.ten(), cu: tc(self.so()), moi: tc(self.so()) },
            3 => Lenh::ChonToc { cu: self.tuy(), moi: self.tuy() },
            4 => Lenh::MacDo { id: self.ten(), mac: self.n(2) == 0 },
            5 => Lenh::ChonClip { cu: self.tuy(), moi: self.tuy() },
            6 => Lenh::DatGiay(self.so()),
            7 => Lenh::Phat(self.n(2) == 0),
            8 | 9 => Lenh::XoayXuong { xuong: self.ten(), cu: tcq(self.quat()), moi: tcq(self.quat()) },
            10 | 11 => {
                let ten = self.ten();
                let mut o = || if self.n(3) == 0 { None } else { Some(self.so()) };
                Lenh::DatNutGat { ten, cu: o(), moi: o() }
            }
            12 => Lenh::ApMau { cu: Box::new(self.tom_tat()), moi: Box::new(self.tom_tat()) },
            13 => Lenh::Xem([LenhXem::Goc(GocNhin::Sau), LenhXem::TocDo(f32::NAN), LenhXem::ChonXuong(None)][self.n(3)].clone()),
            14 => Lenh::BatDauKeo,
            15 => Lenh::DatCachGanDa([CachGanDa::Lbs, CachGanDa::Dqs, CachGanDa::Cor][self.n(3)]),
            16 => Lenh::BatMoPhongVai(self.n(2) == 0),
            17 => Lenh::DatCoNguoi { cu: self.so(), moi: self.so() },
            18 => Lenh::DatNgoaiHinh(NgoaiHinh { mau_mat: [self.so(); 3], ..NgoaiHinh::default() }),
            19 => Lenh::DatDoLot(DoLot { mac: self.n(2) == 0, ..DoLot::default() }),
            _ => Lenh::KetThucKeo,
        }
    }
}

/// Dựng ô tuỳ chọn theo kiểu mới (`Option`): giá trị có NaN → `None` (= xoá khoá, như nghĩa cũ của NaN).
fn tc(v: f32) -> Option<f32> {
    (!v.is_nan()).then_some(v)
}
fn tcq(q: Quat) -> Option<Quat> {
    (!q.is_nan()).then_some(q)
}

fn loai(l: &Lenh) -> usize {
    match l {
        Lenh::DatThanh { .. } => 0, Lenh::ChonToc { .. } => 1, Lenh::MacDo { .. } => 2, Lenh::ChonClip { .. } => 3,
        Lenh::DatGiay(_) => 4, Lenh::Phat(_) => 5, Lenh::XoayXuong { .. } => 6, Lenh::DatNutGat { .. } => 7,
        Lenh::ApMau { .. } => 8, Lenh::Xem(_) => 9, Lenh::BatDauKeo => 10, Lenh::KetThucKeo => 11, Lenh::DatCachGanDa(_) => 12, Lenh::BatMoPhongVai(_) => 13, Lenh::DatCoNguoi { .. } => 14, Lenh::DatNgoaiHinh(_) => 15, Lenh::DatDoLot(_) => 16, Lenh::DatThamSo { .. } => 17, Lenh::DatTach { .. } => 18,
    }
}

/// Bất biến lưu tệp (GD-4.1): mọi số hữu hạn, `==` với chính nó.
fn sach(d: &DuAn) -> bool {
    d.than.values().chain(d.mat.values()).chain(d.nut_gat_tay.values()).all(|v| v.is_finite())
        && d.xoay_tay.values().all(|q| q.is_finite())
        && d.giay.is_finite()
        && d.co_nguoi.is_finite()
        && d == d
}

fn json_khu_hoi(d: &DuAn) {
    let s = serde_json::to_string(d).expect("ghi JSON");
    let doc: DuAn = serde_json::from_str(&s).expect("đọc JSON");
    assert_eq!(&doc, d, "JSON khứ hồi lệch");
}

fn co_du_lieu() -> DuAn {
    let mut d = DuAn::moi();
    for (i, t) in ["a", "nguc", "", "Đầu gối trái ✓"].into_iter().enumerate() {
        d.than.insert(t.into(), i as f32 * 0.3 - 0.5);
        d.mat.insert(t.into(), -0.0);
        d.nut_gat_tay.insert(t.into(), 0.125);
        d.xoay_tay.insert(t.into(), Quat::from_xyzw(0.0, 2.0, 0.0, 0.0)); // không chuẩn hoá
    }
    d.toc = Some("x".repeat(10_000));
    d.do_mac = ["ga", "a"].into_iter().map(String::from).collect();
    d.clip = Some("tay_trai".into());
    d.giay = 3.25;
    d.may_quay = Some([1.0, 2.0, 3.0, 0.1, 0.2, 4.0]);
    d.cai_dat = CaiDatTang { cach_gan: CachGanDa::Cor, mo_phong_vai: true };
    d
}

const HAT: [u64; 4] = [0x5EED_0001, 0xC0FF_EE11, 20_261_210, 31_337];

#[test]
fn khu_hoi_10000_lenh_va_moc_giua() {
    for (i, &hat) in HAT.iter().enumerate() {
        let dau = if i % 2 == 0 { DuAn::moi() } else { co_du_lieu() };
        let mut r = Sinh(hat);
        let ds: Vec<Lenh> = (0..10_000).map(|_| r.lenh()).collect();
        let mut dem = [0usize; 17];
        let mut tang_dt = BTreeSet::new();
        let mut d = dau.clone();
        let mut moc: Vec<(usize, DuAn)> = vec![(0, dau.clone())];
        let mut dao = Vec::with_capacity(ds.len());
        for (k, l) in ds.iter().enumerate() {
            dem[loai(l)] += 1;
            if let Lenh::DatThanh { tang, .. } = l { tang_dt.insert(*tang); }
            let truoc = d.clone();
            dao.push(ap(&mut d, l));
            assert!(sach(&d), "hạt {hat:#x} bước {k}: DuAn bẩn sau {l:?}");
            if !sua_du_an(l) { assert_eq!(d, truoc, "lệnh không sửa mà đổi dự án: {l:?}"); }
            if (k + 1) % 150 == 0 { moc.push((k + 1, d.clone())); }
            if k % 97 == 0 { json_khu_hoi(&d); }
        }
        json_khu_hoi(&d);
        assert!(dem.iter().all(|&c| c > 0), "thiếu biến thể: {dem:?}");
        assert_eq!(tang_dt.len(), 9, "DatThanh phải phủ mọi TangId");
        let so_moc = moc.len();
        for n in (0..ds.len()).rev() {
            ap(&mut d, &dao[n]);
            if moc.last().is_some_and(|(m, _)| *m == n) {
                assert_eq!(d, moc.pop().unwrap().1, "hạt {hat:#x}: hoàn tác về mốc {n} lệch");
            }
        }
        assert!(moc.is_empty() && so_moc >= 50);
        assert_eq!(d, dau, "hạt {hat:#x}: hoàn tác hết không về ban đầu");
        println!("hạt {hat:#x}: 10000 lệnh, {so_moc} mốc đúng, biến thể {dem:?}");
    }
}

#[test]
fn lam_lai_3_vong() {
    let mut r = Sinh(0xABCD_0042);
    let mut d = co_du_lieu();
    for _ in 0..10_000 {
        let l = r.lenh();
        let truoc = d.clone();
        let mut dao = ap(&mut d, &l);
        let sau = d.clone();
        for v in 0..3 {
            let lam_lai = ap(&mut d, &dao);
            assert_eq!(d, truoc, "vòng {v} hoàn tác lệch: {l:?}");
            dao = ap(&mut d, &lam_lai);
            assert_eq!(d, sau, "vòng {v} làm lại lệch: {l:?}");
        }
    }
}

/// Đổi mọi ô `cu` thành giá trị SAI cố ý.
fn cu_sai(l: &Lenh) -> Lenh {
    let mut l = l.clone();
    match &mut l {
        Lenh::DatThanh { cu, .. } => *cu = Some(123_456.0),
        Lenh::ChonToc { cu, .. } | Lenh::ChonClip { cu, .. } => *cu = Some("SAI".into()),
        Lenh::XoayXuong { cu, .. } => *cu = Some(Quat::from_xyzw(9.0, 9.0, 9.0, 9.0)),
        Lenh::DatNutGat { cu, .. } => *cu = Some(-777.0),
        Lenh::DatCoNguoi { cu, .. } => *cu = -777.0,
        Lenh::ApMau { cu, .. } => {
            **cu = DuAnTomTat { than: Some(BTreeMap::new()), toc: Some(Some("SAI".into())), ..Default::default() }
        }
        _ => {}
    }
    l
}

#[test]
fn o_cu_sai_khong_anh_huong() {
    for &hat in &HAT[..2] {
        let mut r = Sinh(hat ^ 0xFFFF);
        let mut d = co_du_lieu();
        let dau = d.clone();
        let mut dao = Vec::new();
        for _ in 0..10_000 {
            let l = r.lenh();
            let mut d2 = d.clone();
            let dao_dung = ap(&mut d2, &l);
            let ds = ap(&mut d, &cu_sai(&l));
            assert_eq!(d, d2, "ô cu sai làm khác kết quả: {l:?}");
            // Ngoại lệ đã ghi trong doc: DatThanh ở tầng khác Than/Mat trả chính lệnh vào (không đổi gì).
            let bo_qua = matches!(&l, Lenh::DatThanh { tang, .. } if !matches!(tang, TangId::Than | TangId::Mat));
            if !bo_qua {
                assert_eq!(format!("{ds:?}"), format!("{dao_dung:?}"), "lệnh đảo phụ thuộc ô cu: {l:?}");
            }
            dao.push(ds);
        }
        for l in dao.iter().rev() { ap(&mut d, l); }
        assert_eq!(d, dau);
    }
}

#[test]
fn lenh_thuong_mang_nan_xoa_khoa() {
    // Ghi nhận hành vi (không phán đúng/sai): lệnh THƯỜNG mang NaN xoá khoá đang có.
    let mut d = co_du_lieu();
    ap(&mut d, &Lenh::DatThanh { tang: TangId::Than, ten: "a".into(), cu: Some(-0.5), moi: tc(f32::NAN) });
    assert!(!d.than.contains_key("a"));
    ap(&mut d, &Lenh::XoayXuong { xuong: "a".into(), cu: Some(Quat::IDENTITY), moi: tcq(Quat::from_xyzw(0.0, f32::NAN, 0.0, 1.0)) });
    assert!(!d.xoay_tay.contains_key("a"));
    // Chuẩn hoá quaternion 0 (lỗi hay gặp ở gizmo) sinh NaN → cũng xoá khoá.
    let q0 = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0).normalize();
    ap(&mut d, &Lenh::XoayXuong { xuong: "nguc".into(), cu: Some(Quat::IDENTITY), moi: tcq(q0) });
    assert!(!d.xoay_tay.contains_key("nguc"), "q0.normalize() = {q0:?}");
    // Vô cực thì bị từ chối (không đổi) — khác cách đối xử với NaN.
    let truoc = d.clone();
    ap(&mut d, &Lenh::DatThanh { tang: TangId::Mat, ten: "".into(), cu: Some(0.0), moi: tc(f32::INFINITY) });
    assert_eq!(d, truoc);
    // Lệnh không đổi gì vẫn báo `sua_du_an` = true (sẽ thành bước hoàn tác rỗng ở GD-1.2).
    assert!(sua_du_an(&Lenh::DatThanh { tang: TangId::Ve, ten: "a".into(), cu: Some(0.0), moi: Some(1.0) }));
    for l in [Lenh::Xem(LenhXem::XoaLoi), Lenh::Phat(false), Lenh::BatDauKeo, Lenh::KetThucKeo] {
        assert!(!sua_du_an(&l));
    }
}
