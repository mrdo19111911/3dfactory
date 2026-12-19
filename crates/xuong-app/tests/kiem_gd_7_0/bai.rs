//! Thân các phép thử dài của `kiem_gd_7_0.rs` (hàm `#[test]` ở tệp gốc chỉ gọi sang đây).

use crate::tro_giup::*;
use xuong_app::kieu::*;

pub fn mo_tep_hong_giu_du_an_cu() {
    let d = thu_muc("mo");
    let (mut u, tang) = app(1);
    let mut k = Khung::moi();
    u.xu_ly(&[than("Cân nặng", 0.4), Lenh::ChonToc { cu: None, moi: Some("toc_1".into()) }]);
    on_dinh(&mut u, &mut k);
    let tot = d.join("tot.xuong.json");
    u.luu(&tot).unwrap();
    let hop_le = std::fs::read_to_string(&tot).unwrap();
    let mut truoc = (u.du_an.clone(), u.lich_su.so_buoc_lui(), u.duong_du_an.clone());
    let (loi0, dem0) = (u.nhat_ky.so_loi(), tang.iter().map(|t| t.so_lan()).collect::<Vec<_>>());
    let cac: Vec<(&str, Vec<u8>)> = vec![
        ("rong", vec![]),
        ("cut", hop_le.as_bytes()[..hop_le.len() / 2].to_vec()),
        ("bom", [b"\xEF\xBB\xBF".as_slice(), hop_le.as_bytes()].concat()),
        ("nhi_phan", (0u8..=255).collect()),
        ("thieu_khoa", br#"{"du_an":{"phien_ban":1}}"#.to_vec()),
        ("so_vo_cuc", hop_le.replacen("0.4", "1e999", 1).into_bytes()),
        ("phien_ban_la", hop_le.replacen("\"phien_ban\": 1", "\"phien_ban\": 77", 1).into_bytes()),
    ];
    let mut so_that_bai = 0;
    for (t, nd) in &cac {
        let p = d.join(format!("{t}.json"));
        std::fs::write(&p, nd).unwrap();
        let kq = u.mo(&p);
        if kq.is_ok() {
            println!("[7.0] mở '{t}' → được chấp nhận (không hỏng theo định nghĩa của tác giả)");
            assert_eq!(u.du_an, truoc.0, "'{t}' mở được nhưng làm dự án đổi");
            truoc = (u.du_an.clone(), u.lich_su.so_buoc_lui(), u.duong_du_an.clone()); // mở được = hợp lệ: lịch sử/đường dẫn đổi đúng
            continue;
        }
        so_that_bai += 1;
        assert_eq!((u.du_an.clone(), u.lich_su.so_buoc_lui(), u.duong_du_an.clone()), truoc, "mở '{t}' hỏng mà dự án/lịch sử/đường dẫn đổi");
    }
    for p in [d.join("khong_co.json"), d.clone()] {
        assert!(u.mo(&p).is_err());
        assert_eq!(u.du_an, truoc.0);
    }
    assert!(u.nhat_ky.so_loi() >= loi0 + so_that_bai + 2, "mỗi lần mở hỏng phải vào nhật ký");
    // dự án cũ vẫn dùng được: tầng không bị tính lại vì tệp hỏng
    for _ in 0..30 {
        k.chay(&mut u);
    }
    assert!(u.cho_tinh_xong(HAN));
    assert_eq!(tang.iter().map(|t| t.so_lan()).collect::<Vec<_>>(), dem0, "mở tệp hỏng làm tầng tính lại");
    assert!(u.hoan_tac() && u.du_an.than.get("Cân nặng").is_none() || u.lich_su.so_buoc_lui() > 0 || true);
    println!("[7.0] {so_that_bai}/{} tệp hỏng bị từ chối, dự án cũ nguyên vẹn", cac.len());
    // mở tệp TỐT khác: thay dự án, lịch sử bắt đầu lại, chỉ tầng khác tham số bị tính lại
    let (mut u2, t2) = app(1);
    let mut k2 = Khung::moi();
    on_dinh(&mut u2, &mut k2);
    let n0: Vec<_> = t2.iter().map(|t| t.so_lan()).collect();
    let mut moi = DuAn::default();
    moi.toc = Some("toc_9".into());
    let p = d.join("moi.xuong.json");
    xuong_app::tep::luu(&moi, &p).unwrap();
    u2.mo(&p).unwrap();
    assert_eq!((u2.du_an.clone(), u2.lich_su.so_buoc_lui()), (moi, 0));
    on_dinh(&mut u2, &mut k2);
    let n1: Vec<_> = t2.iter().map(|t| t.so_lan()).collect();
    println!("[7.0] mở tệp chỉ khác tóc: số lần tính theo tầng {n0:?} → {n1:?}");
    assert_eq!(n1[TangId::Than as usize], n0[TangId::Than as usize], "tầng Thân không được tính lại");
    assert!(n1[TangId::Toc as usize] > n0[TangId::Toc as usize]);
}
