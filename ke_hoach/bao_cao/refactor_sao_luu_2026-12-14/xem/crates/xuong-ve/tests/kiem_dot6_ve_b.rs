//! KIỂM ĐỘC LẬP ĐỢT 6 (xuong-ve, phần B): ảnh nạp muộn / bỏ rồi nạp lại; `ngoai_man`: lưới bị tự dọn → Err, > 8 ứng dụng.
//! Không GPU → "BỎ QUA". Ảnh thử: `kiem/anh_moi/kiem_dot6/`.
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, thong_ke_ve_ngoai, ve_ngoai, NgoaiMan, SO_KHO_VE_NGOAI_TOI_DA};
use xuong_ve::thiet_bi::so_loi_gpu;

const DO: [u8; 4] = [255, 0, 0, 255];
const LUC: [u8; 4] = [0, 255, 0, 255];
const XANH: [u8; 4] = [0, 0, 255, 255];

/// Bước kịch bản mỗi khung của ứng dụng thử da có ảnh màu.
#[derive(Clone, Copy)]
enum B {
    /// Chưa có ảnh (vật liệu không ảnh).
    Khong,
    /// Nạp ảnh màu `c`, dùng ngay.
    Nap([u8; 4]),
    /// Dùng tiếp ảnh hiện có.
    Giu,
    /// Bỏ ảnh hiện có, vật liệu vẫn trỏ id cũ (id chết).
    Bo,
    /// Bỏ ảnh cũ + nạp ảnh `c` mới, dùng id mới.
    Doi([u8; 4]),
}

struct Kich {
    buoc: Vec<B>,
    k: usize,
    id_anh: Option<IdAnh>,
    luoi: Option<IdLuoi>,
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

impl Kich {
    fn moi(buoc: Vec<B>) -> Self {
        Kich { buoc, k: 0, id_anh: None, luoi: None, vat: vec![], den: den_x(2.0) }
    }
}

impl UngDung for Kich {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let luoi = *self.luoi.get_or_insert_with(|| bv.tai_luoi(&cau(0.1, true)));
        match self.buoc[self.k.min(self.buoc.len() - 1)] {
            B::Khong | B::Giu => {}
            B::Nap(c) => self.id_anh = Some(bv.tai_anh(&anh_phang(4, c, true))),
            B::Bo => {
                if let Some(id) = self.id_anh {
                    bv.bo_anh(id);
                }
            }
            B::Doi(c) => {
                if let Some(id) = self.id_anh {
                    bv.bo_anh(id);
                }
                self.id_anh = Some(bv.tai_anh(&anh_phang(4, c, true)));
            }
        }
        self.k += 1;
        let vl = VlDa { mau: self.id_anh, mau_goc: [1.0; 3], ban_kinh_tan_xa: 0.0, ..VlDa::default() };
        self.vat = vec![VatVe { luoi, vat_lieu: VatLieu::Da(vl), hien: true, ma_chon: 1 }];
        self.den[0].huong = -Vec3::Z;
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-0.1), Vec3::splat(0.1)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "kịch bản ảnh".into()
    }
}

fn mau_giua(a: &AnhRgba8) -> [u8; 3] {
    giua(a)
}

fn chay_kich(buoc: Vec<B>, so: usize) -> Vec<AnhRgba8> {
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.tu_don(false);
    let mut u = Kich::moi(buoc);
    let m = may_cho((Vec3::splat(-0.1), Vec3::splat(0.1)), 64, 64);
    (0..so).map(|_| nm.ve(&mut u, 64, 64, &m, 0.0).unwrap()).collect()
}

/// 5. Ảnh nạp sau khi đã vẽ → khung kế tiếp dùng ảnh mới; đổi ảnh nhiều lần, bỏ rồi nạp lại, bỏ hẳn, đều theo kịp ngay.
#[test]
fn anh_nap_muon_doi_bo_nap_lai() {
    if !co_gpu() {
        return;
    }
    let kq = chay_kich(vec![B::Khong, B::Khong, B::Nap(DO), B::Giu, B::Doi(LUC), B::Giu, B::Bo, B::Giu, B::Nap(XANH), B::Giu, B::Doi(DO), B::Doi(LUC), B::Giu], 13);
    let g: Vec<[u8; 3]> = kq.iter().map(mau_giua).collect();
    println!("[5] màu giữa từng khung: {g:?}");
    let troi = |c: [u8; 3], k: usize| (0..3).filter(|&j| j != k).all(|j| c[k] as i32 - c[j] as i32 > 60);
    // khung 0,1: chưa ảnh → màu da trung tính (không đỏ/lục/xanh thuần)
    assert!(g[0][0] == g[0][1] && g[0][1] == g[0][2], "khung 0: {:?}", g[0]);
    assert!(g[6] == g[0] && g[7] == g[0], "id ảnh đã bỏ phải như không ảnh: {:?}", g[6]);
    // khung 2 nạp đỏ: dùng ngay; 3 giữ
    assert!(troi(g[2], 0) && troi(g[3], 0), "đỏ: {:?} {:?}", g[2], g[3]);
    // khung 4 đổi lục, 5 giữ
    assert!(troi(g[4], 1) && troi(g[5], 1), "lục: {:?} {:?}", g[4], g[5]);
    // khung 6: bỏ ảnh nhưng vật liệu trỏ id chết → không panic; phải KHÁC lục (không dùng ảnh đã bỏ)? ghi nhận
    println!("[5] sau khi bỏ ảnh (id chết): {:?}, {:?}", g[6], g[7]);
    // khung 8 nạp xanh sau khi đã bỏ → thấy xanh ngay
    assert!(troi(g[8], 2) && troi(g[9], 2), "xanh nạp lại: {:?} {:?}", g[8], g[9]);
    // đổi liên tiếp hai khung
    assert!(troi(g[10], 0) && troi(g[11], 1) && troi(g[12], 1), "đổi liên tiếp: {:?} {:?} {:?}", g[10], g[11], g[12]);
    assert_eq!(so_loi_gpu(), 0);
}

/// Ứng dụng giữ lưới ngoài cảnh rồi thay cả cảnh; sau đó dùng lại lưới dự phòng.
struct DuPhong {
    k: usize,
    ids: Vec<IdLuoi>,
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

impl UngDung for DuPhong {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.k == 0 {
            self.ids = vec![bv.tai_luoi(&cau(0.1, false)), bv.tai_luoi(&cau(0.05, false))]; // [hiện tại, dự phòng]
        }
        if self.k == 1 {
            let moi = bv.tai_luoi(&cau(0.08, false)); // thay cả cảnh sang lưới mới
            self.vat.clear();
            self.vat.push(VatVe { luoi: moi, vat_lieu: VatLieu::Don([0.5; 3]), hien: true, ma_chon: 1 });
        } else {
            let l = if self.k == 0 { self.ids[0] } else { self.ids[1] };
            self.vat = vec![VatVe { luoi: l, vat_lieu: VatLieu::Don([0.5; 3]), hien: true, ma_chon: 1 }];
        }
        self.k += 1;
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-0.1), Vec3::splat(0.1)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "dự phòng".into()
    }
}

fn du_phong() -> DuPhong {
    DuPhong { k: 0, ids: vec![], vat: vec![], den: den_x(2.0) }
}

/// 6a. Lưới bị tự dọn: dùng lại → Err rõ (không ảnh trống im lặng); `tu_don(false)` thì vẽ được lưới dự phòng.
#[test]
fn luoi_bi_tu_don_dung_lai_ra_err_khong_ra_anh_trong() {
    if !co_gpu() {
        return;
    }
    let m = may_cho((Vec3::splat(-0.1), Vec3::splat(0.1)), 64, 64);
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    let mut u = du_phong();
    let a0 = nm.ve(&mut u, 64, 64, &m, 0.0);
    let a1 = nm.ve(&mut u, 64, 64, &m, 0.0);
    let a2 = nm.ve(&mut u, 64, 64, &m, 0.0);
    println!("[6a] khung0 ok={}, khung1 ok={}, khung2 (dùng lại lưới dự phòng): {:?}", a0.is_ok(), a1.is_ok(), a2.as_ref().map(|_| "ẢNH").map_err(|e| e.chars().take(60).collect::<String>()));
    assert!(a0.is_ok() && a1.is_ok());
    let e = a2.as_ref().expect_err("dùng lại lưới đã dọn phải Err, không phải ảnh");
    assert!(e.contains("DỌN") || e.contains("dọn"), "thông báo không nêu nguyên nhân: {e}");
    // sau Err: khung kế (vẫn dùng lưới chết) cũng Err, KHÔNG panic, ứng dụng khác vẫn vẽ được trên bộ vẽ đó
    assert!(nm.ve(&mut u, 64, 64, &m, 0.0).is_err());
    let mut ok = Kich::moi(vec![B::Khong]);
    assert!(nm.ve(&mut ok, 64, 64, &m, 0.0).is_ok(), "bộ vẽ không được hỏng sau Err");
    // tự dọn tắt → lưới dự phòng còn, ảnh không trống
    let mut nm2 = NgoaiMan::moi(gpu_chung().unwrap());
    nm2.tu_don(false);
    let mut u2 = du_phong();
    let a = (0..3).map(|_| nm2.ve(&mut u2, 64, 64, &m, 0.0).unwrap()).last().unwrap();
    assert!(so_khac_nen(&a, 3) > 20, "tu_don(false): lưới dự phòng phải vẽ được");
    assert_eq!(so_loi_gpu(), 0);
}

/// Ứng dụng thử cho `ve_ngoai`: tải lưới ở khung đầu rồi chỉ dùng id đó; màu theo `i`. `tai_lai` = nạp lại khi lưới mất.
struct Ung {
    i: usize,
    luoi: Option<IdLuoi>,
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

impl UngDung for Ung {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let l = *self.luoi.get_or_insert_with(|| bv.tai_luoi(&cau(0.05 + 0.005 * self.i as f32, false)));
        let c = (self.i % 12) as f32 / 12.0;
        self.vat = vec![VatVe { luoi: l, vat_lieu: VatLieu::Don([1.0 - c, c, 0.4]), hien: true, ma_chon: 1 }];
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-0.1), Vec3::splat(0.1)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "ứng dụng".into()
    }
}

/// 6b. 12 ứng dụng (> 8 kho) gọi vòng tròn 8 vòng: không ảnh sai; Err chỉ ở ứng dụng bị thu hồi; ứng dụng bị Err mà
/// dựng lại (ứng dụng mới) thì vẽ được và các vòng sau vẽ tiếp được; kho không vượt trần.
#[test]
fn muoi_hai_ung_dung_khong_err_vinh_vien() {
    if !co_gpu() {
        return;
    }
    let m = may_cho((Vec3::splat(-0.1), Vec3::splat(0.1)), 48, 48);
    let moi = |i: usize| Box::new(Ung { i, luoi: None, vat: vec![], den: den_x(2.0) });
    let mut apps: Vec<Box<Ung>> = (0..12).map(moi).collect();
    let chuan: Vec<AnhRgba8> = (0..12).map(|i| ve_ngoai(&mut *moi(i), 48, 48, &m, 0.0).unwrap()).collect();
    let (mut ok, mut err, mut sai) = (0, 0, 0);
    let mut err_theo_app = [0usize; 12];
    for _vong in 0..8 {
        for i in 0..12 {
            match ve_ngoai(&mut *apps[i], 48, 48, &m, 0.0) {
                Ok(a) if lech(&a, &chuan[i], 0).0 == 0 => ok += 1,
                Ok(_) => sai += 1,
                Err(_) => {
                    err += 1;
                    err_theo_app[i] += 1;
                }
            }
        }
    }
    let (n_kho, _, _) = thong_ke_ve_ngoai();
    println!("[6b] 12 ứng dụng × 8 vòng (không dựng lại): {ok} đúng, {err} Err, {sai} sai im lặng; Err theo ứng dụng {err_theo_app:?}; kho {n_kho} (trần {SO_KHO_VE_NGOAI_TOI_DA})");
    assert_eq!(sai, 0);
    assert!(n_kho <= SO_KHO_VE_NGOAI_TOI_DA);
    assert!(ok > 0);
    // mô hình ứng dụng thật: nhận Err thì dựng lại lưới (ứng dụng mới) và thử lại — phải vẽ được, và sau đó lâu dài ổn
    let mut apps: Vec<Box<Ung>> = (0..12).map(moi).collect();
    let (mut tai_lai, mut hong) = (0, 0);
    for vong in 0..8 {
        for i in 0..12 {
            let mut thu = 0;
            loop {
                match ve_ngoai(&mut *apps[i], 48, 48, &m, 0.0) {
                    Ok(a) => {
                        if lech(&a, &chuan[i], 0).0 != 0 {
                            hong += 1;
                        }
                        break;
                    }
                    Err(_) => {
                        tai_lai += 1;
                        apps[i] = moi(i); // tải lại lưới
                        thu += 1;
                        if thu > 2 {
                            hong += 1;
                            break;
                        }
                    }
                }
            }
        }
        if vong == 7 {
            println!("[6b] mô hình 'Err thì tải lại': tổng số lần tải lại {tai_lai}, ca hỏng {hong}");
        }
    }
    assert_eq!(hong, 0, "ứng dụng nhận Err rồi tải lại mà vẫn không vẽ được/ảnh sai");
    // ứng dụng nhận Err ở vòng cuối nhiều không?
    assert_eq!(so_loi_gpu(), 0);
}

/// 6c. Quá tải kéo dài: ứng dụng ưa dùng vẫn sống (không bị thu hồi hết như LRU); đo xem ứng dụng nào bị Err ở vòng cuối.
#[test]
fn ung_dung_dung_nhieu_khong_bi_thu_hoi() {
    if !co_gpu() {
        return;
    }
    let m = may_cho((Vec3::splat(-0.1), Vec3::splat(0.1)), 32, 32);
    let moi = |i: usize| Box::new(Ung { i, luoi: None, vat: vec![], den: den_x(2.0) });
    let mut nong: Vec<Box<Ung>> = (20..22).map(moi).collect();
    for u in nong.iter_mut() {
        for _ in 0..5 {
            ve_ngoai(&mut **u, 32, 32, &m, 0.0).unwrap();
        }
    }
    // 14 ứng dụng nguội mỗi cái xuất hiện một lần, xen kẽ với ứng dụng nóng
    let mut loi_nong = 0;
    for i in 0..14 {
        let mut n = moi(30 + i);
        let _ = ve_ngoai(&mut *n, 32, 32, &m, 0.0);
        for u in nong.iter_mut() {
            if ve_ngoai(&mut **u, 32, 32, &m, 0.0).is_err() {
                loi_nong += 1;
            }
        }
    }
    println!("[6c] ứng dụng nóng nhận Err {loi_nong} lần trong 28 lượt khi 14 ứng dụng nguội đi qua");
    assert_eq!(loi_nong, 0, "kho ứng dụng dùng nhiều bị thu hồi");
    assert_eq!(so_loi_gpu(), 0);
}
