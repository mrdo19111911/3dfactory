//! Chẩn đoán lật tư thế NẮM TAY (DA đợt 12): #14, LBS, k = 6; chỉ ĐO, không sửa da/tư thế/ngưỡng.
//! Chạy: `cargo test -p xuong-do-da --release --test nam_tay_cd -- --ignored --nocapture --test-threads=1`
//! (tả đủ 5 câu: vị trí lật, xương tự xuyên, lưới nghỉ, trọng số, đối chứng 4 ngón / chỉ cái / cái ½ / 4 ngón ½).

mod chung_cong;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "nam_tay_cd/luoi.rs"]
mod luoi;
#[path = "nam_tay_cd/pose.rs"]
mod pose;
#[path = "nam_tay_cd/xuong.rs"]
mod xuong;

use std::collections::{BTreeMap, HashSet};

use chung_cong::antonia;
use ctx::{Ca, CH, TAY};
use xuong_phu::ngon::CauHinhNgon;

/// Câu 1 + 4: liệt kê tam giác lật của tay `s` (vùng, chuỗi trội 3 đỉnh, trọng số chuỗi).
fn cau1_4(ca: &Ca, s: usize, lat: &[u32]) {
    println!("  tay {}: {} tam giác thuộc tay, lật {} (toàn tay, không phụ thuộc ô)", TAY[s], ca.tam_tay[s].len(), lat.len());
    let mut theo: BTreeMap<String, usize> = BTreeMap::new();
    let (mut tron2, mut tron_ci) = (0, 0);
    for &t in lat {
        let c = ca.tam_c(t);
        let (vung, [(c0, d0), (c1, d1)]) = ca.vung_tam(s, c);
        *theo.entry(vung.clone()).or_default() += 1;
        let tr = ca.nv.tam[t as usize];
        let mut tb = [0f32; 7];
        for &v in &tr { for k in 0..7 { tb[k] += ca.cw[s][v as usize][k] / 3.0 } }
        let mut ix: Vec<usize> = (0..6).collect();
        ix.sort_by(|&a, &b| tb[b].total_cmp(&tb[a]));
        tron2 += (tb[ix[1]] >= 0.2) as usize;
        tron_ci += (tb[1] >= 0.15 && tb[2] >= 0.15) as usize;
        let w: Vec<String> = tr.iter().map(|&v| {
            let w = &ca.cw[s][v as usize];
            let mut i: Vec<usize> = (0..6).collect();
            i.sort_by(|&a, &b| w[b].total_cmp(&w[a]));
            format!("{}{:.2}/{}{:.2}", CH[i[0]], w[i[0]], CH[i[1]], w[i[1]])
        }).collect();
        println!("    tam#{t:<6} tâm mm ({:>6.1},{:>6.1},{:>6.1}) {:<14} gần: {} {:.1}r, {} {:.1}r | trội {} | w {}",
                 c.x * 1e3, c.y * 1e3, c.z * 1e3, vung, CH[c0], d0, CH[c1], d1,
                 tr.iter().map(|&v| CH[ca.troi(s, v)]).collect::<Vec<_>>().join(","), w.join("  "));
    }
    println!("    GOM VÙNG: {theo:?}");
    // đối chứng: tỉ lệ trộn hai chuỗi của MỌI tam giác tay
    let (mut n2, mut nci) = (0, 0);
    for &t in &ca.tam_tay[s] {
        let mut tb = [0f32; 7];
        for &v in &ca.nv.tam[t as usize] { for k in 0..7 { tb[k] += ca.cw[s][v as usize][k] / 3.0 } }
        let mut b = tb[..6].to_vec();
        b.sort_by(|a, c| c.total_cmp(a));
        n2 += (b[1] >= 0.2) as usize;
        nci += (tb[1] >= 0.15 && tb[2] >= 0.15) as usize;
    }
    println!("    TRỘN TRỌNG SỐ (TB 3 đỉnh): chuỗi thứ hai ≥ 0,2: lật {}/{} · cả tay {}/{} ; cái≥0,15 & trỏ≥0,15: lật {}/{} · cả tay {}/{}",
             tron2, lat.len(), n2, ca.tam_tay[s].len(), tron_ci, lat.len(), nci, ca.tam_tay[s].len());
}

/// Câu 1b: mỗi ô — số tam giác nhóm, số lật; giao/hợp tập lật của 4 ô gốc ngón.
fn cac_o(ca: &Ca, d: &ctx::Dang) {
    let r = ca.lat_o(d);
    for s in 0..2u8 {
        let mut goc: Vec<HashSet<[u32; 3]>> = Vec::new();
        let tong: usize = r.iter().filter(|x| x.1 == s).map(|x| x.3.len()).sum();
        let mut dong = Vec::new();
        for ((ten, b, n, l), (_, _, vd)) in r.iter().zip(&ca.o).filter(|(x, _)| x.1 == s) {
            dong.push(format!("{ten}:{}/{n}(R {:.0}mm)", l.len(), vd.ban_kinh * 1e3));
            if ten.contains(".01.") && !ten.to_lowercase().contains("thumb") && *b == s { goc.push(l.iter().copied().collect()) }
        }
        let hop: HashSet<_> = goc.iter().flatten().copied().collect();
        let giao = hop.iter().filter(|t| goc.iter().all(|g| g.contains(*t))).count();
        println!("  [ô] tay {} Σ lật ô = {tong}; {}\n      4 ô gốc ngón: hợp {} tam giác lật khác nhau, giao cả 4 = {giao} (nếu giao ≈ mỗi ô ⇒ cùng tập, đếm cả bàn)",
                 TAY[s as usize], dong.join(" "), hop.len());
    }
}

/// Đối chứng: tổng lật toàn tay + Σ lật theo ô + gom vùng (chỉ tay TRÁI+PHẢI).
fn thu(ca: &Ca, ten: &str, f_ngon: f64, f_cai: f64) {
    let t = pose::bien_the(ca, &ca.tt_nam, f_ngon, f_cai);
    let d = ca.dang(&t);
    let mut out = format!("  [{ten}] ");
    for s in 0..2 {
        let lat = ca.lat_tam(&d, &ca.tam_tay[s]);
        let mut theo: BTreeMap<String, usize> = BTreeMap::new();
        for &x in &lat { *theo.entry(ca.vung_tam(s, ca.tam_c(x)).0).or_default() += 1 }
        let o: usize = ca.lat_o(&d).iter().filter(|x| x.1 as usize == s).map(|x| x.3.len()).sum();
        out += &format!("tay {}: lật toàn tay {} · Σ lật 15 ô {o} · {theo:?}   ", TAY[s], lat.len());
    }
    println!("{out}");
}

#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture --test-threads=1"]
fn chan_doan_nam_tay() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let cs: [(&str, CauHinhNgon); 3] = [("TẮT xương ngón", CauHinhNgon::default()), ("KHUYEN_DUNG", CauHinhNgon::KHUYEN_DUNG), ("GOC_GON", CauHinhNgon::GOC_GON)];
    for (i, (ten, ch)) in cs.iter().enumerate() {
        let ca = Ca::moi(&nvp, ch);
        println!("\n===== CẤU HÌNH {ten} · {} xương · bẻ tư thế f=1 lệch quaternion {:.2e}", ca.nv.khung.so_xuong(), pose::lech_tai_tao(&ca, &ca.tt_nam));
        let d = ca.dang(&ca.tt_nam);
        if i == 0 {
            println!("--- CÂU 2 (mức xương, độc lập cấu hình) ---");
            for (n, fn_, fc) in [("nắm tay đủ", 1.0, 1.0), ("chỉ 4 ngón", 1.0, 0.0), ("chỉ cái", 0.0, 1.0), ("cái ½", 0.0, 0.5)] {
                let dd = ca.dang(&pose::bien_the(&ca, &ca.tt_nam, fn_, fc));
                xuong::bao_xuong(&ca, n, &dd.tg);
            }
        }
        println!("--- CÂU 1 + 4: tam giác lật, nắm tay đủ ---");
        cac_o(&ca, &d);
        for s in 0..2 {
            let lat = ca.lat_tam(&d, &ca.tam_tay[s]);
            cau1_4(&ca, s, &lat);
            println!("--- CÂU 3: lưới nghỉ, tay {} ---", TAY[s]);
            let canh = luoi::lap_canh(&ca.nv.tam);
            let ds = |v: &[u32]| v.iter().map(|&t| luoi::do_tam(&ca, &canh, t, &ca.tam_tay[s])).collect::<Vec<_>>();
            let nguoi: Vec<u32> = ca.tam_tay[s].iter().copied().filter(|t| !lat.contains(t)).step_by(5).collect();
            luoi::tom_tat("lật", &ds(&lat));
            luoi::tom_tat("không lật", &ds(&nguoi));
        }
        println!("--- ĐỐI CHỨNG TƯ THẾ (câu 4a/b/c) ---");
        thu(&ca, "nắm đủ", 1.0, 1.0);
        thu(&ca, "a: chỉ 4 ngón, cái nghỉ", 1.0, 0.0);
        thu(&ca, "b: chỉ cái, 4 ngón nghỉ", 0.0, 1.0);
        thu(&ca, "c: cái ½, 4 ngón nghỉ", 0.0, 0.5);
        thu(&ca, "d: 4 ngón ½, cái nghỉ", 0.5, 0.0);
        thu(&ca, "e: cái ½ + 4 ngón đủ", 1.0, 0.5);
        thu(&ca, "f: nghỉ (kiểm 0)", 0.0, 0.0);
    }
}
