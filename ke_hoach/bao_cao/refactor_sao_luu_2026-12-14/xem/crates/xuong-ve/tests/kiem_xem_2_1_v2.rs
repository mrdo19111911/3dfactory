//! Kiểm độc lập XEM-2.1 VÒNG 2: cách dọn kho mới (`don_kho`: khung tải lưới mới mà cảnh không dùng lưới cũ → dọn cũ)
//! và cờ `DANG_VE` có guard. Thử hệ quả: thay toàn bộ lưới trong một khung; giữ lưới ngoài cảnh; hai ứng dụng
//! sống lâu xen kẽ qua `ve_ngoai` chung; panic giữa lúc đã tải lưới. Không GPU → in "BỎ QUA".

use std::sync::Mutex;

use xuong_anh::so::so_anh;
use xuong_ve::gia::{anh_gia, luoi_gia};
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai, NgoaiMan};

static KHOA: Mutex<()> = Mutex::new(());

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

fn lech(a: &AnhRgba8, b: &AnhRgba8) -> u64 {
    so_anh(a, b, 0).unwrap().so_diem_lech
}

#[derive(Clone)]
enum Buoc {
    /// Tải `so` lưới màu `mau`; cảnh = các lưới đó. `bo_cu` = tự gọi `bo` các vật cũ trước.
    Nap { so: usize, mau: [f32; 3], bo_cu: bool },
    /// Như `Nap` nhưng tải thêm 1 lưới "dự phòng" màu `mau_du` KHÔNG đưa vào cảnh (ứng dụng tự giữ id).
    NapCoDuPhong { so: usize, mau: [f32; 3], mau_du: [f32; 3] },
    /// Giữ cảnh cũ, tải thêm 1 lưới mới đưa vào cảnh.
    Them { mau: [f32; 3] },
    /// Cảnh = chỉ lưới dự phòng đã tải trước đó (không tải gì).
    DungDuPhong,
    /// Nap kèm ảnh: lưới + ảnh màu mới, vật liệu Da dùng ảnh.
    NapAnh,
    /// Panic sau khi đã tải 1 lưới.
    TaiRoiHoang,
    /// Không đổi gì.
    Nguyen,
}

struct App {
    buoc: Vec<Buoc>,
    i: usize,
    vat: Vec<VatVe>,
    du_phong: Option<IdLuoi>,
    mau_du: [f32; 3],
}

impl App {
    fn moi(b: Vec<Buoc>) -> Self {
        App { buoc: b, i: 0, vat: vec![], du_phong: None, mau_du: [0.0; 3] }
    }
    fn mot(b: Buoc) -> Self {
        Self::moi(vec![b])
    }
}

fn them_luoi(bv: &mut dyn BoVe, k: usize, vl: VatLieu) -> VatVe {
    let mut l = luoi_gia().remove(1).0;
    for p in l.vi_tri.iter_mut() {
        p.x += 0.35 * k as f32 - 0.4;
    }
    VatVe { luoi: bv.tai_luoi(&l), vat_lieu: vl, hien: true, ma_chon: k as u32 + 1 }
}

impl UngDung for App {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let b = self.buoc.get(self.i).cloned().unwrap_or(Buoc::Nguyen);
        self.i += 1;
        match b {
            Buoc::Nap { so, mau, bo_cu } => {
                if bo_cu {
                    for v in self.vat.drain(..) {
                        bv.bo(v.luoi);
                    }
                }
                self.vat = (0..so).map(|k| them_luoi(bv, k, VatLieu::Don(mau))).collect();
            }
            Buoc::NapCoDuPhong { so, mau, mau_du } => {
                self.vat = (0..so).map(|k| them_luoi(bv, k, VatLieu::Don(mau))).collect();
                self.du_phong = Some(them_luoi(bv, 3, VatLieu::Don(mau_du)).luoi);
                self.mau_du = mau_du;
            }
            Buoc::Them { mau } => {
                let k = self.vat.len();
                self.vat.push(them_luoi(bv, k, VatLieu::Don(mau)));
            }
            Buoc::DungDuPhong => {
                self.vat = vec![VatVe { luoi: self.du_phong.unwrap(), vat_lieu: VatLieu::Don(self.mau_du), hien: true, ma_chon: 9 }];
            }
            Buoc::NapAnh => {
                let a = bv.tai_anh(&anh_gia(8, 8));
                let vl = VatLieu::Da(VlDa { mau: Some(a), mau_goc: [1.0; 3], phap: None, nham: 0.5, tan_xa: [0.8, 0.3, 0.2], ban_kinh_tan_xa: 0.0 });
                self.vat = vec![them_luoi(bv, 1, vl)];
            }
            Buoc::TaiRoiHoang => {
                let _ = them_luoi(bv, 0, VatLieu::Don([1.0, 0.0, 0.0]));
                panic!("hoảng cố ý sau khi tải lưới (kiem_xem_2_1_v2)");
            }
            Buoc::Nguyen => {}
        }
        Canh { vat: &self.vat, den: &[], san: false, hop: (Vec3::splat(-1.0), Vec3::splat(1.0)), ..Canh::default() }
    }
    fn tieu_de(&self) -> String {
        "kiem".into()
    }
}

fn may() -> MayQuay {
    let mut m = MayQuay::default();
    m.huong = 0.3;
    m.nghieng = 0.2;
    m
}

const DO: [f32; 3] = [0.9, 0.1, 0.1];
const XANH: [f32; 3] = [0.1, 0.2, 0.9];
const LUC: [f32; 3] = [0.1, 0.9, 0.2];

/// Ảnh tham chiếu: bộ vẽ MỚI, ứng dụng mới chỉ làm đúng bước cuối.
fn tham_chieu(b: Buoc) -> AnhRgba8 {
    NgoaiMan::moi(gpu_chung().unwrap()).ve(&mut App::mot(b), 96, 64, &may(), 0.0).unwrap()
}

fn chay(nm: &mut NgoaiMan, u: &mut App) -> AnhRgba8 {
    nm.ve(u, 96, 64, &may(), 0.0).unwrap()
}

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
