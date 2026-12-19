//! Khứ hồi `GhiPhu` qua văn bản: các trường số mới (`rong`, `hinh`, `bang_k`) giữ đúng TỪNG BIT; bảng sai cỡ báo lỗi.

use xuong_phu::kieu::{BangK, GhiPhu, LoiPhu, LuatPhu, XuongPhu};
use xuong_phu::{ban_le, can, gia};

fn bit64(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn ghi_moi() -> Vec<GhiPhu> {
    let k: Vec<f64> = (0..56).map(|i| if i < 8 { 0.0 } else { (i as f64 * 0.1).sin() * 0.15 + 1e-300 }).collect();
    let mut k2 = k.clone();
    k2[9] = -0.0;
    k2[10] = f64::MAX;
    k2[11] = f64::MIN_POSITIVE / 3.0; // số dưới chuẩn
    vec![
        GhiPhu { loai: "ban_le".into(), tren: "LeftUpperArm".into(), duoi: Some("LeftLowerArm".into()),
                 ten: (1..=12).map(|i| format!("LeftLowerArm_sua{i}")).collect(),
                 he_so: (0..12).map(|i| (i / 4 + 1) as f32 / 4.0).collect(), ban_kinh: 0.034_567_89,
                 rong: 0.069_135_78, hinh: Some([0.0, 1.0, 1.0 / 3.0]), bang_k: Some(BangK::moi(7, 8, k).unwrap()),
                 ..Default::default() },
        GhiPhu { loai: "khop_cau".into(), tren: "hong".into(), duoi: Some("dui".into()), ten: vec!["a".into()],
                 he_so: vec![0.25], ban_kinh: 1e-38, rong: -0.0, hinh: Some([-0.0, f64::EPSILON, -1e-310]),
                 bang_k: Some(BangK::moi(7, 8, k2).unwrap()), ..Default::default() },
        GhiPhu { loai: "ngon".into(), tren: "t".into(), duoi: Some("d".into()),
                 bang_k: Some(BangK::moi(2, 1, vec![0.0, 0.123_45]).unwrap()), ..Default::default() },
    ]
}

#[test]
fn truong_moi_khu_hoi_dung_tung_bit() {
    let ds = ghi_moi();
    let mut nv = gia::ong_thu();
    GhiPhu::ghi_vao(&ds, &mut nv);
    let lai = GhiPhu::doc_tu(&nv).unwrap();
    assert_eq!(lai.len(), ds.len());
    for (a, b) in ds.iter().zip(&lai) {
        assert_eq!((a.rong.to_bits(), a.ban_kinh.to_bits()), (b.rong.to_bits(), b.ban_kinh.to_bits()));
        assert_eq!(a.hinh.map(|h| bit64(&h)), b.hinh.map(|h| bit64(&h)));
        let (ba, bb) = (a.bang_k.as_ref().unwrap(), b.bang_k.as_ref().unwrap());
        assert_eq!((ba.so_phi, ba.so_psi, bit64(&ba.k)), (bb.so_phi, bb.so_psi, bit64(&bb.k)));
        assert_eq!(a.he_so.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                   b.he_so.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    }
    assert_eq!(lai[0], ds[0]);
    // ghi lại lần hai ra đúng chuỗi cũ (tất định)
    assert_eq!(GhiPhu::thanh_chuoi_ds(&lai), GhiPhu::thanh_chuoi_ds(&ds));
}

#[test]
fn bang_sai_co_va_doc_ban_cu() {
    assert!(matches!(BangK::moi(7, 8, vec![0.0; 55]), Err(LoiPhu::GhiHong(_))));
    for s in ["bang_k=7,8:0,1", "bang_k=7:0", "bang_k=7,8", "hinh=1,2", "bang_k=2,1:0,x"] {
        let r = GhiPhu::tu_chuoi_ds(&format!("phien_ban=1\n[ghi]\n{s}\n"));
        assert!(matches!(r, Err(LoiPhu::GhiHong(_))), "{s}");
    }
    // tệp cũ (có k_ngoai/k_trong, không bảng) vẫn đọc được
    let cu = GhiPhu::tu_chuoi_ds("phien_ban=1\n[ghi]\nloai=ban_le\ntren=a\nban_kinh=0.5\nk_ngoai=1.09\nk_trong=0\n")
        .unwrap();
    assert_eq!((cu[0].k_ngoai, cu[0].bang_k.is_none(), cu[0].hinh), (1.09, true, None));
    let k = BangK::khong();
    assert_eq!((k.so_phi, k.so_psi, k.k.len(), k.o(6, 7)), (7, 8, 56, 0.0));
}

#[test]
fn can_bang_than_gia_ghi_bang_dung_co() {
    // ca thành công: thêm xương sửa thật lên ống thử (có dui/ong_chan) rồi cân bảng
    let goc = gia::ong_thu();
    let l = vec![LuatPhu { loai: "ban_le".into(), tren: "dui".into(), duoi: Some("ong_chan".into()) }];
    let (nv, mut ds) = ban_le::BanLe::default().them(&goc, &l).unwrap();
    assert!(!ds.is_empty());
    ds.iter_mut().for_each(|g| g.bang_k = None);
    let n = ds.len();
    ds.push(GhiPhu { loai: "xoan".into(), ..Default::default() });
    can::can_bang(&nv, &mut ds, None, can::K_TRAN).unwrap();
    assert!(ds[..n].iter().all(|g| g.bang_k.as_ref().is_some_and(|b| b.kiem().is_ok())));
    assert!(ds[n].bang_k.is_none());
    // ca thiếu xương: ghi trỏ tới LeftLowerArm không có trong ống thử → KhongCoXuong, không panic
    let mut thieu = ghi_moi();
    assert!(matches!(can::can_bang(&goc, &mut thieu, None, can::K_TRAN), Err(LoiPhu::KhongCoXuong(_))));
}
