//! VAI-3.3: váy nón trên thân giả (trụ + 2 đùi viên nang) đi bộ GIẢ (`DiBoGia`, có hạt giống): 0 đỉnh xuyên
//! viên nang > 1 mm; giãn max < 5 %; không NaN; lặp lại bit; lắng 120 bước xong dời < 1 mm/khung.
//! Hệ cục bộ gốc hông (gốc = mốc "hong" của thân giả). Dữ liệu GIẢ, chuyển động GIẢ.
//! Ca nhẹ (vay_non 544 đỉnh, đi 2 s) chạy thường; ca đúng tiêu chí 10 s + váy dày qua proxy (chỉ ghi số):
//! `#[ignore]`, chạy release:
//! `cargo test -p xuong-vai --release --test vai_rong -- --ignored --nocapture`.

use xuong_kieu::kieu::Vec3;
use xuong_vai::do_rong::{chay_di_bo, doi_goc, dung_yen, manh_doi_goc};
use xuong_vai::gia::{self, ong, ThanGia};
use xuong_vai::kieu::{LoaiManh, Manh, ThamSoVai, ThanMac};
use xuong_vai::kieu_rong::{BoMoPhongRong, DiBoGia, SoDoRong};
use xuong_va_cham::gia::SEED;

const DT: f32 = 1.0 / 60.0;
const MAT_DO: f32 = 0.2;
const GOC: Vec3 = Vec3::new(0.0, 0.95, 0.0);

/// Thân giả (hệ cục bộ) + bộ mô phỏng của mảnh `m`.
fn dung(m: &Manh, ts: ThamSoVai, so_luong: usize) -> (ThanGia, Vec<Vec3>, BoMoPhongRong) {
    let t = gia::than_tru();
    assert_eq!(t.moc.iter().find(|(n, _)| n == "hong").unwrap().1, GOC);
    let dinh = doi_goc(&t.dinh, GOC);
    let than = ThanMac { dinh: &dinh, tam: &t.tam, khung: &t.khung, da: &t.da, moc: &t.moc };
    let bo = BoMoPhongRong::moi(&manh_doi_goc(m, GOC), &than, &ts, MAT_DO, so_luong);
    (t, dinh, bo)
}

/// Lắng 120 khung đứng yên rồi đi `giay` giây. Trả (số đo lắng, số đo đi).
fn chay(m: &Manh, seed: u64, giay: f32, ts: ThamSoVai, so_luong: usize) -> (SoDoRong, SoDoRong, usize) {
    let (t, dinh, mut bo) = dung(m, ts, so_luong);
    let di = DiBoGia::tu_hat_giong(seed);
    let lang = chay_di_bo(&mut bo, &dinh, &t.tam, &dung_yen(&di), 120, DT, 0.0, false);
    let so_khung = (giay / DT).round() as u32;
    let di_bo = chay_di_bo(&mut bo, &dinh, &t.tam, &di, so_khung, DT, 0.0, true);
    (lang, di_bo, bo.mp.vai.so_dinh())
}

fn in_so(ten: &str, n: usize, s: &SoDoRong) {
    println!(
        "{ten} ({n} đỉnh proxy, {} khung): xuyên max {:.3} mm ({} lần > 1 mm), đẹp {:.3} mm ({}), giãn max {:.2} %, \
         dời khung cuối {:.3} mm, chạm đùi max {} đỉnh, NaN {}, {:.2} ms/khung",
        s.so_khung, s.xuyen_max_mm, s.so_xuyen_1mm, s.xuyen_dep_max_mm, s.so_xuyen_dep_1mm,
        s.gian_max * 100.0, s.dich_cuoi_mm, s.cham_dui_max, s.nan, s.ms_khung
    );
}

fn kiem(lang: &SoDoRong, di: &SoDoRong) {
    assert!(!lang.nan && !di.nan, "NaN");
    assert!(di.cham_dui_max > 0, "váy không chạm đùi lúc đi → phép thử xuyên vô nghĩa");
    assert!(lang.dich_cuoi_mm < 1.0, "lắng 120 bước: dời {} mm/khung", lang.dich_cuoi_mm);
    for s in [lang, di] {
        assert_eq!(s.so_xuyen_1mm, 0, "có đỉnh xuyên > 1 mm (max {} mm)", s.xuyen_max_mm);
        assert!(s.gian_max < 0.05, "giãn {}", s.gian_max);
    }
}

/// Váy nón dày (128 × 48 = 6144 đỉnh > 5k) → buộc đi qua proxy.
fn vay_day() -> Manh {
    let (dinh, tam) = ong(0.25, gia::R_THAN + 0.005, 0.6, 1.0, 128, 48);
    Manh { ten: "vay_day".into(), dinh, tam, loai: LoaiManh::Rong, ..Default::default() }
}

#[test]
fn vay_non_lang_va_di_2s() {
    let (lang, di, n) = chay(&gia::vay_non(), SEED, 2.0, ThamSoVai::default(), 1);
    in_so("lắng", n, &lang);
    in_so("đi 2 s", n, &di);
    kiem(&lang, &di);
    assert_eq!(di.xuyen_dep_max_mm, di.xuyen_max_mm, "mảnh ≤ 5k: lưới đẹp = proxy");
}

#[test]
fn khoi_tao_ghim_vong_eo() {
    let (_, _, bo) = dung(&gia::vay_non(), ThamSoVai::default(), 1);
    assert_eq!(bo.mp.ghim.dinh, (512..544).collect::<Vec<u32>>());
    assert_eq!(bo.mp.vai.so_dinh(), 544);
}

#[test]
fn di_bo_gia_lap_lai_va_nghi_luc_dau() {
    let d = DiBoGia::tu_hat_giong(SEED);
    assert_eq!(d, DiBoGia::tu_hat_giong(SEED));
    assert_ne!(d, DiBoGia::tu_hat_giong(SEED + 1));
    let t0 = d.tu_the(0.0);
    assert_eq!(t0.hong, xuong_kieu::kieu::Mat4::IDENTITY);
}

#[test]
#[ignore = "nặng: 10 s, so bit 1/8 luồng và chạy lại; chạy --release"]
fn di_10s_release() {
    let m = gia::vay_non();
    let (lang, di, n) = chay(&m, SEED, 10.0, ThamSoVai::default(), 1);
    in_so("vay_non lắng", n, &lang);
    in_so("vay_non đi 10 s (1 luồng)", n, &di);
    kiem(&lang, &di);
    let (_, di8, _) = chay(&m, SEED, 10.0, ThamSoVai::default(), 8);
    println!("vay_non: 8 luồng {:.2} ms/khung", di8.ms_khung);
    assert_eq!(di.bam, di8.bam, "1 và 8 luồng phải trùng bit");
    let (_, di2, _) = chay(&m, SEED, 10.0, ThamSoVai::default(), 1);
    assert_eq!(di.bam, di2.bam, "chạy lại phải trùng bit");
}

/// Gói sửa VAI-3.5: lưới DÀY ~5k đỉnh, có cấu trúc (ống đều 120 × 40 = 4800, không proxy) VÀ không cấu trúc
/// (váy 6144 đỉnh → proxy 5000), cấu hình mặc định (12 bước con, kéo đối xứng, neo nhiều ghim): giãn < 5 % cả
/// lúc lắng lẫn đi 10 s, 3 hạt giống; 0 xuyên > 1 mm. Trước gói sửa (16 × 1 một chiều, neo một ghim): proxy
/// 23 % / 63 %, lưới đều 1,25 % / 12,3 %.
#[test]
#[ignore = "nặng: 2 lưới 5k × 3 hạt giống × 12 s; chạy --release"]
fn luoi_day_gian_duoi_5_phan_tram() {
    let (dinh, tam) = ong(0.25, gia::R_THAN + 0.005, 0.6, 1.0, 120, 40);
    let deu = Manh { ten: "deu".into(), dinh, tam, loai: LoaiManh::Rong, ..Default::default() };
    for (ten, m) in [("vay_day (proxy)", vay_day()), ("ong deu 4800", deu)] {
        for seed in [SEED, 7, 20261211] {
            let (lang, di, n) = chay(&m, seed, 10.0, ThamSoVai::default(), 4);
            in_so(&format!("{ten} hạt {seed} lắng"), n, &lang);
            in_so(&format!("{ten} hạt {seed} đi 10 s"), n, &di);
            assert!(!lang.nan && !di.nan);
            assert_eq!(di.so_xuyen_1mm + lang.so_xuyen_1mm, 0);
            assert!(lang.gian_max < 0.05 && di.gian_max < 0.05, "{ten}: giãn lắng {} đi {}", lang.gian_max, di.gian_max);
        }
    }
}
