//! Phép kiểm ĐỘC LẬP của GD-1.0 (agent kiểm viết, không phải tác giả): `DuAn` khứ hồi serde_json `==`,
//! `TangGia` đếm đúng N lần và ngủ ≥ ms, `bo_tang_gia` đủ 9 tầng theo thứ tự, ràng buộc kiểu interface.
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
use xuong_app::gia;
use xuong_app::kieu::*;

fn du_an_day() -> DuAn {
    DuAn {
        phien_ban: PHIEN_BAN_DU_AN,
        than: BTreeMap::from([("Chiều cao".to_string(), 0.37), ("Eo".to_string(), -0.125)]),
        mat: BTreeMap::from([("jawOpen".to_string(), 0.3), ("eyeBlinkLeft".to_string(), 1.0)]),
        toc: Some("toc_3".into()),
        do_mac: BTreeSet::from(["do_01".to_string(), "do_05".to_string()]),
        clip: Some("di_bo".into()),
        giay: 1.234_567,
        xoay_tay: BTreeMap::from([("head".to_string(), Quat::from_rotation_y(0.3)), ("neck".to_string(), Quat::IDENTITY)]),
        nut_gat_tay: BTreeMap::from([("nut_gat_00".to_string(), 0.5)]),
        may_quay: Some([0.0, 1.5, 0.1, 0.7, -0.2, 3.0]),
        cai_dat: CaiDatTang { cach_gan: CachGanDa::Dqs, mo_phong_vai: true }, // KHÁC mặc định để khứ hồi có nghĩa
        co_nguoi: 1.1,
        ngoai_hinh: NgoaiHinh { mau_moi: Some([0.4, 0.1, 0.1]), long_mi: false, ..NgoaiHinh::default() },
        ..DuAn::default()
    }
}

#[test]
fn du_an_khu_hoi_serde() {
    let a = du_an_day();
    let s = serde_json::to_string(&a).unwrap();
    let b: DuAn = serde_json::from_str(&s).unwrap();
    assert_eq!(a, b, "khứ hồi JSON phải bằng nhau");
    let s2 = serde_json::to_string_pretty(&b).unwrap();
    assert_eq!(serde_json::from_str::<DuAn>(&s2).unwrap(), a);
    let d = DuAn::default();
    assert_eq!(serde_json::from_str::<DuAn>(&serde_json::to_string(&d).unwrap()).unwrap(), d);
    assert_ne!(a, d);
    assert_ne!(a.cai_dat, d.cai_dat);
    assert_eq!(serde_json::from_str::<DuAn>(&s).unwrap().cai_dat, a.cai_dat, "cai_dat mất khi khứ hồi");
}

#[test]
fn tang_gia_dem_va_ngu() {
    let da = DuAn::default();
    for (n, ms) in [(1usize, 0u64), (4, 5), (7, 2)] {
        let mut t = gia::tang_gia(ms);
        let luc = Instant::now();
        for _ in 0..n {
            let kq = t.tinh(&da, &[]).expect("tầng giả không lỗi");
            assert_eq!(kq.tang, Some(t.tang()));
            assert!(!kq.luoi.is_empty());
        }
        let troi = luc.elapsed();
        assert_eq!(t.so_lan(), n, "đếm sai");
        assert!(troi >= Duration::from_millis(ms * n as u64), "ngủ thiếu: {troi:?} < {n}×{ms} ms");
    }
    // Bản sao chia chung bộ đếm (Arc) — đọc được từ ngoài sau khi chuyển đi.
    let mut t = gia::tang_gia_cho(TangId::Mat, 0);
    let ngoai = t.clone();
    let _ = t.tinh(&da, &[]);
    assert_eq!(ngoai.so_lan(), 1);
}

#[test]
fn bo_tang_gia_du_9() {
    let bo = gia::bo_tang_gia(0);
    assert_eq!(bo.len(), 9);
    let tang: Vec<TangId> = bo.iter().map(|t| t.tang()).collect();
    assert_eq!(tang, TangId::TAT_CA.to_vec(), "đủ 9 tầng theo thứ tự tính");
    // Dùng được như `Box<dyn MayTang>` (Send) ở luồng nền.
    let may: Vec<Box<dyn MayTang>> = bo.into_iter().map(|t| Box::new(t) as Box<dyn MayTang>).collect();
    let h = std::thread::spawn(move || {
        let mut may = may;
        may.iter_mut().map(|m| m.tinh(&DuAn::default(), &[]).is_ok()).all(|x| x)
    });
    assert!(h.join().unwrap());
}

#[test]
fn rang_buoc_kieu() {
    fn can<T: Clone + PartialEq + std::fmt::Debug>() {}
    fn can_mac_dinh<T: Default + PartialEq>() {}
    can::<Lenh>();
    can::<DuAn>();
    can_mac_dinh::<DuAn>();
    can::<KetQuaTang>();
    can::<LoiApp>();
    assert_eq!(DuAn::default().phien_ban, PHIEN_BAN_DU_AN);
}
