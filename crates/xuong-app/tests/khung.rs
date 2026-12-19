//! Test khung GD-1.0: `DuAn` so bằng, `tang_gia` đếm đúng, mọi module giả gọi được không panic.
//! Mỗi mục sau (GD-1.1, 2.1…) viết test riêng ở `tests/<module>.rs` (không sửa file này).
use std::path::Path;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::{canh, chon, gia, ghep, lenh, lich_su, loi, nang_cap, nap_lai, tang, tep, tho, thu_vien};
use xuong_app::{tre, tu_luu, ung_dung};

#[test]
fn du_an_mac_dinh_so_bang() {
    let a = DuAn::default();
    assert_eq!(a, DuAn::default());
    assert_eq!(a, a.clone());
    assert_eq!(a.phien_ban, PHIEN_BAN_DU_AN);
    let mut b = DuAn::moi();
    b.xoay_tay.insert("head".into(), Quat::from_rotation_y(0.3));
    assert_ne!(a, b);
    // serde có sẵn (GD-4.1 dùng): JSON khứ hồi giữ nguyên
    let s = serde_json::to_string(&b).unwrap();
    assert_eq!(serde_json::from_str::<DuAn>(&s).unwrap(), b);
    let _ = DuAn::moi().tom_tat(&DuAnTomTat::default());
}

#[test]
fn tang_gia_dem_dung() {
    let mut t = gia::tang_gia(1);
    let dem = t.dem.clone();
    let da = DuAn::default();
    for _ in 0..5 {
        let kq = t.tinh(&da, &[]).unwrap();
        assert_eq!(kq.luoi.len(), 1);
        assert_eq!(kq.luoi[0].vi_tri.len(), kq.luoi[0].phap.len());
    }
    assert_eq!(dem.load(std::sync::atomic::Ordering::SeqCst), 5);
    assert_eq!(t.so_lan(), 5);
    assert_eq!(gia::bo_tang_gia(0).len(), TangId::TAT_CA.len());
    // công tắc panic
    t.dat_panic(true);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| t.tinh(&da, &[])));
    assert!(r.is_err());
    assert_eq!(t.so_lan(), 6);
}

#[test]
fn module_gia_goi_duoc() {
    let mut da = DuAn::default();
    let l = Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: Some(0.0), moi: Some(0.5) };
    let _ = lenh::ap(&mut da, &l);
    assert!(lenh::sua_du_an(&l) && !lenh::sua_du_an(&Lenh::BatDauKeo));
    let mut ls = lich_su::LichSu::moi();
    ls.thuc_hien(&mut da, &l);
    let _ = (ls.hoan_tac(&mut da), ls.lam_lai(&mut da), ls.so_buoc_lui(), ls.so_buoc_toi(), ls.dang_keo());
    let mut dt = tang::DoThiTang::moi();
    assert_eq!(dt.ban(), TangId::TAT_CA.to_vec());
    dt.xong(TangId::Than);
    dt.danh_dau(&l);
    dt.danh_dau_tang(TangId::Mat);
    let _ = tang::truoc(TangId::Da);
    let mut th = tho::Tho::moi(vec![Box::new(gia::tang_gia(0))]);
    assert_eq!(th.gui(da.clone(), vec![TangId::Than]), 1);
    let _ = (th.nhan(), th.the_he(), th.so_may());
    for mut m in ghep::tat_ca() {
        let _ = (m.tang(), m.tinh(&da, &[]));
    }
    let dl = canh::DuLieuCanh::default();
    let _ = dl.canh();
    let _ = canh::lenh_cam(GocNhin::Ben);
    let _ = (chon::KeoGizmo::default(), nap_lai::NapLai::moi("khong_co.glb".into()).doi());
    // GD-4.1 đã làm thật: ghi vào thư mục tạm hệ thống, dọn tệp do chính test tạo.
    let p = std::env::temp_dir().join(format!("xuong_app_khung_{}.xuong.json", std::process::id()));
    assert_eq!(tep::luu(&da, &p), Ok(()));
    assert_eq!(tep::mo(&p), Ok(da.clone()));
    let _ = std::fs::remove_file(&p);
    let _ = (tep::sang_json(&da), tep::tu_json("{}"), nang_cap::nang_cap(serde_json::json!({})));
    let mut tl = tu_luu::TuLuu::moi("khong_ghi".into(), Duration::from_secs(60));
    assert_eq!(tl.buoc(Instant::now(), &da), Ok(None));
    let _ = tu_luu::TuLuu::thu_muc_mac_dinh();
    let (mau, _) = thu_vien::quet(Path::new("khong_co"));
    let _ = thu_vien::xem(&mau, &da);
    let r: Result<u32, LoiApp> = loi::chay_an_toan(TangId::Da, || Ok(1));
    assert_eq!(r, Ok(1));
    let mut nk = loi::NhatKy::moi(None);
    nk.ghi(&LoiApp::Huy);
    let _ = (nk.so_loi(), nk.xem());
    nk.xoa();
    let mut d = tre::DoTre::moi();
    d.bat_dau(1, Instant::now());
    d.hien(1, Instant::now());
    let _ = (d.so_mau(), d.p95_ms());
    let mut u = ung_dung::UngDungXuong::moi(None);
    u.xu_ly(&[l]);
    // `ung_dung::chay` đã thật (mở cửa sổ) → test không gọi; chỉ kiểm phần đọc đối số.
    assert_eq!(ung_dung::doi_so(&["--gia".into()]).gia, true);
    assert!(LoiApp::ChuaCo("GD-4.1").to_string().contains("chưa có"));
}

#[test]
fn ung_dung_giao_dien_khong_cua_so() {
    use xuong_ve::kieu::UngDung;
    let mut u = ung_dung::UngDungXuong::moi(None);
    u.xem = xuong_bang::gia::bo_cuc();
    let ctx = egui::Context::default();
    let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), 0.0);
    ctx.run_pass(vao, |ctx| u.giao_dien(ctx)).drop_without_applying_deltas();
    assert_eq!(u.tieu_de(), "3Dfactory");
}
