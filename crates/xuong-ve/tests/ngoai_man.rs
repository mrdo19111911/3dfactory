//! XEM-2.1: vẽ ngoài màn hình `ve_ngoai` (không cửa sổ). Không lấy được card đồ hoạ → in "BỎ QUA" và qua.
//! Ảnh thử ghi vào `xuong/kiem/anh_moi/xem_2_1/`.

use std::path::PathBuf;
use std::time::Instant;

use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::{BoVe, MayQuay};
use xuong_ve::ngoai_man::{gpu_chung, thong_ke_ve_ngoai, ve_ngoai, NgoaiMan, SO_KHO_VE_NGOAI_TOI_DA};

/// Các test đếm kho của `ve_ngoai` chung chạy lần lượt (test khác cùng tệp cũng gọi `ve_ngoai`).
static KHOA: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn khoa() -> std::sync::MutexGuard<'static, ()> {
    KHOA.lock().unwrap_or_else(|e| e.into_inner())
}

fn lech(a: &xuong_ve::kieu::AnhRgba8, b: &xuong_ve::kieu::AnhRgba8) -> u64 {
    xuong_anh::so::so_anh(a, b, 0).unwrap().so_diem_lech
}

fn thu_muc_ra() -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_2_1");
    std::fs::create_dir_all(&d).expect("tạo thư mục ảnh thử");
    d
}

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

#[test]
fn hai_lan_ve_canh_gia_trung_tung_byte() {
    if !co_gpu() {
        return;
    }
    let _k = khoa();
    let may = MayQuay::default();
    let t0 = Instant::now();
    let a = ve_ngoai(&mut UngDungGia::moi(), 640, 400, &may, 1.0 / 60.0).unwrap();
    let ms_dau = t0.elapsed().as_secs_f64() * 1e3;
    let t1 = Instant::now();
    let b = ve_ngoai(&mut UngDungGia::moi(), 640, 400, &may, 1.0 / 60.0).unwrap();
    let ms_sau = t1.elapsed().as_secs_f64() * 1e3;
    println!("ve_ngoai 640×400: lần đầu {ms_dau:.1} ms (có thể gồm mở thiết bị, dịch ống dẫn), lần sau {ms_sau:.1} ms");
    assert_eq!((a.rong, a.cao, a.dl.len(), a.srgb), (640, 400, 640 * 400 * 4, true));
    let so = xuong_anh::so::so_anh(&a, &b, 0).unwrap();
    println!("lệch giữa 2 lần: {:.4} % điểm, lệch kênh lớn nhất {}", so.ti_le_lech * 100.0, so.lech_lon_nhat);
    assert_eq!(so.so_diem_lech, 0, "hai lần vẽ phải trùng từng byte");
    // nền dải màu: phải có cảnh chứ không chỉ nền trơn
    let khac = a.dl.chunks_exact(4).filter(|p| p[..3] != a.dl[..3]).count();
    assert!(khac > 640 * 400 / 10, "cảnh phải chiếm chỗ: {khac} điểm");
    std::fs::write(thu_muc_ra().join("ngoai_640x400.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0, "không được có lỗi wgpu");
}

#[test]
fn nhieu_khung_cung_ung_dung_giu_kho_luoi() {
    if !co_gpu() {
        return;
    }
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut u = UngDungGia::moi();
    let may = MayQuay::default();
    let dau = nm.ve(&mut u, 320, 200, &may, 1.0 / 60.0).unwrap();
    let mut cuoi = dau.clone();
    for _ in 0..9 {
        cuoi = nm.ve(&mut u, 320, 200, &may, 1.0 / 60.0).unwrap();
    }
    assert_eq!(nm.kho().so_luoi(), 5, "khung sau không tải lại lưới");
    assert_eq!(u.so_khung, 10);
    // ống nhấp nhô đã chạy 9/60 s → ảnh đổi
    assert!(xuong_anh::so::so_anh(&dau, &cuoi, 2).unwrap().so_diem_lech > 0, "ống phải nhấp nhô");
    // đổi cỡ giữa chừng vẫn vẽ được; cỡ sai → Err, không panic
    assert_eq!(nm.ve(&mut u, 100, 300, &may, 0.0).unwrap().dl.len(), 100 * 300 * 4);
    assert!(nm.ve(&mut u, 0, 10, &may, 0.0).is_err());
    assert!(nm.ve(&mut u, 100_000, 10, &may, 0.0).is_err());
    // ứng dụng khác → kho lưới làm mới (chỉ còn 5 lưới của ứng dụng mới)
    let mut u2 = UngDungGia::moi();
    nm.ve(&mut u2, 64, 64, &may, 0.0).unwrap();
    assert_eq!(nm.kho().so_luoi(), 5);
    // máy quay sống qua khung (như cửa sổ): khung đầu vừa khung và GIỮ cho các khung sau;
    // khung đầu trùng `ve_ngoai` (lệnh vừa khung chỉ áp cho khung đó)
    let mut cam = MayQuay::default();
    let mut u3 = UngDungGia::moi();
    let k1 = nm.ve_tu_dong(&mut u3, 160, 100, &mut cam, 1.0 / 60.0).unwrap();
    assert_ne!(cam, MayQuay::default(), "máy quay của người gọi phải được vừa khung");
    let k1_ngoai = nm.ve(&mut UngDungGia::moi(), 160, 100, &may, 1.0 / 60.0).unwrap();
    assert_eq!(xuong_anh::so::so_anh(&k1, &k1_ngoai, 0).unwrap().so_diem_lech, 0);
    let cam_k1 = cam.clone();
    // ứng dụng tạm vừa vẽ chen vào cùng `NgoaiMan` đã làm kho tự dọn lưới của u3 → u3 nhận Err RÕ RÀNG (không vẽ
    // ảnh trống im lặng), máy quay không đổi; muốn giữ thì dùng NgoaiMan riêng hoặc tu_don(false)
    let e = nm.ve_tu_dong(&mut u3, 160, 100, &mut cam, 1.0 / 60.0).unwrap_err();
    assert!(e.contains("TỰ DỌN"), "{e}");
    assert_eq!(cam, cam_k1, "khung sau không đặt lại máy quay");
    let mut nm3 = NgoaiMan::moi(gpu_chung().unwrap());
    let mut cam3 = MayQuay::default();
    let mut u4 = UngDungGia::moi();
    nm3.ve_tu_dong(&mut u4, 160, 100, &mut cam3, 1.0 / 60.0).unwrap();
    let cam_4 = cam3.clone();
    nm3.ve_tu_dong(&mut u4, 160, 100, &mut cam3, 1.0 / 60.0).unwrap();
    assert_eq!(cam3, cam_4, "khung sau không đặt lại máy quay");
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0, "không được có lỗi wgpu");
}

#[test]
fn kho_anh_qua_bove_va_ve_ngoai_cung_luong() {
    if !co_gpu() {
        return;
    }
    // ảnh hỏng → id 0, không panic; ảnh tốt → id > 0, kho đếm đúng
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut u = UngDungGia::moi();
    nm.ve(&mut u, 32, 32, &MayQuay::default(), 0.0).unwrap();
    let mut kho = xuong_ve::kho_luoi::KhoLuoi::moi(&gpu_chung().unwrap().may, &gpu_chung().unwrap().hang);
    let hong = xuong_ve::kieu::AnhRgba8 { rong: 4, cao: 4, dl: vec![0; 3], srgb: true };
    assert_eq!(kho.tai_anh(&hong), 0);
    let id = kho.tai_anh(&xuong_ve::gia::anh_gia(64, 32));
    assert!(id > 0);
    let a = kho.anh().lay(id).unwrap();
    assert_eq!((a.rong, a.cao, a.so_muc, a.srgb), (64, 32, 7, true));
    kho.bo_anh(id);
    assert_eq!(kho.anh().so_anh(), 0);
}

/// Trung vị (ms) của `n` lần chạy `f`.
fn trung_vi_ms(n: usize, mut f: impl FnMut()) -> f64 {
    let mut v: Vec<f64> = (0..n)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    v.sort_by(f64::total_cmp);
    v[n / 2]
}

/// Đo thời gian một lần `ve_ngoai` 640×400 (in ra; không đặt ngưỡng — số đo phụ thuộc máy).
#[test]
fn toc_do_ve_ngoai() {
    if !co_gpu() {
        return;
    }
    let _k = khoa();
    let may = MayQuay::default();
    let mut u = UngDungGia::moi();
    ve_ngoai(&mut u, 640, 400, &may, 0.0).unwrap();
    let song_lau = trung_vi_ms(30, || drop(ve_ngoai(&mut u, 640, 400, &may, 0.0).unwrap()));
    let tam = trung_vi_ms(30, || drop(ve_ngoai(&mut UngDungGia::moi(), 640, 400, &may, 0.0).unwrap()));
    println!("[toc_do] ve_ngoai 640×400 trung vị 30 lần: cùng ứng dụng {song_lau:.2} ms; ứng dụng tạm mỗi lần {tam:.2} ms");
}

/// Hai ứng dụng sống lâu gọi `ve_ngoai` xen kẽ (A, B, A, B, A, B): mỗi ứng dụng giữ kho riêng, không mất lưới.
/// (Khung đầu của cảnh giả đòi vừa khung nên so từ khung 2; khung 2 so với bộ vẽ riêng chạy đúng 2 khung.)
#[test]
fn hai_ung_dung_xen_ke_giu_kho_rieng() {
    if !co_gpu() {
        return;
    }
    let _k = khoa();
    let m = MayQuay::default();
    let (mut a, mut b) = (UngDungGia::moi(), UngDungGia::moi());
    let mut anh = vec![];
    for _ in 0..3 {
        anh.push((ve_ngoai(&mut a, 96, 64, &m, 0.0).unwrap(), ve_ngoai(&mut b, 96, 64, &m, 0.0).unwrap()));
    }
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut r = UngDungGia::moi();
    nm.ve(&mut r, 96, 64, &m, 0.0).unwrap();
    let tc = nm.ve(&mut r, 96, 64, &m, 0.0).unwrap();
    let ((a2, b2), (a3, b3)) = (&anh[1], &anh[2]);
    let l = [lech(a2, &tc), lech(b2, &tc), lech(a2, a3), lech(b2, b3)];
    println!("[xen_ke] lệch (A2, B2 so tham chiếu; A2-A3; B2-B3) = {l:?}");
    assert_eq!(l, [0; 4], "ứng dụng mất lưới khi ứng dụng khác vẽ xen");
}

/// 20 ứng dụng tạm liên tiếp: kho không tích lưới; nhiều hơn `SO_KHO_VE_NGOAI_TOI_DA` ứng dụng sống lâu:
/// số kho bị chặn, ứng dụng bị bỏ kho nhận Err (không ảnh sai im lặng), ứng dụng còn kho vẽ đúng.
#[test]
fn ung_dung_tam_khong_ro_va_kho_bi_chan() {
    if !co_gpu() {
        return;
    }
    let _k = khoa();
    let m = MayQuay::default();
    let (_, l0, _) = thong_ke_ve_ngoai();
    for _ in 0..20 {
        ve_ngoai(&mut UngDungGia::moi(), 32, 32, &m, 0.0).unwrap();
    }
    let (k1, l1, _) = thong_ke_ve_ngoai();
    println!("[ro] sau 20 ứng dụng tạm: {k1} kho, {l1} lưới (trước {l0})");
    assert!(k1 <= SO_KHO_VE_NGOAI_TOI_DA && l1 <= l0 + 5, "kho phình: {k1} kho, {l1} lưới (trước {l0})");
    let mut ds: Vec<Box<UngDungGia>> = (0..SO_KHO_VE_NGOAI_TOI_DA + 2).map(|_| Box::new(UngDungGia::moi())).collect();
    for u in ds.iter_mut() {
        ve_ngoai(&mut **u, 32, 32, &m, 0.0).unwrap();
    }
    let (k2, l2, _) = thong_ke_ve_ngoai();
    assert!(k2 <= SO_KHO_VE_NGOAI_TOI_DA && l2 <= SO_KHO_VE_NGOAI_TOI_DA * 5, "{k2} kho, {l2} lưới");
    let cuoi = ds.len() - 1;
    let a2 = ve_ngoai(&mut *ds[cuoi], 32, 32, &m, 0.0).unwrap();
    assert_eq!(lech(&a2, &ve_ngoai(&mut *ds[cuoi], 32, 32, &m, 0.0).unwrap()), 0);
    assert!(a2.dl.chunks_exact(4).any(|p| p != &a2.dl[..4]), "ảnh trống");
    let e = ve_ngoai(&mut *ds[0], 32, 32, &m, 0.0).expect_err("ứng dụng bị bỏ kho phải nhận Err");
    println!("[bo_kho] {e}");
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0);
}
