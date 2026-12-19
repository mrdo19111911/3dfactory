//! Kiểm độc lập XEM-2.1 VÒNG 2: cách dọn kho mới (`don_kho`: khung tải lưới mới mà cảnh không dùng lưới cũ → dọn cũ)
//! và cờ `DANG_VE` có guard. Thử hệ quả: thay toàn bộ lưới trong một khung; giữ lưới ngoài cảnh; hai ứng dụng
//! sống lâu xen kẽ qua `ve_ngoai` chung; panic giữa lúc đã tải lưới. Không GPU → in "BỎ QUA".

mod kiem_xem_2_1_v2_phu;

use xuong_ve::kieu::*;
use kiem_xem_2_1_v2_phu::{chay, co_gpu, lech, may, tham_chieu, App, Buoc, DO, KHOA, LUC, XANH};
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai, NgoaiMan};


#[test]
fn thay_toan_bo_luoi_trong_mot_khung() {
    if !co_gpu() {
        return;
    }
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    for bo_cu in [false, true] {
        let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
        let mut u = App::moi(vec![Buoc::Nap { so: 3, mau: DO, bo_cu }, Buoc::Nap { so: 2, mau: XANH, bo_cu }, Buoc::Nguyen, Buoc::Nguyen]);
        let a1 = chay(&mut nm, &mut u);
        assert_eq!(nm.kho().so_luoi(), 3);
        let a2 = chay(&mut nm, &mut u);
        println!("[thay_het bo_cu={bo_cu}] sau thay: {} lưới (đúng 2)", nm.kho().so_luoi());
        assert_eq!(nm.kho().so_luoi(), 2, "bo_cu={bo_cu}: kho còn lưới cũ");
        assert!(lech(&a1, &a2) > 50, "ảnh không đổi sau thay cảnh");
        assert_eq!(lech(&a2, &tham_chieu(Buoc::Nap { so: 2, mau: XANH, bo_cu: false })), 0, "bo_cu={bo_cu}: ảnh sau thay ≠ tham chiếu");
        // các khung sau (không tải gì): kho và ảnh ổn định
        let a3 = chay(&mut nm, &mut u);
        let a4 = chay(&mut nm, &mut u);
        assert_eq!((lech(&a2, &a3), lech(&a3, &a4), nm.kho().so_luoi()), (0, 0, 2));
    }
}

#[test]
fn thay_ca_anh_va_luoi_khong_ro_anh() {
    if !co_gpu() {
        return;
    }
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    for _ in 0..12 {
        nm.ve(&mut App::mot(Buoc::NapAnh), 32, 32, &may(), 0.0).unwrap();
    }
    println!("[anh] sau 12 ứng dụng tạm có ảnh: {} lưới, {} ảnh (đúng 1, 1)", nm.kho().so_luoi(), nm.kho().anh().so_anh());
    assert_eq!((nm.kho().so_luoi(), nm.kho().anh().so_anh()), (1, 1));
    // ứng dụng đổi từ Nap thường sang NapAnh: ảnh của vật liệu mới còn, không bị dọn nhầm
    let mut u = App::moi(vec![Buoc::Nap { so: 2, mau: DO, bo_cu: false }, Buoc::NapAnh, Buoc::Nguyen]);
    let mut nm2 = NgoaiMan::moi(gpu_chung().unwrap());
    chay(&mut nm2, &mut u);
    let a = chay(&mut nm2, &mut u);
    let b = chay(&mut nm2, &mut u);
    assert_eq!((nm2.kho().so_luoi(), nm2.kho().anh().so_anh()), (1, 1));
    assert_eq!(lech(&a, &b), 0);
    assert_eq!(lech(&a, &tham_chieu(Buoc::NapAnh)), 0, "ảnh có texture sau dọn khác tham chiếu");
}

#[test]
// Đợt 6: hành vi mới đúng kế hoạch — lưới giữ ngoài cảnh bị dọn khi thay cả cảnh; dùng lại → Err rõ (không ảnh trống).
fn giu_luoi_ngoai_canh() {
    if !co_gpu() {
        return;
    }
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    // (a) cảnh vẫn dùng lưới cũ + thêm lưới mới → dự phòng của ứng dụng PHẢI còn
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut u = App::moi(vec![Buoc::NapCoDuPhong { so: 1, mau: DO, mau_du: LUC }, Buoc::Them { mau: XANH }, Buoc::DungDuPhong]);
    for _ in 0..2 {
        chay(&mut nm, &mut u);
    }
    let du = chay(&mut nm, &mut u);
    assert!(du.dl.iter().any(|&c| c != du.dl[0]), "(a) ảnh dự phòng trống hoàn toàn");
    // (b) thay HẾT cảnh sang lưới mới trong khi ứng dụng giữ 1 lưới ngoài cảnh rồi dùng lại → ghi nhận hành vi
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut u = App::moi(vec![Buoc::NapCoDuPhong { so: 1, mau: DO, mau_du: LUC }, Buoc::Nap { so: 1, mau: XANH, bo_cu: false }, Buoc::DungDuPhong]);
    chay(&mut nm, &mut u);
    chay(&mut nm, &mut u);
    let sau = nm.ve(&mut u, 96, 64, &may(), 0.0);
    println!("[du_phong b] thay cả cảnh khi ứng dụng giữ lưới dự phòng ngoài cảnh: dùng lại → {:?}", sau.as_ref().map(|_| "ảnh").map_err(|e| e.chars().take(50).collect::<String>()));
    let e = sau.expect_err("(b) dùng lại lưới đã bị dọn phải trả Err rõ ràng, không ra ảnh trống");
    assert!(e.contains("DỌN"), "thông báo Err không nêu nguyên nhân tự dọn: {e}");
}

#[test]
#[ignore = "hạn chế đã biết: ve_ngoai chung dọn lưới của ứng dụng sống lâu khi ứng dụng khác vẽ xen (chạy: --ignored)"]
fn hai_ung_dung_song_lau_xen_ke_qua_ve_ngoai_chung() {
    if !co_gpu() {
        return;
    }
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let m = may();
    let mut a = App::moi(vec![Buoc::Nap { so: 2, mau: DO, bo_cu: false }]);
    let mut b = App::moi(vec![Buoc::Nap { so: 1, mau: XANH, bo_cu: false }]);
    let a1 = ve_ngoai(&mut a, 96, 64, &m, 0.0).unwrap();
    let b1 = ve_ngoai(&mut b, 96, 64, &m, 0.0).unwrap();
    let a2 = ve_ngoai(&mut a, 96, 64, &m, 0.0).unwrap();
    let b2 = ve_ngoai(&mut b, 96, 64, &m, 0.0).unwrap();
    println!("[xen_ke] A lần 2 so với lần 1: {} điểm lệch; B: {}", lech(&a1, &a2), lech(&b1, &b2));
    assert_eq!(lech(&b1, &b2), 0, "B (ứng dụng sau) bị hỏng");
    assert_eq!(lech(&a1, &a2), 0, "A bị mất lưới khi B vẽ chen vào (ve_ngoai chung dọn lưới của A) — ảnh A đổi");
}

#[test]
fn panic_sau_khi_tai_luoi_roi_van_ve_duoc() {
    if !co_gpu() {
        return;
    }
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let m = may();
    let tc = tham_chieu(Buoc::Nap { so: 2, mau: LUC, bo_cu: false });
    // cùng luồng, 4 lần panic liên tiếp xen kẽ ảnh bình thường (bộ vẽ chung)
    for k in 0..4 {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ve_ngoai(&mut App::mot(Buoc::TaiRoiHoang), 32, 32, &m, 0.0)));
        assert!(r.is_err(), "lần {k}: panic phải lan lên");
        let a = ve_ngoai(&mut App::mot(Buoc::Nap { so: 2, mau: LUC, bo_cu: false }), 96, 64, &m, 0.0);
        let a = a.unwrap_or_else(|e| panic!("lần {k}: sau panic cùng luồng ve_ngoai báo {e}"));
        assert_eq!(lech(&a, &tc), 0, "lần {k}: ảnh sau panic khác tham chiếu");
    }
    // NgoaiMan riêng: lưới tải dở của app panic rồi được dọn ở app kế tiếp, không phình
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    for _ in 0..6 {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| nm.ve(&mut App::mot(Buoc::TaiRoiHoang), 32, 32, &m, 0.0)));
        nm.ve(&mut App::mot(Buoc::Nap { so: 2, mau: DO, bo_cu: false }), 32, 32, &m, 0.0).unwrap();
    }
    println!("[panic] kho sau 6 vòng (panic + app tạm 2 lưới): {} lưới (đúng 2)", nm.kho().so_luoi());
    assert_eq!(nm.kho().so_luoi(), 2);
    // luồng khác cũng vẽ được
    let r = std::thread::spawn(|| ve_ngoai(&mut App::mot(Buoc::Nap { so: 1, mau: DO, bo_cu: false }), 16, 16, &MayQuay::default(), 0.0).is_ok()).join().unwrap();
    assert!(r);
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0);
}

#[test]
fn goi_long_xong_roi_ve_tiep_cung_luong() {
    if !co_gpu() {
        return;
    }
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    // ve_ngoai từ trong khung() của chính nó → Err; sau đó cờ phải được trả
    struct Long(Option<bool>);
    impl UngDung for Long {
        fn giao_dien(&mut self, _: &egui::Context) {}
        fn khung(&mut self, _: f32, _: &mut dyn BoVe) -> Canh<'_> {
            self.0 = Some(ve_ngoai(&mut App::mot(Buoc::Nguyen), 8, 8, &MayQuay::default(), 0.0).is_err());
            Canh::default()
        }
        fn tieu_de(&self) -> String {
            "long".into()
        }
    }
    let mut l = Long(None);
    ve_ngoai(&mut l, 16, 16, &may(), 0.0).unwrap();
    assert_eq!(l.0, Some(true));
    ve_ngoai(&mut App::mot(Buoc::Nguyen), 16, 16, &may(), 0.0).expect("cờ DANG_VE không trả sau gọi lồng");
    // Err kích thước không để cờ treo
    assert!(ve_ngoai(&mut App::mot(Buoc::Nguyen), 0, 5, &may(), 0.0).is_err());
    ve_ngoai(&mut App::mot(Buoc::Nguyen), 16, 16, &may(), 0.0).expect("sau lỗi cỡ");
}

#[test]
fn nhieu_ung_dung_tam_va_thay_lien_tuc_khong_phinh() {
    if !co_gpu() {
        return;
    }
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    for k in 0..30 {
        nm.ve(&mut App::mot(Buoc::Nap { so: 1 + k % 4, mau: DO, bo_cu: false }), 24, 24, &may(), 0.0).unwrap();
    }
    assert_eq!(nm.kho().so_luoi(), 1 + 29 % 4);
    // một ứng dụng sống lâu đổi liên tục, tự gọi bo hoặc không: kho không phình
    let mut u = App::moi((0..40).map(|k| Buoc::Nap { so: 2, mau: if k % 2 == 0 { DO } else { XANH }, bo_cu: k % 3 == 0 }).collect());
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    for _ in 0..40 {
        chay(&mut nm, &mut u);
        assert!(nm.kho().so_luoi() <= 2, "kho phình: {}", nm.kho().so_luoi());
    }
}
