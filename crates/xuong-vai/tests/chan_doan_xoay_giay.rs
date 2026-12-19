//! Chẩn đoán (`#[ignore]`, CHỈ IN SỐ, không ngưỡng): thử "xoay ống giày theo cẳng chân" (2026-12-15), mô phỏng trong
//! test, không sửa src. Lấy bộ sau `mac_nghi` thật; mảnh giày = `can_giay::la_giay` (hình học). Mỗi bên (chia theo tâm
//! x thân) một chiếc: mắt cá = đầu xương gần nhất điểm (tâm bàn chân xz, sàn + 6 % cao) cùng bên, gối = đầu xương cha;
//! trục cẳng = gối → mắt cá. Trục ống giày = tâm lát trên cùng (20 % cao giày) → tâm lát ngang mắt cá (± 2 cm).
//! Phép xoay cứng nhỏ nhất đưa trục ống về trục cẳng: `xoay` (quanh tâm lát mắt cá), `xoay_doi` (thêm dời tâm đó về
//! xz mắt cá). Giày thấp (đỉnh < mắt cá + 8 cm) không xoay. Đo |kc| p50/p95 cả chiếc / phần trên / dưới mắt cá, nâng
//! đế, góc xoay; rồi đặt cứng 6 tư thế (`do_cung`, cùng thước `ba_bo`). Chạy: `bash xuong/_thu/vai/cargo_2khe.sh test
//! --offline -p xuong-vai --release --test chan_doan_xoay_giay -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;
mod chung_xg;

use chung_that::bo::ThanThat;
use chung_that::buoc::than_cuoi;
use chung_that::cung::{do_cung, CungGoc};
use chung_that::kho::KhoThat;
use chung_vua::mac;
use chung_xg::{ngan, phan_vi};
use xuong_kieu::kieu::Quat;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::can_giay::{ban_chan, la_giay};
use xuong_vai::kieu::{LoaiManh, Manh, ThamSoAn, ThanMac, TruongKc, Vec3};
use xuong_vai::mac_nghi::mac_nghi;
use xuong_vai::mat_na_an::thu_mat_na_an;

/// (tên xương mắt cá, mắt cá, gối) của bên `s` (−1 trái màn hình x nhỏ, +1).
fn mat_ca(t: &ThanThat, giua: f32, s: f32, dich: Vec3) -> Option<(String, Vec3, Vec3)> {
    let xu = &t.nv.khung.xuong;
    let dau = |i: usize| xu[i].nghi.w_axis.truncate();
    let i = (0..xu.len()).filter(|&i| s * (dau(i).x - giua) > 0.0).min_by(|&a, &b| dau(a).distance(dich).total_cmp(&dau(b).distance(dich)))?;
    let cha = xu[i].cha?;
    Some((format!("{} (cha {})", xu[i].ten, xu[cha].ten), dau(i), dau(cha)))
}

/// Tâm các điểm thoả `f`; < 10 điểm → None.
fn tam(ds: &[Vec3], f: impl Fn(&Vec3) -> bool) -> Option<Vec3> {
    let v: Vec<Vec3> = ds.iter().copied().filter(|p| f(p)).collect();
    (v.len() >= 10).then(|| v.iter().copied().sum::<Vec3>() / v.len() as f32)
}

#[test]
#[ignore = "chẩn đoán xuyên/giãn sau căn cứng"]
fn chan_doan_xoay_giay() {
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let kc = &t.kc;
    let (lo, hi) = than.dinh.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, p| (a.0.min(*p), a.1.max(*p)));
    let (cao, giua) = (hi.y - lo.y, (lo.x + hi.x) * 0.5);
    let chan = ban_chan(than.dinh);
    let kho = KhoThat::mo();
    for b in ["bo_cong_so", "do_chien"] {
        let (mut bo, c) = kho.nap(b).expect("nạp bộ");
        bo.ten = b.into();
        let (moi, _) = mac_nghi(bo, &than, kc, c);
        let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om).collect();
        let an = if om.is_empty() { Vec::new() } else { thu_mat_na_an(&than, &om, &ThamSoAn::default()).unwrap_or_default() };
        for m in moi.manh.iter().filter(|m| la_giay(m, lo.y, cao)) {
            println!("\n== {b} {} ({} đỉnh)", ngan(&m.ten), m.dinh.len());
            for (pa, ten_pa) in ["goc", "xoay", "xoay_doi"].iter().enumerate() {
                let mut v = m.clone();
                let mut mo_ta = Vec::new();
                for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let ben: Vec<usize> = (0..v.dinh.len()).filter(|&i| s * (v.dinh[i].x - giua) >= 0.0).collect();
                    let ds: Vec<Vec3> = ben.iter().map(|&i| v.dinh[i]).collect();
                    let Some(f) = chan.get(k) else { continue };
                    let Some((ten, mc, goi)) = mat_ca(&t, giua, s, Vec3::new(f.x, lo.y + 0.06 * cao, f.z)) else { continue };
                    let (ylo, yhi) = ds.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, p| (a.0.min(p.y), a.1.max(p.y)));
                    let tren = |p: &Vec3| p.y > mc.y;
                    let p_tren = phan_vi(&ds.iter().copied().filter(tren).collect::<Vec<_>>(), kc);
                    let p_duoi = phan_vi(&ds.iter().copied().filter(|p| !tren(p)).collect::<Vec<_>>(), kc);
                    let (Some(ct), Some(ca)) = (tam(&ds, |p| p.y >= yhi - 0.2 * (yhi - ylo)), tam(&ds, |p| (p.y - mc.y).abs() <= 0.02)) else {
                        mo_ta.push(format!("bên {s:+}: {} đỉnh, y [{ylo:.3},{yhi:.3}], mắt cá {ten} y {:.3}: lát < 10 đỉnh, bỏ qua", ds.len(), mc.y));
                        continue;
                    };
                    let (truc_giay, truc_cang) = ((ca - ct).normalize(), (mc - goi).normalize());
                    let goc_xoay = truc_giay.dot(truc_cang).clamp(-1.0, 1.0).acos().to_degrees();
                    mo_ta.push(format!("bên {s:+}: {} đỉnh, mắt cá {ten} ({:.3},{:.3},{:.3}), cao giày {:.2}, góc ống–cẳng {goc_xoay:.1}°, tâm lát mắt cá lệch xz {:.1} cm; |kc| trên mắt cá {:.1}/{:.1}, dưới {:.1}/{:.1} mm",
                        ds.len(), mc.x, mc.y, mc.z, yhi - lo.y, Vec3::new(ca.x - mc.x, 0.0, ca.z - mc.z).length() * 100.0, p_tren.0, p_tren.1, p_duoi.0, p_duoi.1));
                    if pa == 0 || yhi < mc.y + 0.08 {
                        continue;
                    }
                    let q = Quat::from_rotation_arc(truc_giay, truc_cang);
                    let dich = if pa == 2 { Vec3::new(mc.x, ca.y, mc.z) } else { ca };
                    ben.iter().for_each(|&i| v.dinh[i] = dich + q * (v.dinh[i] - ca));
                }
                let p = phan_vi(&v.dinh, kc);
                let day = v.dinh.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - m.dinh.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
                println!(" [{ten_pa}] nghỉ |kc| p50 {:.1} p95 {:.1} mm, kc<0 {} (min {:.1} mm), đế dời {:.1} cm", p.0, p.1, p.3, p.2, day * 100.0);
                mo_ta.iter().for_each(|s| println!("    {s}"));
                tu_the(&t, &than, &v, &an, ten_pa);
            }
        }
    }
}

/// Đặt cứng mảnh `m` lên 6 tư thế (đường `ba_bo`), in tổng.
fn tu_the(t: &ThanThat, than: &ThanMac, m: &Manh, an: &[bool], pa: &str) {
    let g = CungGoc::moi(m, than, &KcLuoi::moi(than.dinh, than.tam));
    let (mut x, mut mm) = (Vec::new(), 0f32);
    let mut d = Vec::new();
    g.ct.dat(than.dinh, &KcLuoi::moi(than.dinh, than.tam), &mut d);
    let p = phan_vi(&d, &t.kc);
    println!("   NGHỈ sau đặt cứng (CungTheo): |kc| p50 {:.1} p95 {:.1} mm, kc<0 {} (min {:.1} mm)", p.0, p.1, p.3, p.2);
    for (ten, den) in &t.tu_the {
        let fin = than_cuoi(t, den);
        let nv = &t.nv;
        let tp = ThanMac { dinh: &fin, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
        let s = do_cung(&g, &tp, &KcLuoi::moi(&fin, &nv.tam), &KcHop::moi(&fin, &nv.tam, 1e-6) as &dyn TruongKc, an, &format!("{pa} {ten}"));
        x.push(format!("{ten} {}", s.dinh_xuyen));
        mm = mm.max(s.xuyen_max_mm);
    }
    println!("   6 TƯ THẾ [{pa}]: xuyên {} | max {mm:.2} mm", x.join(", "));
}
