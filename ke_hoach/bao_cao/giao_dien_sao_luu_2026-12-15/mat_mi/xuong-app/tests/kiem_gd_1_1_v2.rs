//! Kiểm độc lập GD-1.1 VÒNG 2: `DatThanh`/`XoayXuong` đổi `cu`/`moi` sang `Option` (None = xoá khoá,
//! Some(NaN/vô cực) = từ chối). Bộ sinh và so sánh theo BIT tự viết; khứ hồi 10 000 lệnh × nhiều hạt.

use std::collections::BTreeMap;
use xuong_app::kieu::*;
use xuong_app::lenh::ap;
use xuong_app::tep::{sang_json, tu_json};

struct S(u64);
impl S {
    fn u(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn n(&mut self, k: u64) -> u64 {
        (self.u() >> 8) % k
    }
    fn f(&mut self) -> f32 {
        match self.n(12) {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => f32::NEG_INFINITY,
            3 => -0.0,
            4 => f32::from_bits(1 + (self.n(1000)) as u32), // dưới chuẩn
            5 => f32::from_bits(self.u() as u32),
            _ => self.n(2001) as f32 / 1000.0 - 1.0,
        }
    }
    fn of(&mut self) -> Option<f32> {
        (self.n(4) > 0).then(|| self.f())
    }
    fn q(&mut self) -> Quat {
        match self.n(4) {
            0 => Quat::from_xyzw(self.f(), self.f(), self.f(), self.f()),
            1 => Quat::from_xyzw(0.0, 0.0, 0.0, f32::NAN),
            _ => Quat::from_rotation_y(self.n(628) as f32 / 100.0),
        }
    }
    fn ten(&mut self) -> String {
        ["a", "b", "", "Đầu", "x"][self.n(5) as usize].into()
    }
    fn lenh(&mut self) -> Lenh {
        let (cu_ban, ten) = (self.of(), self.ten()); // `cu` điền bậy cố ý
        match self.n(11) {
            0..=2 => Lenh::DatThanh { tang: TangId::Than, ten, cu: cu_ban, moi: self.of() },
            3 | 4 => Lenh::DatThanh { tang: TangId::Mat, ten, cu: cu_ban, moi: self.of() },
            5 => Lenh::DatThanh { tang: TangId::TAT_CA[self.n(9) as usize], ten, cu: cu_ban, moi: self.of() },
            6 | 7 => Lenh::XoayXuong { xuong: ten, cu: (self.n(2) == 0).then(|| self.q()), moi: (self.n(4) > 0).then(|| self.q()) },
            8 => Lenh::DatNutGat { ten, cu: cu_ban, moi: self.of() },
            9 => {
                let mut tt = DuAnTomTat::default();
                if self.n(2) == 0 {
                    tt.than = Some((0..self.n(4)).map(|_| (self.ten(), self.f())).collect());
                }
                if self.n(2) == 0 {
                    tt.mat = Some((0..self.n(3)).map(|_| (self.ten(), self.f())).collect());
                }
                if self.n(3) == 0 {
                    tt.toc = Some((self.n(2) == 0).then(|| self.ten()));
                }
                Lenh::ApMau { cu: Box::default(), moi: Box::new(tt) }
            }
            _ => [Lenh::DatGiay(self.f()), Lenh::ChonToc { cu: None, moi: Some(self.ten()) }, Lenh::MacDo { id: self.ten(), mac: self.n(2) == 0 }][self.n(3) as usize].clone(),
        }
    }
}

fn bit_m(m: &BTreeMap<String, f32>) -> Vec<(String, u32)> {
    m.iter().map(|(k, v)| (k.clone(), v.to_bits())).collect()
}
/// Dấu vân tay THEO BIT của DuAn (phân biệt 0.0 / -0.0).
fn vt(d: &DuAn) -> String {
    let q: Vec<_> = d.xoay_tay.iter().map(|(k, v)| (k.clone(), v.to_array().map(f32::to_bits))).collect();
    format!("{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}", bit_m(&d.than), bit_m(&d.mat), bit_m(&d.nut_gat_tay), q, d.toc, d.do_mac, d.clip, d.giay.to_bits())
}
fn huu_han(d: &DuAn) -> bool {
    d.than.values().chain(d.mat.values()).chain(d.nut_gat_tay.values()).all(|v| v.is_finite()) && d.xoay_tay.values().all(|q| q.is_finite()) && d.giay.is_finite()
}

fn co_du_lieu() -> DuAn {
    let mut d = DuAn::default();
    for (i, t) in ["a", "b", "", "Đầu"].iter().enumerate() {
        d.than.insert((*t).into(), i as f32 * 0.25);
        d.mat.insert((*t).into(), 0.5);
        d.nut_gat_tay.insert((*t).into(), 0.1);
        d.xoay_tay.insert((*t).into(), Quat::from_rotation_x(0.3 + i as f32));
    }
    d.toc = Some("t".into());
    d
}

#[test]
fn khu_hoi_10000_lenh_nhieu_hat_theo_bit() {
    let (mut so_tu_choi, mut so_xoa, mut tong) = (0u32, 0u32, 0u32);
    for (hat, bat_dau) in [(11u64, DuAn::default()), (22, co_du_lieu()), (33, DuAn::default()), (44, co_du_lieu()), (55, co_du_lieu())] {
        let mut r = S(hat.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut d = bat_dau.clone();
        let mut moc = vec![vt(&d)];
        let mut dao = vec![];
        for i in 0..10_000 {
            let l = r.lenh();
            let truoc = vt(&d);
            let da = ap(&mut d, &l);
            tong += 1;
            assert!(huu_han(&d), "hạt {hat} lệnh {i}: DuAn chứa NaN/vô cực sau {l:?}");
            if vt(&d) == truoc {
                so_tu_choi += 1;
                // lệnh không đổi gì: lệnh đảo phải cũng không đổi gì
                let mut d2 = d.clone();
                ap(&mut d2, &da);
                assert_eq!(vt(&d2), vt(&d), "hạt {hat} lệnh {i}: lệnh đảo của lệnh vô hiệu lại đổi DuAn ({l:?} → {da:?})");
            } else if matches!(&l, Lenh::DatThanh { moi: None, .. }) {
                so_xoa += 1;
            }
            dao.push(da);
            if (i + 1) % 500 == 0 {
                moc.push(vt(&d));
            }
        }
        let cuoi = vt(&d);
        // áp đảo ngược thứ tự, kiểm các mốc giữa chừng
        for (i, da) in dao.iter().enumerate().rev() {
            ap(&mut d, da);
            if i % 500 == 0 {
                assert_eq!(vt(&d), moc[i / 500], "hạt {hat}: lệch mốc {i} (theo bit)");
            }
        }
        assert_eq!(vt(&d), vt(&bat_dau), "hạt {hat}: hoàn tác hết != ban đầu (theo bit)");
        assert_eq!(d, bat_dau);
        // làm lại: áp đảo của đảo (thu lại khi hoàn tác) — kiểm một vòng đầy đủ bằng cách tái chạy
        let mut r2 = S(hat.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..10_000 {
            let l = r2.lenh();
            ap(&mut d, &l);
        }
        assert_eq!(vt(&d), cuoi, "hạt {hat}: chạy lại cùng dãy lệnh ra kết quả khác (không tất định)");
    }
    println!("[GD-1.1 v2] 5 hạt × 10 000 lệnh: khứ hồi đúng từng bit, 0 NaN trong DuAn; {so_tu_choi}/{tong} lệnh vô hiệu/bị từ chối, {so_xoa} lệnh xoá khoá thanh");
}

#[test]
fn ngu_nghia_option_xoa_khoa_va_tu_choi() {
    for tang in [TangId::Than, TangId::Mat] {
        let bang = |d: &DuAn| if tang == TangId::Than { d.than.clone() } else { d.mat.clone() };
        let mut d = DuAn::default();
        let dat = |d: &mut DuAn, moi| ap(d, &Lenh::DatThanh { tang, ten: "k".into(), cu: Some(123.0), moi });
        // khoá chưa có + moi None → không đổi gì; đảo cũng không đổi gì
        let da = dat(&mut d, None);
        assert!(bang(&d).is_empty());
        assert!(matches!(da, Lenh::DatThanh { moi: None, cu: None, .. }), "{da:?}");
        // đặt giá trị: lệnh đảo xoá khoá
        let da = dat(&mut d, Some(0.7));
        assert_eq!(bang(&d).get("k"), Some(&0.7));
        assert!(matches!(da, Lenh::DatThanh { moi: None, cu: Some(v), .. } if v == 0.7), "{da:?}");
        // NaN/vô cực: TỪ CHỐI, khoá cũ GIỮ NGUYÊN (không bị xoá)
        for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let truoc = bang(&d);
            dat(&mut d, Some(x));
            assert_eq!(bang(&d), truoc, "Some({x}) làm đổi bảng");
        }
        // None xoá khoá; hoàn tác (áp đảo) trả lại đúng giá trị
        let da = dat(&mut d, None);
        assert!(bang(&d).is_empty());
        ap(&mut d, &da);
        assert_eq!(bang(&d).get("k"), Some(&0.7));
        // -0.0 → trả lại đúng bit 0.0
        let mut d = DuAn::default();
        dat(&mut d, Some(0.0));
        let da = dat(&mut d, Some(-0.0));
        ap(&mut d, &da);
        let v = bang(&d)["k"];
        assert_eq!(v.to_bits(), 0.0f32.to_bits(), "hoàn tác -0.0 không trả đúng bit");
    }
    // ngoài Than/Mat: lệnh không đổi gì
    for tang in [TangId::Xuong, TangId::Da, TangId::Toc, TangId::Vai, TangId::Dong, TangId::GanDa, TangId::Ve] {
        let mut d = co_du_lieu();
        let truoc = vt(&d);
        ap(&mut d, &Lenh::DatThanh { tang, ten: "a".into(), cu: None, moi: Some(9.0) });
        assert_eq!(vt(&d), truoc, "tầng {tang:?} làm đổi DuAn");
    }
}

#[test]
fn xoay_xuong_option_tung_thanh_phan() {
    let mut d = DuAn::default();
    let q0 = Quat::from_rotation_z(0.5);
    let dat = |d: &mut DuAn, moi| ap(d, &Lenh::XoayXuong { xuong: "x".into(), cu: Some(Quat::IDENTITY), moi });
    let da = dat(&mut d, Some(q0));
    assert_eq!(d.xoay_tay.get("x"), Some(&q0));
    assert!(matches!(da, Lenh::XoayXuong { moi: None, cu: Some(c), .. } if c == q0), "{da:?}");
    for k in 0..4 {
        for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut a = q0.to_array();
            a[k] = x;
            let truoc = d.clone();
            dat(&mut d, Some(Quat::from_array(a)));
            assert_eq!(d, truoc, "thành phần {k} = {x}: phải bị từ chối, giữ nguyên xoay cũ");
        }
    }
    // quaternion hữu hạn không chuẩn hoá: ghi nhận (không bị từ chối)
    dat(&mut d, Some(Quat::from_xyzw(0.0, 2.0, 0.0, 0.0)));
    println!("[GD-1.1 v2] XoayXuong quaternion không chuẩn hoá (0,2,0,0) được lưu nguyên: {:?}", d.xoay_tay["x"]);
    dat(&mut d, None);
    assert!(d.xoay_tay.is_empty());
    let da = dat(&mut d, None); // xoá khoá vắng
    assert!(d.xoay_tay.is_empty() && matches!(da, Lenh::XoayXuong { moi: None, cu: None, .. }), "{da:?}");
}

#[test]
fn nut_gat_apmau_giay_va_json() {
    let mut d = co_du_lieu();
    // DatNutGat Some(NaN): quy ước cũ = xoá khoá (KHÁC DatThanh = từ chối) — ghi nhận
    let truoc = d.nut_gat_tay.clone();
    ap(&mut d, &Lenh::DatNutGat { ten: "a".into(), cu: None, moi: Some(f32::NAN) });
    println!("[GD-1.1 v2] DatNutGat Some(NaN) khoá 'a': trước {:?} → sau {:?} (DatThanh/XoayXuong thì từ chối)", truoc.get("a"), d.nut_gat_tay.get("a"));
    ap(&mut d, &Lenh::DatNutGat { ten: "b".into(), cu: None, moi: Some(f32::INFINITY) });
    assert_eq!(d.nut_gat_tay.get("b"), Some(&0.1), "vô cực phải bị từ chối");
    // DatGiay NaN/vô cực bị từ chối
    let g = d.giay;
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        ap(&mut d, &Lenh::DatGiay(x));
        assert_eq!(d.giay, g);
    }
    // ApMau mang NaN/vô cực trong bảng: mục xấu bị bỏ, đảo trả đúng bảng cũ
    let cu_than = d.than.clone();
    let mau = DuAnTomTat { than: Some([("n".to_string(), f32::NAN), ("i".to_string(), f32::INFINITY), ("ok".to_string(), 0.5)].into()), ..Default::default() };
    let da = ap(&mut d, &Lenh::ApMau { cu: Box::default(), moi: Box::new(mau) });
    assert_eq!(d.than, [("ok".to_string(), 0.5)].into());
    ap(&mut d, &da);
    assert_eq!(d.than, cu_than, "đảo ApMau không trả đúng bảng cũ");
    // khứ hồi JSON sau chuỗi lệnh ngẫu nhiên (liên kết GD-4.1)
    let mut r = S(2024);
    for i in 0..3000 {
        ap(&mut d, &r.lenh());
        if i % 100 == 0 {
            assert!(huu_han(&d));
            assert_eq!(tu_json(&sang_json(&d).unwrap()).unwrap(), d, "JSON khứ hồi lệch ở lệnh {i}");
        }
    }
}
