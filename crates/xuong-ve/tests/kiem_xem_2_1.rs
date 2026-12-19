//! Kiểm độc lập XEM-2.1 (`ve_ngoai`). Ca biên, ca xấu, gọi lồng, đa luồng, panic giữa chừng, rò kho lưới.
//! Không GPU → in "BỎ QUA" và qua (như test tác giả). Ảnh thử: kiem/anh_moi/kiem_dot2/.

use std::time::{Duration, Instant};

use xuong_anh::so::so_anh;
use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai, NgoaiMan};

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

fn lech(a: &AnhRgba8, b: &AnhRgba8) -> u64 {
    so_anh(a, b, 0).unwrap().so_diem_lech
}

fn cam(huong: f32, nghieng: f32) -> MayQuay {
    let mut m = MayQuay::default();
    m.huong = huong;
    m.nghieng = nghieng;
    m
}

/// Ứng dụng gọi `ve_ngoai` ngay trong `khung` (gọi lồng).
struct Long(Option<Result<AnhRgba8, String>>);
impl UngDung for Long {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn khung(&mut self, _: f32, _: &mut dyn BoVe) -> Canh<'_> {
        self.0 = Some(ve_ngoai(&mut UngDungGia::moi(), 16, 16, &MayQuay::default(), 0.0));
        Canh::default()
    }
    fn tieu_de(&self) -> String {
        "long".into()
    }
}

/// Ứng dụng panic trong `khung`.
struct Hoang;
impl UngDung for Hoang {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn khung(&mut self, _: f32, _: &mut dyn BoVe) -> Canh<'_> {
        panic!("hoảng cố ý (kiem_xem_2_1)");
    }
    fn tieu_de(&self) -> String {
        "hoang".into()
    }
}

/// Ứng dụng rỗng: không vật, không đèn, hộp bao suy biến hoặc NaN.
struct Rong(Vec3, Vec3);
impl UngDung for Rong {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn khung(&mut self, _: f32, _: &mut dyn BoVe) -> Canh<'_> {
        Canh { hop: (self.0, self.1), ..Canh::default() }
    }
    fn tieu_de(&self) -> String {
        "rong".into()
    }
}

#[test]
fn lap_nhieu_lan_nhieu_co_lech_0() {
    if !co_gpu() {
        return;
    }
    let m = cam(0.7, 0.2);
    let tham_chieu = ve_ngoai(&mut UngDungGia::moi(), 333, 211, &m, 1.0 / 60.0).unwrap();
    assert_eq!((tham_chieu.rong, tham_chieu.cao, tham_chieu.dl.len()), (333, 211, 333 * 211 * 4));
    assert!(tham_chieu.dl.chunks_exact(4).all(|p| p[3] == 255));
    // xen kẽ cỡ khác (đổi ảnh đích) rồi quay lại cỡ cũ: vẫn trùng từng byte
    for (r, c) in [(1, 1), (7, 5), (1, 300), (300, 1), (64, 64)] {
        let a = ve_ngoai(&mut UngDungGia::moi(), r, c, &m, 1.0 / 60.0).unwrap();
        assert_eq!((a.rong, a.cao), (r, c));
        let lai = ve_ngoai(&mut UngDungGia::moi(), 333, 211, &m, 1.0 / 60.0).unwrap();
        assert_eq!(lech(&tham_chieu, &lai), 0, "sau cỡ {r}x{c} ảnh đổi");
    }
    // 20 lần liền
    for k in 0..20 {
        let lai = ve_ngoai(&mut UngDungGia::moi(), 333, 211, &m, 1.0 / 60.0).unwrap();
        assert_eq!(lech(&tham_chieu, &lai), 0, "lần {k}");
    }
    // máy quay KHÁC phải cho ảnh KHÁC (không trả ảnh cũ trong bộ nhớ đệm)
    let khac = ve_ngoai(&mut UngDungGia::moi(), 333, 211, &cam(2.0, 0.0), 1.0 / 60.0).unwrap();
    assert!(lech(&tham_chieu, &khac) > 100);
    // dt khác → ống nhấp nhô khác
    let dt2 = ve_ngoai(&mut UngDungGia::moi(), 333, 211, &m, 0.4).unwrap();
    assert!(lech(&tham_chieu, &dt2) > 0);
    // may của người gọi không bị đổi
    let mut m2 = cam(0.7, 0.2);
    let ban = m2.clone();
    ve_ngoai(&mut UngDungGia::moi(), 100, 100, &m2, 0.0).unwrap();
    assert_eq!(m2, ban);
    m2.huong = 0.0;
    let _ = ve_ngoai(&mut UngDungGia::moi(), 100, 100, &m2, 0.0).unwrap();
    // ghi ảnh xem bằng mắt
    let _ = std::fs::create_dir_all("../../kiem/anh_moi/kiem_dot2");
    std::fs::write("../../kiem/anh_moi/kiem_dot2/xem_2_1_333x211.png", xuong_anh::png::ghi_png(&tham_chieu).unwrap()).unwrap();
}

#[test]
fn co_bien_va_dau_vao_xau() {
    if !co_gpu() {
        return;
    }
    let m = MayQuay::default();
    for (r, c) in [(0, 0), (0, 5), (5, 0), (u32::MAX, 5), (5, u32::MAX), (1 << 20, 1 << 20)] {
        assert!(ve_ngoai(&mut UngDungGia::moi(), r, c, &m, 0.0).is_err(), "cỡ {r}x{c} phải Err");
    }
    // NaN/vô cực: không panic (Ok hay Err đều chấp nhận), sau đó vẫn vẽ bình thường
    for dt in [f32::NAN, f32::INFINITY, -1.0, 1e30] {
        let kq = std::panic::catch_unwind(|| ve_ngoai(&mut UngDungGia::moi(), 32, 32, &MayQuay::default(), dt));
        assert!(kq.is_ok(), "dt {dt} làm panic");
    }
    let mut xau = MayQuay::default();
    xau.khoang_cach = f32::NAN;
    xau.huong = f32::INFINITY;
    xau.ti_le = 0.0;
    assert!(std::panic::catch_unwind(|| ve_ngoai(&mut UngDungGia::moi(), 32, 32, &xau, 0.0)).is_ok(), "máy quay NaN làm panic");
    // cảnh rỗng, hộp suy biến, hộp NaN
    for (a, b) in [(Vec3::ZERO, Vec3::ZERO), (Vec3::splat(f32::NAN), Vec3::splat(f32::NAN)), (Vec3::ONE, -Vec3::ONE)] {
        let kq = std::panic::catch_unwind(|| ve_ngoai(&mut Rong(a, b), 32, 32, &MayQuay::default(), 0.0));
        assert!(kq.is_ok(), "cảnh rỗng hộp {a:?}/{b:?} làm panic");
    }
    // sau mọi ca xấu: bộ vẽ vẫn hoạt động
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0, "lỗi wgpu sau ca xấu");
    let a = ve_ngoai(&mut UngDungGia::moi(), 64, 64, &m, 0.0).unwrap();
    let b = ve_ngoai(&mut UngDungGia::moi(), 64, 64, &m, 0.0).unwrap();
    assert_eq!(lech(&a, &b), 0);
}

#[test]
fn goi_long_tra_err_khong_treo() {
    if !co_gpu() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut u = Long(None);
        let kq = ve_ngoai(&mut u, 16, 16, &MayQuay::default(), 0.0);
        tx.send((kq.is_ok(), u.0.map(|r| r.is_err()))).ok();
    });
    let (ngoai_ok, trong_err) = rx.recv_timeout(Duration::from_secs(30)).expect("TREO khi gọi lồng");
    assert!(ngoai_ok, "lần vẽ ngoài vẫn phải xong");
    assert_eq!(trong_err, Some(true), "lần gọi lồng phải Err");
}

#[test]
fn panic_giua_chung_khong_lam_hong_luong_sau() {
    if !co_gpu() {
        return;
    }
    // luồng riêng: panic trong khung, rồi vẽ tiếp trên CHÍNH luồng đó và trên luồng khác
    let h = std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ve_ngoai(&mut Hoang, 16, 16, &MayQuay::default(), 0.0)));
        assert!(r.is_err(), "ứng dụng hoảng phải làm panic lan lên");
        // cùng luồng
        ve_ngoai(&mut UngDungGia::moi(), 16, 16, &MayQuay::default(), 0.0).map(|_| ())
    });
    let cung_luong = h.join().expect("luồng panic");
    let khac_luong = std::thread::spawn(|| ve_ngoai(&mut UngDungGia::moi(), 16, 16, &MayQuay::default(), 0.0).map(|_| ())).join().unwrap();
    println!("[panic] sau panic: cùng luồng = {cung_luong:?}; luồng khác = {khac_luong:?}");
    assert!(khac_luong.is_ok(), "luồng khác không vẽ được sau panic: {khac_luong:?}");
    assert!(cung_luong.is_ok(), "CÙNG luồng sau panic bị coi là 'gọi lồng' mãi mãi: {cung_luong:?}");
}

#[test]
fn da_luong_ket_qua_trung_tham_chieu() {
    if !co_gpu() {
        return;
    }
    let m = cam(0.3, 0.1);
    let tc = ve_ngoai(&mut UngDungGia::moi(), 200, 120, &m, 1.0 / 60.0).unwrap();
    let kq: Vec<_> = (0..6)
        .map(|i| {
            let m = m.clone();
            std::thread::spawn(move || (0..4).map(|_| ve_ngoai(&mut UngDungGia::moi(), 200, 120, &m, 1.0 / 60.0).unwrap()).collect::<Vec<_>>().len() + i - i)
        })
        .collect();
    for h in kq {
        assert_eq!(h.join().unwrap(), 4);
    }
    // so ảnh thật: 6 luồng × 3 ảnh, mỗi luồng cỡ riêng xen kẽ
    let hs: Vec<_> = (0..6)
        .map(|i| {
            let m = m.clone();
            std::thread::spawn(move || {
                let (r, c) = if i % 2 == 0 { (200, 120) } else { (90 + i, 70) };
                (0..3).map(|_| ve_ngoai(&mut UngDungGia::moi(), r, c, &m, 1.0 / 60.0).unwrap()).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut so_trung = 0;
    for (i, h) in hs.into_iter().enumerate() {
        let v = h.join().unwrap();
        assert!(v.iter().all(|a| lech(a, &v[0]) == 0), "luồng {i}: 3 ảnh lệch nhau");
        if i % 2 == 0 {
            assert_eq!(lech(&v[0], &tc), 0, "luồng {i} lệch tham chiếu 1 luồng");
            so_trung += 1;
        }
    }
    println!("[da_luong] {so_trung} luồng cùng cỡ trùng tham chiếu từng byte");
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0);
}

#[test]
fn kho_luoi_khong_ro_khi_ung_dung_tam_cung_dia_chi() {
    if !co_gpu() {
        return;
    }
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let m = MayQuay::default();
    for _ in 0..20 {
        nm.ve(&mut UngDungGia::moi(), 32, 32, &m, 0.0).unwrap(); // mỗi lần một ứng dụng tạm (thường cùng địa chỉ ngăn xếp)
    }
    let so = nm.kho().so_luoi();
    println!("[ro] sau 20 ứng dụng tạm: kho giữ {so} lưới (đúng = 5)");
    assert_eq!(so, 5, "kho lưới phình: {so} lưới sau 20 ứng dụng tạm — rò GPU");
}

#[test]
fn toc_do_va_cung_goi_nho() {
    if !co_gpu() {
        return;
    }
    let m = MayQuay::default();
    let _ = ve_ngoai(&mut UngDungGia::moi(), 640, 400, &m, 0.0).unwrap();
    let t = Instant::now();
    for _ in 0..10 {
        ve_ngoai(&mut UngDungGia::moi(), 640, 400, &m, 0.0).unwrap();
    }
    println!("[toc_do] ve_ngoai 640x400 (kể dựng lại app + tải lưới): {:.1} ms/lần (debug)", t.elapsed().as_secs_f64() * 100.0);
}
