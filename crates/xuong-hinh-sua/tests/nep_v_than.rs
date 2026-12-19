//! CHẨN ĐOÁN V thân của nguồn "nep" ở háng 90° (đợt 14): vì sao uốn nếp bẹn làm |V thân − 1| tăng.
//! 1. Phân rã ΔV thân (uốn − LBS) theo nhóm tam giác: bên (T/P/giữa) × phía (con = đùi / thân) × trước/sau tâm khớp.
//! 2. Thể tích theo SỐ CUỘN (winding number) dọc cột: V kín có dấu (cách cổng đo) = ∫ w = V hợp (w ≥ 1) + phần
//!    CHỒNG (∫ max(w − 1, 0): vùng hai phần da xuyên nhau bị đếm hai lần) − phần âm. Nếu LBS chỉ "đủ" V thân nhờ
//!    đếm đôi phần chồng thì gỡ chồng (xuyên → 0) buộc V thân hụt đúng phần đó, trừ khi V hợp tăng (phải phồng).
//! Chạy: `cargo test -p xuong-hinh-sua --release --test nep_v_than -- --ignored --nocapture`.

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;

use std::collections::BTreeMap;
use xuong_do_da::cong::{cat::cat_nhan_vat, gan_tu_the, CauHinhCong};
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::the_tich_than::{tam_than_chinh, TI_LE_BO_MAC_DINH};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_hinh_sua::nep::{khop_nep, nguon_nep, ti_le_theo, CauHinhNep, KhopNep, PhiaThan};
use xuong_kieu::kieu::*;

/// (∫w, ∫ w≥1, ∫ max(w−1,0), ∫ max(−w,0), số cột hở) theo cột song song trục y, bước `h` (m), trong hộp xz `hop`
/// (None = cả lưới).
fn cuon(y: &[Vec3], tam: &[[u32; 3]], h: f32, hop: Option<(Vec3, Vec3)>) -> (f64, f64, f64, f64, usize) {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    y.iter().for_each(|p| (lo, hi) = (lo.min(*p), hi.max(*p)));
    if let Some((a, b)) = hop {
        (lo, hi) = (lo.max(a), hi.min(b));
    }
    let (nx, nz) = (((hi.x - lo.x) / h).ceil() as usize + 1, ((hi.z - lo.z) / h).ceil() as usize + 1);
    let mut bin: Vec<Vec<(f32, f32)>> = vec![Vec::new(); nx * nz]; // (y cắt, dấu)
    for t in tam {
        let [a, b, c] = t.map(|i| y[i as usize]);
        let (e1, e2) = (b - a, c - a);
        let ny = e1.z * e2.x - e1.x * e2.z;
        if ny.abs() < 1e-14 {
            continue;
        }
        let (x0, x1) = (a.x.min(b.x).min(c.x), a.x.max(b.x).max(c.x));
        let (z0, z1) = (a.z.min(b.z).min(c.z), a.z.max(b.z).max(c.z));
        let i0 = (((x0 - lo.x) / h).ceil().max(0.0)) as usize;
        let k0 = (((z0 - lo.z) / h).ceil().max(0.0)) as usize;
        let mut i = i0;
        while i < nx && lo.x + i as f32 * h <= x1 {
            let px = lo.x + i as f32 * h;
            let mut k = k0;
            while k < nz && lo.z + k as f32 * h <= z1 {
                let pz = lo.z + k as f32 * h;
                // toạ độ trọng tâm 2D (x, z)
                let d = e1.x * e2.z - e1.z * e2.x;
                let (qx, qz) = (px - a.x, pz - a.z);
                let u = (qx * e2.z - qz * e2.x) / d;
                let v = (e1.x * qz - e1.z * qx) / d;
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                    bin[i * nz + k].push((a.y + u * e1.y + v * e2.y, ny.signum()));
                }
                k += 1;
            }
            i += 1;
        }
    }
    let (mut tong, mut hop_v, mut chong, mut am, mut ho) = (0.0, 0.0, 0.0, 0.0, 0);
    let a2 = (h as f64) * (h as f64);
    for c in bin.iter_mut().filter(|c| !c.is_empty()) {
        c.sort_by(|p, q| q.0.total_cmp(&p.0)); // trên xuống
        if c.iter().map(|p| p.1 as i32).sum::<i32>() != 0 {
            ho += 1;
            continue;
        }
        let mut w = 0i32;
        for j in 0..c.len() - 1 {
            w += c[j].1 as i32;
            let l = (c[j].0 - c[j + 1].0) as f64 * a2;
            tong += w as f64 * l;
            hop_v += if w >= 1 { l } else { 0.0 };
            chong += (w - 1).max(0) as f64 * l;
            am += (-w).max(0) as f64 * l;
        }
    }
    (tong, hop_v, chong, am, ho)
}

fn in_cuon(nhan: &str, y: &[Vec3], tam: &[[u32; 3]], v0: f64, hop: Option<(Vec3, Vec3)>) -> (f64, f64, f64) {
    let (t, u, c, a, ho) = cuon(y, tam, 0.002, hop);
    println!("CUON {nhan}: int_w {:.5} hop {:.5} chong {:.5} am {:.5} (/V0) cot_ho {ho}", t / v0, u / v0, c / v0, a / v0);
    (u / v0, c / v0, a / v0)
}

#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn v_than_hang_90() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(&nvk);
    let tt = tam_than_chinh(&nvk, TI_LE_BO_MAC_DINH);
    let v0 = the_tich_kin(&nvk.dinh, &tt);
    println!("so_dinh {} so_tam_than {} V0 {v0:.5} m3", nvk.dinh.len(), tt.len());
    in_cuon("nghi", &nvk.dinh, &tt, v0, None);
    let muc: Vec<f32> = std::env::var("XUONG_NEP_MUC").ok().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![0.75, 1.0]);
    for t in bo_17(&nvk).unwrap().into_iter().filter(|t| t.ten == "hang_90") {
        let (x, _, mt) = gan_tu_the(&nvk, g.as_ref(), &phu, &t).unwrap();
        println!("== {} vung {:?}", t.ten, t.vung.iter().map(|v| nvk.khung.xuong[v.xuong].ten.clone()).collect::<Vec<_>>());
        println!("V_than LBS {:.5}", the_tich_kin(&x, &tt) / v0);
        in_cuon("lbs", &x, &tt, v0, None);
        let xoay = xuong_do_da::lat::xoay_tron(&nvk, &mt);
        let khop: Vec<_> = t.vung.iter().filter_map(|v| khop_nep(&nvk, v.xuong, &mt)).collect();
        for &m in &muc {
            let Some(kq) = nguon_nep(&nvk, &t.vung, &mt, &x, &CauHinhNep::default(), m) else { continue };
            println!("-- muc {m}: khop {:?}", kq.khop.iter().map(|k| format!("{} rc {:.3} k {:.3}/{:.3} dinh {}", nvk.khung.xuong[k.xuong].ten, k.r_chong, k.k_con, k.k_than, k.mat_na.len())).collect::<Vec<_>>());
            println!("V_than uon {:.5}", the_tich_kin(&kq.y, &tt) / v0);
            in_cuon("uon", &kq.y, &tt, v0, None);
            // phân rã ΔV theo tam giác (gốc 0, chỉ tam giác đổi)
            let mut bang: BTreeMap<String, f64> = BTreeMap::new();
            for tr in &tt {
                if tr.iter().all(|&i| kq.y[i as usize] == x[i as usize]) {
                    continue;
                }
                let vol = |p: &[Vec3]| {
                    let [a, b, c] = tr.map(|i| p[i as usize].as_dvec3());
                    a.dot(b.cross(c)) / 6.0
                };
                let dv = vol(&kq.y) - vol(&x);
                let gt = tr.iter().map(|&i| nvk.dinh[i as usize]).sum::<Vec3>() / 3.0;
                let ben = if gt.x > 0.01 { "+x" } else if gt.x < -0.01 { "-x" } else { "giua" };
                let kh = khop.iter().min_by(|a, b| a.c0.distance(gt).total_cmp(&b.c0.distance(gt))).unwrap();
                let phia = if tr.iter().map(|&i| ti_le_theo(&xoay[i as usize], kh)).sum::<f32>() / 3.0 >= 0.5 { "dui" } else { "than" };
                let truoc = if gt.z > kh.c0.z { "truoc" } else { "sau" };
                let psi = kh.tru(gt).2;
                let mat = if psi < std::f32::consts::PI { "trong" } else { "ngoai" };
                *bang.entry(format!("{ben} {phia} {truoc} {mat}")).or_default() += dv / v0;
            }
            bang.iter().for_each(|(k, v)| println!("    dV {k}: {v:+.5}"));
            println!("    dV tong {:+.5}", bang.values().sum::<f64>());
            // độ dời theo pháp tuyến LBS (âm = lún vào), theo phía + dải r0 tới tâm khớp gần nhất
            let mut n = Vec::new();
            xuong_kieu::kieu::phap_tuyen(&x, &nvk.tam, &mut n);
            let mut dd: BTreeMap<String, (usize, f32, f32, f32)> = BTreeMap::new();
            for v in 0..x.len() {
                if kq.y[v] == x[v] {
                    continue;
                }
                let kh = khop.iter().min_by(|a, b| a.c0.distance(nvk.dinh[v]).total_cmp(&b.c0.distance(nvk.dinh[v]))).unwrap();
                let r0 = nvk.dinh[v].distance(kh.c0);
                let phia = if ti_le_theo(&xoay[v], kh) >= 0.5 { "dui" } else { "than" };
                let e = dd.entry(format!("{phia} r0 {:02}cm", (r0 * 50.0).floor() as i32 * 2)).or_insert((0, 0.0, 0.0, 0.0));
                let dn = (kq.y[v] - x[v]).dot(n[v]);
                *e = (e.0 + 1, e.1 + dn, e.2.min(dn), e.3.max((kq.y[v] - x[v]).length()));
            }
            dd.iter().for_each(|(k, e)| println!("    doi {k}: n {} tb_phap {:+.1} mm min_phap {:+.1} mm max_doi {:.1} mm", e.0, e.1 / e.0 as f32 * 1e3, e.2 * 1e3, e.3 * 1e3));
        }
    }
}

/// Quét tham số uốn (gọi thẳng `uon`, không lọc liên thông): V thân + chỉ số 2 ô đùi + "tệ hơn LBS".
/// Biến môi trường `XUONG_NEP_QUET` = danh sách "be_rong:mo_r:muc:k_con:k_than" cách nhau bởi ';'.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn quet_hang_90() {
    use xuong_do_da::cong::{chuan_bi_vung, do_mot_o};
    use xuong_hinh_sua::cham::{te_hon, Bien};
    use xuong_hinh_sua::nep::{ban_kinh_chong, uon};
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(&nvk);
    let tt = tam_than_chinh(&nvk, TI_LE_BO_MAC_DINH);
    let v0 = the_tich_kin(&nvk.dinh, &tt);
    let t = bo_17(&nvk).unwrap().into_iter().find(|t| t.ten == "hang_90").unwrap();
    let (x, tg, mt) = gan_tu_the(&nvk, g.as_ref(), &phu, &t).unwrap();
    let xoay = xuong_do_da::lat::xoay_tron(&nvk, &mt);
    let vd: Vec<_> = t.vung.iter().map(|v| chuan_bi_vung(&nvk, v)).collect();
    let cs0: Vec<_> = vd.iter().map(|v| do_mot_o(&nvk, v, &mt, &tg, &x)).collect();
    let s = std::env::var("XUONG_NEP_QUET").unwrap_or("2:0.5:0.75:-1:-1;2:0.5:0.75:0:0;2:0.5:0.75:1:1;2:0:0.75:0:0;2:0.5:0.5:0:0".into());
    for cau in s.split(';') {
        let p: Vec<f32> = cau.split(':').map(|x| x.parse().unwrap_or(f32::NAN)).collect();
        let ch = CauHinhNep { be_rong: p[0], mo_r: p[1], giu_v_than: p.get(5).copied().filter(|g| *g > 0.0),
            phia_than: [PhiaThan::Cau, PhiaThan::TiepTuyen, PhiaThan::Bo, PhiaThan::KepLun(0.005)][p.get(6).map_or(1, |&m| m as usize)], ..CauHinhNep::default() };
        let mut y = x.clone();
        let mut so = 0;
        // k = "a": đúng đường `nguon_nep` (lọc liên thông + chọn k)
        if p[3].is_nan() {
            let kq = nguon_nep(&nvk, &t.vung, &mt, &x, &ch, p[2]).unwrap();
            so = kq.khop.iter().map(|k| k.mat_na.len()).sum();
            y = kq.y;
        }
        for v in t.vung.iter().filter(|_| !p[3].is_nan()) {
            let Some(kh) = khop_nep(&nvk, v.xuong, &mt) else { continue };
            let rc = ban_kinh_chong(&nvk, &kh, &xoay);
            let phia: Vec<bool> = xoay.iter().map(|r| ti_le_theo(r, &kh) >= 0.5).collect();
            let c1 = kh.m_cha.transform_point3(kh.c0);
            let rm = 0.16 * xuong_do_da::cong::ban_kinh_vung::ti_le_co(&nvk.dinh);
            let b = kh.c0.x.signum();
            let lom = nvk.dinh.iter().zip(&x).filter(|(q, _)| q.distance(kh.c0) < rm && q.x * b > 0.0).map(|(q, z)| q.distance(kh.c0) - z.distance(c1)).fold(0.0, f32::max);
            for (i, q, _) in uon(&nvk, &kh, (rc, p[2]), &ch, &x, ((p[3], p[4]), lom), &phia, None) {
                y[i as usize] = q;
                so += 1;
            }
        }
        let cs: Vec<_> = vd.iter().map(|v| do_mot_o(&nvk, v, &mt, &tg, &y)).collect();
        let kh: Vec<_> = t.vung.iter().filter_map(|v| khop_nep(&nvk, v.xuong, &mt)).collect();
        let (lun, loi, n5) = lun_than(&nvk, &kh, &xoay, &x, &y);
        println!("QUET {cau}: dinh {so} V_than {:.5} than: lun_max {lun:.1} mm loi_max {loi:.1} mm dinh>5mm {n5}", the_tich_kin(&y, &tt) / v0);
        for (a, b) in cs0.iter().zip(&cs) {
            println!("    V {:.4}->{:.4} lat {}->{} xuy {}->{} bep {}->{} nep {}->{} gian2 {}->{} canh {:.2}/{:.2}->{:.2}/{:.2} loi {:.2}->{:.2} lom {:.2}->{:.2} te {:?}",
                a.v_v0, b.v_v0, a.lat, b.lat, a.xuyen_them, b.xuyen_them, a.bep05, b.bep05, a.nep_moi, b.nep_moi, a.gian2, b.gian2,
                a.canh_min, a.canh_max, b.canh_min, b.canh_max, a.loi_mm, b.loi_mm, a.lom_mm, b.lom_mm, te_hon(a, b, &Bien::default()));
        }
    }
}

/// (lún max mm, lồi max mm theo pháp tuyến LBS, số đỉnh lún > 5 mm) của đỉnh PHÍA THÂN (theo < 1/2 góc gập của khớp
/// gần nhất) đã dời từ `x` sang `y`.
fn lun_than(nv: &NhanVat, kh: &[KhopNep], xoay: &[glam::Mat3], x: &[Vec3], y: &[Vec3]) -> (f32, f32, usize) {
    let mut n = Vec::new();
    xuong_kieu::kieu::phap_tuyen(x, &nv.tam, &mut n);
    let (mut lun, mut loi, mut n5) = (0f32, 0f32, 0);
    for v in (0..x.len()).filter(|&v| x[v] != y[v]) {
        let Some(k) = kh.iter().min_by(|a, b| a.c0.distance(nv.dinh[v]).total_cmp(&b.c0.distance(nv.dinh[v]))) else { continue };
        if ti_le_theo(&xoay[v], k) >= 0.5 {
            continue;
        }
        let d = (y[v] - x[v]).dot(n[v]) * 1e3;
        (lun, loi, n5) = (lun.max(-d), loi.max(d), n5 + usize::from(-d > 5.0));
    }
    (lun, loi, n5)
}
