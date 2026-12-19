//! Chất lượng ĐƯỜNG MẶC ĐỊNH CỦA APP (thứ người dùng thấy) trên 3 bộ × 6 tư thế của `ba_bo`: mảnh Ôm bám da (LBS
//! `manh.da` của `mac_nghi_co_da`), mảnh Cứng mỗi mảnh rời theo một xương (`cung_xuong::da_cung`), mảnh Rộng mô phỏng đường nhanh
//! (`BoRong`, `RONG_CHUYEN + RONG_LANG` khung từ nghỉ như `ba_bo`). Đo ở thân tư thế cuối bằng `KcHop` độc lập: Ôm/Cứng
//! qua `thu_do_xuyen_than` (mặt nạ ẩn của bộ như `ba_bo`), Rộng = đỉnh kc < 0 (max qua khung, như `ba_bo`); giãn cạnh
//! thô (l − l0)/l0 max/p99 (Ôm/Cứng: cạnh ≥ 1 mm; Rộng: mọi cạnh, max qua khung). Chỉ số báo cáo, không ngưỡng.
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
        let om: Vec<&Manh> = bo.manh.iter().filter(|m| m.loai == LoaiManh::Om).collect();
        let an = if om.is_empty() { Vec::new() } else { thu_mat_na_an(&than, &om, &ThamSoAn::default()).unwrap_or_default() };
        let mut tong = [Gop::default(); 3]; // Ôm, Rộng, Cứng — max qua tư thế
        for (tt_ten, den) in &t.tu_the {
            let mut br = BoRong::moi(&bo, &than);
            let (mut tm, mut mt) = (Vec::new(), Vec::new());
            let mut rong_khung = vec![Gop::default(); br.manh.len()];
            for f in 1..=RONG_CHUYEN + RONG_LANG {
                than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
                br.vat.cap_nhat(&mt);
                let vat = &br.vat;
                let kch = (!br.manh.is_empty()).then(|| KcHop::moi(&tm, &nv.tam, 1e-6));
                for ((i, r), g) in br.manh.iter_mut().zip(&mut rong_khung) {
                    let dep = r.buoc(&mt, vat, DT);
                    let (n, mm, _) = xuyen_luoi(dep, kch.as_ref().expect("kc"));
                    let gm = gian(dep, &bo.manh[*i].dinh, &bo.manh[*i].tam, 0.0);
                    *g = Gop(g.0.max(n), g.1.max(mm), g.2.max(gm.0), g.3.max(gm.1));
                }
            }
            let tp = ThanMac { dinh: &tm, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
            let kch = KcHop::moi(&tm, &nv.tam, 1e-6);
            let mut g = [Gop::default(); 3];
            let mut ra = Vec::new();
            for (i, m) in bo.manh.iter().enumerate() {
                match (m.loai, &ao.cach[i]) {
                    (LoaiManh::Om, _) => {
                        let Some(da) = &m.da else { println!("  [{ten}] ôm '{}' không có da — bỏ", m.ten); continue };
                        lbs_dinh(&m.dinh, da, &mt, &mut ra);
                        let (n, mm) = xuyen(&ra, m, &tp, &kch, &an);
                        g[0].them(n, mm, gian(&ra, &m.dinh, &m.tam, 1e-3));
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
            println!("  {tt_ten} [{ten}] ÔM {} | RỘNG {} | CỨNG {}", g[0].s(), g[1].s(), g[2].s());
            (0..3).for_each(|k| tong[k].max(&g[k]));
        }
        println!("[{ten}] max qua 6 tư thế: ÔM {} | RỘNG {} | CỨNG {}", tong[0].s(), tong[1].s(), tong[2].s());
    }
}
