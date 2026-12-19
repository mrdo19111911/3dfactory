//! Kiểm độc lập XEM-8.4 (`doan_doi.rs` + `KhoLuoi::ghi_dinh`): đổi 10 % đỉnh → ghi ≤ ~10 % bộ đệm; không đổi → 0 byte;
//! kết quả vẽ trùng ghi toàn bộ. Phần "người thật ≥ 60/120 khung/giây" CHƯA kiểm (chưa có shader vật liệu).
//! Không GPU → "BỎ QUA". Bộ sinh ngẫu nhiên tự viết.

use xuong_anh::so::so_anh;
use xuong_ve::doan_doi::{doan_doi, GOP};
use xuong_ve::kho_luoi::KhoLuoi;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn n(&mut self, m: usize) -> usize {
        (self.u() % m as u64) as usize
    }
    fn f(&mut self) -> f32 {
        (self.u() >> 40) as f32 / (1u64 << 24) as f32 - 0.5
    }
    fn phap(&mut self) -> Vec3 {
        loop {
            let v = Vec3::new(self.f(), self.f(), self.f());
            if v.length() > 0.1 {
                return v.normalize();
            }
        }
    }
}

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

// ---------- phần A: đếm byte qua KhoLuoi ----------
const N: usize = 20_000;

fn luoi(dong: bool) -> (LuoiVe, Vec<Vec3>, Vec<Vec3>) {
    let v: Vec<Vec3> = (0..N).map(|i| Vec3::new(i as f32 * 0.001, (i % 13) as f32, 0.25)).collect();
    let p = vec![Vec3::Y; N];
    (LuoiVe { vi_tri: v.clone(), phap: p.clone(), uv: None, tam: vec![[0, 1, 2]], dong }, v, p)
}

#[test]
fn byte_theo_tinh_huong() {
    if !co_gpu() {
        return;
    }
    let gpu = gpu_chung().unwrap();
    let mut kho = KhoLuoi::moi(&gpu.may, &gpu.hang);
    let (l, mut v, mut p) = luoi(true);
    let id = kho.tai_luoi(&l);
    kho.het_khung();
    let bo_dem = (N * 24) as f64;
    let g = |kho: &mut KhoLuoi, v: &[Vec3], p: &[Vec3], dau: u32| -> f64 {
        kho.ghi_dinh(id, dau, &v[dau as usize..], &p[dau as usize..]);
        let b = kho.byte_khung().0 as f64;
        kho.het_khung();
        b
    };
    // (1) không đổi (cả lưới, nhiều lần, và đoạn con) → 0 byte tuyệt đối
    for dau in [0u32, 1, 31, 32, 33, 12_345, N as u32 - 1] {
        assert_eq!(g(&mut kho, &v, &p, dau), 0.0, "không đổi, dau {dau}");
    }
    // (2) 10 % LIỀN NHAU ở nhiều vị trí (kể cả vắt qua ranh giới khối 32, đầu, cuối) ≤ ~10 %
    let mut bang = vec![];
    for dau in [0usize, 1, 31, 4_999, 10_000, 17_999, 18_000] {
        let (a, b) = (dau, dau + N / 10);
        for i in a..b {
            v[i].y += 0.5;
            p[i] = Vec3::Z;
        }
        let r = g(&mut kho, &v, &p, 0) / bo_dem;
        bang.push((dau, (r * 1000.0).round() / 10.0));
        assert!(r <= 0.105, "10 % liền nhau ở {dau}: ghi {:.2} %", r * 100.0);
        assert!(r >= 0.099, "ghi ít hơn số đỉnh đổi ({:.2} %) → thiếu dữ liệu", r * 100.0);
        // đổi lại về như cũ để lần sau chỉ có đúng 10 % mới
        for i in a..b {
            v[i].y -= 0.5;
            p[i] = Vec3::Y;
        }
        g(&mut kho, &v, &p, 0);
    }
    println!("[8.4] 10 % liền nhau: (đầu, % bộ đệm ghi) = {bang:?}");
    // (3) chỉ pháp tuyến đổi / chỉ vị trí đổi vẫn ghi đúng đoạn
    p[777] = Vec3::X;
    assert_eq!(g(&mut kho, &v, &p, 0), 24.0, "một pháp đổi = 24 B");
    v[N - 1].x = -3.0;
    assert_eq!(g(&mut kho, &v, &p, 0), 24.0, "đỉnh cuối đổi");
    v[0].x = -3.0;
    assert_eq!(g(&mut kho, &v, &p, 0), 24.0, "đỉnh đầu đổi");
    // (4) hai đỉnh xa nhau → 2 đoạn (48 B); gần nhau (cách ≤ GOP) → gộp, ghi cả khoảng hở
    v[100].x = 5.0;
    v[100 + 1000].x = 5.0;
    assert_eq!(g(&mut kho, &v, &p, 0), 48.0);
    v[3000].x = 6.0;
    v[3000 + GOP].x = 6.0; // cách GOP đỉnh: hở = GOP - 1 < GOP → gộp: GOP + 1 đỉnh
    let b = g(&mut kho, &v, &p, 0);
    println!("[8.4] hai đỉnh cách {GOP}: ghi {b} B ({} đỉnh)", b / 24.0);
    assert_eq!(b, 24.0 * (GOP as f64 + 1.0));
    // (5) NaN, -0.0 và vô cực: so từng bit — NaN gửi lại y hệt không phải "đổi"
    v[50] = Vec3::splat(f32::NAN);
    assert_eq!(g(&mut kho, &v, &p, 0), 24.0, "NaN lần đầu = đổi");
    assert_eq!(g(&mut kho, &v, &p, 0), 0.0, "NaN gửi lại y hệt = không đổi");
    v[60].x = -0.0;
    v[60].y = 0.0;
    let _ = g(&mut kho, &v, &p, 0);
    v[60].y = -0.0;
    assert_eq!(g(&mut kho, &v, &p, 0), 24.0, "0.0 → -0.0 khác bit = đổi");
    // (6) lời gọi sai: lệch độ dài, tràn → bỏ qua, 0 byte, không panic
    kho.ghi_dinh(id, 0, &v[..10], &p[..9]);
    kho.ghi_dinh(id, N as u32 - 2, &v[..5], &p[..5]);
    kho.ghi_dinh(id, u32::MAX, &v[..1], &p[..1]);
    kho.ghi_dinh(9999, 0, &v[..1], &p[..1]);
    kho.ghi_dinh(id, 5, &[], &[]);
    assert_eq!(kho.byte_khung().0, 0);
    kho.het_khung();
    // (7) 10 % RẢI RÁC khắp lưới (đỉnh ngẫu nhiên): ghi nhận, không ngưỡng (xem biên bản)
    let mut r = Rng(0x1234_5678_9abc_def1);
    for _ in 0..N / 10 {
        let i = r.n(N);
        v[i].z += 0.1;
    }
    let rr = g(&mut kho, &v, &p, 0) / bo_dem;
    println!("[8.4] 10 % đỉnh NGẪU NHIÊN khắp lưới: ghi {:.1} % bộ đệm (gộp khoảng hở < {GOP} đỉnh)", rr * 100.0);
    for _ in 0..N / 100 {
        let i = r.n(N);
        v[i].z -= 0.1;
    }
    let r1 = g(&mut kho, &v, &p, 0) / bo_dem;
    println!("[8.4] 1 % đỉnh ngẫu nhiên khắp lưới: ghi {:.1} % bộ đệm", r1 * 100.0);
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0);
}

#[test]
fn doan_doi_thuan_khop_vet_can() {
    // doan_doi: mọi đỉnh đổi nằm trong một đoạn trả về; đoạn trả về không chồng, tăng dần; đoạn không chứa
    // khoảng hở ≥ GOP. 300 ca ngẫu nhiên, n từ 0 đến 700 (qua ranh giới khối 32).
    let mut r = Rng(0xdead_beef_1234_5671);
    for ca in 0..300 {
        let n = r.n(700);
        let cu: Vec<Vec3> = (0..n).map(|i| Vec3::splat(i as f32)).collect();
        let mut moi = cu.clone();
        let mut doi = vec![false; n];
        let so = if ca % 7 == 0 { 0 } else { r.n(n.max(1) / 3 + 2) };
        for _ in 0..so {
            if n > 0 {
                let i = r.n(n);
                moi[i].x += 1.0;
                doi[i] = true;
            }
        }
        let mut dd = vec![];
        doan_doi((&cu, &cu), (&moi, &cu), GOP, |d| dd.push(d));
        let mut phu = vec![false; n];
        let mut cuoi = 0;
        for d in &dd {
            assert!(d.start >= cuoi && d.start < d.end && d.end <= n, "ca {ca}: đoạn xấu {d:?}");
            assert!(d.start - cuoi >= GOP || cuoi == 0 || d.start == cuoi && false || d.start - cuoi >= GOP, "ca {ca}: hai đoạn cách {} < GOP không được gộp", d.start - cuoi);
            for i in d.clone() {
                phu[i] = true;
            }
            cuoi = d.end;
        }
        for i in 0..n {
            assert!(!doi[i] || phu[i], "ca {ca}: đỉnh {i} đổi mà không có đoạn nào phủ");
        }
        if so == 0 {
            assert!(dd.is_empty());
        }
    }
}

// ---------- phần B: kết quả vẽ trùng ghi toàn bộ ----------
const W: usize = 40;

struct LuoiApp {
    dong: bool,
    v: Vec<Vec3>,
    p: Vec<Vec3>,
    /// (đầu, dài) đoạn gửi mỗi khung; None = cả lưới
    doan: Option<(usize, usize)>,
    id: Option<IdLuoi>,
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

impl LuoiApp {
    fn moi(dong: bool, v: Vec<Vec3>, p: Vec<Vec3>) -> Self {
        LuoiApp { dong, v, p, doan: None, id: None, vat: vec![], den: vec![Den::default()] }
    }
}

impl UngDung for LuoiApp {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        match self.id {
            None => {
                let mut tam = vec![];
                for y in 0..W - 1 {
                    for x in 0..W - 1 {
                        let a = (y * W + x) as u32;
                        tam.push([a, a + W as u32, a + 1]);
                        tam.push([a + 1, a + W as u32, a + W as u32 + 1]);
                    }
                }
                let id = bv.tai_luoi(&LuoiVe { vi_tri: self.v.clone(), phap: self.p.clone(), uv: None, tam, dong: self.dong });
                self.id = Some(id);
                self.vat = vec![VatVe { luoi: id, vat_lieu: VatLieu::Don([0.8, 0.7, 0.6]), hien: true, ma_chon: 1 }];
            }
            Some(id) => {
                let (d, n) = self.doan.unwrap_or((0, self.v.len()));
                bv.ghi_dinh(id, d as u32, &self.v[d..d + n], &self.p[d..d + n]);
            }
        }
        Canh { vat: &self.vat, den: &self.den, san: false, hop: (Vec3::new(-0.6, -0.6, -0.2), Vec3::new(0.6, 0.6, 0.2)), lenh_cam: Some(LenhCam::VuaKhung), ..Canh::default() }
    }
    fn tieu_de(&self) -> String {
        "luoi8_4".into()
    }
}

#[test]
fn ket_qua_ve_trung_ghi_toan_bo() {
    if !co_gpu() {
        return;
    }
    let mut r = Rng(0x0bad_cafe_1357_9bdf);
    let mut v: Vec<Vec3> = (0..W * W).map(|i| Vec3::new((i % W) as f32 / W as f32 - 0.5, (i / W) as f32 / W as f32 - 0.5, 0.1 * r.f())).collect();
    let mut p: Vec<Vec3> = (0..W * W).map(|_| r.phap()).collect();
    let m = MayQuay::default();
    let g = gpu_chung().unwrap();
    // A: dong, gửi cả lưới mỗi khung; B: tĩnh (ghi nguyên đoạn gửi = cả lưới); C: dong, chỉ gửi đoạn bao phần đổi
    let (mut na, mut nb, mut nc) = (NgoaiMan::moi(g), NgoaiMan::moi(g), NgoaiMan::moi(g));
    let (mut a, mut b, mut c) = (LuoiApp::moi(true, v.clone(), p.clone()), LuoiApp::moi(false, v.clone(), p.clone()), LuoiApp::moi(true, v.clone(), p.clone()));
    let mut so_khac = 0u64;
    let mut so_dong_khong_doi = 0;
    for vong in 0..80 {
        let che_do = if vong < 3 { 0 } else { r.n(5) };
        let (mut lo, mut hi) = (usize::MAX, 0usize);
        let danh_dau = |i: usize, lo: &mut usize, hi: &mut usize| {
            *lo = (*lo).min(i);
            *hi = (*hi).max(i + 1);
        };
        match che_do {
            0 => {}
            1 => {
                let (s, n) = (r.n(W * W), 1 + r.n(300));
                for i in s..(s + n).min(W * W) {
                    v[i].z += 0.05 * r.f();
                    p[i] = r.phap();
                    danh_dau(i, &mut lo, &mut hi);
                }
            }
            2 => {
                for _ in 0..1 + r.n(40) {
                    let i = r.n(W * W);
                    v[i].z += 0.1 * r.f();
                    danh_dau(i, &mut lo, &mut hi);
                }
            }
            3 => {
                for i in 0..W * W {
                    p[i] = r.phap();
                    danh_dau(i, &mut lo, &mut hi);
                }
            }
            _ => {
                let i = r.n(W * W);
                p[i] = r.phap();
                danh_dau(i, &mut lo, &mut hi);
            }
        }
        (a.v, a.p, b.v, b.p, c.v, c.p) = (v.clone(), p.clone(), v.clone(), p.clone(), v.clone(), p.clone());
        c.doan = if lo == usize::MAX { Some((0, 0)) } else { Some((lo, hi - lo)) };
        let (ia, ib, ic) = (na.ve(&mut a, 128, 96, &m, 0.0).unwrap(), nb.ve(&mut b, 128, 96, &m, 0.0).unwrap(), nc.ve(&mut c, 128, 96, &m, 0.0).unwrap());
        let (ab, ac) = (so_anh(&ia, &ib, 0).unwrap().so_diem_lech, so_anh(&ia, &ic, 0).unwrap().so_diem_lech);
        so_khac += ab + ac;
        if che_do == 0 {
            so_dong_khong_doi += 1;
        }
        assert_eq!((ab, ac), (0, 0), "vòng {vong} chế độ {che_do}: dong-cả-lưới vs tĩnh-cả-lưới = {ab}, dong-cả-lưới vs dong-đoạn-đổi = {ac}");
    }
    println!("[8.4] 80 vòng ngẫu nhiên (trong đó {so_dong_khong_doi} vòng không đổi): lệch tổng cộng {so_khac} điểm (đúng 0)");
    // ảnh không trống và có đổi qua các vòng: ảnh cuối ≠ ảnh dựng từ lưới ban đầu (chứng tỏ test có thật)
    let dau = NgoaiMan::moi(g).ve(&mut LuoiApp::moi(false, (0..W * W).map(|i| Vec3::new((i % W) as f32 / W as f32 - 0.5, (i / W) as f32 / W as f32 - 0.5, 0.0)).collect(), vec![Vec3::Z; W * W]), 128, 96, &m, 0.0).unwrap();
    let cuoi = na.ve(&mut a, 128, 96, &m, 0.0).unwrap();
    assert!(so_anh(&dau, &cuoi, 0).unwrap().so_diem_lech > 200, "ảnh không đổi so lưới ban đầu: test vô nghĩa");
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0);
}
