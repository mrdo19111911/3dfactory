//! CỔNG P-2 (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TOC_PHONG.md`): thanh "Chân tóc" chỉ dời mép trán, thái dương / trên
//! tai đứng yên. Đo trên thân A thật, cả tóc tệp (white, ponytail: tóc chính) lẫn 5 kiểu sinh (sinh + đẩy 1 mm):
//! - m = 0: `nang_va_day` không đụng đỉnh nào (trùng từng bit);
//! - mọi đỉnh có phương vị ≥ `PV_HET` không dời (độ dời đúng 0, so bit);
//! - mép trán |x| ≤ 20 mm: dời như trọng số cũ (60° → 120°) ± 1 mm ở m = −20, +20, +40 (bản sao công thức cũ ngay dưới);
//! - báo số đỉnh thái dương / trên tai (φ 45–110°) bị dời ở đường app (dịch + đẩy) trước → sau.
//! Chạy: cargo test --offline --profile thu -p xuong-toc --test cong_toc_phong -- --ignored --nocapture
mod chung_than;
use chung_than::*;
use xuong_toc::chan_toc::tim_chan;
use xuong_toc::do_can::day_va_do;
use xuong_toc::goi::{doc, MAC_DINH};
use xuong_toc::kieu::*;
use xuong_toc::nang_chan::{nang_chan_toc, nang_va_day, DauNang, PV_HET};
use xuong_toc::sinh_kieu::sinh;
use xuong_va_cham::kc_hop::KcHop;

const MM: f32 = 1000.0;

/// Công thức trước P-2 (giữ tới 60°, về 0 ở 120°): chỉ để so.
fn dich_cu(d: &DauNang, p: Vec3, m: f32) -> f32 {
    let pv = d.moc.phuong_vi(p);
    let t = ((pv - 60.0) / 60.0).clamp(0.0, 1.0);
    let w = 1.0 - t * t * (3.0 - 2.0 * t);
    if w <= 0.0 {
        return 0.0;
    }
    let y_dinh = d.moc.y(1.0);
    m * w * ((y_dinh - p.y) / (y_dinh - d.moc.y_chan(pv) + m.max(0.0))).clamp(0.0, 1.0)
}

/// Mép trán: đỉnh CHÂN (kc ≤ 5 mm) phía trước, |x| ≤ 20 mm, thấp nhất trong 4 dải 10 mm, lấy trung bình (m).
fn mep_tran(dinh: &[Vec3], chan: &[bool], d: &DauNang) -> f32 {
    let mut bc = [f32::MAX; 4];
    for (i, &p) in dinh.iter().enumerate() {
        let x = p.x - d.moc.tam.x;
        if chan[i] && x.abs() <= 0.02 && p.z > d.moc.tam.z {
            let b = (((x + 0.02) / 0.01) as usize).min(3);
            bc[b] = bc[b].min(p.y);
        }
    }
    let v: Vec<f32> = bc.iter().cloned().filter(|&y| y < f32::MAX).collect();
    v.iter().sum::<f32>() / v.len().max(1) as f32
}

fn bits(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

#[test]
#[ignore = "đo trên thân A thật"]
fn cong_chan_toc_chi_dời_mep_tran() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A") else { return };
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let hop = hop_dau(&nv);
    let h = nv.khung.vrm_xuong(TenVrm::Head).unwrap();
    let d = DauNang::moi(hop, &kc, nv.khung.xuong[h].nghi.y_axis.truncate());
    let mut ca: Vec<(String, LuoiToc)> = Vec::new();
    for n in &NGUON_TOC_DA_CHOT {
        if let Some(t) = bat_buoc(nap_toc(n, &nv, &kc), n.tep) {
            ca.push((n.ten.to_string(), t));
        }
    }
    assert!(ca.len() == NGUON_TOC_DA_CHOT.len(), "thiếu tóc tệp: cổng phải đo cả white và ponytail");
    for (ma, nd) in MAC_DINH {
        let mut l = LuoiToc::clone(&sinh(&doc(ma, nd).unwrap().kieu, hop, &kc).luoi);
        day_va_do(&mut l.dinh, &kc, 1e-3);
        ca.push((ma.to_string(), l));
    }
    let mut loi = Vec::new();
    for (ten, toc) in &ca {
        let kcs: Vec<f32> = toc.dinh.iter().map(|&p| kc.kc(p).0).collect();
        let chan = tim_chan(toc, &kcs, 0.005);
        let mut a = toc.dinh.clone();
        nang_va_day(&mut a, &d, &kc, 0.0);
        if bits(&a) != bits(&toc.dinh) {
            loi.push(format!("{ten}: m = 0 không trùng từng bit"));
        }
        let mep0 = mep_tran(&toc.dinh, &chan, &d);
        let pv: Vec<f32> = toc.dinh.iter().map(|&p| d.moc.phuong_vi(p)).collect();
        let thai_duong = |i: usize| (45.0..=110.0).contains(&pv[i]) && toc.dinh[i].y > d.moc.y(0.4);
        println!("\n== {ten} ({} đỉnh) | mép trán m=0: {:+.1} mm so đỉnh", toc.dinh.len(), (mep0 - d.moc.y(1.0)) * MM);
        for m in [-20.0f32, 20.0, 40.0] {
            let mut moi = toc.dinh.clone();
            nang_chan_toc(&mut moi, &d, m / MM);
            let cu: Vec<Vec3> = toc.dinh.iter().map(|&p| p + d.len * dich_cu(&d, p, m / MM)).collect();
            let ngoai = (0..moi.len()).filter(|&i| pv[i] >= PV_HET && moi[i].to_array().map(f32::to_bits) != toc.dinh[i].to_array().map(f32::to_bits)).count();
            let (dm, dc) = ((mep_tran(&moi, &chan, &d) - mep0) * MM, (mep_tran(&cu, &chan, &d) - mep0) * MM);
            let mut app = toc.dinh.clone();
            nang_va_day(&mut app, &d, &kc, m / MM);
            let mut app_cu = cu.clone();
            xuong_toc::nguon_toc::day_khoi_da(&mut app_cu, &kc, xuong_toc::nang_chan::KHE);
            let dem = |v: &[Vec3]| (0..v.len()).filter(|&i| thai_duong(i) && v[i].distance(toc.dinh[i]) > 1e-4).count();
            let (td_cu, td_moi) = (dem(&app_cu), dem(&app));
            let tran = |v: &[Vec3]| (0..v.len()).filter(|&i| thai_duong(i)).map(|i| v[i].distance(toc.dinh[i])).fold(0.0f32, f32::max) * MM;
            println!("m {m:+4.0} | mép trán dời: cũ {dc:+.2} → mới {dm:+.2} mm | đỉnh φ ≥ {PV_HET}° bị dời: {ngoai} | thái dương/trên tai (φ 45–110°) bị dời: {td_cu} (max {:.1} mm) → {td_moi} (max {:.1} mm)",
                tran(&app_cu), tran(&app));
            if ngoai > 0 {
                loi.push(format!("{ten} m={m}: {ngoai} đỉnh φ ≥ {PV_HET}° bị dời"));
            }
            if (dm - dc).abs() > 1.0 {
                loi.push(format!("{ten} m={m}: mép trán dời {dm:.2} mm, cũ {dc:.2} mm"));
            }
        }
    }
    assert!(loi.is_empty(), "CỔNG P-2 trượt:\n{}", loi.join("\n"));
}
