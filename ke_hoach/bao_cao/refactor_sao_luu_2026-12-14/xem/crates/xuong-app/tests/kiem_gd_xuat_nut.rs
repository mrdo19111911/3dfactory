//! Kiểm độc lập (đợt 9, 10): nút Cài đặt & xuất ở mức app. Bảng egui thật không cửa sổ → lệnh → `UngDungXuong` → bảng. Dữ liệu GIẢ.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use xuong_app::kieu::{CachGanDa, DuAn, Lenh, LenhXem, LoiApp};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::bo_cuc::{BangBoCuc, The};
use xuong_bang::cai_dat::BangCaiDat;
use xuong_bang::chay_thu::{bam, chay_bang, ctx_moi, dau_vao};
use xuong_bang::kieu::{DangXuat, XemCaiDat};

fn thu(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("kiem9_nut_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn tep_trong(p: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(p).map(|d| d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

fn app_xuat(nv: xuong_kieu::kieu::NhanVat, thu_muc: &Path) -> UngDungXuong {
    let mut u = app_nv(nv);
    u.thu_muc_xuat = Some(thu_muc.to_path_buf());
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    u
}

fn loi_vrm(byte: &[u8]) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(byte).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).map(|l| format!("{l:?}")).collect()
}

/// Phiên bảng thật: vẽ `BangCaiDat` theo `u.xem.cai_dat`, bấm nút theo chữ, trả lệnh phát ra.
struct Bam {
    ctx: egui::Context,
    b: BangCaiDat,
    k: usize,
}

impl Bam {
    fn moi() -> Self {
        Bam { ctx: ctx_moi(), b: BangCaiDat::default(), k: 0 }
    }
    fn khung(&mut self, xem: &XemCaiDat, sk: Vec<egui::Event>) -> Vec<Lenh> {
        self.k += 1;
        chay_bang(&self.ctx, &mut self.b, xem, dau_vao(1280.0, 800.0, sk, self.k as f64 / 60.0)).lenh
    }
    fn bam_chu(&mut self, u: &mut UngDungXuong, chu: &str) -> Vec<Lenh> {
        u.dong_bo_xem();
        let xem = u.xem.cai_dat.clone();
        self.khung(&xem, vec![]);
        self.khung(&xem, vec![]);
        let o = self.b.vi_tri.lay(chu).unwrap_or_else(|| panic!("không thấy nút {chu}")).center();
        let mut ra = Vec::new();
        for sk in bam(o).into_iter().chain([vec![]]) {
            ra.extend(self.khung(&xem, sk));
        }
        ra
    }
}

#[test]
fn bam_nut_that_dung_lenh_va_trang_thai_theo_hoan_tac_lam_lai_mo_tep() {
    let (mut u, mut k) = (UngDungXuong::moi(None), Khung::moi());
    k.on_dinh(&mut u);
    let mut b = Bam::moi();
    let buoc0 = u.lich_su.so_buoc_lui();
    // bấm giá trị đang có (LBS) → không lệnh, không bước
    assert!(b.bam_chu(&mut u, "LBS").is_empty());
    assert_eq!(u.lich_su.so_buoc_lui(), buoc0);
    // DQS → đúng 1 lệnh → 1 bước; bấm DQS lần nữa → không thêm
    let l = b.bam_chu(&mut u, "DQS");
    assert_eq!(l, [Lenh::DatCachGanDa(CachGanDa::Dqs)]);
    u.xu_ly(&l);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc0 + 1);
    assert!(b.bam_chu(&mut u, "DQS").is_empty());
    assert_eq!(u.lich_su.so_buoc_lui(), buoc0 + 1);
    // lệnh trùng (bấm khi xem chưa kịp đổi) gửi thẳng cho app: không thêm bước
    u.xu_ly(&[Lenh::DatCachGanDa(CachGanDa::Dqs), Lenh::DatCachGanDa(CachGanDa::Dqs)]);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc0 + 1, "lệnh trùng giá trị đang có vẫn tạo bước");
    // ô vải: bật → BatMoPhongVai(true); trạng thái cập nhật; bấm lần nữa → tắt
    let l = b.bam_chu(&mut u, "Mô phỏng vải");
    assert_eq!(l, [Lenh::BatMoPhongVai(true)]);
    u.xu_ly(&l);
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat, XemCaiDat { cach_gan: CachGanDa::Dqs, mo_phong_vai: true });
    assert_eq!(b.bam_chu(&mut u, "Mô phỏng vải"), [Lenh::BatMoPhongVai(false)]);
    // hoàn tác 2 lần → về mặc định; nút LBS lại là "đang có" (bấm không phát gì), DQS phát lại
    assert!(u.hoan_tac() && u.hoan_tac());
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat, XemCaiDat::default());
    assert!(b.bam_chu(&mut u, "LBS").is_empty());
    assert_eq!(b.bam_chu(&mut u, "DQS"), [Lenh::DatCachGanDa(CachGanDa::Dqs)]);
    // làm lại → DQS + vải bật; rồi mở tệp có CoR → nút CoR là "đang có", DQS phát lệnh
    assert!(u.lam_lai() && u.lam_lai());
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat, XemCaiDat { cach_gan: CachGanDa::Dqs, mo_phong_vai: true });
    let mut d = DuAn::default();
    d.cai_dat.cach_gan = CachGanDa::Cor;
    let f = thu("mo").join("cor.xuong.json");
    xuong_app::tep::luu(&d, &f).unwrap();
    u.mo(&f).unwrap();
    assert!(b.bam_chu(&mut u, "CoR").is_empty(), "sau mở tệp CoR là giá trị đang có");
    assert_eq!(b.bam_chu(&mut u, "DQS"), [Lenh::DatCachGanDa(CachGanDa::Dqs)]);
    assert!(!u.xem.cai_dat.mo_phong_vai, "mở tệp phải đặt lại ô vải theo tệp");
}

#[test]
fn nut_xuat_that_ba_lan_ba_ten_khac_khong_de_tep_cu() {
    let t = thu("ba_lan");
    let mut u = app_xuat(xuong_vrm::gia::nhan_vat_a(), &t);
    let ten = xuong_app::ung_dung_xuat::ten_goc_sach(&u.nhan_vat_hien_tai().unwrap().ten);
    std::fs::write(t.join(format!("{ten}.glb")), b"CU").unwrap();
    let mut b = Bam::moi();
    let ban0 = tap(&u);
    for lan in 0..3 {
        let l = b.bam_chu(&mut u, "Xuất GLB…");
        assert_eq!(l, [Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))], "lần {lan}");
        u.xu_ly(&l);
    }
    let ds = tep_trong(&t);
    assert_eq!(ds, [format!("{ten}.glb"), format!("{ten}_2.glb"), format!("{ten}_3.glb"), format!("{ten}_4.glb")], "{ds:?}");
    assert_eq!(std::fs::read(t.join(format!("{ten}.glb"))).unwrap(), b"CU", "tệp có sẵn bị đè");
    for i in 2..=4 {
        let nv = xuong_glb::kieu::doc_tep(&t.join(format!("{ten}_{i}.glb"))).expect("đọc lại được").nhan_vat;
        assert!(nv.dinh.len() > 10);
    }
    // VRM xen kẽ: tên .vrm bắt đầu lại từ không số
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]);
    assert!(t.join(format!("{ten}.vrm")).is_file() && tep_trong(&t).iter().all(|n| !n.ends_with(".tam")));
    // bấm xuất không phải một bước hoàn tác và không làm bẩn tầng
    assert_eq!(tap(&u), ban0, "xuất không được làm bẩn/sạch tầng nào");
}

#[test]
fn ten_nhan_vat_la_khong_pha_duong_dan() {
    let dai: String = "a".repeat(300);
    let ten_la = ["a<b>:c\"d|e?f*g/h\\i", "", "   ", "..", "../../thoat", "Người đẹp số 1", "con.nguoi", "x\u{0}y", dai.as_str(), "nul"];
    for ten in ten_la {
        let t = thu("ten_la");
        let mut nv = xuong_vrm::gia::nhan_vat_a();
        nv.ten = ten.to_string();
        let mut u = app_xuat(nv, &t);
        let t0 = std::time::Instant::now();
        let r = u.xuat_dang(DangXuat::Glb);
        let ms = t0.elapsed().as_millis();
        let ds = tep_trong(&t);
        let dong = format!("{ms} ms ten={:?}(dài {}) -> {:?} ds={:?}", ten.chars().take(20).collect::<String>(), ten.chars().count(), r.as_ref().map(|p| p.file_name().map(|n| n.to_string_lossy().chars().take(40).collect::<String>())), ds.iter().map(|d| d.chars().take(40).collect::<String>()).collect::<Vec<_>>());
        println!("[dot9_xuat_ten] {dong}");
        match r {
            Ok(p) => {
                assert_eq!(p.parent().unwrap(), t, "{dong}: đường dẫn thoát khỏi thư mục xuất");
                assert!(p.is_file() && std::fs::metadata(&p).unwrap().len() > 100, "{dong}: tệp không thật");
                assert!(ds.len() == 1 && !ds[0].ends_with(".tam"), "{dong}");
            }
            Err(_) => assert!(ds.is_empty() && u.nhat_ky.so_loi() >= 1, "{dong}: lỗi thì không tệp rác + phải có nhật ký"),
        }
        assert!(!t.parent().unwrap().join("thoat.glb").exists());
    }
}

#[test]
fn thu_muc_xuat_khong_ghi_duoc_hien_loi() {
    let t = thu("khong_ghi");
    let la_tep = t.join("la_tep.txt");
    std::fs::write(&la_tep, "x").unwrap();
    let mut u = app_xuat(xuong_vrm::gia::nhan_vat_a(), &t);
    for chan in [la_tep.join("con"), PathBuf::from(r"Q:\khong_co_o_dia\x"), t.join("a<b>|c")] {
        u.thu_muc_xuat = Some(chan.clone());
        let truoc = u.nhat_ky.so_loi();
        u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]);
        assert!(u.nhat_ky.so_loi() > truoc, "{}: không có dòng lỗi", chan.display());
        assert!(u.thong_bao_xuat.is_none());
        u.dong_bo_xem();
        assert!(!u.xem.bao_loi.loi.is_empty(), "bảng lỗi phải hiện");
    }
    assert_eq!(tep_trong(&t), ["la_tep.txt"], "không để tệp rác: {:?}", tep_trong(&t));
}

#[test]
fn xuat_vrm_xuong_phu_ok_va_thieu_ghi_chu_loi_co_kieu() {
    let nv = xuong_phu::cau_hinh::them_mac_dinh(&xuong_vrm::gia::nhan_vat_a()).unwrap();
    assert!(nv.ghi_chu.contains_key("xuong_phu"));
    let t = thu("phu");
    let mut u = app_xuat(nv.clone(), &t);
    let p = u.xuat_dang(DangXuat::Vrm).expect("VRM có xương phụ + ghi chú phải xuất được");
    let byte = std::fs::read(&p).unwrap();
    assert!(loi_vrm(&byte).is_empty(), "{:?}", loi_vrm(&byte));
    let mut thieu = nv;
    thieu.ghi_chu.remove("xuong_phu");
    let t2 = thu("phu_thieu");
    let mut u2 = app_xuat(thieu, &t2);
    match u2.xuat_dang(DangXuat::Vrm) {
        Err(LoiApp::Tep { noi_dung, .. }) => assert!(noi_dung.contains("xuong_phu"), "{noi_dung}"),
        r => panic!("phải LoiApp::Tep nêu xuong_phu, được {r:?}"),
    }
    assert!(tep_trong(&t2).is_empty() && u2.nhat_ky.so_loi() >= 1);
}

#[test]
fn tang_than_xuong_dong_loi_thi_xuat_err_neu_tang() {
    let t = thu("tang");
    for (hong, clip, tang) in [(Hong::PanicLuoi, None, "Than"), (Hong::ErrDung, None, "Xuong"), (Hong::Khong, Some("khong_co_dong_tac"), "Dong")] {
        let mut u = app_thu(hong);
        let mut k = Khung::moi();
        k.on_dinh(&mut u);
        if let Some(c) = clip {
            u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(c.into()) }]);
        } else {
            u.xu_ly(&[dat("x", 1.0)]);
        }
        let _ = cho(&mut u, &mut k);
        let dich = t.join(format!("{tang}.glb"));
        let e = u.xuat_tep(&dich).expect_err("tầng lỗi mà vẫn xuất nhân vật cũ");
        assert!(e.to_string().contains(tang), "{tang}: lỗi phải nêu tầng: {e}");
        assert!(!dich.exists());
        // qua nút: không tệp, có dòng lỗi
        let truoc = u.nhat_ky.so_loi();
        u.thu_muc_xuat = Some(t.join("nut"));
        u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
        assert!(u.nhat_ky.so_loi() > truoc && !t.join("nut").join("x.glb").exists());
    }
}

#[test]
fn cai_dat_khong_phai_doi_tuong_la_dinh_dang() {
    use serde_json::json;
    let goc = xuong_app::tep::sang_json(&DuAn::default()).unwrap();
    for xau in [json!([]), json!(["dqs"]), json!("dqs"), json!(0), json!(null), json!(false), json!([{"cach_gan": "dqs"}])] {
        let mut v: serde_json::Value = serde_json::from_str(&goc).unwrap();
        v.as_object_mut().unwrap().insert("cai_dat".into(), xau.clone());
        assert!(matches!(xuong_app::tep::tu_json(&v.to_string()), Err(LoiApp::DinhDang(_))), "cai_dat = {xau} phải DinhDang");
    }
    // đối tượng nhưng giá trị sai kiểu → lỗi (không âm thầm về mặc định)
    let mut v: serde_json::Value = serde_json::from_str(&goc).unwrap();
    v.as_object_mut().unwrap().insert("cai_dat".into(), json!({"cach_gan": 5, "mo_phong_vai": "co"}));
    let r = xuong_app::tep::tu_json(&v.to_string());
    println!("[dot9_cai_dat] đối tượng sai kiểu → {:?}", r.as_ref().map(|d| (d.cai_dat.cach_gan, d.cai_dat.mo_phong_vai)));
    // cửa sổ hẹp: bảng bố cục chung ở 360 và 480 điểm rộng — mọi nút còn nằm trong dải (không tràn ngang)
    for rong in [360.0f32, 480.0] {
        let ctx = ctx_moi();
        let xem = xuong_bang::kieu::XemBoCuc { cai_dat: XemCaiDat { cach_gan: CachGanDa::Cor, mo_phong_vai: true }, ..Default::default() };
        for the in The::TAT_CA {
        let mut b = BangBoCuc { the, ..Default::default() };
        for g in 0..3 {
            chay_bang(&ctx, &mut b, &xem, dau_vao(rong, 700.0, vec![], g as f64 / 60.0));
        }
        for chu in ["LBS", "DQS", "CoR", "Mô phỏng vải", "Xuất GLB…", "Xuất VRM…"] {
            let o = b.cai_dat.vi_tri.lay(chu).unwrap_or_else(|| panic!("thiếu {chu} ở rộng {rong}"));
            assert!(o.max.x <= rong + 0.5 && o.min.x >= -0.5, "thẻ {the:?}: {chu} tràn ngang ở cửa sổ {rong}: {o:?}");
        }
        }
    }
}

/// Lỗi đợt 9 (đã sửa, đợt 10 bỏ `ignore`): tên trùng thiết bị Windows từng treo nút Xuất ~177 s.
#[test]
fn ten_thiet_bi_windows_khong_treo_giao_dien() {
    for ten in ["AUX", "COM1", "PRN", "LPT1"] {
        let t = thu("thiet_bi");
        let mut nv = xuong_vrm::gia::nhan_vat_a();
        nv.ten = ten.to_string();
        let mut u = app_xuat(nv, &t);
        let t0 = std::time::Instant::now();
        let r = u.xuat_dang(DangXuat::Glb);
        let giay = t0.elapsed().as_secs_f32();
        println!("[dot9_thiet_bi] {ten}: {giay:.1} s -> {:?}", r.is_ok());
        assert!(giay < 5.0, "tên `{ten}` treo giao diện {giay:.1} s");
        assert!(r.is_ok() && r.unwrap().is_file(), "{ten}: nên xuất được với tên đã đổi (vd. AUX_)");
    }
}

/// Đợt 10: biến thể tên thiết bị (đuôi, chấm/cách cuối, CONIN$) bị chặn Err < 2 s; COM0/COM10 không phải thiết bị.
#[test]
fn ten_thiet_bi_bien_the_bi_chan_nhanh() {
    use xuong_app::ghep::xuat::{ghi_tep, la_ten_goc_thiet_bi};
    let t = thu("bien_the");
    for ten in ["con", "NUL.tar.glb", "COM1.glb", "LPT9 .glb", "aux..glb", "CONIN$.glb", "CONOUT$.glb", "Prn.vrm", "COM\u{b2}.glb", "AUX .glb"] {
        let t0 = std::time::Instant::now();
        let r = ghi_tep(&t.join(ten), b"x", true);
        assert!(r.is_err() && t0.elapsed().as_secs_f32() < 2.0, "{ten}: {r:?} sau {:.1} s", t0.elapsed().as_secs_f32());
    }
    for ten in ["aux.", "LPT9 ", "Con", "COM9.", "nul "] {
        assert!(la_ten_goc_thiet_bi(ten), "{ten:?} phải là thiết bị");
        assert_ne!(xuong_app::ung_dung_xuat::ten_goc_sach(ten), ten.trim_end_matches(['.', ' ']), "{ten:?}");
    }
    assert!(["COM0", "COM10", "LPT0", "AUXX", "CONSOLE", "a.aux", "xuong"].iter().all(|t| !la_ten_goc_thiet_bi(t)));
    assert!(["COM0.glb", "COM10.glb", "AUXX.glb"].iter().all(|ten| ghi_tep(&t.join(ten), b"x", true).is_ok()));
    let sach = xuong_app::ung_dung_xuat::ten_goc_sach;
    assert_eq!([sach("aux."), sach("LPT9 "), sach("CONIN$"), sach("COM0")], ["aux_", "LPT9_", "CONIN", "COM0"]);
}
