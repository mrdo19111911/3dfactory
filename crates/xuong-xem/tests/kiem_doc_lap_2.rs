//! Kiểm độc lập (người kiểm, không phải tác giả), phần 2 — tách từ `kiem_doc_lap.rs` cho dưới trần 300 dòng:
//! file cắt cụt / hỏng, đường dẫn có dấu, nạp lại nóng, biên hoạt ảnh, đo gắn da trên người thật.
use glam::{Quat, Vec3};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use xuong_xem::da::gan_da;
use xuong_xem::doc::doc_glb;
use xuong_xem::hoat::lay_mau;
use xuong_xem::kieu::*;
use xuong_xem::ung_dung::XemNhanVat;

const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";

fn nhap(ten: &str) -> PathBuf {
    let goc = std::env::var("KIEM_NHAP").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("kiem_xem"));
    let d = goc.join(ten);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// xorshift64* tất định.
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() % k as u64) as usize
    }
}

fn nguoi() -> Option<NhanVat> {
    Path::new(NGUOI).exists().then(|| doc_glb(Path::new(NGUOI)).expect("đọc được"))
}

fn doc_khong_panic(p: &Path) -> Result<Result<NhanVat, String>, String> {
    catch_unwind(AssertUnwindSafe(|| doc_glb(p))).map_err(|_| "PANIC".to_string())
}

#[test]
fn k2_glb_cat_cut_va_hong_byte() {
    let Ok(goc) = std::fs::read(NGUOI) else { return };
    let d = nhap("cat_cut");
    for pt in [10usize, 50, 99] {
        let p = d.join(format!("cat_{pt}.glb"));
        std::fs::write(&p, &goc[..goc.len() * pt / 100]).unwrap();
        let kq = doc_khong_panic(&p).expect("không được panic");
        println!("[K2] cắt {pt}% → {}", kq.as_ref().err().map_or("Ok (!)".into(), |e| e.chars().take(110).collect::<String>()));
        assert!(kq.is_err());
    }
    // hỏng byte ngẫu nhiên trong phần nhị phân (giữ JSON): Ok hay Err đều được, miễn không panic; Ok thì gắn da không panic
    let dau_bin = 20 + u32::from_le_bytes(goc[12..16].try_into().unwrap()) as usize + 8;
    let mut g = Rng(42);
    let (mut ok, mut err) = (0, 0);
    for lan in 0..12 {
        let mut b = goc.clone();
        for _ in 0..(200 << (lan % 6)) {
            let i = dau_bin + g.n(b.len() - dau_bin);
            b[i] = g.u() as u8 | 0x80;
        }
        let p = d.join(format!("hong_{lan}.glb"));
        std::fs::write(&p, &b).unwrap();
        match doc_khong_panic(&p) {
            Err(_) => panic!("panic khi đọc hong_{lan}.glb"),
            Ok(Err(_)) => err += 1,
            Ok(Ok(nv)) => {
                ok += 1;
                let mut ra = LuoiRa::default();
                let mut tt = nv.tu_the_nghi();
                if let Some(ha) = nv.hoat_anh.first() {
                    lay_mau(&nv, ha, 0.37, &mut tt);
                }
                catch_unwind(AssertUnwindSafe(|| gan_da(&nv, &tt, &mut ra))).expect("gắn da panic trên file hỏng");
            }
        }
    }
    println!("[K2] hỏng byte: {ok} lần đọc Ok, {err} lần Err, 0 panic");
}

#[test]
fn k4_duong_dan_co_dau_va_nap_lai_nong() {
    let Ok(goc) = std::fs::read(NGUOI) else { return };
    let d = nhap("thư mục có dấu");
    let p = d.join("nhân vật thử.glb");
    std::fs::write(&p, &goc).unwrap();
    let mut x = XemNhanVat::moi(Some(p.clone()));
    assert_eq!(x.so_lan_nap(), 1, "{}", x.thong_tin().trang_thai);
    let so_dinh = x.nhan_vat().dinh.len();
    x.khung(0.0);
    // ghi dở (50 %) → giữ bản cũ
    std::fs::write(&p, &goc[..goc.len() / 2]).unwrap();
    x.khung(0.6);
    assert_eq!((x.so_lan_nap(), x.nhan_vat().dinh.len()), (1, so_dinh));
    assert!(x.thong_tin().trang_thai.contains("LỖI"), "{}", x.thong_tin().trang_thai);
    // ghi xong → nạp lại; rồi nạp lại nhiều lần
    for lan in 0..6 {
        std::fs::write(&p, &goc).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let k = x.khung(0.6);
        assert!(k.dinh.iter().all(|v| v.is_finite()));
        assert_eq!(x.so_lan_nap(), 2 + lan, "{}", x.thong_tin().trang_thai);
    }
    // dt rất lớn (cửa sổ bị treo), dt 0
    for dt in [0.0, 1e4, 3.7e7, 1e-7] {
        let k = x.khung(dt);
        assert!(k.dinh.iter().all(|v| v.is_finite()) && k.hop.0.is_finite());
    }
    // file biến mất → giữ bản cũ
    std::fs::remove_file(&p).unwrap();
    x.khung(0.6);
    assert_eq!(x.nhan_vat().dinh.len(), so_dinh);
}

#[test]
fn k4_bien_hoat_anh_1_khung_0_xuong_0_tam() {
    let mut nv = xuong_xem::gia::nhan_vat_gia(8, 10);
    let q = Quat::from_rotation_z(0.7);
    nv.hoat_anh = vec![HoatAnh { ten: "1k".into(), fps: 30.0, so_khung: 1, kenh: vec![KenhXuong { xuong: 1, t: None, r: Some(vec![q]), s: None }], hinh: vec![] }];
    let mut tt = TuThe::default();
    for g in [0.0, 0.01, 0.5, -3.0, 1e6] {
        lay_mau(&nv, &nv.hoat_anh[0], g, &mut tt);
        assert!(tt.cuc_bo[1].r.angle_between(q) < 1e-4, "giay {g}");
    }
    let mut ra = LuoiRa::default();
    // 0 xương nhưng có da
    let mut nv0 = nv.clone();
    nv0.xuong.clear();
    gan_da(&nv0, &TuThe::default(), &mut ra);
    assert_eq!(ra.dinh, nv0.dinh);
    // 0 tam giác: pháp tuyến = Y, không panic
    nv0.tam.clear();
    gan_da(&nv0, &TuThe::default(), &mut ra);
    assert!(ra.phap.iter().all(|n| *n == Vec3::Y));
    // lưới rỗng hoàn toàn
    gan_da(&NhanVat::default(), &TuThe::default(), &mut ra);
    assert!(ra.dinh.is_empty());
}

/// Đo trên người thật: cargo test -p xuong-xem --release --test kiem_doc_lap_2 -- --ignored --nocapture
#[test]
#[ignore]
fn k6_do_gan_da_nguoi_that() {
    let Some(nv) = nguoi() else { return };
    let ha = &nv.hoat_anh[0];
    let tts: Vec<TuThe> = (0..ha.so_khung)
        .map(|k| {
            let mut t = TuThe::default();
            lay_mau(&nv, ha, (k as f32 + 0.3) / ha.fps, &mut t);
            t
        })
        .collect();
    let mut ra = LuoiRa::default();
    gan_da(&nv, &tts[0], &mut ra);
    let so = 600;
    let t0 = std::time::Instant::now();
    for k in 0..so {
        gan_da(&nv, &tts[k % tts.len()], &mut ra);
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3 / so as f64;
    println!("[K6] người thật: {} đỉnh, {} xương, {} xương/đỉnh max: gan_da {ms:.3} ms/khung", nv.dinh.len(), nv.xuong.len(), nv.da.as_ref().unwrap().nhieu_nhat());
}
