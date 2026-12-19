//! G-5 bước A (BẰNG CHỨNG): tóc MakeHuman có thật sự ngồi trên ĐẦU MẪU (`dau_mau_makehuman.glb`, phần đầu của
//! `base.obj`, cùng hệ toạ độ dm với các `mh_*.glb`) không. Chỉ IN số, không assert.
//! (a) mặt cầu `cau_trong_toc` của tóc so với của đầu mẫu (lệch tâm mm, tỉ số bán kính);
//! (b) kc có dấu đỉnh tóc → mặt đầu mẫu (`KcHop`): min, % đỉnh chìm > 2 mm (chỉ đỉnh cao hơn đáy đầu mẫu
//!     + 0,3 dm, vì đầu mẫu hở ở cổ), kc nhỏ nhất của phần trên đỉnh đầu (hướng từ tâm cầu đầu mẫu ≥ 45° vĩ độ).
//! TOC_DAU_MAU=<glb> TOC_THU_DS='a.glb;b.glb' cargo test --offline --profile thu -p xuong-toc --test do_dau_mau -- --ignored --nocapture
use std::path::PathBuf;
use xuong_toc::hop_dau::cau_trong_toc;
use xuong_toc::kieu::{LuoiToc, TruongKc};
use xuong_toc::nguon_toc::tu_nhom;
use xuong_va_cham::kc_hop::KcHop;

/// dm → mm.
const MM: f32 = 100.0;

fn doc(p: &PathBuf) -> Result<LuoiToc, String> {
    let kq = xuong_glb::kieu::doc_tep(p).map_err(|e| format!("đọc GLB: {e:?}"))?;
    Ok(tu_nhom(&kq.nhan_vat, |_| true))
}

#[test]
#[ignore = "đo tóc MakeHuman so với đầu mẫu; đặt TOC_DAU_MAU + TOC_THU_DS"]
fn do_dau_mau() {
    let Ok(dm) = std::env::var("TOC_DAU_MAU") else { return println!("BỎ QUA: không đặt TOC_DAU_MAU") };
    let dau = doc(&PathBuf::from(dm)).expect("đầu mẫu");
    let kc = KcHop::moi(&dau.dinh, &dau.tam, 1e-6);
    let (cd, rd) = cau_trong_toc(&dau);
    let day = dau.dinh.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let dinh_dau = dau.dinh.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    println!("đầu mẫu: {} đỉnh, cầu tâm ({:.3}, {:.3}, {:.3}) r {:.3} dm, y {:.3}..{:.3}", dau.dinh.len(), cd.x, cd.y, cd.z, rd, day, dinh_dau);
    println!("id | đỉnh | lệch tâm mm (dx, dy, dz, |d|) | r tóc / r đầu | min kc mm | % chìm >2mm | min kc chỏm mm | p50 kc chỏm mm | đỉnh tóc − đỉnh đầu mm");
    let ds = std::env::var("TOC_THU_DS").unwrap_or_default();
    for p in ds.split(';').map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from) {
        let id = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
        let t = match doc(&p) {
            Ok(t) if !t.dinh.is_empty() => t,
            Ok(_) => { println!("{id} | LOI: rỗng"); continue }
            Err(e) => { println!("{id} | LOI: {e}"); continue }
        };
        let (c, r) = cau_trong_toc(&t);
        let d = (c - cd) * MM;
        let (mut min, mut chim, mut xet, mut chom) = (f32::INFINITY, 0usize, 0usize, Vec::new());
        for &q in &t.dinh {
            let k = kc.kc(q).0 * MM;
            if q.y < day + 0.3 || k.is_nan() {
                continue;
            }
            xet += 1;
            min = min.min(k);
            chim += (k < -2.0) as usize;
            let h = (q - cd).normalize_or_zero();
            if h.y >= 45f32.to_radians().sin() {
                chom.push(k);
            }
        }
        chom.sort_by(|a, b| a.total_cmp(b));
        let p50 = chom.get(chom.len() / 2).copied().unwrap_or(f32::NAN);
        let top = t.dinh.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
        println!("{id} | {} | ({:.0}, {:.0}, {:.0}, {:.0}) | {:.3} | {:.1} | {:.1} | {:.1} | {:.1} | {:.0}",
            t.dinh.len(), d.x, d.y, d.z, d.length(), r / rd, min, 100.0 * chim as f32 / xet.max(1) as f32,
            chom.first().copied().unwrap_or(f32::NAN), p50, (top - dinh_dau) * MM);
    }
}
