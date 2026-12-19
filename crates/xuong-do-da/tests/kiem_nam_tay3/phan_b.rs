//! Phần B + C: tìm độc lập nghiệm kín nhất (cấu hình mặc định, bán kính trung vị), bỏ từng ràng buộc để chỉ ra cái chặn,
//! thử tư thế "tì cạnh trỏ".
use crate::ca_cau_hinh;
use crate::do_diem::*;
use crate::tim::{Tay, P};
use crate::tim_doc_lap::*;

fn tay2<'a>(ca: &'a crate::ctx::Ca, tg: &[xuong_kieu::kieu::Mat4], f: f64) -> Vec<[Tay<'a>; 2]> {
    let sets = vec![("tv".to_string(), ca.bk.iter().map(|x| x * f).collect::<Vec<f64>>())];
    vec![[0, 1].map(|s| Tay::moi_voi(ca, tg, s, &sets, 0.0))]
}

fn mo_ta(nhan: &str, t: &Tay, r: Option<(f64, P)>) {
    match r {
        None => println!("B {nhan:<34}: KHÔNG có nghiệm khả thi"),
        Some((o, p)) => {
            let c = t.cham(&p);
            let h: Vec<String> = c.ho.iter().map(|x| format!("{:+.2}", x * 1e3)).collect();
            println!("B {nhan:<34}: mục tiêu {o:.2} | xa {:.2} mm (trừ r cái {:.2}) | góc {:.2}° | hở[trỏ,giữa,nhẫn,út,lòng] {} | p = {:.2?}", c.xa * 1e3, c.xa_mat * 1e3, c.goc, h.join(","), p);
        }
    }
}

pub fn chay() {
    let ca = ca_cau_hinh(0);
    let tg = ca.dang(&ca.tt_nam).tg;
    let ls: usize = std::env::var("LS").ok().and_then(|x| x.parse().ok()).unwrap_or(30);
    let t = tay2(&ca, &tg, 1.0);
    let t0 = std::time::Instant::now();
    let base = Rb::goc();
    for (ten, muc) in [("Xa", Muc::Xa), ("Goc", Muc::Goc), ("Mix", Muc::Mix)] {
        mo_ta(&format!("cơ sở, mục tiêu {ten}"), &t[0][0], tim(&t, &base, muc, 0xC0FFEE, ls * 2));
        println!("   ({:.0}s)", t0.elapsed().as_secs_f64());
    }
    for le in [0.5, 1.0, 2.0] {
        let rb = Rb { le, ..base.clone() };
        mo_ta(&format!("hở ≥ {le} mm, Xa"), &t[0][0], tim(&t, &rb, Muc::Xa, 7 + le as u64, ls));
    }
    // bỏ từng ràng buộc: mục tiêu Xa rồi Goc
    let mut bien: Vec<(String, Rb, f64)> = Vec::new();
    let mut r = base.clone(); r.cap[4] = false; bien.push(("bỏ cặp cái–lòng bàn".into(), r, 1.0));
    let mut r = base.clone(); r.cap[2] = false; r.cap[3] = false; bien.push(("bỏ cặp cái–nhẫn,út".into(), r, 1.0));
    let mut r = base.clone(); r.cap[0] = false; r.cap[1] = false; bien.push(("bỏ cặp cái–trỏ,giữa".into(), r, 1.0));
    let mut r = base.clone(); r.cap = [false; 5]; bien.push(("bỏ MỌI hở (chỉ giữ phía lưng)".into(), r, 1.0));
    let mut r = base.clone(); r.lung = false; bien.push(("bỏ ràng buộc phía lưng".into(), r, 1.0));
    bien.push(("bán kính ×0,5".into(), base.clone(), 0.5));
    bien.push(("bán kính ×0 (xương mảnh)".into(), base.clone(), 0.0));
    for (khop, ten) in [(0, "CMC"), (1, "MCP"), (2, "IP")] {
        let mut r = base.clone();
        for j in 0..3 { let i = 3 * khop + j; r.gh[i] = (r.gh[i].0 * 2.0 - 0.0, r.gh[i].1 * 2.0) }
        bien.push((format!("giới hạn {ten} ×2 (cả 3 trục)"), r, 1.0));
    }
    let mut r = base.clone();
    for i in 0..9 { r.gh[i] = (r.gh[i].0 * 2.0, r.gh[i].1 * 2.0) }
    bien.push(("giới hạn MỌI khớp ×2".into(), r, 1.0));
    // riêng CMC gập/dạng
    let mut r = base.clone(); r.gh[1].1 = 100.0; bien.push(("CMC gập max 50→100".into(), r, 1.0));
    let mut r = base.clone(); r.gh[2] = (-80.0, 80.0); bien.push(("CMC dạng ±40→±80".into(), r, 1.0));
    let mut r = base.clone(); r.gh[0] = (-60.0, 60.0); bien.push(("CMC xoắn ±30→±60".into(), r, 1.0));
    for (ten, rb, f) in &bien {
        let tt = tay2(&ca, &tg, *f);
        mo_ta(&format!("{ten} / Xa"), &tt[0][0], tim(&tt, rb, Muc::Xa, 11, ls));
        mo_ta(&format!("{ten} / Goc"), &tt[0][0], tim(&tt, rb, Muc::Goc, 13, ls));
        println!("   ({:.0}s)", t0.elapsed().as_secs_f64());
    }
    // C: tì cạnh
    let mut r = base.clone(); r.lung = false;
    mo_ta("C tì cạnh: khe tới đốt giữa (không lưng)", &t[0][0], tim(&t, &r, Muc::Ben, 17, ls));
    mo_ta("C khe tới đốt giữa (có lưng)", &t[0][0], tim(&t, &base, Muc::Ben, 19, ls));
}

/// Phần D: tìm đối xứng, hở trung vị ≥ `le` mm ở CẢ 4 cấu hình; in 9 góc để dán vào `PROP`.
pub fn tim_4(le: f64, ls: usize, muc: Muc, lui: f64) {
    let cas: Vec<_> = (0..4).map(ca_cau_hinh).collect();
    let tgs: Vec<_> = cas.iter().map(|c| c.dang(&c.tt_nam).tg).collect();
    let ts: Vec<[Tay; 2]> = cas.iter().zip(&tgs).flat_map(|(c, tg)| tay2(c, tg, 1.0)).collect();
    let mut rb = Rb { le, ..Rb::goc() };
    for g in rb.gh.iter_mut() { *g = (g.0 + lui, g.1 - lui) }
    let r = tim(&ts, &rb, muc, 0xBADA55 + le as u64, ls);
    mo_ta(&format!("4 cấu hình, hở ≥ {le} mm, lùi biên {lui}°"), &ts[0][0], r);
    if let Some((_, p)) = r { println!("PROP_{le}_lui{lui} = {}", p.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(",")) }
}
