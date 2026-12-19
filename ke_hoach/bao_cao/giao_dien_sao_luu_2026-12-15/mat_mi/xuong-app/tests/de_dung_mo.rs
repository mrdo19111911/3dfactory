//! G1 — mở tệp bất kỳ: định tuyến theo đuôi, mở GLB tự xuất, đổi nguồn hai lần, tệp hỏng/bị chặn, kéo thả, hộp thoại.
use egui::DroppedFile;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::ghep::{nguon_glb::nguon_tu_glb, xuat::xuat_byte};
use xuong_app::hop_thoai::{hoi, HopTep};
use xuong_app::kieu::TangId;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::{doi_so, UngDungXuong};
use xuong_app::ung_dung_chay::app_mac_dinh;

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_de_dung_mo_{}_{ten}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// GLB tự xuất từ người giả VRM (không đụng `models/`).
fn glb_tu_xuat(thu: &Path, ten: &str) -> PathBuf {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let kq = xuat_byte("glb", &nv, &[], None).expect("xuất GLB giả");
    let p = thu.join(ten);
    std::fs::write(&p, kq.byte).unwrap();
    p
}

fn cho_nap(u: &mut UngDungXuong) {
    let het = Instant::now() + Duration::from_secs(60);
    while u.mo_nen.dang_ban() && Instant::now() < het {
        u.nhan_mo_nen();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!u.mo_nen.dang_ban(), "mở tệp quá lâu");
}

fn loi_chua(u: &UngDungXuong, chu: &str) -> bool {
    u.nhat_ky.xem().loi.iter().any(|d| d.noi_dung.contains(chu))
}

#[test]
fn khong_tham_so_van_mo_duoc_va_x_glb_van_loi() {
    let u = app_mac_dinh(Path::new(r"Z:\khong\co\antonia_e.npz"));
    assert!(loi_chua(&u, "Antonia") && loi_chua(&u, "Mở…"), "{:?}", u.nhat_ky.xem());
    assert!(u.dang_tinh() || !u.kho.is_empty() || u.tho.so_may() > 0, "app vẫn phải chạy");
    assert!(doi_so(&["x.glb".into()]).loi.is_some(), "x.glb trên dòng lệnh vẫn là đối số sai (thoát mã 2)");
}

#[test]
fn doi_nguon_hai_lan_khong_sap_the_he_tang() {
    let mut u = UngDungXuong::moi(None);
    assert!(u.cho_tinh_xong(Duration::from_secs(30)));
    let g0 = u.do_thi.the_he();
    u.doi_nguon(NguonGhep::gia());
    u.doi_nguon(NguonGhep::gia());
    assert!(u.do_thi.the_he() > g0, "thế hệ phải tăng");
    assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
    assert!(u.kho.contains_key(&TangId::Xuong));
}

#[test]
fn mo_glb_tu_xuat_duoc() {
    let thu = thu_muc("glb_ok");
    let p = glb_tu_xuat(&thu, "nguoi_thu.glb");
    assert!(nguon_tu_glb(&p, &thu).is_ok());
    let mut u = UngDungXuong::moi(None);
    let g0 = u.do_thi.the_he();
    u.mo_tep_bat_ky(&p);
    cho_nap(&mut u);
    assert!(u.do_thi.the_he() > g0);
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
    assert!(u.xem.thong_tin.tep.contains("nguoi_thu.glb"), "{}", u.xem.thong_tin.tep);
    let nv = u.nhan_vat_hien_tai().expect("có nhân vật từ GLB");
    assert!(!nv.dinh.is_empty() && !nv.tam.is_empty());
    assert!(u.xem.tao_than.thanh.is_empty(), "GLB không có thanh dáng người");
    // mở lần hai ngay sau lần một
    u.mo_tep_bat_ky(&p);
    cho_nap(&mut u);
    assert!(u.cho_tinh_xong(Duration::from_secs(60)));
}

#[test]
fn tep_hong_bi_chan_va_dui_la_deu_bao_loi_app_song() {
    let thu = thu_muc("loi");
    let mut u = UngDungXuong::moi(None);
    let hong = thu.join("hong.glb");
    std::fs::write(&hong, b"khong phai glb").unwrap();
    let npz_hong = thu.join("hong.npz");
    std::fs::write(&npz_hong, b"khong phai npz").unwrap();
    let chan = glb_tu_xuat(&thu, "huyen_thu.glb");
    let chan2 = thu.join("Japanese_School_Uniform.glb");
    std::fs::write(&chan2, b"x").unwrap();
    let la = thu.join("a.txt");
    std::fs::write(&la, b"x").unwrap();
    let g0 = u.do_thi.the_he();
    let mut so_loi = u.nhat_ky.so_loi();
    for p in [&hong, &npz_hong, &chan, &chan2, &la] {
        u.mo_tep_bat_ky(p);
        cho_nap(&mut u);
        assert!(u.nhat_ky.so_loi() > so_loi, "{p:?} phải báo lỗi");
        so_loi = u.nhat_ky.so_loi();
    }
    assert!(nguon_tu_glb(&chan, &thu).is_err());
    assert_eq!(u.do_thi.the_he(), g0, "nguồn không được đổi");
    assert!(u.cho_tinh_xong(Duration::from_secs(30)));
}

#[test]
fn mo_xuong_json_va_bam_mo_khong_hop_thoai() {
    let thu = thu_muc("json");
    let mut u = UngDungXuong::gia(0);
    let p = thu.join("du.xuong.json");
    u.luu(&p).expect("lưu dự án");
    u.mo_tep_bat_ky(&p);
    assert_eq!(u.duong_du_an.as_deref(), Some(p.as_path()));
    let n = u.nhat_ky.so_loi();
    u.bam_mo(); // hoi_duong = false → lỗi dễ hiểu, không bật hộp
    assert_eq!(u.nhat_ky.so_loi(), n + 1);
    assert!(!u.mo_nen.dang_ban());
}

#[test]
fn keo_tha_tep_vao_cua_so() {
    #[derive(Debug)]
    struct Tha(PathBuf);
    impl DroppedFile for Tha {
        fn path(&self) -> &Path {
            &self.0
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            Ok(Vec::new())
        }
    }
    let thu = thu_muc("tha");
    let p = glb_tu_xuat(&thu, "tha.glb");
    let mut u = UngDungXuong::moi(None);
    let g0 = u.do_thi.the_he();
    let ctx = egui::Context::default();
    let mut vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), 0.0);
    vao.dropped_files.push(Arc::new(Tha(p)));
    ctx.run_pass(vao, |c| u.nhan_tha_tep(c)).drop_without_applying_deltas();
    cho_nap(&mut u);
    assert!(u.do_thi.the_he() > g0);
}

#[test]
fn hop_thoai_cua_so_an_khong_bat_hop() {
    // Cửa sổ thử ẩn: không bật hộp thật. Biến này chỉ đặt trong tiến trình test này (các test khác không đọc).
    std::env::set_var("XUONG_XEM_AN_CUA_SO", "1");
    let rx = hoi(HopTep::Mo);
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(None));
    let rx = hoi(HopTep::Luu { ten_goi_y: "a".into(), duoi: "glb" });
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(None));
}
