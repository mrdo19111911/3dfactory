//! Chẩn đoán nguồn "kẽ" (DA-5.2, đợt 14): nắm tay, nền = mặc định + `GOC_GON`, LBS, k = 6. In đỉnh lồi nhất của ô gốc trỏ
//! và tam giác lật của ô gốc trỏ/giữa kèm trọng số theo chuỗi (bàn / chuỗi lệch / chuỗi khác).
//! Chạy: `cargo test -p xuong-hinh-sua --release --test ke_cd -- --ignored --nocapture`.
#![allow(dead_code)]

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;

use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, do_mot_o, gan_tu_the};
use xuong_hinh_sua::kieu::*;

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

/// `KE_THU="tau,goc_day,truot0,truot1;…"`: đo ô tay nắm tay (LBS vs nguồn kẽ) cho từng cấu hình.
#[test]
#[ignore = "chẩn đoán"]
fn ke_thu() {
    use xuong_hinh_sua::ke::{CauHinhKe, GanKe};
    let nv0 = nap::nap_nv("lbs_antonia", "antonia").expect("golden");
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv0).unwrap();
    let nv = cat_nhan_vat(&xuong_phu::ngon::them_vao(&nvp, &xuong_phu::ngon::CauHinhNgon::GOC_GON).unwrap(), 6);
    let phu = xuong_phu::chuoi::mac_dinh();
    let t = xuong_do_da::tu_the_chuan::bo_ten(&nv, &["nam_tay"], Default::default()).unwrap().remove(0);
    let mut ds = vec![("LBS".to_string(), None)];
    let s = std::env::var("KE_THU").unwrap_or_else(|_| "0.1,0.35,0.6,1.0".into());
    for c in s.split(';').filter(|c| !c.trim().is_empty()) {
        let f: Vec<f64> = c.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let giu_hai = [f.get(4).copied().unwrap_or(0.0), f.get(5).copied().unwrap_or(0.0)];
        let ch = CauHinhKe { tau: f[0] as f32, goc_day: f[1], truot: [f[2], f[3]], giu_hai, ..Default::default() };
        ds.push((c.to_string(), Some(ch)));
    }
    for (ten, ch) in ds {
        let g: Box<dyn GanDa> = match ch {
            Some(c) => {
                let k = GanKe::moi(lbs(&nv), c, &nv);
                println!("[{ten}] trượt {} đỉnh, chuỗi {:?}", k.vung.truot.len(), k.vung.chuoi);
                Box::new(k)
            }
            None => lbs(&nv),
        };
        let t0 = std::time::Instant::now();
        let (x, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
        println!("[{ten}] gắn {:.1} ms", t0.elapsed().as_secs_f64() * 1e3);
        for vg in &t.vung {
            let tn = &nv.khung.xuong[vg.xuong].ten;
            if !(tn.contains(".01") || tn.contains("thumb.02")) {
                continue;
            }
            let c = do_mot_o(&nv, &chuan_bi_vung(&nv, vg), &m, &tg, &x);
            println!("  {tn:<14} V {:.3} r {:.3} lat {:>2} loi {:>5.2} lom {:>5.2} gian2 {:>3} bep {:>3} nep {:>3} xuyen {:>3} canh {:.2}/{:.2}",
                     c.v_v0, c.r_r0, c.lat, c.loi_mm, c.lom_mm, c.gian2, c.bep05, c.nep_moi, c.xuyen_them, c.canh_min, c.canh_max);
        }
    }
}

#[test]
#[ignore = "chẩn đoán"]
fn ke_cd() {
    let nv0 = nap::nap_nv("lbs_antonia", "antonia").expect("golden");
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv0).unwrap();
    let nv = cat_nhan_vat(&xuong_phu::ngon::them_vao(&nvp, &xuong_phu::ngon::CauHinhNgon::GOC_GON).unwrap(), 6);
    let phu = xuong_phu::chuoi::mac_dinh();
    let t = xuong_do_da::tu_the_chuan::bo_ten(&nv, &["nam_tay"], Default::default()).unwrap().remove(0);
    let g = lbs(&nv);
    let (x, tg, m) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
    let kh = &nv.khung;
    let (chu, goc) = xuong_phu::ngon_cai::ro::ma_chuoi(kh);
    for (i, (b, d)) in goc.iter().enumerate() {
        println!("chuoi {i}: ban {} dot1 {} goc_ke {:.3}", kh.xuong[*b].ten, kh.xuong[*d].ten, xuong_phu::ngon_cai::ro::goc_ke(kh, &goc, i));
    }
    let da = nv.da.as_ref().unwrap();
    let wchuoi = |v: usize| {
        let (xs, ws) = da.hang(v);
        let mut s = String::new();
        for (&b, &w) in xs.iter().zip(ws) {
            let c = chu[b as usize].map_or("-".to_string(), |c| c.to_string());
            s += &format!(" {}[{c}]:{w:.2}", kh.xuong[b as usize].ten);
        }
        s
    };
    for vg in &t.vung {
        let ten = &kh.xuong[vg.xuong].ten;
        if !(ten.contains("index.01") || ten.contains("middle.01") || ten.contains("thumb")) {
            continue;
        }
        let vd = chuan_bi_vung(&nv, vg);
        let c = do_mot_o(&nv, &vd, &m, &tg, &x);
        println!("\n== {ten}: V {:.3} lat {} loi {:.2} lom {:.2} gian2 {} bep {} canh {:.2}/{:.2} | R {:.4} Rm {:.4}", c.v_v0, c.lat, c.loi_mm, c.lom_mm, c.gian2, c.bep05, c.canh_min, c.canh_max, vd.ban_kinh, vd.ban_kinh_mom);
        let c1 = tg[vg.xuong].w_axis.truncate();
        let mut ds: Vec<(f32, u32)> = vd.dinh_mom.iter().map(|&v| ((x[v as usize] - c1).length() - (nv.dinh[v as usize] - vd.tam_nghi).length(), v)).collect();
        ds.sort_by(|a, b| b.0.total_cmp(&a.0));
        let ben = if ten.ends_with(".L") { "L" } else { "R" };
        let (bt, bi) = (kh.vi_tri(&format!("thumb.02.{ben}")).unwrap(), kh.vi_tri(&format!("f_index.01.{ben}")).unwrap());
        let (ct0, ci0) = (kh.dau(bt), kh.dau(bi));
        let (ct1, ci1) = (tg[bt].w_axis.truncate(), tg[bi].w_axis.truncate());
        println!("  D cái2–trỏ1 nghỉ {:.1} → {:.1} mm", ct0.distance(ci0) * 1e3, ct1.distance(ci1) * 1e3);
        for (d, v) in ds.iter().take(6) {
            let (p0, p1) = (nv.dinh[*v as usize], x[*v as usize]);
            println!("  loi {:.2} mm v{v} r0 {:.1} mm | tới cái2 {:.1}→{:.1}, tới trỏ1 {:.1}→{:.1} |{}", d * 1000.0, (p0 - vd.tam_nghi).length() * 1000.0,
                     p0.distance(ct0) * 1e3, p1.distance(ct1) * 1e3, p0.distance(ci0) * 1e3, p1.distance(ci1) * 1e3, wchuoi(*v as usize));
        }
        let mat = xuong_do_da::lat::mat_na_lat(&nv, &m, &x, &vd.tam_nhom);
        for (tt, _) in vd.tam_nhom.iter().zip(&mat).filter(|(_, l)| **l) {
            println!("  LAT {:?}", tt);
            for &v in tt {
                println!("     v{v} r0 {:.1} |{}", (nv.dinh[v as usize] - vd.tam_nghi).length() * 1000.0, wchuoi(v as usize));
            }
        }
    }
}
