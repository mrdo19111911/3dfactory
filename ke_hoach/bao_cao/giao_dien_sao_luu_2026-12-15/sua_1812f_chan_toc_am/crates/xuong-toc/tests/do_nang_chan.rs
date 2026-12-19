//! ĐO (chỉ đo) thanh "Chân tóc" trên Antonia thật: kiểu `white` (và `ponytail`) ở m = 0 / +23 / +39 / +40 / −20 mm —
//! mép chân tóc trán so đường giải phẫu `CHAN_TOC`, số đỉnh tóc nằm trong thân (kc < 0), đỉnh tóc cao nhất.
//! Cách đo mép như `dieu_tra_chan_toc.rs`: đỉnh CHÂN (kc ≤ 5 mm ở vị trí gốc) thấp nhất mỗi dải x (6 dải ±30 mm, phương vị
//! < 50°), lấy trung bình.
//! Chạy: cargo test --offline --profile thu -p xuong-toc --test do_nang_chan -- --ignored --nocapture

mod chung_than;
use chung_than::*;
use xuong_kieu::kieu::TenVrm;
use xuong_toc::chan_toc::tim_chan;
use xuong_toc::kieu::*;
use xuong_toc::nang_chan::{nang_chan_toc, nang_va_day, DauNang};
use xuong_va_cham::kc_hop::KcHop;

const MM: f32 = 1000.0;

/// (mép chân tóc trán tb, đỉnh trong thân, sâu nhất mm, đỉnh tóc cao nhất).
fn do_mep(dinh: &[Vec3], chan: &[bool], kc: &KcHop, d: &DauNang) -> (f32, usize, f32, f32) {
    let moc = &d.moc;
    let mut bc = [f32::MAX; 6];
    for (i, &p) in dinh.iter().enumerate() {
        if chan[i] && (p.x - moc.tam.x).abs() <= 0.03 && p.z > moc.tam.z && moc.phuong_vi(p) < 50.0 {
            let b = (((p.x - moc.tam.x + 0.03) / 0.01) as usize).min(5);
            bc[b] = bc[b].min(p.y);
        }
    }
    let v: Vec<f32> = bc.iter().cloned().filter(|&y| y < f32::MAX).collect();
    let mep = v.iter().sum::<f32>() / v.len().max(1) as f32;
    let kcs: Vec<f32> = dinh.iter().map(|&p| kc.kc(p).0).collect();
    let trong = kcs.iter().filter(|&&k| k < 0.0).count();
    let sau = kcs.iter().cloned().fold(f32::MAX, f32::min);
    (mep, trong, sau * MM, dinh.iter().map(|p| p.y).fold(f32::MIN, f32::max))
}

#[test]
#[ignore = "đo trên Antonia thật"]
fn do_chan_toc_sau_khi_nang() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A") else { return };
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let h = nv.khung.vrm_xuong(TenVrm::Head).unwrap();
    let d = DauNang::moi(hop_dau(&nv), &kc, nv.khung.xuong[h].nghi.y_axis.truncate());
    let y_ct = d.moc.y_chan(0.0);
    println!("trục lên Head {:?}; CHAN_TOC(0°) y {:.1} mm; đỉnh đầu y {:.1} mm", d.len, y_ct * MM, d.moc.y(1.0) * MM);
    for n in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(n, &nv, &kc), n.tep) else { continue };
        let kcs: Vec<f32> = toc.dinh.iter().map(|&p| kc.kc(p).0).collect();
        let chan = tim_chan(&toc, &kcs, 0.005);
        println!("\n== {} ({} đỉnh) ==", n.ten, toc.dinh.len());
        for m in [0.0, 23.0, 39.0, 40.0, -20.0] {
            let mut dinh = toc.dinh.clone();
            nang_chan_toc(&mut dinh, &d, m / MM);
            let (_, truoc, sau0, _) = do_mep(&dinh, &chan, &kc, &d);
            let mut dinh = toc.dinh.clone();
            nang_va_day(&mut dinh, &d, &kc, m / MM); // đúng đường app: dịch rồi đẩy khỏi da ≥ 1 mm
            let (mep, trong, sau, cao) = do_mep(&dinh, &chan, &kc, &d);
            println!("m {m:+5.0} mm | mép chân tóc trán so CHAN_TOC {:+6.1} mm | trong thân: chỉ dịch {truoc:4} (sâu {sau0:+.2} mm) → dịch+đẩy {trong:4} (sâu nhất {sau:+.2} mm) | đỉnh tóc so đỉnh đầu {:+6.1} mm",
                (mep - y_ct) * MM, (cao - d.moc.y(1.0)) * MM);
            if m != 0.0 {
                assert_eq!(trong, 0, "{} m={m}: còn đỉnh trong thân sau khi đẩy", n.ten);
            }
        }
    }
}
