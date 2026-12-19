//! Chất lượng ĐƯỜNG MẶC ĐỊNH CỦA APP (thứ người dùng thấy) trên 3 bộ × 6 tư thế của `ba_bo`: mảnh Ôm bám da (LBS
//! `manh.da` của `mac_nghi_co_da`), mảnh Cứng mỗi mảnh rời theo một xương (`cung_xuong::da_cung`), mảnh Rộng mô phỏng đường nhanh
//! (`BoRong`, `RONG_CHUYEN + RONG_LANG` khung từ nghỉ như `ba_bo`). Đo ở thân tư thế cuối bằng `KcHop` độc lập: Ôm/Cứng
//! qua `thu_do_xuyen_than` (mặt nạ ẩn của bộ như `ba_bo`), Rộng = đỉnh kc < 0 (max qua khung, như `ba_bo`); giãn cạnh
//! thô (l − l0)/l0 max/p99 (Ôm/Cứng: cạnh ≥ 1 mm; Rộng: mọi cạnh, max qua khung). Chỉ số báo cáo, không ngưỡng.
//! Thêm (2026-12-16): ÔM+ĐẨY = lớp `om_nhanh::DayOm` (chạy mọi khung như app); sai số trường `TruongDa` so `KcHop`
//! (đỉnh Ôm |kc thật| < 3 cm, tư thế cuối); xuyên Ôm do thân "lạ" (xương trội của tam giác thân gần nhất có trọng
//! số < 0,05 trong da của đỉnh) hay thân "nhà"; ms/khung trung vị (Rộng, Ôm đẩy, tổng) qua mọi khung 6 tư thế.
//! `cargo test --release --offline -p xuong-vai --test do_ao_nhanh_6 -- --ignored --nocapture`

mod chung_that;
mod chung_vua;

use chung_that::bo::{RONG_CHUYEN, RONG_LANG};
use chung_that::kho::KhoThat;
use chung_that::rong::xuyen_luoi;
use chung_that::than_bat_buoc;
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_vua::mac;
use xuong_kieu::lbs::lbs_dinh;
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::ao_nhanh::{AoNhanh, BoRong, CachDi};
use xuong_vai::do_xuyen::thu_do_xuyen_than;
use xuong_vai::kieu::{LoaiManh, Manh, ThamSoAn, ThanMac, Vec3};
use xuong_vai::mac_khung::DT;
use xuong_vai::mac_nghi::mac_nghi_co_da;
use xuong_vai::mat_na_an::thu_mat_na_an;
use xuong_vai::om_nhanh::DayOm;
use xuong_vai::kieu::{Da, TruongKc};
use xuong_va_cham::kc_luoi::KcLuoi;
use std::time::Instant;

const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];

/// Giãn cạnh (l − l0)/l0 trên cạnh l0 ≥ `l0_min` (và > 0): (max, p99).
fn gian(dinh: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]], l0_min: f32) -> (f32, f32) {
    let mut v: Vec<f32> = Vec::new();
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = goc[a].distance(goc[b]);
            if l0 > 0.0 && l0 >= l0_min {
                let g = (dinh[a].distance(dinh[b]) - l0) / l0;
                v.push(if g.is_finite() { g } else { f32::INFINITY });
            }
        }
    }
    v.sort_by(f32::total_cmp);
    v.last().map_or((0.0, 0.0), |&m| (m, v[((v.len() - 1) as f32 * 0.99).round() as usize]))
}

/// Gộp một loại mảnh: (đỉnh xuyên, xuyên max mm, giãn max, giãn p99) — cộng số đỉnh, max phần còn lại.
#[derive(Default, Clone, Copy)]
struct Gop(u32, f32, f32, f32);

impl Gop {
    fn them(&mut self, n: u32, mm: f32, g: (f32, f32)) {
        *self = Gop(self.0 + n, self.1.max(mm), self.2.max(g.0), self.3.max(g.1));
    }
    fn max(&mut self, o: &Gop) {
        *self = Gop(self.0.max(o.0), self.1.max(o.1), self.2.max(o.2), self.3.max(o.3));
    }
    fn s(&self) -> String {
        format!("{} đỉnh / {:.1} mm, giãn {:.1} % (p99 {:.1} %)", self.0, self.1, self.2 * 100.0, self.3 * 100.0)
    }
}

/// Xuyên (Ôm/Cứng) qua `thu_do_xuyen_than`.
fn xuyen(dinh: &[Vec3], m: &Manh, tp: &ThanMac, kc: &KcHop, an: &[bool]) -> (u32, f32) {
    thu_do_xuyen_than(dinh, &m.tam, tp, kc, an).map_or((u32::MAX, f32::NAN), |x| (x.so_dinh_xuyen, x.xuyen_max_mm))
}

/// Sai số trường `f` (`TruongDa`) − `d` (KcHop) trên đỉnh |d| < 3 cm (f = KC_XA bỏ, đếm vào p.x); đếm đỉnh trường báo ngoài (f ≥ 0) mà thân trong (d < 0).
fn sai_so(ra: &[Vec3], vat: &dyn TruongKc, kch: &KcHop, sai: &mut Vec<f32>, ho: &mut (u32, f32)) {
    for &p in ra {
        let (d, f) = (kch.kc(p).0, vat.kc(p).0);
        if d.abs() < 0.03 && f < 1.0 {
            sai.push(f - d);
        }
        if d < 0.0 && f >= 0.0 {
            *ho = (ho.0 + 1, ho.1.max(-d * 1e3));
        }
    }
}

/// Đỉnh xuyên (d < 0): (do thân lạ, do thân nhà) — lạ = xương trội của tam giác thân gần nhất có w < 0,05 ở đỉnh.
fn la_nha(ra: &[Vec3], da: &Da, kch: &KcHop, luoi: &KcLuoi, tam: &[[u32; 3]], da_than: &Da) -> (u32, u32) {
    let (mut la, mut nha) = (0, 0);
    for (i, &p) in ra.iter().enumerate() {
        if kch.kc(p).0 >= 0.0 {
            continue;
        }
        let ti = luoi.diem_gan(p).1 as usize;
        let mut w = std::collections::BTreeMap::<u32, f32>::new();
        tam[ti].iter().for_each(|&k| { let (x, v) = da_than.hang(k as usize); x.iter().zip(v).for_each(|(&b, &v)| *w.entry(b).or_default() += v) });
        let troi = w.iter().max_by(|a, b| a.1.total_cmp(b.1)).map_or(u32::MAX, |e| *e.0);
        let (x, v) = da.hang(i);
        let wi = x.iter().zip(v).find(|e| *e.0 == troi).map_or(0.0, |e| *e.1);
        if wi < 0.05 { la += 1 } else { nha += 1 }
    }
    (la, nha)
}

fn trung_vi(v: &mut [f32]) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

fn phan_vi(v: &[f32], q: f32) -> f32 {
    v.get(((v.len().max(1) - 1) as f32 * q).round() as usize).copied().unwrap_or(f32::NAN)
}

#[test]
#[ignore = "đo chất lượng đường mặc định app, 3 bộ × 6 tư thế"]
fn chat_luong_duong_app() {
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    let nv = &t.nv;
    for ten in BA_BO {
        let (bo, cao) = kho.nap(ten).unwrap_or_else(|e| panic!("nạp {ten}: {e}"));
        let (bo, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        let ao = AoNhanh::moi(&bo, &than);
        let t0 = Instant::now();
        let mut dom = DayOm::moi(&bo, &than);
        let so_dinh_om: usize = dom.manh.iter().map(|m| bo.manh[m.chi_so].dinh.len()).sum();
        println!("[{ten}] DayOm::moi {:.0} ms, {} mảnh Ôm / {so_dinh_om} đỉnh, {} đỉnh thân", t0.elapsed().as_secs_f32() * 1e3, dom.manh.len(), dom.truong.so_dinh());
        let (mut ms_r, mut ms_o, mut sai, mut ho) = (Vec::new(), Vec::new(), Vec::new(), (0u32, 0.0f32));
        let (mut tong_d, mut la_nha_t, mut ms_tach) = (Gop::default(), (0u32, 0u32), Vec::<[f32; 2]>::new());
        let om: Vec<&Manh> = bo.manh.iter().filter(|m| m.loai == LoaiManh::Om).collect();
        let an = if om.is_empty() { Vec::new() } else { thu_mat_na_an(&than, &om, &ThamSoAn::default()).unwrap_or_default() };
        let mut tong = [Gop::default(); 3]; // Ôm, Rộng, Cứng — max qua tư thế
        for (tt_ten, den) in &t.tu_the {
            let mut br = BoRong::moi(&bo, &than);
            let (mut tm, mut mt) = (Vec::new(), Vec::new());
            let mut rong_khung = vec![Gop::default(); br.manh.len()];
            for f in 1..=RONG_CHUYEN + RONG_LANG {
                than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
                let kch = (!br.manh.is_empty()).then(|| KcHop::moi(&tm, &nv.tam, 1e-6));
                let tr = Instant::now();
                br.vat.cap_nhat(&mt);
                let mut r_ms = tr.elapsed().as_secs_f32() * 1e3;
                let vat = &br.vat;
                for ((i, r), g) in br.manh.iter_mut().zip(&mut rong_khung) {
                    let tr = Instant::now();
                    let dep = r.buoc(&mt, vat, DT);
                    r_ms += tr.elapsed().as_secs_f32() * 1e3;
                    let (n, mm, _) = xuyen_luoi(dep, kch.as_ref().expect("kc"));
                    let gm = gian(dep, &bo.manh[*i].dinh, &bo.manh[*i].tam, 0.0);
                    *g = Gop(g.0.max(n), g.1.max(mm), g.2.max(gm.0), g.3.max(gm.1));
                }
                let to = Instant::now();
                dom.buoc(&mt);
                ms_o.push(to.elapsed().as_secs_f32() * 1e3);
                ms_tach.push(dom.ms);
                ms_r.push(if br.manh.is_empty() { 0.0 } else { r_ms });
            }
            let tp = ThanMac { dinh: &tm, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
            let kch = KcHop::moi(&tm, &nv.tam, 1e-6);
            let mut g = [Gop::default(); 3];
            let mut gd = Gop::default();
            let luoi = KcLuoi::moi(&tm, &nv.tam);
            let mut ra = Vec::new();
            for (i, m) in bo.manh.iter().enumerate() {
                match (m.loai, &ao.cach[i]) {
                    (LoaiManh::Om, _) => {
                        let Some(da) = &m.da else { println!("  [{ten}] ôm '{}' không có da — bỏ", m.ten); continue };
                        lbs_dinh(&m.dinh, da, &mt, &mut ra);
                        let (n, mm) = xuyen(&ra, m, &tp, &kch, &an);
                        g[0].them(n, mm, gian(&ra, &m.dinh, &m.tam, 1e-3));
                        sai_so(&ra, &dom.truong, &kch, &mut sai, &mut ho);
                        let ln = la_nha(&ra, da, &kch, &luoi, &nv.tam, nv.da.as_ref().expect("da"));
                        la_nha_t = (la_nha_t.0 + ln.0, la_nha_t.1 + ln.1);
                        if let Some(md) = dom.manh.iter().find(|x| x.chi_so == i) {
                            let (n, mm) = xuyen(md.dinh(), m, &tp, &kch, &an);
                            gd.them(n, mm, gian(md.dinh(), &m.dinh, &m.tam, 1e-3));
                        }
                    }
                    (LoaiManh::Cung, CachDi::Cung { da, xuong }) => {
                        lbs_dinh(&m.dinh, da, &mt, &mut ra);
                        let (n, mm) = xuyen(&ra, m, &tp, &kch, &an);
                        let gm = gian(&ra, &m.dinh, &m.tam, 1e-3);
                        g[2].them(n, mm, gm);
                        let ten_x: Vec<&str> = xuong.iter().map(|&x| nv.khung.xuong[x as usize].ten.as_str()).collect();
                        if n > 0 { println!("    {tt_ten} [{ten}] cứng '{}' (xương {ten_x:?}): xuyên {n} đỉnh / {mm:.1} mm", m.ten); }
                    }
                    _ => {}
                }
            }
            rong_khung.iter().for_each(|r| g[1].them(r.0, r.1, (r.2, r.3)));
            println!("  {tt_ten} [{ten}] ÔM {} | ÔM+ĐẨY {} | RỘNG {} | CỨNG {}", g[0].s(), gd.s(), g[1].s(), g[2].s());
            (0..3).for_each(|k| tong[k].max(&g[k]));
            tong_d.max(&gd);
        }
        println!("[{ten}] max qua 6 tư thế: ÔM {} | ÔM+ĐẨY {} | RỘNG {} | CỨNG {}", tong[0].s(), tong_d.s(), tong[1].s(), tong[2].s());
        sai.sort_by(f32::total_cmp);
        println!(
            "[{ten}] trường TruongDa − KcHop (mm, {} đỉnh |d|<3cm): p1 {:.1} p50 {:.1} p99 {:.1} | báo ngoài khi thân trong: {} đỉnh, sâu max {:.1} mm | xuyên Ôm do thân lạ {} / nhà {}",
            sai.len(), phan_vi(&sai, 0.01) * 1e3, phan_vi(&sai, 0.5) * 1e3, phan_vi(&sai, 0.99) * 1e3, ho.0, ho.1, la_nha_t.0, la_nha_t.1
        );
        let tong_ms: Vec<f32> = ms_r.iter().zip(&ms_o).map(|(a, b)| a + b).collect();
        println!(
            "[{ten}] ms/khung trung vị: Rộng {:.2} | Ôm đẩy {:.2} (trường {:.2} + mảnh {:.2}) | tổng {:.2} (p95 tổng {:.2})",
            trung_vi(&mut ms_r), trung_vi(&mut ms_o), trung_vi(&mut ms_tach.iter().map(|x| x[0]).collect::<Vec<_>>()),
            trung_vi(&mut ms_tach.iter().map(|x| x[1]).collect::<Vec<_>>()), trung_vi(&mut tong_ms.clone()), { let mut t = tong_ms; t.sort_by(f32::total_cmp); phan_vi(&t, 0.95) }
        );
    }
}
