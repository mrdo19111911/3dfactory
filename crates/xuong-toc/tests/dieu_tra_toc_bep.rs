//! ĐIỀU TRA (chỉ đo, không assert ngưỡng): "đỉnh đầu bẹp tóc, chân tóc lùi cao, thái dương trần" (ảnh bản 1812e).
//! Mọi kiểu tóc app đưa ra (5 kiểu sinh + 2 tệp) trên thân A mặc định, đo ở từng chặng của đường app:
//!   sinh: `sinh_kieu::sinh` → `do_can::day_va_do(1 mm)` (KhoTocThat::dung) → `nang_chan_toc` → `nang_va_day` (= hình nghỉ);
//!   tệp : `nguon_toc::can_vao_than` (căn + đẩy 1 mm) → `nang_chan_toc` → `nang_va_day`.
//! Số đo: độ phồng đỉnh đầu (tia từ tâm đầu, nón ≤ 25°), ảnh chiếu mặt trước (chân tóc trán, thái dương, đỉnh tóc so
//! đỉnh sọ), cạnh lưới cắt vào sọ, độ dời từng chặng. Chạy:
//! cargo test --offline --profile thu -p xuong-toc --test dieu_tra_toc_bep -- --ignored --nocapture
mod chung_than;
use chung_than::*;
use std::f32::consts::TAU;
use xuong_toc::do_can::day_va_do;
use xuong_toc::goi::{doc, MAC_DINH};
use xuong_toc::kieu::*;
use xuong_toc::nang_chan::{nang_chan_toc, nang_va_day, DauNang, MocDau};
use xuong_toc::sinh_kieu::sinh;
use xuong_va_cham::kc_hop::KcHop;

const MM: f32 = 1000.0;
/// Mũ chân tóc của `sinh_the::MU`: 14 hàng × 97 cột đỉnh, nằm đầu lưới sinh.
const SO_DINH_MU: usize = 14 * 97;

fn pv(v: &[f32], q: f32) -> f32 {
    if v.is_empty() {
        return f32::NAN;
    }
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f32 * q).round() as usize]
}

fn bon(v: &[f32]) -> String {
    format!("{:.1}/{:.1}/{:.1}/{:.1}", pv(v, 0.1), pv(v, 0.5), pv(v, 0.9), pv(v, 1.0))
}

/// Giao tia (o, h) với tam giác (hai mặt): t > 0.
fn giao(o: Vec3, h: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = h.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = o - a;
    let u = s.dot(p) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = h.dot(q) / det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(q) / det;
    (t > 0.0).then_some(t)
}

fn tam_giac(l: &LuoiToc, y_min: f32) -> Vec<[Vec3; 3]> {
    l.tam.iter().map(|t| t.map(|i| l.dinh[i as usize])).filter(|t| t.iter().any(|p| p.y > y_min)).collect()
}

/// Đỉnh đầu: (mặt ngoài tóc − da theo tia, mặt trong tóc − da theo tia, kc từng đỉnh trong nón; mm) + số tia trượt.
fn dinh_dau(l: &LuoiToc, d: &MocDau, kc: &KcHop) -> (Vec<f32>, Vec<f32>, Vec<f32>, usize) {
    let tg = tam_giac(l, d.y(0.75));
    let (mut ngoai, mut trong, mut truot) = (Vec::new(), Vec::new(), 0);
    for i in 0..=5 {
        let th = (5.0 * i as f32).to_radians();
        let nj = if i == 0 { 1 } else { 12 };
        for j in 0..nj {
            let ph = TAU * j as f32 / nj as f32;
            let h = Vec3::new(th.sin() * ph.sin(), th.cos(), th.sin() * ph.cos());
            let ts = (d.tia(h, kc).0 - d.tam).length();
            let t: Vec<f32> = tg.iter().filter_map(|&t| giao(d.tam, h, t)).collect();
            if t.is_empty() {
                truot += 1;
                continue;
            }
            ngoai.push((t.iter().cloned().fold(f32::MIN, f32::max) - ts) * MM);
            trong.push((t.iter().cloned().fold(f32::MAX, f32::min) - ts) * MM);
        }
    }
    let c25 = 25f32.to_radians().cos();
    let kd = l.dinh.iter().filter(|&&p| (p - d.tam).normalize().y >= c25).map(|&p| kc.kc(p).0 * MM).collect();
    (ngoai, trong, kd, truot)
}

/// Ảnh chiếu từ trước (tia −z), cột cách 4 mm, hàng cách 2 mm: 0 trống, 1 da trần, 2 tóc trước da, 3 tóc không có da sau.
struct MatTruoc {
    x: Vec<f32>,
    y: Vec<f32>,
    o: Vec<Vec<u8>>,
}

fn mat_truoc(l: &LuoiToc, d: &MocDau, kc: &KcHop) -> MatTruoc {
    let (y0, y1) = (d.y(0.45), d.y(1.0) + 0.08);
    let x: Vec<f32> = (-25..=25).map(|k| d.tam.x + k as f32 * 0.004).collect();
    let y: Vec<f32> = (0..).map(|k| y0 + k as f32 * 0.002).take_while(|&v| v <= y1).collect();
    let tg = tam_giac(l, y0);
    let z0 = d.tam.z + 0.25;
    let mut o = vec![vec![0u8; y.len()]; x.len()];
    for (c, &xc) in x.iter().enumerate() {
        let cot: Vec<[Vec3; 3]> = tg.iter().filter(|t| t.iter().map(|p| p.x).fold(f32::MAX, f32::min) <= xc && t.iter().map(|p| p.x).fold(f32::MIN, f32::max) >= xc).cloned().collect();
        for (r, &yr) in y.iter().enumerate() {
            let goc = Vec3::new(xc, yr, z0);
            let toc = cot.iter().filter_map(|&t| giao(goc, Vec3::NEG_Z, t)).fold(f32::MAX, f32::min);
            let mut t = 0.0;
            let mut da = None;
            for _ in 0..300 {
                let k = kc.kc(goc - Vec3::Z * t).0;
                if k < 2e-4 {
                    da = Some(t);
                    break;
                }
                t += k.max(2e-4);
                if t > 0.5 {
                    break;
                }
            }
            o[c][r] = match (da, toc < f32::MAX) {
                (None, false) => 0,
                (Some(td), true) if toc <= td + 5e-4 => 2,
                (Some(_), _) => 1,
                (None, true) => 3,
            };
        }
    }
    MatTruoc { x, y, o }
}

impl MatTruoc {
    /// y cao nhất của ô thoả `f` ở cột c (None = không có).
    fn tren(&self, c: usize, f: impl Fn(u8) -> bool) -> Option<f32> {
        (0..self.y.len()).rev().find(|&r| f(self.o[c][r])).map(|r| self.y[r])
    }
    /// Ở hàng gần y nhất, nửa phải (x tăng từ giữa): (x mép trong của tóc phủ da, x mép sọ), mm so tâm.
    fn hang(&self, yy: f32, giua: f32) -> (f32, f32) {
        let r = (0..self.y.len()).min_by(|&a, &b| (self.y[a] - yy).abs().total_cmp(&(self.y[b] - yy).abs())).unwrap();
        let phai: Vec<usize> = (25..self.x.len()).collect();
        let trong = phai.iter().find(|&&c| self.o[c][r] == 2).map_or(f32::NAN, |&c| (self.x[c] - giua) * MM);
        let so = phai.iter().rev().find(|&&c| matches!(self.o[c][r], 1 | 2)).map_or(f32::NAN, |&c| (self.x[c] - giua) * MM);
        (trong, so)
    }
}

/// Cạnh lưới vùng đầu (mọi đỉnh trên tỉ lệ 0,6): % trung điểm cạnh nằm trong da, kc trung điểm nhỏ nhất (mm), dài p50/p90.
fn canh(l: &LuoiToc, d: &MocDau, kc: &KcHop) -> (f32, f32, f32, f32) {
    let (mut trong, mut tong, mut min, mut dai) = (0, 0, f32::MAX, Vec::new());
    for t in &l.tam {
        let p = t.map(|i| l.dinh[i as usize]);
        if p.iter().any(|q| q.y < d.y(0.6)) {
            continue;
        }
        for k in 0..3 {
            let (a, b) = (p[k], p[(k + 1) % 3]);
            let m = kc.kc((a + b) * 0.5).0;
            tong += 1;
            trong += (m < 0.0) as usize;
            min = min.min(m);
            dai.push(a.distance(b) * MM);
        }
    }
    (100.0 * trong as f32 / tong.max(1) as f32, min * MM, pv(&dai, 0.5), pv(&dai, 0.9))
}

fn in_chang(ten: &str, l: &LuoiToc, truoc: Option<&[Vec3]>, d: &MocDau, kc: &KcHop) {
    let doi = truoc.map_or(String::new(), |t| {
        let v: Vec<f32> = l.dinh.iter().zip(t).map(|(a, b)| a.distance(*b) * MM).filter(|&x| x > 0.01).collect();
        format!(" | dời {} đỉnh p50 {:.1} max {:.1}", v.len(), pv(&v, 0.5), pv(&v, 1.0))
    });
    let (ngoai, trong, kd, truot) = dinh_dau(l, d, kc);
    println!("  [{ten}]{doi}");
    println!("    đỉnh đầu (61 tia, {truot} trượt): mặt ngoài−da p10/50/90/max {} | mặt trong−da min {:.1} | kc đỉnh trong nón ({} đỉnh) {}", bon(&ngoai), pv(&trong, 0.0), kd.len(), bon(&kd));
    let mt = mat_truoc(l, d, kc);
    let (dinh, ty) = (d.y(1.0), |y: f32| (y - d.cam) / d.cao);
    let giua = 25;
    let da_x0 = mt.tren(giua, |o| matches!(o, 1 | 2)).unwrap_or(f32::NAN);
    let toc_x0 = mt.tren(giua, |o| o >= 2).unwrap_or(f32::NAN);
    let tran: Vec<f32> = [20, 21, 29, 30].iter().filter_map(|&c| mt.tren(c, |o| o == 1)).collect();
    let tran_tb = tran.iter().sum::<f32>() / tran.len().max(1) as f32;
    println!("    mặt trước: đỉnh sọ x=0 {:+.1} mm so y_dinh; đỉnh tóc − đỉnh sọ (x=0) {:+.1} mm; chân tóc trán (|x|=16–20) {:+.1} mm so y_dinh = tỉ lệ {:.3}",
        (da_x0 - dinh) * MM, (toc_x0 - da_x0) * MM, (tran_tb - dinh) * MM, ty(tran_tb));
    let s: Vec<String> = [-64i32, -48, -32, -16, 0, 16, 32, 48, 64]
        .iter()
        .map(|&xm| {
            let c = (25 + xm / 4) as usize;
            let b = mt.tren(c, |o| o == 1).map_or(f32::NAN, |y| (y - dinh) * MM);
            let ts = mt.tren(c, |o| o >= 2).map_or(f32::NAN, |y| (y - dinh) * MM);
            let ds = mt.tren(c, |o| matches!(o, 1 | 2)).map_or(f32::NAN, |y| (y - dinh) * MM);
            format!("x{:+.0}:trần{b:+.0}/sọ{ds:+.0}/tóc{ts:+.0}", (mt.x[c] - d.tam.x) * MM)
        })
        .collect();
    println!("    cột (mm so y_dinh; trần = da trần cao nhất): {}", s.join(" "));
    let h: Vec<String> = [0.65, 0.72, 0.80, 0.88]
        .iter()
        .map(|&t| {
            let (a, b) = mt.hang(d.y(t), d.tam.x);
            format!("{t}: tóc từ x={a:.0} sọ tới x={b:.0}")
        })
        .collect();
    println!("    hàng (nửa phải, mm từ giữa): {}", h.join(" | "));
    let (pt, mn, d50, d90) = canh(l, d, kc);
    println!("    cạnh vùng đầu: {pt:.1}% trung điểm trong da, kc trung điểm min {mn:.1} mm, dài p50 {d50:.1} p90 {d90:.1} mm");
}

/// Hàng (0 = chân lọn) của các đỉnh thẻ trong nón đỉnh đầu (chỉ kiểu sinh).
fn hang_dinh(l: &LuoiToc, d: &MocDau, so_doan: u32, co_bui: bool) -> String {
    let bc = 3 * (so_doan as usize + 1);
    let n_the = (l.dinh.len() - SO_DINH_MU - if co_bui { 16 * 21 * 3 } else { 0 }) / bc;
    let c25 = 25f32.to_radians().cos();
    let mut dem = vec![0usize; so_doan as usize + 1];
    let mut mu = 0;
    for (i, &p) in l.dinh.iter().enumerate() {
        if (p - d.tam).normalize().y < c25 {
            continue;
        }
        if i < SO_DINH_MU {
            mu += 1;
        } else if (i - SO_DINH_MU) / bc < n_the {
            dem[(i - SO_DINH_MU) % bc / 3] += 1;
        }
    }
    format!("{n_the} thẻ; đỉnh trong nón: mũ {mu}, thẻ theo hàng {:?}", dem)
}

#[test]
#[ignore = "điều tra trên thân A thật"]
fn dieu_tra_toc_bep() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A") else { return };
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let hop = hop_dau(&nv);
    let h = nv.khung.vrm_xuong(TenVrm::Head).unwrap();
    let dn = DauNang::moi(hop, &kc, nv.khung.xuong[h].nghi.y_axis.truncate());
    let d = dn.moc;
    println!("ĐẦU: cằm y {:.1} mm, cao (cằm→đỉnh hộp) {:.1} mm, tâm {:?}, đỉnh hộp {:.1}, chân tóc giải phẫu 0° tỉ lệ 0,80 = {:+.1} mm so đỉnh",
        d.cam * MM, d.cao * MM, d.tam * MM, hop.1.y * MM, (d.y_chan(0.0) - d.y(1.0)) * MM);
    let mut ca: Vec<(String, LuoiToc, Vec<(&str, LuoiToc)>)> = Vec::new();
    for (ma, nd) in MAC_DINH {
        let k = doc(ma, nd).unwrap().kieu;
        let s0 = LuoiToc::clone(&sinh(&k, hop, &kc).luoi);
        let mut s1 = s0.clone();
        let so = day_va_do(&mut s1.dinh, &kc, 1e-3);
        println!("\n== {ma}: phong {:.3} m, so_lon {}, so_doan {}, y_ngon {}; bề dày ĐỊNH ở đỉnh: {:.1}–{:.1} mm (+0/1,5/3 theo loại), tăng dần trong 70 mm đầu từ 1,5 mm; day_va_do đẩy {} đỉnh",
            k.phong, k.so_lon, k.so_doan, k.y_ngon, (0.0025 + k.phong * 0.55) * MM, (0.0025 + k.phong * 1.05) * MM, so.so_day);
        println!("    {}", hang_dinh(&s1, &d, k.so_doan, k.bui[1] > 0.0));
        ca.push((ma.to_string(), s1, vec![("sinh", s0)]));
    }
    for n in &NGUON_TOC_DA_CHOT {
        let Some(t) = bat_buoc(nap_toc(n, &nv, &kc), n.tep) else { continue };
        println!("\n== tệp {}: {} đỉnh", n.ten, t.dinh.len());
        ca.push((n.ten.to_string(), t, vec![]));
    }
    // thanh "Độ phồng" (khoá phong) có cứu được đỉnh đầu không: dai_thang với phong lớn
    let nd = MAC_DINH.iter().find(|x| x.0 == "sinh_dai_thang").unwrap().1;
    for p in [0.03f32, 0.05] {
        let k = xuong_toc::sinh_kieu::KieuSinh { phong: p, ..doc("sinh_dai_thang", nd).unwrap().kieu };
        let mut s = LuoiToc::clone(&sinh(&k, hop, &kc).luoi);
        day_va_do(&mut s.dinh, &kc, 1e-3);
        println!("\n######## sinh_dai_thang phong = {p}");
        in_chang("day_va_do 1 mm, m = 0", &s, None, &d, &kc);
    }
    for (ten, s1, truoc) in &ca {
        println!("\n######## {ten}");
        for (tc, l) in truoc {
            in_chang(tc, l, None, &d, &kc);
        }
        let ten1 = if truoc.is_empty() { "can_vao_than (căn + đẩy 1 mm)" } else { "day_va_do 1 mm (= hình nghỉ khi m = 0)" };
        in_chang(ten1, s1, truoc.first().map(|x| &x.1.dinh[..]), &d, &kc);
        for m in [20.0f32, 40.0, -20.0] {
            let mut a = s1.clone();
            nang_chan_toc(&mut a.dinh, &dn, m / MM);
            in_chang(&format!("m={m:+} nang_chan_toc"), &a, Some(&s1.dinh), &d, &kc);
            let mut b = s1.clone();
            nang_va_day(&mut b.dinh, &dn, &kc, m / MM);
            in_chang(&format!("m={m:+} nang_va_day (= hình nghỉ)"), &b, Some(&a.dinh), &d, &kc);
        }
    }
}
