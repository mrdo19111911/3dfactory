//! MAT-9.2 trên MẶT PHIM thật (Antonia, 9 nguồn + hình sửa phối hợp, qua `BoTron::chay`):
//! - tương quan giữa độ nén cạnh gộp theo 8 vùng (`BoNenCanh::tinh` → `VungDinh::gop`) và trọng số theo núm
//!   (`nep(w, None)`), mỗi núm một mình ở w = 1, trên 52 núm (52 × 8 cặp) — Pearson, CHỈ IN (quyết định
//!   2026-12-11: bỏ ngưỡng tương quan);
//! - thời gian mỗi khung của thứ app xuất ra = 8 hệ số vùng `NenVung::do_dam`, đo ngay sau `BoTron::chay` như
//!   dây chuyền thật, 1 luồng, ≥ 1000 khung, in trung vị/p95/max — chấm p95 ≤ 0,3 ms (chỉ ở release);
//!   in cả ca nguội (xoay 52 khung đã lưu);
//! - giữ: lưới nghỉ → 0, nén 20 % → 1, giãn → 0 trên mặt thật; `NenVung` khớp bản đủ mọi đỉnh;
//!   in thêm: bản đồ độ nén ĐỦ MỌI ĐỈNH (`BoNenCanh::moi` + `tinh` + `gop`), và cùng thứ đó trên dữ liệu nguội.
//! In thêm (không chấm): Spearman, Pearson mỗi vùng, tổng mỗi núm, chỉ các núm có trong bảng.
//! UV da thật chưa có → UV GIẢ chiếu thẳng khớp mốc (`do_nen::uv_mat`).
//! Chạy: `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-mat-nep --offline --release --test nen_canh_that -- --nocapture`.

#[path = "../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
#[path = "../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
#[path = "../../xuong-mat-khop/tests/dung/mod.rs"]
#[allow(dead_code)]
mod dung;
#[path = "../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;
#[path = "../../xuong-mat-khop/tests/nap_phoi/mod.rs"]
#[allow(dead_code)]
mod nap_phoi;
#[path = "../../xuong-mat-vung/tests/nap_moi/mod.rs"]
mod nap_moi;
mod do_nen;
#[path = "../../xuong-mat-khop/tests/tron_mat/mod.rs"]
#[allow(dead_code)]
mod tron_mat;

use do_nen::{pearson, spearman, tv_p95, uv_mat};
use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{NutArkit, TrongNut, SO_NUT};
use xuong_mat::{BoTron, HeSua};
use xuong_mat_nep::kieu::{VungNep, SO_VUNG_NEP};
use xuong_mat_nep::trong_so_nep::nep;
use xuong_mat_nep::{BoNenCanh, NenVung};

const NGUONG_MS: f64 = 0.3;

fn mot_num(k: NutArkit) -> TrongNut {
    let mut w = [0.0; SO_NUT];
    w[k.chi_so()] = 1.0;
    w
}

/// 52 khung một núm + 52 khung w ngẫu nhiên [0; 0,5).
fn bo_w() -> Vec<TrongNut> {
    let mut ws: Vec<TrongNut> = NutArkit::tat_ca().map(mot_num).collect();
    let mut x = 0x9E37_79B9u32;
    for _ in 0..52 {
        ws.push(std::array::from_fn(|_| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; (x >> 8) as f32 / (1u32 << 24) as f32 * 0.5 }));
    }
    ws
}

/// Số vòng đo (× 104 khung = 2080 khung).
const SO_VONG: usize = 20;

/// Thời gian (trung vị, p95, max) của `f` đo ngay sau `BoTron::chay` mỗi khung, SO_VONG vòng.
fn do_tg(bo: &mut BoTron, p: &mut [Vec3], mut f: impl FnMut(&[Vec3]) -> f32) -> (f64, f64, f64) {
    let ws = bo_w();
    let mut tg = Vec::with_capacity(ws.len() * SO_VONG);
    let mut chan = 0.0;
    for _ in 0..SO_VONG {
        for w in &ws {
            bo.chay(w, p).expect("chạy");
            let t = Instant::now();
            chan += f(p);
            tg.push(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    assert!(chan.is_finite());
    tv_p95(tg)
}

/// Trên mặt thật: lưới nghỉ → 0, co đều 0,8 quanh trọng tâm → 1, giãn 1,2 → 0 (8 vùng).
fn kiem_mau(nv: &mut NenVung, nen: &[Vec3]) {
    let c = nen.iter().copied().sum::<Vec3>() / nen.len() as f32;
    let co = |k: f32| nen.iter().map(|p| c + (*p - c) * k).collect::<Vec<_>>();
    let (nghi, nen20, gian) = (nv.do_dam(nen).expect("do_dam"), nv.do_dam(&co(0.8)).expect("do_dam"), nv.do_dam(&co(1.2)).expect("do_dam"));
    println!("mặt thật: nghỉ {nghi:?}; nén 20 % {nen20:?}; giãn 20 % {gian:?}");
    assert_eq!(nghi, [0.0; SO_VUNG_NEP], "lưới nghỉ phải ra 0");
    assert!(nen20.iter().all(|&x| (x - 1.0).abs() < 1e-4), "nén 20 % phải ra 1");
    assert_eq!(gian, [0.0; SO_VUNG_NEP], "giãn phải ra 0");
}

/// Tương quan 52 núm × 8 vùng; trả Pearson chính.
fn tuong_quan(bo: &mut BoTron, nv: &mut NenVung, day: &BoNenCanh, p: &mut [Vec3]) -> f64 {
    let (mut a, mut b, mut tong_a, mut tong_b) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut d = vec![0.0f32; p.len()];
    let f = |x: &[f32; 8]| x.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" ");
    println!("{:<20} | nep(w) theo bảng 8 vùng          | nén cạnh gộp 8 vùng", "núm");
    for k in NutArkit::tat_ca() {
        let w = mot_num(k);
        bo.chay(&w, p).expect("chạy");
        let (ka, kb) = (nep(&w, None), nv.do_dam(p).expect("do_dam"));
        day.tinh(p, &mut d).expect("tinh");
        assert_eq!(kb, nv.vung_dinh().gop(&d).expect("gop"), "{k:?}: NenVung khác bản đủ mọi đỉnh");
        println!("{:<20} | {} | {}", k.ten(), f(&ka), f(&kb));
        a.extend(ka.iter().map(|&x| x as f64));
        b.extend(kb.iter().map(|&x| x as f64));
        tong_a.push(ka.iter().sum::<f32>() as f64);
        tong_b.push(kb.iter().sum::<f32>() as f64);
    }
    let r = pearson(&a, &b);
    let lai: Vec<usize> = (0..52).filter(|&k| tong_a[k] > 0.0).collect();
    let (al, bl): (Vec<f64>, Vec<f64>) = lai.iter().flat_map(|&k| (0..8).map(move |v| k * 8 + v)).map(|i| (a[i], b[i])).unzip();
    println!("Pearson 52×8 = {r:.3} (chỉ in); Spearman {:.3}; tổng mỗi núm (52): Pearson {:.3}; chỉ {} núm có trong bảng: Pearson {:.3}",
        spearman(&a, &b), pearson(&tong_a, &tong_b), lai.len(), pearson(&al, &bl));
    for v in VungNep::TAT_CA {
        let i = v as usize;
        let (x, y): (Vec<f64>, Vec<f64>) = (0..52).map(|k| (a[k * 8 + i], b[k * 8 + i])).unzip();
        println!("  vùng {:<14} Pearson theo 52 núm {:.3}", v.ten(), pearson(&x, &y));
    }
    r
}

#[test]
fn nen_canh_mat_phim() {
    let Some(m) = tron_mat::dung_mat() else { return };
    let (nen, tam, n) = (&m.nen, &m.ca.du.tam_da, m.nen.len());
    let vung9 = tron_mat::vung9();
    let mut bo = BoTron::moi(&vung9, &m.ra, nen).expect("dựng BoTron");
    bo.them_sua(&m.phoi, HeSua::TheGioi).expect("hình sửa phối hợp");
    let t = Instant::now();
    let day = BoNenCanh::moi(nen, tam);
    let ms_day = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let mut nv = NenVung::moi(nen, tam, &uv_mat(nen, tam, &m.ca.du.moc)).expect("NenVung");
    let ms_vung = t.elapsed().as_secs_f64() * 1e3;
    let so_vung: Vec<usize> = (0..SO_VUNG_NEP).map(|v| nv.vung_dinh().so_dinh_vung(v)).collect();
    println!("{n} đỉnh, {} tam giác da; đủ mọi đỉnh {} cạnh (dựng {ms_day:.2} ms); NenVung {} cạnh (dựng {ms_vung:.2} ms); đỉnh mỗi vùng {so_vung:?}",
        tam.len(), day.so_canh(), nv.so_canh());
    let mut p = vec![Vec3::ZERO; n];
    bo.chay(&[0.0; SO_NUT], &mut p).expect("chạy");
    println!("w = 0: vùng {:?}", nv.do_dam(&p).expect("do_dam"));
    kiem_mau(&mut nv, nen);
    let r = tuong_quan(&mut bo, &mut nv, &day, &mut p);
    let (tv, p95, mx) = do_tg(&mut bo, &mut p, |q| nv.do_dam(q).expect("do_dam")[0]);
    println!("MỖI KHUNG NenVung::do_dam (sau BoTron::chay, {} khung): trung vị {tv:.4} ms, p95 {p95:.4} ms (≤ {NGUONG_MS}), max {mx:.4} ms",
        104 * SO_VONG);
    println!("DO nen_canh_ms_trung_vi={tv:.4} ms");
    println!("DO nen_canh_ms_p95={p95:.4} ms");
    println!("DO nen_canh_ms_max={mx:.4} ms");
    let mut d = vec![0.0f32; n];
    let (td, pd, md) = do_tg(&mut bo, &mut p, |q| { day.tinh(q, &mut d).expect("tinh"); nv.vung_dinh().gop(&d).expect("gop")[0] });
    println!("(tham khảo) bản đồ đủ mọi đỉnh tinh+gop (sau BoTron::chay): trung vị {td:.4} ms, p95 {pd:.4} ms, max {md:.4} ms");
    let nguoi: Vec<Vec<Vec3>> = NutArkit::tat_ca().map(|k| { bo.chay(&mot_num(k), &mut p).expect("chạy"); p.clone() }).collect();
    let do_nguoi = |f: &mut dyn FnMut(&[Vec3])| {
        let tl: Vec<f64> = (0..SO_VONG).flat_map(|_| nguoi.iter()).map(|q| {
            let t = Instant::now();
            f(q);
            t.elapsed().as_secs_f64() * 1e3
        }).collect();
        tv_p95(tl)
    };
    let (tn, pn, mn) = do_nguoi(&mut |q| { let _ = nv.do_dam(q).expect("do_dam"); });
    println!("DO nen_canh_nguoi_ms_p95={pn:.4} ms");
    println!("NenVung::do_dam dữ liệu nguội (xoay 52 mảng, 22 MB): trung vị {tn:.4} ms, p95 {pn:.4} ms, max {mn:.4} ms");
    let (tn, pn, mn) = do_nguoi(&mut |q| { day.tinh(q, &mut d).expect("tinh"); nv.vung_dinh().gop(&d).expect("gop"); });
    println!("(tham khảo) bản đồ đủ mọi đỉnh dữ liệu nguội: trung vị {tn:.4} ms, p95 {pn:.4} ms, max {mn:.4} ms");
    println!("DO nen_canh_pearson_52x8={r:.3}");
    println!("tương quan Pearson 52×8 = {r:.3} (chỉ in)");
    if !cfg!(debug_assertions) {
        assert!(p95 <= NGUONG_MS, "p95 {p95:.4} ms > {NGUONG_MS}");
    }
}
