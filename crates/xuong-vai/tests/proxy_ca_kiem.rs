//! VAI-3.2 — tái hiện ca người kiểm vòng 1 (hạt giống MỚI, lưới tự dựng): tấm hở nhiễu có góc (đỉnh lệch ±40 %
//! ô, đường chéo ngẫu nhiên; phẳng / sóng 0,05 / chia bất đối xứng), có lỗ (xoá 6 % tam giác), tam giác rời
//! (đỉnh trùng, không hàn), bộ nhiều hình (cầu + ống kín nắp + tấm nhiễu + váy sóng), lưới bẩn (suy biến, đỉnh
//! mồ côi, đỉnh trùng). Tiêu chí: proxy ≤ 5000 đỉnh, lệch nghỉ < 1 mm; lưới bẩn → lỗi/cảnh báo rõ; tam giác đều.
//! Ca nặng (bộ ≥ 531k tam giác): `cargo test -p xuong-vai --release --test proxy_ca_kiem -- --ignored --nocapture`.

use std::f32::consts::{PI, TAU};
use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_va_cham::gia::XorShift;
use xuong_vai::gia;
use xuong_vai::kieu::Manh;
use xuong_vai::lam_deu::{chat_luong, ChatLuongTam};
use xuong_vai::proxy::{lech_nghi, thu_dung_proxy, BaoCaoProxy};

const HAT: u64 = 0x5632_7a11_c0de;

/// Tấm nx × ny đỉnh trên [0, 1.2] × [0, 0.8]; nhiễu ±`nhieu` ô; sóng biên độ `song`; `lech` = chia bất đối xứng.
fn tam_nhieu(nx: usize, ny: usize, nhieu: f32, song: f32, lech: bool, seed: u64) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut r = XorShift::moi(seed);
    let mut dinh = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            // Nhiễu (theo ô tham số, trước khi uốn) mọi đỉnh trừ 4 góc: đỉnh mép lệch dọc mép ±nhieu ô và vuông
            // góc ±nhieu/2 ô (mép răng cưa, vẫn nằm trong miền).
            let (mx, my) = (i == 0 || i == nx - 1, j == 0 || j == ny - 1);
            let fx = if mx && my { 0.0 } else if mx { 0.5 } else { 1.0 };
            let fy = if mx && my { 0.0 } else if my { 0.5 } else { 1.0 };
            let ju = r.khoang(-nhieu, nhieu) * fx / (nx - 1) as f32;
            let jv = r.khoang(-nhieu, nhieu) * fy / (ny - 1) as f32;
            let (mut u, mut v) = ((i as f32 / (nx - 1) as f32 + ju).clamp(0.0, 1.0), (j as f32 / (ny - 1) as f32 + jv).clamp(0.0, 1.0));
            if lech {
                (u, v) = (u * u * 0.6 + u * 0.4, v.powf(1.4));
            }
            let (x, y) = (u * 1.2, v * 0.8);
            dinh.push(Vec3::new(x, y + 0.5, song * (7.0 * x).sin() * (5.0 * y).cos()));
        }
    }
    let mut tam = Vec::with_capacity(2 * (nx - 1) * (ny - 1));
    for j in 0..ny as u32 - 1 {
        for i in 0..nx as u32 - 1 {
            let (a, b, c, d) = (j * nx as u32 + i, j * nx as u32 + i + 1, (j + 1) * nx as u32 + i, (j + 1) * nx as u32 + i + 1);
            if r.khoang(0.0, 1.0) < 0.5 { tam.extend([[a, b, d], [a, d, c]]) } else { tam.extend([[a, b, c], [b, d, c]]) }
        }
    }
    (dinh, tam)
}

fn manh(ten: &str, (dinh, tam): (Vec<Vec3>, Vec<[u32; 3]>)) -> Manh {
    Manh { ten: ten.into(), dinh, tam, ..Default::default() }
}

/// Cầu UV kín bán kính r tâm c.
fn cau(c: Vec3, r: f32, nk: usize, nv: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut dinh = vec![c + Vec3::Y * r, c - Vec3::Y * r];
    for k in 1..nk {
        let th = PI * k as f32 / nk as f32;
        (0..nv).for_each(|j| {
            let g = TAU * j as f32 / nv as f32;
            dinh.push(c + r * Vec3::new(th.sin() * g.sin(), th.cos(), th.sin() * g.cos()));
        });
    }
    let id = |k: usize, j: usize| (2 + (k - 1) * nv + j % nv) as u32;
    let mut tam = Vec::new();
    for j in 0..nv {
        tam.push([0, id(1, j), id(1, j + 1)]);
        tam.push([1, id(nk - 1, j + 1), id(nk - 1, j)]);
        for k in 1..nk - 1 {
            tam.extend([[id(k, j), id(k + 1, j), id(k + 1, j + 1)], [id(k, j), id(k + 1, j + 1), id(k, j + 1)]]);
        }
    }
    (dinh, tam)
}

/// Ống kín hai nắp (quạt quanh tâm nắp).
fn ong_kin(nv: usize, nt: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut dinh, mut tam) = gia::ong(0.08, 0.08, -0.5, 0.0, nv, nt);
    let (c0, c1) = (dinh.len() as u32, dinh.len() as u32 + 1);
    dinh.extend([Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 0.0, 0.0)]);
    let tren = ((nt - 1) * nv) as u32;
    for j in 0..nv as u32 {
        tam.push([(j + 1) % nv as u32, j, c0]);
        tam.push([tren + j, tren + (j + 1) % nv as u32, c1]);
    }
    (dinh, tam)
}

fn gop(ds: Vec<(Vec<Vec3>, Vec<[u32; 3]>)>) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut d, mut t) = (Vec::new(), Vec::new());
    for (dd, tt) in ds {
        let o = d.len() as u32;
        t.extend(tt.iter().map(|x| x.map(|i| i + o)));
        d.extend(dd);
    }
    (d, t)
}

fn xoa_tam(m: &mut Manh, ti_le: f32, seed: u64) {
    let mut r = XorShift::moi(seed);
    m.tam.retain(|_| r.khoang(0.0, 1.0) >= ti_le);
    // Đỉnh chỉ thuộc tam giác đã xoá → mồ côi: bỏ khỏi ca (ca người kiểm đo lỗ, không đo mồ côi).
    let mut dung = vec![u32::MAX; m.dinh.len()];
    m.tam.iter().flatten().for_each(|&i| dung[i as usize] = 0);
    let mut d = Vec::new();
    for (i, p) in m.dinh.iter().enumerate() {
        if dung[i] == 0 {
            dung[i] = d.len() as u32;
            d.push(*p);
        }
    }
    m.tam.iter_mut().for_each(|t| *t = t.map(|i| dung[i as usize]));
    m.dinh = d;
}

fn tach_roi(m: &Manh) -> Manh {
    let dinh: Vec<Vec3> = m.tam.iter().flat_map(|t| t.map(|i| m.dinh[i as usize])).collect();
    let tam = (0..m.tam.len() as u32).map(|k| [3 * k, 3 * k + 1, 3 * k + 2]).collect();
    Manh { ten: "roi".into(), dinh, tam, ..Default::default() }
}

/// Dựng + đo; kiểm ≤ 5000 đỉnh và lệch < 1 mm. Trả (lệch mm, chất lượng, báo cáo).
fn do_ca(ten: &str, m: &Manh) -> (f32, ChatLuongTam, BaoCaoProxy) {
    let t0 = Instant::now();
    let (p, bc) = thu_dung_proxy(m, 5000).unwrap_or_else(|e| panic!("{ten}: {e}"));
    let s = t0.elapsed().as_secs_f64();
    let l = lech_nghi(m, &p) * 1e3;
    let cl = chat_luong(&p.dinh, &p.tam);
    println!("{ten}: {} tg → proxy {} đỉnh, {s:.2} s; lệch nghỉ {l:.4} mm; {cl:?}; cảnh báo {:?}", m.tam.len(), p.dinh.len(), bc.canh_bao());
    assert!(p.dinh.len() <= 5000, "{ten}: {} đỉnh", p.dinh.len());
    assert!(l < 1.0, "{ten}: lệch nghỉ {l} mm");
    (l, cl, bc)
}

/// Tam giác proxy phải đều: đo thật, ngưỡng đặt dưới mức đạt được của mọi ca (xem in số).
fn kiem_deu(ten: &str, cl: &ChatLuongTam) {
    assert!(cl.goc_min_do >= 5.0 && cl.goc_min_p1_do >= 20.0 && cl.ti_le_canh_tb <= 1.4, "{ten}: tam giác không đều {cl:?}");
}

#[test]
fn tam_ho_nhieu_co_goc() {
    for (k, (nx, ny, song, lech)) in [(150, 100, 0.0, false), (150, 100, 0.05, false), (150, 100, 0.0, true), (220, 160, 0.0, true)].into_iter().enumerate() {
        let m = manh("tam", tam_nhieu(nx, ny, 0.4, song, lech, HAT + k as u64));
        let (_, cl, _) = do_ca(&format!("tấm {nx}×{ny} sóng {song} lệch {lech}"), &m);
        kiem_deu("tấm", &cl);
    }
}

#[test]
fn co_lo_va_tam_giac_roi() {
    let mut m = manh("lo", tam_nhieu(150, 100, 0.4, 0.02, false, HAT + 10));
    xoa_tam(&mut m, 0.06, HAT + 11);
    let (_, cl, bc) = do_ca("có lỗ 6 %", &m);
    assert!(bc.so_lo_lap > 0);
    kiem_deu("có lỗ", &cl);
    let r = tach_roi(&manh("g", tam_nhieu(121, 101, 0.4, 0.03, false, HAT + 12)));
    assert_eq!(r.dinh.len(), 72_000);
    let (_, cl, bc) = do_ca("tam giác rời 72k đỉnh", &r);
    assert!(bc.so_dinh_trung > 0 && !bc.canh_bao().is_empty(), "đỉnh trùng phải được báo");
    kiem_deu("tam giác rời", &cl);
}

#[test]
fn bo_nhieu_hinh_nho() {
    let m = manh("bo", gop(vec![cau(Vec3::new(0.0, 1.5, 0.5), 0.12, 60, 80), ong_kin(120, 80), tam_nhieu(120, 80, 0.4, 0.03, true, HAT + 20), gia::ong(0.25, 0.105, 0.6, 1.0, 160, 80)]));
    let (_, cl, _) = do_ca("bộ nhiều hình", &m);
    kiem_deu("bộ nhiều hình", &cl);
}

#[test]
fn luoi_ban_bao_loi_hoac_canh_bao() {
    let (mut dinh, mut tam) = tam_nhieu(120, 80, 0.3, 0.0, false, HAT + 30);
    // Suy biến chỉ số + diện tích 0 + đỉnh trùng (tam giác phụ dùng bản sao vị trí).
    let n = dinh.len() as u32;
    dinh.extend([dinh[5], dinh[6], (dinh[5] + dinh[6]) * 0.5]);
    tam.extend([[7, 7, 8], [5, 6, n + 2], [n, n + 1, 200]]);
    let m = Manh { ten: "ban".into(), dinh: dinh.clone(), tam: tam.clone(), ..Default::default() };
    let (p, bc) = thu_dung_proxy(&m, 5000).unwrap();
    println!("lưới bẩn: {:?}", bc.canh_bao());
    assert!(bc.so_tam_suy_bien >= 1 && bc.so_tam_dien_tich_0 >= 1 && bc.so_dinh_trung >= 2, "{bc:?}");
    assert!(lech_nghi(&m, &p) < 1e-3);
    // Đỉnh mồ côi xa 5 m → LỖI nêu rõ.
    dinh.push(Vec3::new(5.0, 2.0, 1.0));
    let e = thu_dung_proxy(&Manh { ten: "mo_coi".into(), dinh, tam, ..Default::default() }, 5000).unwrap_err();
    println!("lỗi: {e}");
    assert!(e.contains("mồ côi"));
}

#[test]
fn lap_lai_bit_ca_kiem() {
    let m = manh("tam", tam_nhieu(150, 100, 0.4, 0.05, true, HAT + 40));
    let (a, b) = (thu_dung_proxy(&m, 5000).unwrap().0, thu_dung_proxy(&m, 5000).unwrap().0);
    assert_eq!(a, b);
}

#[test]
#[ignore = "nặng: bộ ≥ 531k tam giác, tấm 300×250; chạy --release"]
fn ca_nang_release() {
    for (k, (nx, ny)) in [(300, 200), (300, 250)].into_iter().enumerate() {
        let m = manh("tam", tam_nhieu(nx, ny, 0.4, 0.0, k == 1, HAT + 50 + k as u64));
        kiem_deu("tấm lớn", &do_ca(&format!("tấm {nx}×{ny}"), &m).1);
    }
    let m = manh("bo", gop(vec![cau(Vec3::new(0.0, 1.5, 0.5), 0.12, 200, 300), ong_kin(400, 300), tam_nhieu(400, 300, 0.4, 0.03, true, HAT + 60), gia::ong(0.25, 0.105, 0.6, 1.0, 400, 280)]));
    assert!(m.tam.len() >= 531_000);
    let t0 = Instant::now();
    let (_, cl, _) = do_ca("bộ lớn nhiều hình", &m);
    assert!(t0.elapsed().as_secs_f64() < 5.0);
    kiem_deu("bộ lớn", &cl);
}
