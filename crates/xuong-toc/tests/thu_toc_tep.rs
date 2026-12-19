//! SÀNG LỌC tệp tóc GLB tải về bằng ĐÚNG đường của app (G-2): `xuong_glb::doc_tep` → `the_tu_nhom` → `can_vao_than`
//! trên thân A mặc định (không qua `nguon_da_chot`). Chỉ IN số (một dòng mỗi tệp), không assert chất lượng.
//! `TOC_THU_DS` = đường GLB tuyệt đối cách nhau bằng `;` (rỗng/không đặt → hai tệp có sẵn `NGUON_TOC_DA_CHOT`).
//! Cách đo đỉnh p50 / mép trán lấy từ `dieu_tra_toc_bep.rs`. Cột cuối: DAT / LOAI theo "ngưỡng CHỌN" G-2.
//! `TOC_THU_DAU_MAU=<glb đầu mẫu>` (G-5b) ⇒ đặt bằng `can_dau_mau` (một ma trận cho cả lô) thay `can_vao_than`, in thêm cột.
//! TOC_THU_DS='D:\a\mh_x.glb;D:\a\mh_y.glb' cargo test --offline --profile thu -p xuong-toc --test thu_toc_tep -- --ignored --nocapture
mod chung_than;
use chung_than::*;
use std::f32::consts::TAU;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::time::Instant;
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::kieu::*;
use xuong_toc::nang_chan::{DauNang, MocDau};
use xuong_toc::can_dau_mau::{dat_theo_dau_mau, ma_tran_dau_mau};
use xuong_toc::hop_dau::cau_trong_toc;
use xuong_toc::nguon_toc::{ap_ma_tran, can_vao_than, the_tu_nhom, tu_nhom};
use xuong_va_cham::kc_hop::KcHop;

const MM: f32 = 1000.0;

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

/// Độ phồng đỉnh đầu: p50 của (mặt ngoài tóc − da) theo 61 tia từ tâm đầu, nón ≤ 25° (mm); NaN nếu mọi tia trượt.
fn dinh_p50(l: &LuoiToc, d: &MocDau, kc: &KcHop) -> f32 {
    let tg = tam_giac(l, d.y(0.75));
    let mut v = Vec::new();
    for i in 0..=5 {
        let th = (5.0 * i as f32).to_radians();
        for j in 0..(if i == 0 { 1 } else { 12 }) {
            let ph = TAU * j as f32 / if i == 0 { 1.0 } else { 12.0 };
            let h = Vec3::new(th.sin() * ph.sin(), th.cos(), th.sin() * ph.cos());
            let ts = (d.tia(h, kc).0 - d.tam).length();
            let ngoai = tg.iter().filter_map(|&t| giao(d.tam, h, t)).fold(f32::MIN, f32::max);
            if ngoai > f32::MIN {
                v.push((ngoai - ts) * MM);
            }
        }
    }
    v.sort_by(|a, b| a.total_cmp(b));
    if v.is_empty() { f32::NAN } else { v[((v.len() - 1) as f32 * 0.5).round() as usize] }
}

/// Ô ảnh chiếu từ trước tại (xc, yr): 0 trống, 1 da trần, 2 tóc trước da, 3 tóc không có da sau.
fn o_anh(cot: &[[Vec3; 3]], kc: &KcHop, xc: f32, yr: f32, z0: f32) -> u8 {
    let goc = Vec3::new(xc, yr, z0);
    let toc = cot.iter().filter_map(|&t| giao(goc, Vec3::NEG_Z, t)).fold(f32::MAX, f32::min);
    let (mut t, mut da) = (0.0, None);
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
    match (da, toc < f32::MAX) {
        (None, false) => 0,
        (Some(td), true) if toc <= td + 5e-4 => 2,
        (Some(_), _) => 1,
        (None, true) => 3,
    }
}

/// (mép trán giữa: mm dưới đỉnh sọ, = da trần cao nhất ở |x| = 16–20 mm; phủ thái dương: tóc phủ da ở x = ±56 mm hàng 0,72).
fn mat_truoc(l: &LuoiToc, d: &MocDau, kc: &KcHop) -> (f32, bool) {
    let (y0, y1) = (d.y(0.45), d.y(1.0) + 0.08);
    let tg = tam_giac(l, y0);
    let z0 = d.tam.z + 0.25;
    let cot = |c: i32| -> (f32, Vec<[Vec3; 3]>) {
        let xc = d.tam.x + c as f32 * 0.004;
        let v = tg.iter().filter(|t| t.iter().map(|p| p.x).fold(f32::MAX, f32::min) <= xc && t.iter().map(|p| p.x).fold(f32::MIN, f32::max) >= xc).cloned().collect();
        (xc, v)
    };
    let hang = |k: i32| ((k as f32 * 0.002 + y0) <= y1).then_some(y0 + k as f32 * 0.002);
    let tran: Vec<f32> = [-5, -4, 4, 5]
        .iter()
        .filter_map(|&c| {
            let (xc, v) = cot(c);
            (0..).map_while(hang).filter(|&yr| o_anh(&v, kc, xc, yr, z0) == 1).fold(None, |m: Option<f32>, y| Some(m.map_or(y, |a| a.max(y))))
        })
        .collect();
    let tb = tran.iter().sum::<f32>() / tran.len().max(1) as f32;
    let r = ((d.y(0.72) - y0) / 0.002).round() as i32;
    let yr = hang(r).unwrap_or(d.y(0.72));
    let phu = [-14, 14].iter().all(|&c| {
        let (xc, v) = cot(c);
        o_anh(&v, kc, xc, yr, z0) == 2
    });
    (if tran.is_empty() { f32::NAN } else { (d.y(1.0) - tb) * MM }, phu)
}

/// Tam giác mà pháp tuyến sau căn + đẩy ngược pháp tuyến trước đẩy (bỏ tam giác suy biến từ trước).
fn lat(l: &LuoiToc, tho: &[Vec3]) -> usize {
    let phap = |d: &[Vec3], t: &[u32; 3]| (d[t[1] as usize] - d[t[0] as usize]).cross(d[t[2] as usize] - d[t[0] as usize]);
    l.tam.iter().filter(|t| {
        let p0 = phap(tho, t);
        p0.length() > 1e-12 && p0.dot(phap(&l.dinh, t)) <= 0.0
    }).count()
}

struct Ca<'a> {
    kc: &'a KcHop,
    hop: (Vec3, Vec3),
    d: MocDau,
    /// Ma trận đầu mẫu (G-5b); None ⇒ đường cũ.
    mau: Option<Mat4>,
}

/// Cột thêm của đường đầu mẫu (đo TRƯỚC đẩy): đỉnh p50; % đỉnh chìm > 2 mm; trong số đó % ở vùng da đầu (y ≥ tâm đầu);
/// chìm sâu nhất (mm).
fn cot_chim(l: &LuoiToc, ca: &Ca) -> String {
    let k: Vec<(f32, f32)> = l.dinh.iter().map(|&p| (ca.kc.kc(p).0 * MM, p.y)).collect();
    let chim: Vec<&(f32, f32)> = k.iter().filter(|(d, _)| *d < -2.0).collect();
    let da_dau = chim.iter().filter(|(_, y)| *y >= ca.d.tam.y).count();
    let sau = k.iter().map(|x| x.0).fold(f32::INFINITY, f32::min);
    format!("{:.1} | {:.1} | {:.0} | {:.1}", dinh_p50(l, &ca.d, ca.kc), 100.0 * chim.len() as f32 / k.len().max(1) as f32,
        100.0 * da_dau as f32 / chim.len().max(1) as f32, sau)
}

/// Khít đầu mẫu: |kc| (mm) của đỉnh đầu mẫu đã đặt, phần trên tâm cầu da đầu (≈ trên tai): (trung vị, p90, số đỉnh).
fn khit_dau_mau(dau: &LuoiToc, m: Mat4, kc: &KcHop) -> (f32, f32, usize) {
    let y0 = m.transform_point3(cau_trong_toc(dau).0).y;
    let mut v: Vec<f32> = dau.dinh.iter().map(|&p| m.transform_point3(p)).filter(|p| p.y >= y0).map(|p| kc.kc(p).0.abs() * MM).collect();
    v.sort_by(|a, b| a.total_cmp(b));
    let q = |f: f32| v.get(((v.len().max(1) - 1) as f32 * f).round() as usize).copied().unwrap_or(f32::NAN);
    (q(0.5), q(0.9), v.len())
}

/// Một tệp → (dòng số, lý do loại).
fn do_mot(ca: &Ca, duong: &PathBuf, id: &str) -> Result<String, String> {
    let kq = xuong_glb::kieu::doc_tep(duong).map_err(|e| format!("đọc GLB: {e:?}"))?;
    let tho = the_tu_nhom(&kq.nhan_vat, |_| true);
    if tho.luoi.dinh.is_empty() || tho.luoi.tam.is_empty() {
        return Err("lưới tóc rỗng".into());
    }
    let t0 = Instant::now();
    let (toc, m, dc, them, ms) = match ca.mau {
        Some(m) => {
            let truoc = cot_chim(&ap_ma_tran(&tho.luoi, m), ca);
            let t1 = Instant::now();
            let (toc, dc) = dat_theo_dau_mau(&tho.luoi, m, ca.kc, 1e-3);
            let ms = t1.elapsed().as_secs_f64() * 1e3;
            let day = format!("{:.1} | {:.1} | {:.2} | {ms:.1}", 100.0 * dc.so_day as f64 / dc.so_dinh.max(1) as f64, dc.doi_max * MM, dc.doi_tren_10mm * 100.0);
            (toc, m, dc, format!(" | {truoc} | {day}"), ms)
        }
        None => {
            let (toc, m, _, dc) = can_vao_than(&tho.luoi, ca.hop, ca.kc, 1e-3, &ThamSoCan::default());
            (toc, m, dc, String::new(), t0.elapsed().as_secs_f64() * 1e3)
        }
    };
    let p50 = dinh_p50(&toc, &ca.d, ca.kc);
    let (tran, phu) = mat_truoc(&toc, &ca.d, ca.kc);
    let thap = (toc.dinh.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - ca.d.y(1.0)) * MM;
    let l = lat(&toc, &ap_ma_tran(&tho.luoi, m).dinh);
    let (ngoai, min, co) = (dc.ngoai_sau * 100.0, dc.min_sau * MM, m.x_axis.length());
    let mut loai = Vec::new();
    if ngoai < 99.5 { loai.push(format!("ngoài da {ngoai:.1}%")); }
    if !(min >= -2.0) { loai.push(format!("min {min:.1} mm")); }
    if !(p50 >= 5.0) { loai.push(format!("đỉnh p50 {p50:.1} mm")); }
    if !(35.0..=110.0).contains(&tran) { loai.push(format!("mép trán {tran:.1} mm")); }
    if ms >= 2000.0 { loai.push(format!("căn {ms:.0} ms")); }
    if dc.khong_huu_han > 0 || toc.dinh.iter().any(|p| !p.is_finite()) { loai.push("đỉnh không hữu hạn".into()); }
    let kq = if loai.is_empty() { "DAT".to_string() } else { format!("LOAI: {}", loai.join(", ")) };
    Ok(format!("{id} | {} | {} | {ms:.1} | {co:.3} | {ngoai:.1} | {min:.1} | {p50:.1} | {tran:.1} | {} | {thap:.1} | {l} | {kq}{them}",
        tho.luoi.dinh.len(), tho.luoi.tam.len(), if phu { "có" } else { "không" }))
}

#[test]
#[ignore = "sàng lọc tệp tóc trên thân A thật; đặt TOC_THU_DS"]
fn thu_toc_tep() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A") else { return };
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let hop = hop_dau(&nv);
    let h = nv.khung.vrm_xuong(TenVrm::Head).unwrap();
    let d = DauNang::moi(hop, &kc, nv.khung.xuong[h].nghi.y_axis.truncate()).moc;
    let mut ca = Ca { kc: &kc, hop, d, mau: None };
    let mau = std::env::var("TOC_THU_DAU_MAU").unwrap_or_default();
    if !mau.trim().is_empty() {
        let dau = tu_nhom(&xuong_glb::kieu::doc_tep(std::path::Path::new(mau.trim())).expect("đọc đầu mẫu").nhan_vat, |_| true);
        let t0 = Instant::now();
        let (m, kq) = ma_tran_dau_mau(&dau, hop, &kc);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let (p50, p90, n) = khit_dau_mau(&dau, m, &kc);
        println!("ĐẦU MẪU {mau}: ma_tran_dau_mau {ms:.1} ms, co {:.4}, xoay {:.2}°, vòng {}, mốc {}; khít da đầu (trên tâm cầu, {n} đỉnh): trung vị {p50:.2} mm, p90 {p90:.2} mm",
            m.x_axis.length(), kq.goc_xoay.to_degrees(), kq.so_vong, kq.so_moc);
        ca.mau = Some(m);
    }
    let ds = std::env::var("TOC_THU_DS").unwrap_or_default();
    let ds: Vec<PathBuf> = if ds.trim().is_empty() {
        NGUON_TOC_DA_CHOT.iter().map(|n| goc_du_an().join(n.tep)).collect()
    } else {
        ds.split(';').map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from).collect()
    };
    println!("id | đỉnh | tam giác | ms căn | tỉ lệ co | % đỉnh ngoài da | min kc mm | đỉnh p50 mm | mép trán giữa mm dưới đỉnh | phủ thái dương | thấp nhất so đỉnh đầu mm | tam giác lật | kết quả{}", if ca.mau.is_some() {
        " | TRƯỚC ĐẨY: đỉnh p50 mm | % chìm >2mm | % chìm ở vùng da đầu | chìm sâu nhất mm | % đỉnh bị đẩy | đẩy xa nhất mm | % dời >10mm | ms đặt (áp + đẩy, = cột ms căn)"
    } else { "" });
    for p in &ds {
        let id = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
        let kq = catch_unwind(AssertUnwindSafe(|| do_mot(&ca, p, &id))).unwrap_or_else(|_| Err("panic khi đọc/căn".into()));
        match kq {
            Ok(dong) => println!("{dong}"),
            Err(e) => println!("{id} | LOI: {e}"),
        }
    }
}
