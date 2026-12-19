//! (c) số đo lệch pháp tuyến: cỡ tập · tất định bit/luồng · lệch của ứng viên hợp lệ (snapshot, bao, quay cứng).
use super::doi::*;
use super::phap::*;
use std::collections::HashMap;
use std::fmt::Write;

const KHOA: [&str; 3] = ["hang_90", "ngoi_xom", "vai_150"];
const CHI: [&str; 7] = ["APP_E", "A14", "AV1", "G19", "G20", "GOC4", "CO"];

fn ban_hash(ca: &Ca) -> u64 {
    ca.tu.iter().fold(0u64, |h, t| h.rotate_left(7) ^ bam(&t.dinh))
}

pub fn chay() -> String {
    let doi = cac_doi(true);
    let mut md = String::new();
    // tất định: dựng APP 3 lần (cùng luồng, luồng phụ, luồng phụ thứ hai)
    let app_d = &doi[0];
    let h1 = ban_hash(&dung(app_d));
    let h2 = ban_hash(&dung(app_d));
    let h3 = std::thread::scope(|s| s.spawn(|| ban_hash(&dung(app_d))).join().unwrap());
    let _ = writeln!(md, "## Tất định\n\nbăm 17 tư thế APP: lần1 {h1:016x}, lần2 {h2:016x}, luồng phụ {h3:016x}; trùng bit: {}\n(so giữa các tiến trình/RAYON/số luồng: chạy lại test và đối chiếu dòng này; số luồng hệ thống {})\n", h1 == h2 && h2 == h3,
        std::thread::available_parallelism().map_or(0, |x| x.get()));
    let ca: HashMap<&str, Ca> = doi.iter().map(|d| (d.ma, dung(d))).collect();
    let app = &ca["APP"];
    // cỡ tập
    let _ = writeln!(md, "## Cỡ tập thân (độc lập) — tác giả nói háng 1 072, vai ~620\n");
    for tt in KHOA {
        for (vrm, v) in &app.tu(tt).o {
            let n = tap_than(&app.nvk, v.xuong, app.s).len();
            let _ = writeln!(md, "- {tt}/{vrm}: {n} đỉnh");
        }
    }
    // lệch của từng đối tượng so APP: snapshot / quay cứng / bao
    let _ = writeln!(md, "\n## Lệch so ẢNH CHỤP APP (mm, theo pháp tuyến; tập thân APP). max|d| / lún / phồng / #>5mm. Mốc đề xuất: max ≤ 1,5, #>5 = 0\n");
    let _ = writeln!(md, "| đối tượng | ô | snapshot max / lún / phồng / #>5 | bao (loại chính nó) max / #>5 | quay cứng max (APP gốc → đối tượng) |\n|---|---|---|---|---|");
    let mut toi_da: HashMap<&str, (f32, u32)> = HashMap::new();
    for d in doi.iter().skip(1).filter(|d| ca[d.ma].nvk.dinh.len() == app.nvk.dinh.len()) {
        let c = &ca[d.ma];
        for tt in app.tu.iter().map(|t| t.ten.as_str()) {
            let (ta, tc) = (app.tu(tt), c.tu(tt));
            for (vrm, v) in &ta.o {
                let than = tap_than(&app.nvk, v.xuong, app.s);
                let n = n_dinh(&ta.dinh, &app.nvk.tam);
                let sn = do_lech(&than, &tc.dinh, &ta.dinh, &n, app.s);
                let e = toi_da.entry(d.ma).or_default();
                *e = (e.0.max(sn.max_abs), e.1.max(sn.dem));
                if !KHOA.contains(&tt) {
                    continue;
                }
                let kh: Vec<&[glam::Vec3]> = CHI.iter().filter(|m| **m != d.ma).map(|m| &ca[m].tu(tt).dinh[..]).collect();
                let (lo, hi) = bao(&than, &kh, &ta.dinh, &n, app.s);
                let (bm, bd) = ngoai_bao(&than, &tc.dinh, &ta.dinh, &n, app.s, &lo, &hi);
                let rb = xuong_than(&app.nvk, v.xuong);
                let (ra, rc) = (cung_theo_than(&app.nvk, &ta.m, rb), cung_theo_than(&c.nvk, &tc.m, rb));
                let (rn, rn2) = (n_dinh(&ra, &app.nvk.tam), n_dinh(&rc, &app.nvk.tam));
                let (da, dc) = (do_lech(&than, &ta.dinh, &ra, &rn, app.s), do_lech(&than, &tc.dinh, &rc, &rn2, app.s));
                let _ = writeln!(md, "| {} | {tt}/{vrm} | {:.2} / {:.2} / {:.2} / {} | {bm:.2} / {bd} | {:.1} → {:.1} |", d.ma, sn.max_abs, sn.lun, sn.phong, sn.dem, da.max_abs, dc.max_abs);
            }
        }
    }
    let _ = writeln!(md, "\n### Lệch snapshot lớn nhất qua MỌI tư thế có ô háng/vai (max|d| mm, #>5mm lớn nhất)\n");
    for d in doi.iter().skip(1).filter(|d| toi_da.contains_key(d.ma)) {
        let _ = writeln!(md, "- {}: {:.2} mm, {} đỉnh", d.ma, toi_da[d.ma].0, toi_da[d.ma].1);
    }
    md
}
