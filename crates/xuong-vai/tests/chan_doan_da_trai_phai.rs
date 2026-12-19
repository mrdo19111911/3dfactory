//! Chẩn đoán (luợt 6): da/xương mảnh đồ có đúng BÊN trái/phải không, và khi đi bộ (đùi ±30°) áo cách chân của nó bao xa.
//! Đúng lời gọi app: thân Antonia, `mac_nghi_co_da`, `AoNhanh::moi`. In bảng + ghi OBJ (thân/áo, nghỉ + đi bộ) cho ảnh.
//! Chạy: `bash xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_da_trai_phai -- --ignored --nocapture`

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_that::tu_the::{nghi, than_va_ma_tran};
use chung_vua::mac;
use xuong_kieu::dong_hoc::the_gioi;
use xuong_kieu::kieu::{Da, Mat4, Quat, Vec3};
use xuong_kieu::lbs::lbs_dinh;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::ao_nhanh::{AoNhanh, CachDi};
use xuong_vai::cung_xuong::manh_roi;
use xuong_vai::mac_nghi::mac_nghi_co_da;

/// Bên của xương theo đầu xương nghỉ: +1 / −1 / 0 (giữa).
fn ben_xuong(nv: &xuong_kieu::kieu::NhanVat) -> Vec<i32> {
    nv.khung.xuong.iter().map(|x| { let t = x.nghi.w_axis.x; if t.abs() < 0.02 { 0 } else if t > 0.0 { 1 } else { -1 } }).collect()
}

/// Xương trội (trọng số lớn nhất) của đỉnh `i`.
fn troi(da: &Da, i: usize) -> Option<u32> {
    let (xs, ws) = da.hang(i);
    xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map(|(&x, _)| x)
}

fn pct(v: &mut Vec<f32>, q: f32) -> f32 {
    if v.is_empty() { return f32::NAN; }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f32 * q) as usize]
}

/// Lưới con của thân: tam giác nằm hẳn một bên (dấu x) và dưới độ cao `yc`.
fn chan_con(dinh: &[Vec3], tam: &[[u32; 3]], yc: f32, dau: f32) -> KcLuoi {
    let tot = |i: u32| dinh[i as usize].y < yc && dinh[i as usize].x * dau > 0.0;
    KcLuoi::moi(dinh, &tam.iter().copied().filter(|t| t.iter().all(|&i| tot(i))).collect::<Vec<_>>())
}

fn ghi_obj(ten: &str, v: &[Vec3], f: &[[u32; 3]]) {
    let d = chung_that::thu_muc_ra().join("lech_ao").join("luot6");
    std::fs::create_dir_all(&d).unwrap();
    let mut s = String::new();
    for p in v { s += &format!("v {} {} {}\n", p.x, p.y, p.z); }
    for t in f { s += &format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1); }
    std::fs::write(d.join(ten), s).unwrap();
}

#[test]
#[ignore = "cần model thật; chẩn đoán"]
fn da_trai_phai_do_chien() {
    let hau = std::env::var("HAU").unwrap_or_else(|_| "truoc".into());
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let nv = &t.nv;
    let ben = ben_xuong(nv);
    let kho = KhoThat::mo();
    let (ymin, ymax) = than.dinh.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, p| (a.0.min(p.y), a.1.max(p.y)));
    let yc = ymin + 0.46 * (ymax - ymin);
    // Tư thế đi bộ: đùi trái +30°, phải −30° quanh trục x thế giới (đi dọc z).
    let mut tt = nghi(nv);
    let mut tg0 = Vec::new();
    the_gioi(&nv.khung, &tt, &mut tg0);
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        let n = x.ten.to_lowercase();
        if !(n.contains("thigh") || n.contains("upperleg") || n.contains("upper_leg")) || ben[i] == 0 { continue; }
        let goc = if ben[i] > 0 { 30f32 } else { -30f32 }.to_radians();
        let rp = x.cha.map_or(Quat::IDENTITY, |p| Quat::from_mat4(&tg0[p]).normalize());
        tt.cuc_bo[i].r = (rp.inverse() * Quat::from_rotation_x(goc) * rp * tt.cuc_bo[i].r).normalize();
        println!("ĐI BỘ: xoay xương {i} '{}' bên {} {:.0}°", x.ten, ben[i], goc.to_degrees());
    }
    let (mut dp, mut mt) = (Vec::new(), Vec::new());
    than_va_ma_tran(nv, &tt, &mut dp, &mut mt);
    let ten_bo: Vec<&str> = if let Ok(b) = std::env::var("BO") { vec![Box::leak(b.into_boxed_str())] } else { vec!["do_chien", "vay_xanh_mu", "bo_cong_so"] };
    println!("== thân: {} đỉnh, cao {:.3} m, yc {:.3}", than.dinh.len(), ymax - ymin, yc);
    ghi_obj(&format!("than_nghi.obj"), than.dinh, than.tam);
    ghi_obj(&format!("than_dibo.obj"), &dp, than.tam);
    let kc_nghi = [chan_con(than.dinh, than.tam, yc, 1.0), chan_con(than.dinh, than.tam, yc, -1.0)];
    let kc_dp = [chan_con(&dp, than.tam, yc, 1.0), chan_con(&dp, than.tam, yc, -1.0)];
    for b in ten_bo {
        let (mut bo, cao) = kho.nap(b).expect("nạp");
        bo.ten = b.into();
        let (ra, hong) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        let an = AoNhanh::moi(&ra, &than);
        println!("\n##### {b} ({hau}): {} mảnh, loại {hong:?}", ra.manh.len());
        let (mut tv, mut tt_) = (Vec::new(), Vec::new());
        for (mi, m) in ra.manh.iter().enumerate() {
            let da_manh = std::env::var("DA_MANH").is_ok();
            let da: &Da = match (&an.cach[mi], &m.da) { (CachDi::Cung { da, .. }, _) if !da_manh => da, (_, Some(d)) => d, _ => { println!("{}: không da", m.ten); continue } };
            let cung = matches!(an.cach[mi], CachDi::Cung { .. }) && !da_manh;
            // 1. Đếm sai bên (đỉnh chân, |x|>1 cm, xương trội có bên ≠ 0).
            let (mut n, mut sai, mut ben_n) = (0, [0usize; 2], [0usize; 2]);
            let mut ten_xuong: std::collections::BTreeMap<String, usize> = Default::default();
            for (i, p) in m.dinh.iter().enumerate().filter(|(_, p)| p.y < yc && p.x.abs() > 0.01) {
                let Some(x) = troi(da, i) else { continue };
                let k = (p.x < 0.0) as usize;
                ben_n[k] += 1;
                if cung { *ten_xuong.entry(format!("{}{}", nv.khung.xuong[x as usize].ten, if p.x < 0.0 { "(x<0)" } else { "(x>0)" })).or_default() += 1; }
                if ben[x as usize] != 0 && ben[x as usize] != if p.x > 0.0 { 1 } else { -1 } { sai[k] += 1; }
                n += 1;
            }
            // 2. Khoảng cách tới chân của nó: nghỉ và đi bộ.
            let mut posed = Vec::new();
            lbs_dinh(&m.dinh, da, &mt, &mut posed);
            let mut d = [[Vec::new(), Vec::new()], [Vec::new(), Vec::new()]]; // [nghỉ/đi][bên]
            for (i, p) in m.dinh.iter().enumerate().filter(|(_, p)| p.y < yc && p.x.abs() > 0.01) {
                let k = (p.x < 0.0) as usize;
                d[0][k].push(kc_nghi[k].diem_gan(*p).0.distance(*p));
                d[1][k].push(kc_dp[k].diem_gan(posed[i]).0.distance(posed[i]));
            }
            if n == 0 { println!("{:<28} [{:?}{}] không có đỉnh chân", m.ten, m.loai, if cung { "/cứng" } else { "" }); continue; }
            for k in 0..2 {
                let ten_b = if k == 0 { "x>0" } else { "x<0" };
                let mut dn = d[0][k].clone(); let mut dd = d[1][k].clone();
                let xa = dd.iter().filter(|&&v| v > 0.05).count();
                println!("{:<26} [{:?}{}] chân {ten_b}: đỉnh {:>6}, SAI BÊN {:>5} | nghỉ p50/p95 {:.1}/{:.1} cm | đi bộ p50/p95 {:.1}/{:.1} cm, >5cm: {}",
                    m.ten, m.loai, if cung { "/cứng" } else { "" }, ben_n[k], sai[k], pct(&mut dn, 0.5) * 100.0, pct(&mut dn, 0.95) * 100.0, pct(&mut dd, 0.5) * 100.0, pct(&mut dd, 0.95) * 100.0, xa);
            }
            if cung {
                let (nhan, so) = manh_roi(&m.dinh, &m.tam);
                let CachDi::Cung { xuong, .. } = &an.cach[mi] else { unreachable!() };
                for c in 0..so {
                    let ids: Vec<usize> = (0..nhan.len()).filter(|&i| nhan[i] as usize == c).collect();
                    let cx = ids.iter().map(|&i| m.dinh[i].x).sum::<f32>() / ids.len() as f32;
                    if ids.len() > 50 { println!("     rời #{c}: {} đỉnh, tâm x {:+.3}, xương {} '{}' bên {}", ids.len(), cx, xuong[c], nv.khung.xuong[xuong[c] as usize].ten, ben[xuong[c] as usize]); }
                }
                println!("     xương theo đỉnh: {ten_xuong:?}");
            }
            let o = tv.len() as u32;
            tv.extend(posed.iter().copied());
            tt_.extend(m.tam.iter().map(|t| [t[0] + o, t[1] + o, t[2] + o]));
        }
        // OBJ gộp cả bộ: nghỉ + đi bộ.
        let nghi_v: Vec<Vec3> = ra.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect();
        let mut off = 0u32;
        let nghi_f: Vec<[u32; 3]> = ra.manh.iter().flat_map(|m| { let o = off; off += m.dinh.len() as u32; m.tam.iter().map(move |t| [t[0] + o, t[1] + o, t[2] + o]) }).collect();
        ghi_obj(&format!("{b}_{hau}_nghi.obj"), &nghi_v, &nghi_f);
        ghi_obj(&format!("{b}_{hau}_dibo.obj"), &tv, &tt_);
        let _ = Mat4::IDENTITY;
    }
}
