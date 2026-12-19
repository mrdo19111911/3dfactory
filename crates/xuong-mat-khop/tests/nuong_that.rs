//! MAT-7.2 trên dữ liệu thật (Antonia, dáng gốc, MẶT PHIM 9 nguồn + phối hợp 6.3 — `tron_mat`, như `tron_that`).
//! Đo: 52 Hinh tên ARKit; thời gian nướng; rig game vs rig phim ở w = 1 từng núm (≤ 0,05 mm, trừ jaw*/eyeLook*
//! vẫn in); xương thật giữ lại; SÀN biên độ theo vùng + đúng hướng + kiểm hình học (`xuong_mat::san_do`, quyết định
//! 2026-12-11 thay "≥ Python") đo trên đường chạy game; biên độ Python (`vang_mat.npz`) chỉ in để chẩn đoán.
//! Roll chấm bằng DIỆN TÍCH môi đỏ nhìn thẳng như MAT-5.6 (`do_moi::BoDo`, môi đỏ = phần thấy lúc nghỉ; quyết định
//! người dùng 2026-12-10); phép mốc của `san_mieng` cho Roll chỉ in để chẩn đoán.
//! Thời gian = trung vị 5 lần `nuong` trên `BoTron` đã dựng (in thêm tổng kể cả `BoTron::moi` + hình sửa phối hợp).
//! Chạy: `cargo test -p xuong-mat-khop --offline --release --test nuong_that -- --nocapture`.

#[path = "../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
#[path = "../../xuong-mat-vung/tests/do_cat/mod.rs"]
#[allow(dead_code, unused_imports)]
mod do_cat;
#[path = "../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
#[path = "../../xuong-mat-vung/tests/do_moi/mod.rs"]
#[allow(dead_code)]
mod do_moi;
mod dung;
mod kiem_hinh;
#[path = "../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;
#[allow(dead_code)]
mod nap_phoi;
#[path = "../../xuong-mat-vung/tests/nap_moi/mod.rs"]
#[allow(dead_code)]
mod nap_moi;
#[allow(dead_code)]
mod tron_mat;

use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{bang_nguong, Nguong};
use xuong_mat::gia_tron::Lcg;
use xuong_mat::kieu::{Muc, NutArkit, TrongNut, VaoVung, TEN_ARKIT};
use xuong_mat::nuong::{chay_game, la_nut_xuong, nuong, nut_nen};
use xuong_mat::san_do::{BoDoSan, HamDo, VaoSan};
use xuong_mat::{BoTron, HeSua, MatGame};

const NGUONG_MM: f32 = 0.05;
const NGUONG_MS: f64 = 300.0;

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

fn mot(i: usize, k: f32) -> TrongNut {
    let mut w = [0.0; 52];
    w[i] = k;
    w
}

/// Biên độ Python (mm) ở dáng gốc, w = 1 của 37 núm cũ: (tên, dời max mọi đỉnh); và số đỉnh Python.
fn bien_do_python() -> Option<(Vec<(String, f64)>, usize)> {
    let v = xuong_vang::nap::nap("mat", "vang_mat").expect("đọc vang_mat.npz")?;
    let (ten, gt) = (v.chuoi("vao.ten_lai").expect("ten_lai"), v.f64("vao.gia_tri").expect("gia_tri"));
    let so_dang = v.chuoi("vao.dang.ten").expect("dáng").len();
    let nen = v.f64("vao.nen").expect("nen");
    let n = nen.len() / 3 / so_dang;
    let g = gt.iter().position(|&x| x == 1.0).expect("giá trị 1");
    let (ct, cs, dinh) = (v.i64("ra.con_tro").expect("con_tro"), v.i64("ra.chi_so").expect("chi_so"), v.f64("ra.dinh").expect("dinh"));
    let bd = ten.iter().enumerate().map(|(k, t)| {
        let l = k * gt.len() + g; // dáng 0
        let mx = (ct[l] as usize..ct[l + 1] as usize).map(|j| {
            let i = cs[j] as usize;
            (0..3).map(|c| (dinh[3 * j + c] - nen[3 * i + c]).powi(2)).sum::<f64>().sqrt()
        }).fold(0.0, f64::max);
        (t.clone(), mx * 1e3)
    }).collect();
    Some((bd, n))
}

/// Chấm sàn/hướng/kiểm 52 núm qua `chay_game`; in bảng (kèm biên độ max và Python để chẩn đoán); trả (núm trượt,
/// điểm khe mouthClose PHIM trượt trên chéo/trên chéo).
fn cham_san(m: &tron_mat::MatPhim, g: &MatGame, bien: &[f64], bt: &mut BoTron) -> (Vec<String>, Vec<String>) {
    let (nen, n) = (&m.nen, m.nen.len());
    let la_da = m.ca.la_da();
    let la = |l: i64| m.ca.loai.iter().map(|&x| x == l).collect::<Vec<bool>>();
    let (la_mat, la_luoi, la_rang) = (la(1), la(2 + 1), la(2));
    // Hàm: bản lề = đầu xương game do jawOpen lái; mép răng cửa dưới = đỉnh răng gần đuôi xương (đuôi = mép răng
    // cửa dưới, MAT-5.7); mép trên = đỉnh THẤP nhất của răng KHÔNG theo hàm (da game 0) trong cột ±3 mm (x, z)
    // quanh mép dưới (như `mep_khoi` của MAT-5.7: điểm cực dưới của dải trước răng trên).
    let ham = g.bang.dong.iter().find(|d| d.0 == NutArkit::JawOpen).map(|d| &g.xuong[d.1 as usize]).map(|x| {
        let mep = x.duoi.vi_tri(nen);
        let duoi = (0..n).filter(|&k| la_rang[k]).min_by(|&a, &b| nen[a].distance(mep).total_cmp(&nen[b].distance(mep))).expect("răng dưới");
        let p = nen[duoi];
        let tren = (0..n)
            .filter(|&k| la_rang[k] && g.da.hang(k).1.iter().all(|&w| w == 0.0) && (nen[k].x - p.x).abs() <= 3e-3 && (nen[k].z - p.z).abs() <= 3e-3)
            .min_by(|&a, &b| nen[a].y.total_cmp(&nen[b].y))
            .expect("răng trên");
        HamDo { ban_le: x.dau.vi_tri(nen), rang_duoi: duoi as u32, rang_tren: tren as u32 }
    });
    let mut bo = BoDoSan::moi(VaoSan { nen, la_da: &la_da, la_mat: &la_mat, la_luoi: &la_luoi, moc: &m.ca.du.moc, ham }).expect("bộ đo sàn");
    // W chung với vùng mày (MAT-7.2): cùng hàm `san_do::rong_khe_mat`, cùng hai điểm (hai đầu chuỗi mí trên của khớp).
    let du = nap_phoi::nap().expect("nạp khớp rigify");
    let vao_vung = VaoVung { luoi: &du.du.nv, nen_goc: nen, l3: &[], nhom: &du.du.nhom, khop: &du.du.khop, muc: Muc::Phim };
    println!("W theo mốc NGUON (chỉ in): {:.2}/{:.2} mm", bo.kt.rong_khe_mat[0] * 1e3, bo.kt.rong_khe_mat[1] * 1e3);
    bo.dat_rong_khe_mat(xuong_mat_vung::may::rong_khe_hai_ben(&vao_vung).expect("W theo khớp"));
    let kt = bo.kt;
    println!("kích thước nghỉ (mm): khe mắt cao {:.2}/{:.2}, rộng {:.2}/{:.2}; mày–mí {:.2}/{:.2}; miệng {:.2}; cánh mũi {:.2}",
        kt.cao_khe_mat[0] * 1e3, kt.cao_khe_mat[1] * 1e3, kt.rong_khe_mat[0] * 1e3, kt.rong_khe_mat[1] * 1e3,
        kt.may_mi[0] * 1e3, kt.may_mi[1] * 1e3, kt.rong_mieng * 1e3, kt.rong_mui * 1e3);
    // Roll: bộ đo diện tích MAT-5.6 trên CÙNG lưới nghỉ (dựng vùng môi chỉ để lấy hệ toạ độ môi `HinhMoi`).
    let ca_moi = do_moi::ca::dung(1.0, Vec3::ZERO).expect("ca môi");
    assert!(lech(&ca_moi.nv.dinh, nen) < 1e-7, "lưới nghỉ môi khác lưới nuong");
    let bo_moi = do_moi::BoDo::moi(&ca_moi.nv.dinh, &ca_moi.tam_da, &ca_moi.h);
    let san_roll = match bang_nguong()[NutArkit::MouthRollUpper.chi_so()].chinh.nguong {
        Nguong::ItNhat(x) => x,
        x => panic!("ngưỡng Roll {x:?}"),
    };
    let py: Vec<(String, f64)> = bien_do_python().map(|x| x.0).unwrap_or_default();
    let (mut goc_j, mut a, mut b) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    chay_game(g, nen, &mot(NutArkit::JawOpen.chi_so(), 1.0), &mut goc_j).expect("game");
    println!("{:<19} {:<30} {:>8} {:>8} {:>6} {:<34} {:>8} {:>9} {:>8} {:>8} KQ",
        "núm", "đại lượng sàn", "giá trị", "sàn", "cos", "kiểm hình học", "kiểm", "ngưỡng", "max mm", "Python");
    let mut truot = Vec::new();
    for k in NutArkit::tat_ca() {
        let mut w = mot(k.chi_so(), 1.0);
        let goc: &[Vec3] = if let Some(c) = nut_nen(k) {
            w[c.chi_so()] = 1.0;
            &goc_j
        } else {
            nen
        };
        chay_game(g, nen, &w, &mut b).expect("game");
        let mut s = bo.do_nut(k, goc, &b).unwrap_or_else(|e| panic!("đo {}: {e}", k.ten()));
        if matches!(k, NutArkit::MouthRollUpper | NutArkit::MouthRollLower) {
            let pt = bo_moi.do_nut(k, &b).chinh;
            println!("chẩn đoán {}: phép mốc {:.3} / sàn mốc {:.3} mm (không chấm)", k.ten(), s.gia_tri, s.san);
            (s.do_gi, s.don_vi, s.gia_tri, s.san) = ("diện tích môi đỏ giảm (MAT-5.6)", "%", pt, san_roll);
        }
        let ky = |x: bool| if x { "" } else { "✗" };
        let kq = format!("{}{}{}", ky(s.dat_san()).replace('✗', "SÀN "), ky(s.dat_huong()).replace('✗', "HƯỚNG "), ky(s.dat_kiem()).replace('✗', "KIỂM"));
        let p = py.iter().find(|x| x.0 == k.ten()).map_or("—".to_string(), |x| format!("{:.2}", x.1));
        let tran = s.tran.map_or(String::new(), |t| format!("–{t:.1}"));
        println!("{:<19} {:<30} {:>8.3} {:>8} {:>6.2} {:<34} {:>8.3} {:>9} {:>8.2} {:>8} {}", k.ten(), s.do_gi, s.gia_tri,
            format!("{:.2}{tran}{}", s.san, s.don_vi), s.cos, s.kiem_gi, s.kiem,
            format!("{}{:.3}", if s.kiem_nguong.1 { "≥" } else { "≤" }, s.kiem_nguong.0), bien[k.chi_so()], p, if s.dat() { "đạt" } else { kq.trim() });
        println!("DO san_{}_{}={:.3} {}", k.ten(), if s.dat() { "dat" } else { "truot" }, s.gia_tri, s.don_vi);
        if !s.dat() {
            truot.push(format!("{} ({})", k.ten(), kq.trim()));
        }
    }
    // Chẩn đoán cheekPuff: mốc má dưới và đỉnh da dời nhiều nhất.
    chay_game(g, nen, &mot(NutArkit::CheekPuff.chi_so(), 1.0), &mut a).expect("game");
    let lon = (0..n).filter(|&k| la_da[k]).max_by(|&x, &y| (a[x] - nen[x]).length().total_cmp(&(a[y] - nen[y]).length())).expect("da");
    for t in ["ma_duoi_t", "ma_duoi_p", "khoe_mieng_t", "stomion"] {
        let i = bo.dinh(t).expect("mốc") as usize;
        println!("chẩn đoán cheekPuff: mốc {t} tại {:.1?} mm dời {:.2?} mm", nen[i] * 1e3, (a[i] - nen[i]) * 1e3);
    }
    println!("chẩn đoán cheekPuff: đỉnh dời max tại {:.1?} mm, dời {:.2?} mm", nen[lon] * 1e3, (a[lon] - nen[lon]) * 1e3);
    // Tham khảo quy ước ARKit: tongueOut một mình (jawOpen = 0) trên đường game.
    chay_game(g, nen, &mot(NutArkit::TongueOut.chi_so(), 1.0), &mut a).expect("game");
    let ra = (0..n).filter(|&k| la_luoi[k]).map(|k| a[k].z - nen[k].z).fold(0.0f32, f32::max);
    println!("tham khảo: tongueOut = 1, jawOpen = 0 (game): lưỡi ra trước max {:.2} mm (MAT-1.5 phụ: ≤ 2 mm; cần chặn ở runtime theo độ há)", ra * 1e3);
    let (kq_khe, rong, k0) = kiem_hinh::khe_close::do_khe(&bo, bt, g, nen);
    let truot_khe = kiem_hinh::khe_close::truot_khe(&kq_khe, rong, k0);
    let truot_phim = kiem_hinh::khe_close::truot_phim(&kq_khe, rong, k0);
    kiem_hinh::khe_close::so_khop_cheo(&bo, bt, g, nen, &m.ca.du.tam_da, &la_da);
    // PHIM (2026-12-12, núm dẫn xuất `tron_doi`: mức khép = Close/jaw theo ARKit): CHẤM Close ≥ jaw ở 4 mức hàm.
    println!("DO khe_close_phim_truot={} diem", truot_phim.len());
    println!("khe mouthClose PHIM (chéo + trên chéo, CHẤM): {} điểm lệch ngưỡng {truot_phim:?}", truot_phim.len());
    // CHỈ IN (MAT-7.2 mức hàm, TỒN 2026-12-12): GAME 52 hình tuyến tính giữ nướng cũ (jaw 1); chéo lệch
    // 0,64/0,89/0,64/0,03 mm; khớp 4 mức chéo thì 0,5 còn 0,57 mm và xuyên ở (1, 1).
    println!("khe mouthClose GAME theo mức hàm (đường chéo, CHƯA CHẤM): {} điểm lệch ngưỡng {truot_khe:?}", truot_khe.len());
    println!("DO nuong_san_nut_dat={} /52", 52 - truot.len());
    println!("sàn + hướng + kiểm: {}/52 đạt; trượt: {truot:?}", 52 - truot.len());
    (truot, truot_phim)
}

/// Hình game đổi bao nhiêu (mm, max mọi núm/đỉnh) giữa nướng có đổi biến Close (`g`) và nướng cũ (tắt đổi biến).
fn doi_hinh_game(bo: &mut BoTron, g: &MatGame, n: usize) -> f32 {
    let doi = bo.doi_bien().to_vec();
    bo.dat_doi_bien(&[]);
    let cu = nuong(bo).expect("nướng cũ");
    bo.dat_doi_bien(&doi);
    let dac = |h: &xuong_kieu::kieu::Hinh| {
        let mut d = vec![Vec3::ZERO; n];
        h.chi_so.iter().zip(&h.delta).for_each(|(&i, v)| d[i as usize] = *v);
        d
    };
    let mm = g.hinh.iter().zip(&cu.hinh).map(|(a, b)| lech(&dac(a), &dac(b))).fold(0.0f32, f32::max) * 1e3;
    let c = NutArkit::MouthClose.chi_so();
    println!("DO hinh_game_doi_mm={mm:.6} mm (mouthClose {:.6} mm); bảng lái giống: {}", lech(&dac(&g.hinh[c]), &dac(&cu.hinh[c])) * 1e3, g.bang.dong == cu.bang.dong);
    mm
}

#[test]
fn nuong_mat_phim() {
    let Some(m) = tron_mat::dung_mat() else { return };
    let (nen, n) = (&m.nen, m.nen.len());
    let vung = tron_mat::vung9();
    let t = Instant::now();
    let mut bo = BoTron::moi(&vung, &m.ra, nen).expect("dựng BoTron");
    bo.them_sua(&m.phoi, HeSua::TheGioi).expect("hình sửa phối hợp");
    let dung_ms = t.elapsed().as_secs_f64() * 1e3;
    // 1. Thời gian.
    let mut ms = Vec::new();
    let mut g = nuong(&mut bo).expect("nướng");
    for _ in 0..5 {
        let t = Instant::now();
        g = nuong(&mut bo).expect("nướng");
        ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    ms.sort_by(f64::total_cmp);
    let tv = ms[2];
    let doi_game = doi_hinh_game(&mut bo, &g, n);
    println!("DO nuong_ms_trung_vi={tv:.1} ms");
    println!("DO nuong_ms_max={:.1} ms", ms[4]);
    println!("DO dung_botron_ms={dung_ms:.1} ms");
    println!("{n} đỉnh; dựng BoTron + phối hợp {dung_ms:.1} ms; nướng 5 lần: trung vị {tv:.1} / max {:.1} ms; tổng (dựng + nướng) {:.1} ms", ms[4], dung_ms + tv);
    // 2. Tên + xương thật.
    let ten: Vec<&str> = g.hinh.iter().map(|h| h.ten.as_str()).collect();
    let du_ten = ten == TEN_ARKIT.to_vec();
    let tong_w = (0..n).map(|i| g.da.hang(i).1.iter().sum::<f32>()).fold(0.0, f32::max);
    println!("52 Hinh tên ARKit: {du_ten}; xương thật: {:?}; bảng lái {} dòng; da {} mục, Σ trọng số/đỉnh max {tong_w:.4}",
        g.xuong.iter().map(|x| x.ten.as_str()).collect::<Vec<_>>(), g.bang.dong.len(), g.da.xuong.len());
    // 3. Game vs phim ở w = 1 (+ w = 0,5 tham khảo) + biên độ.
    let (mut a, mut b) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    let (mut sai, mut bien) = (Vec::new(), vec![0.0f64; 52]);
    println!("{:<20} {:>8} {:>10} {:>10} {:>9}", "núm", "số đỉnh", "lệch w=1", "lệch w=.5", "biên độ");
    let mut goc_j = vec![Vec3::ZERO; n];
    chay_game(&g, nen, &mot(NutArkit::JawOpen.chi_so(), 1.0), &mut goc_j).expect("game");
    let kh = kiem_hinh::KiemHinh::moi(nen, &m.ca.du.tam_da, &m.ca.la_da());
    let mut te_hon = Vec::new();
    for k in NutArkit::tat_ca() {
        let i = k.chi_so();
        let nen_k = nut_nen(k).map(|c| c.chi_so());
        let w_k = |x: f32| {
            let mut w = mot(i, x);
            nen_k.iter().for_each(|&c| w[c] = 1.0);
            w
        };
        bo.chay(&w_k(1.0), &mut a).expect("chạy");
        chay_game(&g, nen, &w_k(1.0), &mut b).expect("game");
        let l1 = lech(&a, &b) * 1e3;
        if let Err(e) = kh.so(k.ten(), &a, &b) {
            te_hon.push(e);
        }
        bien[i] = (lech(&b, if nen_k.is_some() { &goc_j } else { nen }) * 1e3) as f64;
        bo.chay(&w_k(0.5), &mut a).expect("chạy");
        chay_game(&g, nen, &w_k(0.5), &mut b).expect("game");
        let l5 = lech(&a, &b) * 1e3;
        let xuong = la_nut_xuong(k);
        if !xuong && l1 > NGUONG_MM {
            sai.push((k.ten(), l1));
        }
        let ghi = if xuong { "  (xương thật)" } else if nen_k.is_some() { "  (trên jawOpen = 1)" } else { "" };
        println!("DO bien_do_{}_mm={:.3} mm", k.ten(), bien[i]);
        println!("DO game_vs_phim_{}_w1_mm={l1:.5} mm", k.ten());
        println!("{:<20} {:>8} {l1:>10.5} {l5:>10.4} {:>9.3}{ghi}", k.ten(), g.hinh[i].chi_so.len(), bien[i]);
    }
    let max_khong_xuong = NutArkit::tat_ca().filter(|k| !la_nut_xuong(*k)).map(|k| k.chi_so()).count();
    println!("DO game_vs_phim_so_nut_vuot={} nut", sai.len());
    println!("game vs phim w=1: {} / {max_khong_xuong} núm (không kể jaw*/eyeLook*) vượt {NGUONG_MM} mm: {sai:?}", sai.len());
    let mut gg = Lcg(17);
    for tran in [1.0f32, 0.5, 0.2] {
        let mut lon = 0.0f32;
        for _ in 0..20 {
            let w: TrongNut = std::array::from_fn(|_| gg.f() * tran);
            bo.chay(&w, &mut a).expect("chạy");
            chay_game(&g, nen, &w, &mut b).expect("game");
            lon = lon.max(lech(&a, &b));
        }
        println!("tham khảo: game vs phim ở 20 tổ hợp 52 núm w ∈ [0, {tran}]: max {:.3} mm (không chấm)", lon * 1e3);
    }
    // 4. Sàn biên độ + hướng + kiểm hình học trên ĐƯỜNG CHẠY GAME (Python chỉ in để chẩn đoán).
    let (truot, truot_phim) = cham_san(&m, &g, &bien, &mut bo);
    assert!(du_ten, "tên 52 Hinh");
    assert!(te_hon.is_empty(), "kiểm hình học: game tệ hơn phim ({}): {te_hon:?}", te_hon.len());
    assert!(sai.is_empty(), "game vs phim vượt {NGUONG_MM} mm: {sai:?}");
    assert!(truot.is_empty(), "trượt sàn/hướng/kiểm: {truot:?}");
    assert!(truot_phim.is_empty(), "khe mouthClose phim Close ≥ jaw: {truot_phim:?}");
    assert!(doi_game <= 1e-3, "hình game đổi {doi_game} mm do đổi biến Close");
    if !cfg!(debug_assertions) {
        assert!(tv <= NGUONG_MS, "nướng {tv} ms > {NGUONG_MS}");
    }
}
