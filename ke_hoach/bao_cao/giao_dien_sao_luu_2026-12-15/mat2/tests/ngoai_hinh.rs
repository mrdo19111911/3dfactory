//! Màu người trong dự án: tệp cũ (chưa có `ngoai_hinh`) mở được ở mức 0,5; lưu/mở giữ màu; đổi màu, kéo mức không làm
//! bẩn tầng nào và một lần kéo = một bước hoàn tác.
mod gd_7_chung;
mod tac_gia_nut;

use gd_7_chung::Khung;
use tac_gia_nut::thu_muc;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ngoai_hinh::MucMau;
use xuong_app::lenh::ap;
use xuong_app::ung_dung::UngDungXuong;

fn khac() -> NgoaiHinh {
    let mut n = NgoaiHinh { mau_da: [0.3, 0.15, 0.1], mau_moi: Some([0.5, 0.1, 0.1]), long_mi: false, ..NgoaiHinh::default() };
    (n.muc.mat, n.muc.toc) = (0.8, 0.1);
    n
}

#[test]
fn tep_cu_mo_duoc_va_luu_mo_giu_mau() {
    let mut d = DuAn::default();
    let dao = ap(&mut d, &Lenh::DatNgoaiHinh(khac()));
    assert_eq!(d.ngoai_hinh, khac());
    let p = thu_muc("ngoai_hinh").join("a.xuong.json");
    xuong_app::tep::luu(&d, &p).unwrap();
    assert_eq!(xuong_app::tep::mo(&p).unwrap(), d);
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    // tệp thiếu một mức → mức đó 0,5
    v["ngoai_hinh"]["muc"].as_object_mut().unwrap().remove("toc").unwrap();
    std::fs::write(&p, v.to_string()).unwrap();
    assert_eq!(xuong_app::tep::mo(&p).unwrap().ngoai_hinh.muc.toc, 0.5);
    // tệp cũ không có trường này
    v.as_object_mut().unwrap().remove("ngoai_hinh").unwrap();
    std::fs::write(&p, v.to_string()).unwrap();
    let cu = xuong_app::tep::mo(&p).unwrap().ngoai_hinh;
    assert_eq!(cu, NgoaiHinh::default());
    assert_eq!((cu.muc.da, cu.muc.mat, cu.muc.may, cu.long_mi), (0.5, 0.5, 0.5, true));
    ap(&mut d, &dao);
    assert_eq!(d, DuAn::default());
}

#[test]
fn mau_hong_bi_tu_choi() {
    let mut d = DuAn::default();
    for x in [f32::NAN, -0.1, 1.5] {
        let mut n = NgoaiHinh::default();
        n.muc.da = x;
        ap(&mut d, &Lenh::DatNgoaiHinh(n));
        ap(&mut d, &Lenh::DatNgoaiHinh(NgoaiHinh { mau_mat: [x, 0.0, 0.0], ..NgoaiHinh::default() }));
        assert_eq!(d, DuAn::default(), "{x} phải bị từ chối");
    }
}

#[test]
fn doi_mau_khong_tinh_lai_tang_nao() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let tang = |u: &UngDungXuong| u.kho.iter().map(|(t, k)| (*t, k.the_he)).collect::<std::collections::BTreeMap<_, _>>();
    let (truoc, buoc) = (tang(&u), u.lich_su.so_buoc_lui());
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 0..=20 {
        u.xu_ly(&[Lenh::DatNgoaiHinh(NgoaiHinh { muc: MucMau::deu(i as f32 / 20.0), ..NgoaiHinh::default() })]);
        assert!(u.do_thi.ban().is_empty(), "không tầng nào bẩn: {:?}", u.do_thi.ban());
        k.chay(&mut u);
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    k.on_dinh(&mut u);
    assert_eq!(tang(&u), truoc, "không tầng nào tính lại");
    assert_eq!((u.du_an.ngoai_hinh.muc, u.lich_su.so_buoc_lui()), (MucMau::deu(1.0), buoc + 1));
    u.hoan_tac();
    assert_eq!(u.du_an.ngoai_hinh, NgoaiHinh::default());
}
