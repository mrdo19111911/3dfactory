//! CHẨN ĐOÁN 4 ô da chạm da (háng 90°, ngồi xổm — đùi T/P), Antonia + xương phụ mặc định, k = 6, cùng thước ô:
//! 1. `nguon`: lật/xuyên/bẹp/V/r của ô với LBS, CoR, DQS (+ phụ) — LBS sụp thể tích thì CoR/DQS phải bớt hẳn.
//! 2. `lop`: tam giác lật/bẹp và cặp xuyên chia theo CHỖ (lúc nghỉ, theo trọng số + phía trước/sau tâm khớp):
//!    bung/mong (thân, w_đùi < 0,1), nep_ben/mong_dui (chuyển tiếp), dui_truoc/dui_sau (w_đùi > 0,9), goi (w_cẳng > 0,5);
//!    cặp xuyên thêm khoảng cách lúc nghỉ (< 1 cm, 1–3, 3–10, ≥ 10 cm) — "nếp" vs "hai mảng xa".
//! 3. `chuyen`: bề rộng dải chuyển tiếp trọng số hông–đùi (cm dọc trục đùi), trước/sau.
//! 4. `xuong`: capsule xương (bán kính = phân vị 25 % khoảng cách đỉnh trội tới đoạn xương — lõi bảo thủ) tự xuyên
//!    ở tư thế, trừ mức chồng sẵn lúc nghỉ (khớp liền kề).
//! 5. `can_duoi`: cận dưới cho da lý tưởng — xem `nep_chan/can.rs`.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test nep_chan -- --ignored --nocapture`.

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;
#[path = "nep_chan/can.rs"]
mod can;
#[path = "nep_chan/ro.rs"]
mod ro;
#[path = "kiem_da_4_ngoai_mau/tu_the.rs"]
#[allow(dead_code)]
mod tu_the;

use std::collections::BTreeMap;
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_do_da::{gian, lat, xuyen};
use xuong_kieu::kieu::*;

pub fn cay_con(k: &BoKhung, i: usize) -> Vec<bool> {
    let mut m = vec![false; k.so_xuong()];
    m[i] = true;
    for j in i + 1..k.so_xuong() {
        m[j] = k.xuong[j].cha.is_some_and(|c| m[c]);
    }
    m
}

pub fn w_tren(da: &Da, v: usize, m: &[bool]) -> f32 {
    let (xs, ws) = da.hang(v);
    xs.iter().zip(ws).filter(|(x, _)| m[**x as usize]).map(|(_, w)| *w).sum()
}

fn ten_lop(wd: f32, wc: f32, truoc: bool) -> &'static str {
    match (wc > 0.5, wd < 0.1, wd > 0.9, truoc) {
        (true, ..) => "goi",
        (_, true, _, true) => "bung",
        (_, true, _, false) => "mong",
        (_, _, true, true) => "dui_truoc",
        (_, _, true, false) => "dui_sau",
        (.., true) => "nep_ben",
        _ => "mong_dui",
    }
}

fn khoang_nghi(nv: &NhanVat, a: [u32; 3], b: [u32; 3]) -> f32 {
    a.iter().flat_map(|&i| b.iter().map(move |&j| nv.dinh[i as usize].distance(nv.dinh[j as usize]))).fold(f32::MAX, f32::min)
}

fn bin_cm(d: f32) -> &'static str {
    match d {
        d if d < 0.01 => "<1cm",
        d if d < 0.03 => "1-3cm",
        d if d < 0.10 => "3-10cm",
        _ => ">=10cm",
    }
}

fn in_bang(ten: &str, m: &BTreeMap<String, usize>) {
    let s: Vec<String> = m.iter().map(|(k, v)| format!("{k}={v}")).collect();
    println!("    {ten}: {}", s.join(" "));
}

#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn chan_doan_nep() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let da = nvk.da.as_ref().unwrap();
    let mut nguon: Vec<(&str, Box<dyn GanDa>)> = vec![("lbs", xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs)), ("dqs", xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs))];
    nguon.push(("cor", Box::new(xuong_da::kieu::GanCor { so_luong: 8, ..Default::default() })));
    nguon.iter_mut().for_each(|(_, g)| g.chuan_bi(&nvk));
    println!("co={} so_dinh={} so_tam={}", ti_le_co(&nvk.dinh), nvk.dinh.len(), nvk.tam.len());
    for t in bo_17(&nvk).unwrap().into_iter().filter(|t| t.ten == "hang_90" || t.ten == "ngoi_xom") {
        let mut lbs = None;
        for (ten, g) in &nguon {
            let (x, tg, mt) = gan_tu_the(&nvk, g.as_ref(), &phu, &t).unwrap();
            for v in t.vung.iter().filter(|v| nvk.khung.vrm_cua(v.xuong).is_some_and(|n| n.ten().contains("UpperLeg"))) {
                let c = do_mot_o(&nvk, &chuan_bi_vung(&nvk, v), &mt, &tg, &x);
                println!("NGUON {} {} {ten}: V {:.4} r {:.3} lat {} xuy {} bep {} nep {} gian2 {} loi {:.2} lom {:.2}", t.ten, nvk.khung.xuong[v.xuong].ten, c.v_v0, c.r_r0, c.lat, c.xuyen_them, c.bep05, c.nep_moi, c.gian2, c.loi_mm, c.lom_mm);
            }
            if *ten == "lbs" {
                lbs = Some((x, tg, mt));
            }
        }
        let (x, tg, mt) = lbs.unwrap();
        for v in t.vung.iter().filter(|v| nvk.khung.vrm_cua(v.xuong).is_some_and(|n| n.ten().contains("UpperLeg"))) {
            let b = v.xuong;
            let vd = chuan_bi_vung(&nvk, v);
            let tam = &vd.tam_nhom;
            let c0 = nvk.khung.dau(b);
            let cang = nvk.khung.xuong.iter().position(|x| x.cha == Some(b) && x.lop == LopXuong::Chinh).unwrap();
            let (md, mc) = (cay_con(&nvk.khung, b), cay_con(&nvk.khung, cang));
            let xoay = lat::xoay_tron(&nvk, &mt);
            let kh = can::khop(&nvk, b, cang, &mt);
            let _ = &md;
            // f = phần góc gập mà da của đỉnh theo (R̄ trộn, kể cả xương phụ): 0 = thân, 1 = đùi
            let lop_dinh = |i: u32| (can::ti_le_theo(&xoay[i as usize], &kh), w_tren(da, i as usize, &mc));
            let lop_tam = |tr: [u32; 3]| {
                let (wd, wc) = tr.iter().map(|&i| lop_dinh(i)).fold((0.0, 0.0), |a, w| (a.0 + w.0 / 3.0, a.1 + w.1 / 3.0));
                let g = tr.iter().map(|&i| nvk.dinh[i as usize]).sum::<Vec3>() / 3.0;
                ten_lop(wd, wc, g.z > c0.z)
            };
            println!("O {} {} (tam_nhom {}, R {:.3})", t.ten, nvk.khung.xuong[b].ten, tam.len(), vd.ban_kinh);
            let mut tong = BTreeMap::new();
            tam.iter().for_each(|&tr| *tong.entry(lop_tam(tr).to_string()).or_insert(0) += 1);
            in_bang("tam_nhom", &tong);
            let ml = lat::mat_na_lat(&nvk, &mt, &x, tam);
            let mut wx: BTreeMap<String, f32> = BTreeMap::new();
            for (&tr, _) in tam.iter().zip(ml.iter()).filter(|(_, &b)| b) {
                for &i in &tr {
                    let (xs, ws) = da.hang(i as usize);
                    xs.iter().zip(ws).for_each(|(&xx, &w)| *wx.entry(nvk.khung.xuong[xx as usize].ten.clone()).or_insert(0.0) += w);
                }
            }
            let mut wx: Vec<_> = wx.into_iter().collect();
            wx.sort_by(|a, b| b.1.total_cmp(&a.1));
            println!("    xuong cua tam lat: {:?}", wx.iter().take(6).map(|(t, w)| format!("{t}:{w:.0}")).collect::<Vec<_>>());
            let mb = gian::chi_tiet_gian(&nvk.dinh, &x, tam).mat_na_bep;
            for (ten, m) in [("lat", &ml), ("bep", &mb)] {
                let mut d = BTreeMap::new();
                tam.iter().zip(m.iter()).filter(|(_, &b)| b).for_each(|(&tr, _)| *d.entry(lop_tam(tr).to_string()).or_insert(0) += 1);
                in_bang(ten, &d);
            }
            let bo = xuyen::tam_cham(&nvk.dinh, tam);
            let cap: Vec<(u32, u32)> = xuyen::cap_tu_xuyen(&x, tam).into_iter().filter(|&(i, j)| !bo[i as usize] && !bo[j as usize]).collect();
            let (mut theo_lop, mut theo_kc) = (BTreeMap::new(), BTreeMap::new());
            for &(i, j) in &cap {
                let (a, bb) = (tam[i as usize], tam[j as usize]);
                let (la, lb) = (lop_tam(a), lop_tam(bb));
                let k = if la <= lb { format!("{la}|{lb}") } else { format!("{lb}|{la}") };
                *theo_lop.entry(k).or_insert(0) += 1;
                *theo_kc.entry(bin_cm(khoang_nghi(&nvk, a, bb)).to_string()).or_insert(0) += 1;
            }
            println!("    xuyen {} cap", cap.len());
            in_bang("xuyen_lop", &theo_lop);
            in_bang("xuyen_kc_nghi", &theo_kc);
            // 3. dải chuyển tiếp: t dọc trục đùi (cm) của đỉnh trong nhóm theo w_đùi
            let x0 = nvk.khung.xuong[b].nghi.col(1).truncate();
            let mut dinh: Vec<u32> = tam.iter().flatten().copied().collect();
            dinh.sort_unstable();
            dinh.dedup();
            for (phia, tr) in [("truoc", true), ("sau", false)] {
                let mut bins = [(f32::MAX, f32::MIN, 0usize); 3];
                for &i in dinh.iter().filter(|&&i| (nvk.dinh[i as usize].z > c0.z) == tr) {
                    let (wd, _) = lop_dinh(i);
                    let k = if wd < 0.1 { 0 } else if wd > 0.9 { 2 } else { 1 };
                    let s = (nvk.dinh[i as usize] - c0).dot(x0) * 100.0;
                    bins[k] = (bins[k].0.min(s), bins[k].1.max(s), bins[k].2 + 1);
                }
                println!("    chuyen {phia}: than t[{:.1},{:.1}]cm n{} | chuyen t[{:.1},{:.1}]cm n{} | dui t[{:.1},{:.1}]cm n{}", bins[0].0, bins[0].1, bins[0].2, bins[1].0, bins[1].1, bins[1].2, bins[2].0, bins[2].1, bins[2].2);
            }
            can::xuong(&nvk, b, &tg);
            can::can_duoi(&nvk, &kh, &xoay, &x, tam);
            can::can_bep(&nvk, &kh, tam, vd.ban_kinh_mom);
        }
        thu_uon(&nvk, &t, &x, &tg, &mt);
    }
}

/// Thử nguồn "nep" (uốn góc) với vài bộ tham số: chỉ số MỌI ô của tư thế, cờ "tệ hơn LBS" (`cham::te_hon`).
fn thu_uon(nv: &NhanVat, t: &xuong_do_da::tu_the_chuan::TuTheChuan, x: &[Vec3], tg: &[Mat4], mt: &[Mat4]) {
    use xuong_hinh_sua::cham::{te_hon, Bien};
    use xuong_hinh_sua::nep::{nguon_nep, CauHinhNep};
    let xa: f32 = std::env::var("XUONG_NEP_KEO_XA").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let ph: f32 = std::env::var("XUONG_NEP_PHONG_MM").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    println!("THU keo_xa {xa} phong_mm {ph}");
    for (bw, mo) in [(2.0, 0.75), (2.0, 0.6), (2.0, 0.5)] {
        let ch = CauHinhNep { be_rong: bw, keo_xa: xa, phong: ph * 1e-3, ..Default::default() };
        let Some(kq) = nguon_nep(nv, &t.vung, mt, x, &ch, mo) else {
            println!("UON {} be_rong {bw} mo_r {mo}: khong khop nao", t.ten);
            continue;
        };
        println!("UON {} be_rong {bw} do_manh {mo}: khop {:?}", t.ten, kq.khop.iter().map(|k| format!("{} theta {:.0} rc {:.3} k {:.3}/{:.3} dinh {}", nv.khung.xuong[k.xuong].ten, k.theta_do, k.r_chong, k.k_con, k.k_than, k.mat_na.len())).collect::<Vec<_>>());
        let tt = xuong_do_da::the_tich_than::tam_than_chinh(nv, xuong_do_da::the_tich_than::TI_LE_BO_MAC_DINH);
        let v0 = xuong_do_da::the_tich::the_tich_kin(&nv.dinh, &tt);
        println!("    V_than/V0: lbs {:.4} uon {:.4}", xuong_do_da::the_tich::the_tich_kin(x, &tt) / v0, xuong_do_da::the_tich::the_tich_kin(&kq.y, &tt) / v0);
        for v in &t.vung {
            let vd = chuan_bi_vung(nv, v);
            let (a, b) = (do_mot_o(nv, &vd, mt, tg, x), do_mot_o(nv, &vd, mt, tg, &kq.y));
            println!("    {}: V {:.4}->{:.4} lat {}->{} xuy {}->{} bep {}->{} nep {}->{} gian2 {}->{} canh {:.2}/{:.2}->{:.2}/{:.2} loi {:.2}->{:.2} lom {:.2}->{:.2} te {:?}",
                nv.khung.xuong[v.xuong].ten, a.v_v0, b.v_v0, a.lat, b.lat, a.xuyen_them, b.xuyen_them, a.bep05, b.bep05, a.nep_moi, b.nep_moi, a.gian2, b.gian2,
                a.canh_min, a.canh_max, b.canh_min, b.canh_max, a.loi_mm, b.loi_mm, a.lom_mm, b.lom_mm, te_hon(&a, &b, &Bien::default()));
        }
    }
}

/// Rò rỉ ngoài mẫu (vòng 2): bàn chân/đùi ở "ngồi xổm nửa" đổi khi bật nep. Nặng (dựng hình 2 lần).
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn ro_ri_ngoai_mau() {
    use tu_the::Phan::*;
    use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    // XUONG_NEP_PHU14=1: xương phụ cấu hình #14 (mặc định cũ, lượt 1 — nơi bật nep có chọn háng 90)
    let nvp = if std::env::var_os("XUONG_NEP_PHU14").is_some() {
        xuong_phu::cau_hinh::them_theo(&nv, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14)
    } else {
        xuong_phu::cau_hinh::them_mac_dinh(&nv)
    };
    let nvk = cat_nhan_vat(&nvp.expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let bo = |ch: &CauHinhDich| {
        let kq = dung_dich(&nvk, &phu, ch).expect("đích");
        println!("chon {:?}", kq.chon.iter().map(|c| format!("{} {} {}", c.tu_the, c.vung, c.cach)).collect::<Vec<_>>());
        println!("giua_them {:?}", kq.giua_them);
        xuong_hinh_sua::sinh::sinh(&nvk, &kq.mau).expect("sinh").0
    };
    let tat = bo(&CauHinhDich::default());
    let bat = if std::env::var_os("XUONG_NEP_EP_HANG").is_some() {
        // ÉP hình nep (mức 0,75) vào mẫu háng 90 (bỏ qua cổng) để xem hình đó có rò sang ô khác ở góc xen giữa không
        let mut kq = dung_dich(&nvk, &phu, &CauHinhDich::default()).expect("đích");
        let t = bo_17(&nvk).unwrap().into_iter().find(|t| t.ten == "hang_90").unwrap();
        let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
        g.chuan_bi(&nvk);
        let (x, _, mt) = gan_tu_the(&nvk, g.as_ref(), &phu, &t).unwrap();
        let mut y = xuong_hinh_sua::nep::nguon_nep(&nvk, &t.vung, &mt, &x, &Default::default(), 0.75).unwrap().y;
        xuong_hinh_sua::guong::doi_xung_hoa(&mut y, &x, &xuong_hinh_sua::guong::bang_guong(&nvk));
        let m = kq.mau.iter_mut().find(|m| m.ten == "hang_90").unwrap();
        m.sua.clear();
        xuong_hinh_sua::guong::chia_phan(&nvk, &t, &[0, 1], 0.3, &x, &y, m);
        println!("ep hang_90: {:?}", m.sua.iter().map(|s| (nvk.khung.xuong[s.0].ten.clone(), s.1.len())).collect::<Vec<_>>());
        xuong_hinh_sua::sinh::sinh(&nvk, &kq.mau).expect("sinh").0
    } else {
        bo(&CauHinhDich { nep: Some(xuong_hinh_sua::nep::CauHinhNep::default()), ..Default::default() })
    };
    let t = tu_the::dung(&nvk, "ngoi xom nua + khuyu 90", &[Hang(60.0), Goi(80.0), CoChan(15.0), Khuyu(90.0)]);
    ro::ro_ri(&nvk, &phu, &t, &tat, &bat);
}
