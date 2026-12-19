//! KIỂM ĐỘC LẬP DA-3.15 vòng 2 (cổng N, k = 0). Chạy:
//! `cargo test -p xuong-do-da --release --test kiem_da_3_15_v2 -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs, nap_nen, vrm_cua_ten};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;

fn them_phu(nv: &NhanVat) -> (NhanVat, Vec<Box<dyn xuong_phu::kieu::XuongPhu>>) {
    let phu = xuong_phu::chuoi::mac_dinh();
    (xuong_phu::chuoi::them_chuoi(nv, &phu).expect("thêm xương phụ"), phu)
}

fn chay(nv: &NhanVat, phu: &[Box<dyn xuong_phu::kieu::XuongPhu>]) -> KetQuaCong {
    chay_cong_k(nv, &lbs, phu, CapCong::N, &CauHinhCong::v1())
}

fn tom_tat(ten: &str, kq: &KetQuaCong) {
    let t: Vec<String> = kq.o.iter().filter(|o| !o.truot.is_empty()).map(|o| format!("{}/{}", o.tu_the, o.vung)).collect();
    println!("{ten}: dat={} trượt {}/{} ô; toàn cục {:?}", kq.dat, t.len(), kq.o.len(), kq.chung.truot);
}

/// Sai số Rust–Python từng loại số (lớn nhất), số ô xuyên lệch ±1 và >1.
#[test]
#[ignore = "nặng: đo sai số Rust-Python, chạy tay --release -- --ignored"]
fn a_sai_so_rust_python() {
    let nv = antonia();
    let (nvp, phu) = them_phu(&nv);
    let kq = chay(&nvp, &phu);
    let (vang, ..) = nap_nen("nen_antonia_phu_k0");
    let (mut mv, mut mr, mut mc, mut ml, mut mo) = (0f64, 0f64, 0f64, 0f64, 0f64);
    let (mut x1, mut x2, mut dem_khac, mut vang_duoc) = (Vec::new(), 0, 0, 0);
    for o in &kq.o {
        let vr = vrm_cua_ten(&nvp.khung, &o.vung);
        let g = vang.iter().find(|g| g.tu_the == o.tu_the && g.vung == vr).expect("ô golden");
        vang_duoc += 1;
        let c = &o.chi_so;
        let rel = |a: f32, b: f64| (a as f64 - b).abs() / b.abs().max(1.0);
        mv = mv.max(rel(c.v_v0, g.v));
        mr = mr.max(rel(c.r_r0, g.r));
        mc = mc.max(rel(c.canh_max, g.canh_max));
        if !(c.loi_mm.is_nan() && g.loi.is_nan()) { ml = ml.max((c.loi_mm as f64 - g.loi).abs()); }
        if !(c.lom_mm.is_nan() && g.lom.is_nan()) { ml = ml.max((c.lom_mm as f64 - g.lom).abs()); }
        let d = [c.lat, c.nep_moi, c.gian2, c.bep05].map(|x| x as i64);
        if d != [g.dem[0], g.dem[2], g.dem[3], g.dem[4]] { dem_khac += 1; }
        let dx = (c.xuyen_them as i64 - g.dem[1]).abs();
        mo = mo.max(dx as f64);
        if dx == 1 { x1.push(format!("{}/{}: {} vs {}", o.tu_the, vr, c.xuyen_them, g.dem[1])); }
        if dx > 1 { x2 += 1; }
    }
    println!("A: {vang_duoc} ô; max sai tương đối V {mv:.2e} r {mr:.2e} cạnh {mc:.2e}; lồi/lõm max {ml:.2e} mm; đếm khác (lật,nếp,giãn,bẹp) {dem_khac} ô; xuyên lệch ±1: {} ô {x1:?}; lệch >1: {x2}; max {mo}", x1.len());
    tom_tat("A bật phụ", &kq);
    assert!(kq.dat);
    let k0 = chay(&nv, &[]);
    tom_tat("A tắt phụ", &k0);
}

/// Thử phá 1: tắt hẳn xương phụ nặng nhất (trọng số → 0, chuẩn hoá lại hàng). Thử phá 2: dời khớp cẳng tay trái 1 cm.
#[test]
#[ignore = "nặng: thử phá (tắt xương phụ, dời khớp), chạy tay --release -- --ignored"]
fn b_thu_pha() {
    let nv = antonia();
    let (nvp, phu) = them_phu(&nv);
    let n0 = nv.khung.so_xuong() as u32;
    let da = nvp.da.as_ref().unwrap();
    let mut tong = vec![0f32; nvp.khung.so_xuong()];
    for (x, w) in da.xuong.iter().zip(&da.trong_so) { tong[*x as usize] += w; }
    let nang = (n0 as usize..tong.len()).max_by(|&a, &b| tong[a].total_cmp(&tong[b])).unwrap();
    println!("B1: xương phụ nặng nhất {} (Σw {:.1})", nvp.khung.xuong[nang].ten, tong[nang]);
    let mut d2 = da.clone();
    for i in 0..d2.so_dinh() {
        let (a, b) = (d2.con_tro[i] as usize, d2.con_tro[i + 1] as usize);
        let mut s = 0.0;
        for j in a..b { if d2.xuong[j] as usize == nang { d2.trong_so[j] = 0.0; } s += d2.trong_so[j]; }
        if s > 0.0 { for j in a..b { d2.trong_so[j] /= s; } }
    }
    let mut p1 = nvp.clone();
    p1.da = Some(d2);
    tom_tat("B1 (w xương phụ nặng nhất = 0)", &chay(&p1, &phu));
    // B2: dời khớp forearm.L (nghỉ) 1 cm theo x trước khi thêm phụ.
    let i = nv.khung.vi_tri("forearm.L").expect("forearm.L");
    let xs = nv.khung.xuong.iter().enumerate().map(|(k, x)| {
        let mut x = x.clone();
        if k == i { x.nghi.w_axis.x += 0.01; }
        x
    }).collect();
    let mut nv2 = nv.clone();
    nv2.khung = BoKhung::moi(xs, nv.khung.ten_vrm.clone()).unwrap();
    let (p2, phu2) = them_phu(&nv2);
    tom_tat("B2 (dời khớp forearm.L 1 cm)", &chay(&p2, &phu2));
}

fn phong(nv: &NhanVat, s: f32) -> NhanVat {
    let mut to = nv.clone();
    to.dinh.iter_mut().for_each(|p| *p *= s);
    let xs = to.khung.xuong.iter().map(|x| Xuong { nghi: Mat4::from_cols(x.nghi.x_axis, x.nghi.y_axis, x.nghi.z_axis, (x.nghi.w_axis.truncate() * s).extend(1.0)), dai: x.dai * s, ..x.clone() }).collect();
    to.khung = BoKhung::moi(xs, to.khung.ten_vrm.clone()).unwrap();
    to
}

/// Phóng 1,2×: số ô đạt, tỉ số chỉ số so bản gốc (V, r, cạnh, đếm, lồi/lõm ÷ 1,2).
#[test]
#[ignore = "nặng: phóng 1,2 lần, chạy tay --release -- --ignored"]
fn c_phong_1_2() {
    let nv = antonia();
    let (nvp, phu) = them_phu(&nv);
    let g = chay(&nvp, &phu);
    let to = phong(&nv, 1.2);
    let (top, phu2) = them_phu(&to);
    let k = chay(&top, &phu2);
    tom_tat("C gốc bật phụ", &g);
    tom_tat("C 1,2x bật phụ", &k);
    let (mut mv, mut mr, mut mc, mut mm, mut dem) = (0f32, 0f32, 0f32, 0f32, 0);
    for (a, b) in g.o.iter().zip(&k.o) {
        let (p, q) = (&a.chi_so, &b.chi_so);
        mv = mv.max((p.v_v0 - q.v_v0).abs()); mr = mr.max((p.r_r0 - q.r_r0).abs()); mc = mc.max((p.canh_max - q.canh_max).abs());
        if !p.loi_mm.is_nan() { mm = mm.max((p.loi_mm * 1.2 - q.loi_mm).abs()).max((p.lom_mm * 1.2 - q.lom_mm).abs()); }
        if [p.lat, p.xuyen_them, p.nep_moi, p.gian2, p.bep05] != [q.lat, q.xuyen_them, q.nep_moi, q.gian2, q.bep05] { dem += 1; }
    }
    println!("C: max |ΔV| {mv:.4} |Δr| {mr:.4} |Δcạnh| {mc:.4}; lồi/lõm (×1,2) lệch max {mm:.3} mm; ô đổi số đếm {dem}");
    for o in k.o.iter().filter(|o| !o.truot.is_empty()) { println!("  trượt {}/{}: {:?}", o.tu_the, o.vung, o.truot); }
    tom_tat("C 1,2x tắt phụ", &chay(&to, &[]));
}
