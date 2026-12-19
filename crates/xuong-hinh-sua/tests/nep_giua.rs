//! CHẨN ĐOÁN góc xen giữa + V thân 17 tư thế của nguồn "nep" (đợt 14): dựng hình sửa TẮT và BẬT (cùng lần chạy) trên
//! Antonia + phụ mặc định, k = 6; in |V thân − 1| từng tư thế (tắt/bật) và, ở các góc xen giữa (f = 1/3 … 0,9) giữa
//! tiền nhiệm và tư thế có khớp đã uốn, chỉ số nào của ô nào tệ hơn LBS + phụ (`cham::te_hon`, luật của `kiem_giua`).
//! Chạy: `cargo test -p xuong-hinh-sua --release --test nep_giua -- --ignored --nocapture`.

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;

use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::the_tich_than::{tam_than_chinh, TI_LE_BO_MAC_DINH};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_hinh_sua::cham::{te_hon, Bien};
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::giua::{cap_lien_ke, tu_the_giua};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::nep::{khop_nep, ti_le_theo, CauHinhNep};
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

#[test]
#[ignore = "nặng (~5 phút): --release -- --ignored --nocapture"]
fn giua_va_v_than() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let dung = |ch: &CauHinhDich| {
        let t = std::time::Instant::now();
        let kq = dung_dich(&nvk, &phu, ch).expect("đích");
        let (bo, _) = sinh(&nvk, &kq.mau).expect("sinh");
        println!("DUNG {:.1}s hinh {} giua_them {:?} giua_xau {:?}", t.elapsed().as_secs_f64(), bo.so_hinh(), kq.giua_them, kq.giua_xau);
        println!("  chon_nep {:?}", kq.chon.iter().filter(|c| c.cach.starts_with("nep")).map(|c| format!("{} {} {}", c.tu_the, c.vung, c.cach)).collect::<Vec<_>>());
        GanHinhSua::moi(lbs(&nvk), bo, &nvk)
    };
    let tat = dung(&CauHinhDich::default());
    let bat = dung(&CauHinhDich { nep: Some(CauHinhNep::default()), ..CauHinhDich::default() });
    let g = lbs(&nvk);
    let tt = tam_than_chinh(&nvk, TI_LE_BO_MAC_DINH);
    let v0 = the_tich_kin(&nvk.dinh, &tt);
    let bo = bo_17(&nvk).unwrap();
    let lech = |gan: &dyn GanDa, t: &xuong_do_da::tu_the_chuan::TuTheChuan| (the_tich_kin(&gan_tu_the(&nvk, gan, &phu, t).unwrap().0, &tt) / v0 - 1.0).abs();
    for t in &bo {
        println!("VTHAN {:<12} lbs {:.5} tat {:.5} bat {:.5}", t.ten, lech(g.as_ref(), t), lech(&tat, t), lech(&bat, t));
    }
    // lún/lồi theo pháp tuyến LBS của da PHÍA THÂN (theo < 1/2 góc gập háng; bụng dưới + mông) trong R vùng đùi
    for t in bo.iter().filter(|t| t.ten == "hang_90" || t.ten == "ngoi_xom") {
        let (x, _, mt) = gan_tu_the(&nvk, g.as_ref(), &phu, t).unwrap();
        let xoay = xuong_do_da::lat::xoay_tron(&nvk, &mt);
        let kh: Vec<_> = t.vung.iter().filter(|v| nvk.khung.vrm_cua(v.xuong).is_some_and(|n| n.ten().contains("UpperLeg"))).filter_map(|v| khop_nep(&nvk, v.xuong, &mt)).collect();
        let mut n = Vec::new();
        xuong_kieu::kieu::phap_tuyen(&x, &nvk.tam, &mut n);
        let r = 0.22 * xuong_do_da::cong::ban_kinh_vung::ti_le_co(&nvk.dinh);
        for (ten, gan) in [("tat", &tat), ("bat", &bat)] {
            let y = gan_tu_the(&nvk, gan, &phu, t).unwrap().0;
            let mut d: Vec<f32> = Vec::new();
            for v in 0..x.len() {
                let Some(k) = kh.iter().filter(|k| k.c0.x * nvk.dinh[v].x > 0.0).min_by(|a, b| a.c0.distance(nvk.dinh[v]).total_cmp(&b.c0.distance(nvk.dinh[v]))) else { continue };
                if nvk.dinh[v].distance(k.c0) < r && ti_le_theo(&xoay[v], k) < 0.5 {
                    d.push((y[v] - x[v]).dot(n[v]) * 1e3);
                }
            }
            let mut lun: Vec<f32> = d.iter().map(|&a| (-a).max(0.0)).collect();
            lun.sort_by(|a, b| a.total_cmp(b));
            let p99 = lun.get(lun.len() * 99 / 100).copied().unwrap_or(0.0);
            let loi = d.iter().fold(0f32, |m, &a| m.max(a));
            println!("LUN {} {ten}: dinh {} lun_max {:.1} mm p99 {p99:.1} mm dinh>5mm {} loi_max {loi:.1} mm", t.ten, d.len(), lun.last().copied().unwrap_or(0.0), lun.iter().filter(|&&a| a > 5.0).count());
        }
    }
    let bien = Bien::default();
    for (a, b) in cap_lien_ke(&bo).into_iter().filter(|&(_, b)| bo[b].ten == "hang_90" || bo[b].ten == "ngoi_xom") {
        for f in [1.0 / 3.0, 2.0 / 3.0, 0.8, 1.0] {
            let m = tu_the_giua(&nvk, a.map(|i| &bo[i]), &bo[b], f);
            let (x, tg, mt) = gan_tu_the(&nvk, g.as_ref(), &phu, &m).unwrap();
            let (y0, y1) = (gan_tu_the(&nvk, &tat, &phu, &m).unwrap().0, gan_tu_the(&nvk, &bat, &phu, &m).unwrap().0);
            for v in &m.vung {
                let vd = chuan_bi_vung(&nvk, v);
                let (c, c0, c1) = (do_mot_o(&nvk, &vd, &mt, &tg, &x), do_mot_o(&nvk, &vd, &mt, &tg, &y0), do_mot_o(&nvk, &vd, &mt, &tg, &y1));
                let (e0, e1) = (te_hon(&c, &c0, &bien), te_hon(&c, &c1, &bien));
                println!(
                    "GIUA {}@{f:.2} {:<10} tat {:?} bat {:?} | lbs canh {:.2}/{:.2} V {:.4} gian2 {} bep {} lat {} | bat canh {:.2}/{:.2} V {:.4} gian2 {} bep {} lat {} xuy {} nep {}",
                    bo[b].ten, nvk.khung.xuong[v.xuong].ten, e0, e1, c.canh_min, c.canh_max, c.v_v0, c.gian2, c.bep05, c.lat, c1.canh_min, c1.canh_max, c1.v_v0, c1.gian2, c1.bep05, c1.lat, c1.xuyen_them, c1.nep_moi
                );
            }
        }
    }
}
