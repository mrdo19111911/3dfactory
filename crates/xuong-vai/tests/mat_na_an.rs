//! VAI-2.6: mặt nạ ẩn thân. Dữ liệu GIẢ: thân trụ kín 3 xương (vòng y = 0.9 + 0.8·i/63), áo trụ r + 5 mm
//! (dài y 1.0–1.4; ngắn hở eo y 1.2–1.4), ca ngẫu nhiên có hạt giống; 6 tư thế cong giả (như tests/day_ao.rs)
//! đo % điểm ảnh da lộ + thủng bằng bộ dựng ảnh CPU `anh_da_lo` (12 hướng chuẩn và quét độ cao nhìn). Chưa có 6 tư thế thật của DONG / ảnh XEM.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::time::Instant;
use xuong_kieu::kieu::{Da, Mat4, Quat, Vec3};
use xuong_kieu::lbs::lbs_dinh;
use xuong_va_cham::gia::{XorShift, SEED};
use xuong_vai::anh_da_lo::{do_da_lo, do_da_lo_huong, HUONG};
use xuong_vai::chuyen_trong_so::chuyen_trong_so;
use xuong_vai::gia::{self, R_THAN};
use xuong_vai::kieu::{DayAoNhanh, Manh, SoDoDaLo, ThamSoAn, TuTheAn, KHOANG_HO};
use xuong_vai::kin_nhin::ThamSoNhin;
use xuong_vai::mat_na_an::{mat_na_an, thu_mat_na_an, thu_mat_na_an_nhieu, thu_mat_na_an_nhin};

const TIEU_CHI_PHAN_TRAM: f64 = 0.05;

fn ao(y0: f32, y1: f32) -> Manh {
    let so_tang = ((y1 - y0) / 0.025).round() as usize + 1;
    let (dinh, tam) = gia::ong(R_THAN + 0.005, R_THAN + 0.005, y0, y1, 32, so_tang);
    Manh { ten: "ao".into(), dinh, tam, ..Default::default() }
}

/// Tập giả định: tam giác thân có MỌI đỉnh ở y ∈ [a + lề, b − lề] (điểm trúng trên mặt áo phẳng cách gấu đúng
/// |y − y_gấu|). Đỉnh cực (y = 0.9 / 1.7) nằm ngoài mọi áo thử.
fn tap_gia_dinh(than: &gia::ThanGia, a: f32, b: f32, le: f32) -> Vec<bool> {
    than.tam.iter().map(|t| t.iter().all(|&i| { let y = than.dinh[i as usize].y; y >= a + le && y <= b - le })).collect()
}

#[test]
fn gia_dung_tap_gia_dinh_100() {
    let t = gia::than_tru();
    let le = ThamSoAn::default().le_mep;
    for (a, b) in [(1.0, 1.4), (1.2, 1.4)] {
        let m = ao(a, b);
        let an = mat_na_an(&t.mac(), &[&m]);
        let mong = tap_gia_dinh(&t, a, b, le);
        let sai = an.iter().zip(&mong).filter(|(x, y)| x != y).count();
        println!("áo y {a}–{b}: ẩn {} / {} tam giác, lệch giả định {sai}", an.iter().filter(|&&x| x).count(), an.len());
        assert_eq!(sai, 0);
        assert!(an.iter().any(|&x| x));
    }
    assert!(mat_na_an(&t.mac(), &[]).iter().all(|&x| !x), "không áo → không ẩn");
}

/// Ca ngẫu nhiên: gấu ngẫu nhiên (tránh ngưỡng a+lề, b−lề cách vòng thân < 1 mm), áo nhiễu bán kính ±1.5 mm.
fn ca_ngau_nhien(r: &mut XorShift, than: &gia::ThanGia, le: f32) -> (Manh, Vec<bool>) {
    let gan_vong = |y: f32| (0..64).any(|i| (0.9 + 0.8 * i as f32 / 63.0 - y).abs() < 1e-3);
    loop {
        let a = r.khoang(0.95, 1.35);
        let b = (a + r.khoang(0.1, 0.3)).min(1.62);
        if gan_vong(a + le) || gan_vong(b - le) {
            continue;
        }
        let mut m = ao(a, b);
        for p in &mut m.dinh {
            let q = Vec3::new(p.x, 0.0, p.z).normalize();
            *p += q * r.khoang(-0.0015, 0.0015);
        }
        return (m, tap_gia_dinh(than, a, b, le));
    }
}

#[test]
fn ngau_nhien_hat_giong_dung_100_lap_lai_bit() {
    let t = gia::than_tru();
    let le = ThamSoAn::default().le_mep;
    let mut r = XorShift::moi(SEED);
    for k in 0..12 {
        let (m, mong) = ca_ngau_nhien(&mut r, &t, le);
        let an = mat_na_an(&t.mac(), &[&m]);
        assert_eq!(an, mat_na_an(&t.mac(), &[&m]), "ca {k}: không lặp lại");
        let sai = an.iter().zip(&mong).filter(|(x, y)| x != y).count();
        assert_eq!(sai, 0, "ca {k}: lệch {sai} tam giác");
    }
}

fn quay(y: f32, m: Mat4) -> Mat4 {
    let truc = Vec3::new(0.0, y, 0.0);
    Mat4::from_translation(truc) * m * Mat4::from_translation(-truc)
}

/// 6 tư thế giả của tests/day_ao.rs: nghỉ, cúi 90°, 45°+45°, xoắn 60°, nghiêng 40°, ngửa 50° + xoắn cổ 30°.
fn sau_tu_the() -> Vec<[Mat4; 3]> {
    let (k1, k2, i) = (1.1875, 1.45, Mat4::IDENTITY);
    let cui90 = quay(1.2, Mat4::from_rotation_x(FRAC_PI_2));
    let c45 = quay(k1, Mat4::from_rotation_x(FRAC_PI_4));
    let xoan = quay(k1, Mat4::from_rotation_y(1.05));
    let nghieng = quay(k1, Mat4::from_rotation_z(0.70));
    let ngua = quay(k1, Mat4::from_rotation_x(-0.87));
    vec![[i, i, i], [i, cui90, cui90], [i, c45, c45 * quay(k2, Mat4::from_rotation_x(FRAC_PI_4))],
         [i, xoan, xoan], [i, nghieng, nghieng], [i, ngua, ngua * quay(k2, Mat4::from_rotation_y(0.52))]]
}

/// Nội suy ma trận (quay slerp, dời lerp) từ nghỉ tới tư thế.
fn tron(b: &[Mat4; 3], t: f32) -> [Mat4; 3] {
    [0, 1, 2].map(|k| {
        let (s, r, d) = b[k].to_scale_rotation_translation();
        Mat4::from_scale_rotation_translation(s, Quat::IDENTITY.slerp(r, t), d * t)
    })
}

/// Đỉnh thân + áo ở ma trận `mt` (LBS rồi đẩy áo VAI-2.7, như đường chạy thật).
fn dat_tu_the(t: &gia::ThanGia, m: &Manh, da_ao: &Da, mt: &[Mat4; 3]) -> (Vec<Vec3>, Vec<Vec3>) {
    let (mut than, mut dinh) = (Vec::new(), Vec::new());
    lbs_dinh(&t.dinh, &t.da, mt, &mut than);
    lbs_dinh(&m.dinh, da_ao, mt, &mut dinh);
    DayAoNhanh::moi(&m.dinh, &t.dinh, &t.tam).unwrap().day(&mut dinh, &than, &t.tam, KHOANG_HO);
    (than, dinh)
}

/// Mặt nạ xuất (`thu_mat_na_an_nhieu`: che + kín tầm nhìn ở nghỉ; giao che 6 tư thế nếu `nhieu`).
fn mat_na(t: &gia::ThanGia, m: &Manh, da_ao: &Da, nhieu: bool) -> Vec<bool> {
    let tt: Vec<TuTheAn> = sau_tu_the()
        .iter()
        .map(|mt| { let (than, d) = dat_tu_the(t, m, da_ao, mt); TuTheAn { than, manh: vec![d] } })
        .collect();
    thu_mat_na_an_nhieu(&t.mac(), &[m], if nhieu { &tt } else { &[] }, &ThamSoAn::default()).unwrap()
}

/// Đo ở 6 tư thế + 6 tư thế NỬA ĐƯỜNG (không dùng lúc dựng mặt nạ) cho từng bộ hướng trong `cac` (mặt nạ dựng
/// MỘT lần): trả ([(Σ số đo, % da lộ lớn nhất/ảnh)] theo `cac`, số tam giác ẩn).
fn do_sau_tu_the_cac_huong(m: &Manh, nhieu: bool, in_bang: bool, cac: &[Vec<[f32; 3]>]) -> (Vec<(SoDoDaLo, f64)>, usize) {
    let t = gia::than_tru();
    let da_ao = chuyen_trong_so(m, &t.mac());
    let an = mat_na(&t, m, &da_ao, nhieu);
    let duoi = thu_mat_na_an(&t.mac(), &[m], &ThamSoAn { le_mep: 0.0, ..Default::default() }).unwrap();
    let mut kq = vec![(SoDoDaLo::default(), 0.0f64); cac.len()];
    for (ti, mt) in sau_tu_the().iter().enumerate() {
        for f in [1.0, 0.5] {
            let (than, dinh) = dat_tu_the(&t, m, &da_ao, &tron(mt, f));
            for (k, huong) in cac.iter().enumerate() {
                let s = do_da_lo_huong((&than, &t.tam), &an, &duoi, &[(&dinh, &m.tam)], 256, huong);
                if in_bang && s.da_lo + s.thung > 0 {
                    println!("  tư thế {ti} ×{f}: vùng áo {} px, da lộ {} ({:.4} %), thủng {}", s.vung_ao, s.da_lo, s.phan_tram_da_lo(), s.thung);
                }
                let (tong, lon) = &mut kq[k];
                *lon = lon.max(s.phan_tram_da_lo());
                *tong = SoDoDaLo { vung_ao: tong.vung_ao + s.vung_ao, da_lo: tong.da_lo + s.da_lo, thung: tong.thung + s.thung,
                                 thung_ngoai_ao: tong.thung_ngoai_ao + s.thung_ngoai_ao };
            }
        }
    }
    (kq, an.iter().filter(|&&x| x).count())
}

fn do_sau_tu_the_huong(m: &Manh, nhieu: bool, in_bang: bool, huong: &[[f32; 3]]) -> (SoDoDaLo, f64, usize) {
    let (kq, so_an) = do_sau_tu_the_cac_huong(m, nhieu, in_bang, &[huong.to_vec()]);
    (kq[0].0, kq[0].1, so_an)
}

fn do_sau_tu_the(m: &Manh, nhieu: bool, in_bang: bool) -> (SoDoDaLo, f64, usize) {
    do_sau_tu_the_huong(m, nhieu, in_bang, &HUONG)
}

#[test]
fn sau_tu_the_da_lo_duoi_tieu_chi() {
    for (a, b) in [(1.0, 1.4), (1.2, 1.4)] {
        for nhieu in [false, true] {
            println!("áo y {a}–{b}, mặt nạ {}:", if nhieu { "giao nghỉ + 6 tư thế" } else { "chỉ nghỉ" });
            let (s, lon, so_an) = do_sau_tu_the(&ao(a, b), nhieu, true);
            println!("  ẩn {so_an}/4096 tam giác; tổng 12 ảnh×12 hướng: {:.4} % da lộ (lớn nhất/ảnh {lon:.4} %), vùng áo {} px, thủng {} px",
                     s.phan_tram_da_lo(), s.vung_ao, s.thung);
            // Mặt nạ CHỈ-NGHỈ không còn bảo đảm ở tư thế (dải ẩn hẹp theo hướng nhìn, không còn lề 95 mm): chỉ in số.
            if nhieu {
                assert!(lon < TIEU_CHI_PHAN_TRAM, "da lộ {lon} % ≥ {TIEU_CHI_PHAN_TRAM} %");
                assert_eq!(s.thung, 0, "thủng thân");
            }
        }
    }
    let x = do_sau_tu_the(&ao(1.2, 1.4), true, false);
    assert_eq!(x, do_sau_tu_the(&ao(1.2, 1.4), true, false), "đo không lặp lại");
}

/// Tái hiện ca người kiểm (VAI-2.6 vòng 1–2) + gấu 1.25: 0 điểm ảnh thủng ở cả mặt nạ chỉ-nghỉ và giao
/// (trước vòng 3: 651/574 với áo 1.2–1.4). Áo ngắn khe 5 mm: kín tầm nhìn ở 3° không còn tam giác nào ẩn được
/// (dải giữ lại ≈ 5 mm/tan 3° ≈ 95 mm mỗi đầu ≥ nửa áo 200 mm) — đánh đổi được báo bằng số in ra.
#[test]
fn tai_hien_thung_ngoai_ao_ao_ngan() {
    let mut lech = Vec::new();
    for (a, b) in [(1.2, 1.4), (1.25, 1.4)] {
        for nhieu in [false, true] {
            let (s, _, so_an) = do_sau_tu_the(&ao(a, b), nhieu, false);
            println!("áo {a}–{b}, {}: ẩn {so_an}, thủng {} px", if nhieu { "giao" } else { "chỉ nghỉ" }, s.thung);
            if nhieu {
                lech.push(s.thung);
            }
        }
    }
    assert!(lech.iter().all(|&x| x == 0), "thủng {lech:?}");
}

/// Quét ĐỘ CAO nhìn trên mặt nạ giao: DẢI CHẤM −30°…+45° × 4 phương vị × 6 tư thế × {1, ½} phải 0 px thủng và da
/// lộ < 0,05 % (quyết định người dùng VAI-2.6: 12 hướng chuẩn + dải này; độ dốc ≥ 60° chỉ GHI số, không chấm).
/// Cũng in số tam giác ẩn của bản cũ (bán cầu đầy đủ, `dai_cao` = None) và bản mới, áo dài/ngắn.
#[test]
fn quet_do_cao_nhin_khong_thung() {
    let huong_e = |e: f32| -> Vec<[f32; 3]> {
        [0.0f32, 90.0, 180.0, 270.0]
            .map(|az| { let (e, az) = (e.to_radians(), az.to_radians()); [e.cos() * az.sin(), -e.sin(), e.cos() * az.cos()] })
            .to_vec()
    };
    let t = gia::than_tru();
    for (a, b) in [(1.0, 1.4), (1.2, 1.4)] {
        let cu = ThamSoNhin { dai_cao: None, ..Default::default() };
        let an_cu = thu_mat_na_an_nhin(&t.mac(), &[&ao(a, b)], &[], &ThamSoAn::default(), Some(&cu)).unwrap();
        println!("áo {a}–{b}: ẩn (chỉ nghỉ) bản cũ {} → bản mới {}", an_cu.iter().filter(|&&x| x).count(),
                 mat_na(&t, &ao(a, b), &chuyen_trong_so(&ao(a, b), &t.mac()), false).iter().filter(|&&x| x).count());
        let (mut tong, mut da_lon) = (0, 0.0f64);
        let cham = [45.0f32, 37.0, 30.0, 20.0, 10.0, 0.0, -10.0, -20.0, -30.0];
        let ghi = [60.0f32, 70.0, 80.0, 88.0];
        let cac: Vec<Vec<[f32; 3]>> = cham.iter().chain(&ghi).map(|&e| huong_e(e)).collect();
        let (kq, so_an) = do_sau_tu_the_cac_huong(&ao(a, b), true, false, &cac);
        for (k, (s, lon)) in kq.iter().enumerate() {
            if k < cham.len() {
                println!("CHẤM áo {a}–{b} (ẩn {so_an}) độ cao {}°: thủng {} px (ngoài vùng áo {}), da lộ lớn nhất {lon:.4} %", cham[k], s.thung, s.thung_ngoai_ao);
                tong += s.thung;
                da_lon = da_lon.max(*lon);
            } else {
                println!("GHI SỐ (không chấm) áo {a}–{b} độ cao {}°: thủng {} px, da lộ lớn nhất {lon:.4} %", ghi[k - cham.len()], s.thung);
            }
        }
        assert!(tong == 0 && da_lon < TIEU_CHI_PHAN_TRAM, "áo {a}–{b}: thủng {tong} px, da lộ {da_lon} %");
    }
}

#[test]
fn khong_mat_na_thi_do_thay_da_lo() {
    // Kiểm thước đo: áo lún vào thân 3 mm, không ẩn → phải thấy da lộ.
    let t = gia::than_tru();
    let (dinh, tam) = gia::ong(R_THAN - 0.003, R_THAN - 0.003, 1.0, 1.4, 32, 17);
    let s = do_da_lo((&t.dinh, &t.tam), &[], &[], &[(&dinh, &tam)], 128);
    assert!(s.phan_tram_da_lo() > 50.0, "{s:?}");
    let m = Manh { dinh, tam, ..Default::default() };
    let an = mat_na_an(&t.mac(), &[&m]);
    let s2 = do_da_lo((&t.dinh, &t.tam), &an, &[], &[(&m.dinh, &m.tam)], 128);
    // Lún 3 mm < kc_trong → vùng giữa ẩn hết; còn dải lề gấu (2 cm mỗi đầu) vẫn hiện và vẫn xuyên áo.
    println!("áo lún 3 mm: không ẩn {:.2} %, có ẩn {:.2} % da lộ", s.phan_tram_da_lo(), s2.phan_tram_da_lo());
    assert!(s2.da_lo < s.da_lo / 2, "{s2:?}");
}

#[test]
fn toc_do_than_day() {
    // Thân ống dày 256×256 vòng (130k tam giác) + áo 128×65 đỉnh (16k tam giác).
    let (dinh, tam) = gia::ong(R_THAN, R_THAN, 0.9, 1.7, 256, 257);
    let t0 = gia::than_tru();
    let than = gia::ThanGia { dinh, tam, ..t0 };
    let (d, ta) = gia::ong(R_THAN + 0.005, R_THAN + 0.005, 1.0, 1.4, 128, 65);
    let m = Manh { dinh: d, tam: ta, ..Default::default() };
    let bd = Instant::now();
    let an = mat_na_an(&than.mac(), &[&m]);
    let ms = bd.elapsed().as_secs_f64() * 1e3;
    println!("thân {} tam giác, áo {} tam giác: {ms:.1} ms, ẩn {}", than.tam.len(), m.tam.len(), an.iter().filter(|&&x| x).count());
    assert!(an.iter().any(|&x| x));
}

#[test]
fn dau_vao_hong_tra_loi() {
    let t = gia::than_tru();
    let mut m = ao(1.0, 1.4);
    m.dinh[3] = Vec3::new(f32::NAN, 1.2, 0.0);
    assert!(thu_mat_na_an(&t.mac(), &[&m], &ThamSoAn::default()).is_err());
    let m2 = ao(1.0, 1.4);
    let ts = ThamSoAn { le_mep: f32::NAN, ..Default::default() };
    assert!(thu_mat_na_an(&t.mac(), &[&m2], &ts).is_err());
    let sai = ThamSoNhin { goc_sat: 0.0, ..Default::default() };
    assert!(thu_mat_na_an_nhin(&t.mac(), &[&m2], &[], &ThamSoAn::default(), Some(&sai)).is_err());
}

