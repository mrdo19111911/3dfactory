//! DA-2.1: GhiPhu khứ hồi qua `NhanVat.ghi_chu`; mọi thân giả gọi được, không panic, đúng kích thước.

use std::collections::BTreeMap;

use xuong_kieu::kieu::{ChuyenDong, LopXuong, Mat4, Quat, Trs, TuThe};
use xuong_phu::kieu::{nuong, them_tat_ca, BoBa, GhiPhu, LoiPhu, LuatPhu, XuongPhu, KHOA_GHI_CHU};
use xuong_phu::{ban_le, ban_le_tinh, chuoi, gia, khop_cau, khop_cau_tinh, luat, ngon, trong_so, vung_tron, xoan,
                xoan_tinh};

fn ghi_mau() -> Vec<GhiPhu> {
    let mut bs = BTreeMap::new();
    bs.insert("rong".to_string(), "0.07".to_string());
    bs.insert("la=,%\n[x]".to_string(), "+gia tri, có dấu; = %".to_string());
    vec![
        GhiPhu { loai: "xoan".into(), tren: "canh_tay".into(), duoi: None, ten: vec!["a_xoan1".into(), "b,c".into()],
                 he_so: vec![-1.0, -0.333_333_34, 1e-30, f32::MAX], ..Default::default() },
        GhiPhu { loai: "ban_le".into(), tren: "dui".into(), duoi: Some("ong_chan".into()), ten: vec![], he_so: vec![],
                 ban_kinh: 0.043_217, k_ngoai: 1.09, k_trong: -0.25, bo_sung: bs , ..Default::default() },
        GhiPhu { loai: "ngon".into(), tren: "".into(), duoi: Some("".into()), ten: vec!["".into()],
                 ..Default::default() },
    ]
}

#[test]
fn ghi_phu_khu_hoi_qua_ghi_chu() {
    let mut nv = gia::ong_thu();
    let ds = ghi_mau();
    GhiPhu::ghi_vao(&ds, &mut nv);
    assert!(nv.ghi_chu.contains_key(KHOA_GHI_CHU));
    assert_eq!(GhiPhu::doc_tu(&nv).unwrap(), ds);
    GhiPhu::them_vao(&ds[..1], &mut nv).unwrap();
    let lai = GhiPhu::doc_tu(&nv).unwrap();
    assert_eq!(lai.len(), 4);
    assert_eq!(lai[3], ds[0]);
    assert_eq!(GhiPhu::doc_tu(&gia::vai_gia()).unwrap(), vec![]);
    assert!(GhiPhu::tu_chuoi_ds("phien_ban=1\n[ghi]\nla=1\n").is_err());
    assert!(GhiPhu::tu_chuoi_ds("khong\n").is_err());
    assert!(matches!(GhiPhu::tu_chuoi_ds("phien_ban=1\n[ghi]\nban_kinh=x\n"), Err(LoiPhu::GhiHong(_))));
}

#[test]
fn trong_so_than_gia_chay_duoc() {
    let nv = gia::ong_thu();
    let (n, da) = (nv.dinh.len(), nv.da.as_ref().unwrap());
    let bb = trong_so::da_bo_ba(da);
    assert_eq!(trong_so::bo_ba_thanh_da(&bb, n, Some(4)).so_dinh(), n);
    assert_eq!(trong_so::mu(&[0.0, 0.5], 4).len(), 8);
    let _ = trong_so::thay_cot(&bb, 1, &[1, 4], &vec![0.5; 2 * n]);
    assert_eq!(trong_so::tong_theo_dinh(&bb, &[1], n).len(), n);
    let k = trong_so::noi_xuong(&nv.khung, &["x".into()], &[1], &[Mat4::IDENTITY], &[0.1], LopXuong::Xoan).unwrap();
    assert!(k.so_xuong() >= nv.khung.so_xuong());
    let m = trong_so::mui(&nv.khung, &nv.dinh, 2);
    assert_eq!((m.nghi.len(), m.w.len(), m.r.len()), (4, n, n));
    let _ = trong_so::xuong_phu_con(&nv.khung, 1, LopXuong::Xoan);
}

#[test]
fn luat_va_loai_than_gia_chay_duoc() {
    let nv = gia::ban_tay_gia(true);
    let _ = (luat::luat_xoan_mac_dinh(&nv.khung), luat::luat_sua_mac_dinh(&nv.khung));
    let _ = (luat::luat_khop_mac_dinh(&nv.khung), luat::luat_ngon_mac_dinh(&nv.khung));
    let loai: Vec<Box<dyn XuongPhu>> = vec![Box::new(xoan::Xoan::default()), Box::new(ban_le::BanLe::default()),
                                            Box::new(khop_cau::KhopCau::default()), Box::new(ngon::Ngon::default())];
    // ca thành công: thân giả CÓ đủ xương dui/ong_chan, mỗi loại dùng luật đúng loại của mình
    let hang = gia::hang_gia();
    for x in &loai {
        let l = vec![LuatPhu { loai: x.loai().into(), tren: "dui".into(), duoi: Some("ong_chan".into()) }];
        let (moi, ghi) = x.them(&hang, &l).unwrap_or_else(|e| panic!("{}: {e:?}", x.loai()));
        assert_eq!(moi.dinh.len(), hang.dinh.len());
        let _ = x.luat_mac_dinh(&moi.khung);
        for g in &ghi {
            let mut tt = TuThe { cuc_bo: vec![Trs::DON_VI; moi.khung.so_xuong()], hinh: vec![] };
            x.tinh(g, &moi.khung, &mut tt).unwrap_or_else(|e| panic!("{}: {e:?}", x.loai()));
            assert_eq!(tt.cuc_bo.len(), moi.khung.so_xuong());
        }
    }
    // ca thiếu xương: bàn tay giả không có dui/ong_chan → KhongCoXuong, không panic (ngon còn TẠM nên bỏ qua)
    let tt0 = TuThe { cuc_bo: vec![Trs::DON_VI; nv.khung.so_xuong()], hinh: vec![] };
    for x in loai.iter().filter(|x| x.loai() != "ngon") {
        let l = vec![LuatPhu { loai: x.loai().into(), tren: "dui".into(), duoi: Some("ong_chan".into()) }];
        assert!(matches!(x.them(&nv, &l), Err(LoiPhu::KhongCoXuong(_))), "{}", x.loai());
        let mut tt = tt0.clone();
        assert!(matches!(x.tinh(&ghi_mau()[1], &nv.khung, &mut tt), Err(LoiPhu::KhongCoXuong(_))), "{}", x.loai());
    }
    assert_eq!(chuoi::mac_dinh().iter().map(|x| x.loai()).collect::<Vec<_>>(), chuoi::THU_TU);
    assert!(chuoi::tao("la").is_none());
    let phu = them_tat_ca(&nv, &chuoi::mac_dinh()).unwrap();
    assert!(phu.ghi_chu.contains_key(KHOA_GHI_CHU));
    let mut tt = tt0.clone();
    chuoi::tinh_khung(&phu, &chuoi::mac_dinh(), &mut tt).unwrap();
}

#[test]
fn ham_le_than_gia_chay_duoc() {
    let nv = gia::hang_gia();
    let n = nv.dinh.len();
    let w = vec![0.5; n];
    assert_eq!(ban_le::trong_so_vong(&w, &w, &w, 0.1, 3, false).len(), n * 5);
    let _ = ban_le::o_vong(&vec![0.0; n * 5], 3, &vec![[0.25; 4]; n], 5);
    assert_eq!(ban_le::phan_vong(3).len(), 12);
    let _ = ban_le::them_vong(&nv.khung, &nv.dinh, &BoBa::default(), 2, 3, &[2], &[3], &w, &w, 0.1, 5, 3);
    let q = Quat::from_rotation_y(0.3);
    let _ = (xoan_tinh::goc_van(q), xoan_tinh::goc_van_chuoi(&[q, q]), ban_le_tinh::luy_thua(q, 0.5));
    let _ = (ban_le_tinh::tra_bang(&xuong_phu::kieu::BangK::khong(), 1.0, 2.0), khop_cau_tinh::lac(q));
    assert_eq!(khop_cau::cay_con(&nv.khung, 2).len(), 5);
    assert_eq!(khop_cau::ten_mui("dui", 12).len(), 12);
    let _ = khop_cau::phan_chia(&nv.khung, &BoBa::default(), &[], n);
    let _ = vung_tron::duoc_noi(&GhiPhu::default());
    let _ = vung_tron::noi_tat_ca(&nv, 1.0);
    let ghi = ghi_mau();
    let mut cd = ChuyenDong::nghi(&nv.khung, 3, 30.0, "nghi");
    xoan_tinh::nuong_xoan(&ghi[0], &nv.khung, &nv.khung, &cd.clone(), &mut cd);
    ban_le_tinh::nuong_sua(&ghi[1], &nv.khung, &nv.khung, &cd.clone(), &mut cd, None, true);
}

#[test]
fn nuong_than_gia_giu_xuong_goc() {
    let goc = gia::ong_thu();
    let mut cd = ChuyenDong::nghi(&goc.khung, 2, 30.0, "thu");
    let o = cd.o(1, 2);
    cd.xoay[o] = Quat::from_rotation_x(0.7);
    let mut phu = goc.clone();
    phu.khung = trong_so::noi_xuong(&goc.khung, &[], &[], &[], &[], LopXuong::Sua).unwrap();
    let ra = nuong(&phu, &cd);
    assert_eq!((ra.so_khung, ra.so_xuong, ra.xoay.len()), (2, phu.khung.so_xuong(), 2 * phu.khung.so_xuong()));
    assert_eq!(ra.xoay[ra.o(1, 2)], cd.xoay[cd.o(1, 2)]);
}
