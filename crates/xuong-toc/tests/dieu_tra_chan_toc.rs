//! ĐIỀU TRA chân tóc (chỉ đo, không sửa gì): từng kiểu tóc gói/sinh trên Antonia thật so với đường chân tóc giải phẫu
//! `sinh_dau::CHAN_TOC` (qua `MocDau::y_chan`), mắt, đỉnh sọ; cùng số đo của bước căn (`nguon_toc`).
//! Chạy: cargo test --offline --profile thu -p xuong-toc --test dieu_tra_chan_toc -- --ignored --nocapture

mod chung_than;
use chung_than::*;
use xuong_toc::chan_toc::tim_chan;
use xuong_toc::goi::{doc, MAC_DINH};
use xuong_toc::hop_dau::cau_trong_toc;
use xuong_toc::kieu::*;
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::nguon_toc::{can_theo_hop_dau, can_vao_than, the_tu_nhom};
use xuong_toc::sinh_kieu::sinh;
use xuong_va_cham::kc_hop::KcHop;

const MM: f32 = 1000.0;

/// Đỉnh phía trước dải giữa mặt (|x| ≤ 30 mm, phương vị < 50°).
fn truoc(d: &MocDau, p: Vec3) -> bool {
    (p.x - d.tam.x).abs() <= 0.03 && p.z > d.tam.z && d.phuong_vi(p) < 50.0
}

fn tk(v: &[f32]) -> String {
    if v.is_empty() {
        return "—".into();
    }
    let tb = v.iter().sum::<f32>() / v.len() as f32;
    format!("min {:+6.1} tb {:+6.1} max {:+6.1}", v.iter().cloned().fold(f32::MAX, f32::min), tb, v.iter().cloned().fold(f32::MIN, f32::max))
}

fn do_kieu(ten: &str, toc: &LuoiToc, kc: &KcHop, d: &MocDau, hi_y: f32, mat_y: f32) {
    let kcs: Vec<f32> = toc.dinh.iter().map(|&p| kc.kc(p).0).collect();
    let chan = tim_chan(toc, &kcs, 0.005);
    let (mut dy, mut ya, mut yt, mut ymin_truoc) = (Vec::new(), Vec::new(), Vec::new(), f32::MAX);
    // 6 dải x trong ±30 mm: đỉnh chân thấp nhất mỗi dải = mép chân tóc; đỉnh thấp nhất mọi loại = mép dưới (mái)
    let (mut bc, mut bt) = ([f32::MAX; 6], [f32::MAX; 6]);
    for (i, &p) in toc.dinh.iter().enumerate() {
        if truoc(d, p) {
            let b = (((p.x - d.tam.x + 0.03) / 0.01) as usize).min(5);
            bt[b] = bt[b].min(p.y);
            if chan[i] { bc[b] = bc[b].min(p.y); }
        }
    }
    let ym = |b: &[f32; 6]| { let v: Vec<f32> = b.iter().cloned().filter(|&y| y < f32::MAX).collect(); (v.iter().sum::<f32>() / v.len().max(1) as f32, v.iter().cloned().fold(f32::MAX, f32::min)) };
    let (mc, mc_min) = ym(&bc);
    let (mt, mt_min) = ym(&bt);
    println!("{ten:44} | MÉP chân tóc (đỉnh chân thấp nhất mỗi dải x): tb y {:.1} mm → so CHAN_TOC(0°) {:+6.1} mm, so mắt {:+6.1}, trán/cao mặt {:.3}; thấp nhất {:+6.1} mm so CHAN_TOC",
        mc * MM, (mc - d.y_chan(0.0)) * MM, (mc - mat_y) * MM, (hi_y - mc) / (hi_y - d.cam), (mc_min - d.y_chan(0.0)) * MM);
    println!("{:44} | MÉP dưới mọi đỉnh trước: tb y {:.1} mm → so CHAN_TOC {:+6.1}, so mắt {:+6.1} mm; thấp nhất {:+6.1} mm so mắt", "", mt * MM, (mt - d.y_chan(0.0)) * MM, (mt - mat_y) * MM, (mt_min - mat_y) * MM);
    for (i, &p) in toc.dinh.iter().enumerate() {
        if !truoc(d, p) {
            continue;
        }
        ymin_truoc = ymin_truoc.min(p.y);
        if chan[i] {
            dy.push((p.y - d.y_chan(d.phuong_vi(p))) * MM);
            ya.push(p.y);
        }
        yt.push(p.y);
    }
    let y_tb = if ya.is_empty() { f32::NAN } else { ya.iter().sum::<f32>() / ya.len() as f32 };
    let cao_mat = d.y(1.0) - d.cam;
    let ngoai = kcs.iter().filter(|&&k| k < 0.0).count();
    let sau = kcs.iter().cloned().fold(f32::MAX, f32::min);
    let ymax = toc.dinh.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    println!("{ten:44} | CHÂN trước ({:3} đỉnh) so CHAN_TOC (mm): {}", dy.len(), tk(&dy));
    println!("{:44} | chân tb cách mắt {:+6.1} mm; trán (đỉnh−chân)/cao mặt = {:.3} (giải phẫu 0,333 → chân ở {:.3}); đỉnh trước thấp nhất {:+6.1} mm so mắt (mép dưới mái nếu có)",
        "", (y_tb - mat_y) * MM, (hi_y - y_tb) / cao_mat, 1.0 - 0.3333, (ymin_truoc - mat_y) * MM);
    println!("{:44} | đỉnh tóc cao nhất so đỉnh đầu {:+6.1} mm; {} đỉnh kc<0 (sâu nhất {:+.2} mm); {} đỉnh / {} chân tổng", "", (ymax - hi_y) * MM, ngoai, sau * MM, toc.dinh.len(), chan.iter().filter(|&&c| c).count());
}

#[test]
#[ignore = "đo chân tóc trên Antonia thật"]
fn do_chan_toc_cac_kieu() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A") else { return };
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let hop = hop_dau(&nv);
    let d = MocDau::moi(hop, &kc);
    let mat = {
        let v: Vec<f32> = (0..nv.khung.so_xuong()).filter(|&i| nv.khung.xuong[i].ten.to_lowercase().contains("eye") && !nv.khung.xuong[i].ten.to_lowercase().contains("lash")).map(|i| { println!("xương mắt: {} y {:.1}", nv.khung.xuong[i].ten, nv.khung.dau(i).y * MM); nv.khung.dau(i).y }).collect();
        if v.is_empty() { println!("(không có xương mắt → mắt ƯỚC LƯỢNG = cằm + 0,54 × cao; trán/cao mặt ở đây = (đỉnh − mép)/(đỉnh − cằm))"); f32::NAN } else { v.iter().sum::<f32>() / v.len() as f32 }
    };
    let (lo, hi) = hop;
    let mat = if mat.is_nan() { d.y(0.54) } else { mat };
    println!("ĐẦU: hộp y {:.1}..{:.1} mm (cao {:.0}), cằm(tia) {:.1}, đỉnh {:.1}, mắt {:.1}; CHAN_TOC phía trước y_chan(0)={:.1} (tỉ lệ 0,80), mắt ở tỉ lệ {:.3}; tâm ({:.1},{:.1},{:.1})",
        lo.y * MM, hi.y * MM, (hi.y - lo.y) * MM, d.cam * MM, hi.y * MM, mat * MM, d.y_chan(0.0) * MM, (mat - d.cam) / d.cao, d.tam.x * MM, d.tam.y * MM, d.tam.z * MM);
    println!("(mỗi kiểu: dương = cao hơn đường giải phẫu)");
    // kiểu gói ngoài: tóc thô, căn thô, căn đầy đủ
    for n in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(n, &nv, &kc), n.tep) else { continue };
        let raw = {
            let g = xuong_glb::kieu::doc_tep(&goc_du_an().join(n.tep)).expect("đọc GLB").nhan_vat;
            the_tu_nhom(&g, |_| true).luoi
        };
        let (c, r) = cau_trong_toc(&raw);
        let (ymin, ymax) = raw.dinh.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
        let (tho, m0) = can_theo_hop_dau(&raw, hop);
        let r_d = 0.25 * ((hi.x - lo.x) + (hi.z - lo.z));
        let (_, m, kq, _) = can_vao_than(&raw, hop, &kc, 1e-3, &ThamSoCan::default());
        let tinh = (m * m0.inverse()).transform_point3(Vec3::ZERO);
        println!("\n== {} ==\n  thô: y {:.3}..{:.3} (cao {:.3}), cầu trong tâm.y {:.3} r {:.3}; r_đầu {:.1} mm, tỉ lệ thô {:.3}, tỉ lệ tổng {:.3}; sau căn thô đỉnh cao nhất {:+.1} mm so đỉnh đầu; căn tinh dời {:+.1},{:+.1},{:+.1} mm",
            n.ten, ymin, ymax, ymax - ymin, c.y, r, r_d * MM, r_d / r, m.transform_vector3(Vec3::X).length(),
            (tho.dinh.iter().map(|p| p.y).fold(f32::MIN, f32::max) - hi.y) * MM, tinh.x * MM, tinh.y * MM, tinh.z * MM);
        let _ = kq;
        let ten = if n.tep.contains("white") { "white (căn đầy đủ)" } else { "ponytail (căn đầy đủ)" };
        do_kieu(ten, &toc, &kc, &d, hi.y, mat);
        do_kieu(&format!("{} (chỉ căn thô)", &ten[..ten.find(' ').unwrap()]), &tho, &kc, &d, hi.y, mat);
    }
    // kiểu sinh
    println!();
    for (ma, nd) in MAC_DINH {
        let g = doc(ma, nd).expect("gói");
        let mut luoi = LuoiToc::clone(&sinh(&g.kieu, hop, &kc).luoi);
        xuong_toc::do_can::day_va_do(&mut luoi.dinh, &kc, 1e-3);
        do_kieu(ma, &luoi, &kc, &d, hi.y, mat);
        if g.kieu.mai > 0.0 {
            println!("{:44} | có mái: y_mai tham số {:.2} → {:+.1} mm so mắt", "", g.kieu.y_mai, (d.y(g.kieu.y_mai) - mat) * MM);
        }
    }
}

// ---- Bản sao chỉ-đọc của `sinh_dau` (module riêng tư, không đổi src): CHAN_TOC + MocDau::{moi, y, y_chan, phuong_vi} ----
const CHAN_TOC: [(f32, f32); 11] = [
    (0.0, 0.80), (25.0, 0.795), (42.0, 0.75), (56.0, 0.66), (68.0, 0.55), (78.0, 0.47), (88.0, 0.52), (100.0, 0.57), (116.0, 0.50), (138.0, 0.27), (180.0, 0.22),
];

struct MocDau {
    tam: Vec3,
    cam: f32,
    cao: f32,
}

fn noi_suy(bang: &[(f32, f32)], x: f32) -> f32 {
    let i = bang.partition_point(|p| p.0 < x).clamp(1, bang.len() - 1);
    let ((x0, y0), (x1, y1)) = (bang[i - 1], bang[i]);
    let t = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
    y0 + (y1 - y0) * t * t * (3.0 - 2.0 * t)
}

impl MocDau {
    fn moi<D: TruongKc>((lo, hi): (Vec3, Vec3), da: &D) -> MocDau {
        let giua = (lo + hi) * 0.5;
        let cao0 = hi.y - lo.y;
        let mut cam = lo.y;
        for i in 0..40 {
            let y = lo.y + cao0 * 0.4 * i as f32 / 40.0;
            if da.kc(Vec3::new(giua.x, y, lo.z + (hi.z - lo.z) * 0.80)).0 < 0.004 {
                cam = y;
                break;
            }
        }
        let cao = hi.y - cam;
        MocDau { tam: Vec3::new(giua.x, cam + 0.62 * cao, giua.z), cam, cao }
    }
    fn y(&self, y: f32) -> f32 {
        self.cam + y * self.cao
    }
    fn phuong_vi(&self, p: Vec3) -> f32 {
        let d = p - self.tam;
        d.x.abs().atan2(d.z).to_degrees()
    }
    fn y_chan(&self, pv: f32) -> f32 {
        self.y(noi_suy(&CHAN_TOC, pv))
    }
}
