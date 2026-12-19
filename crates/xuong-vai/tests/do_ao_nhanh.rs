//! Đo ĐƯỜNG NHANH của áo theo khung (`ao_nhanh`: Cứng mỗi mảnh rời theo một xương, Rộng mô phỏng với `VatNang`) trên 3 bộ chuẩn +
//! thân A, cùng chuyển động 120 khung như `do_ms_khung` (nghỉ → tư thế 1 → tư thế 2), một luồng. In ms/khung trung
//! vị/p95 từng phần + TỔNG CPU (ma trận da coi như app có sẵn; LBS mảnh ôm chạy GPU, in riêng để tham khảo), và chất
//! lượng mảnh Rộng so với đường chính xác cũ (`RongSong` + `KcLuoi`/`KcHop`) cùng chuỗi khung: số đỉnh xuyên thân thật
//! (kc < 0 theo `KcHop` của thân khung, đo NGOÀI vòng thời gian) + max mm, giãn lưới hiển thị max/p99. Chỉ số báo cáo.
//! `cargo test --release --offline -p xuong-vai --test do_ao_nhanh -- --ignored --nocapture`

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_that::rong::xuyen_luoi;
use chung_that::{bam_dinh, than_bat_buoc};
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_vua::mac;
use std::time::Instant;
use xuong_kieu::kieu::TuThe;
use xuong_kieu::lbs::lbs_dinh;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::ao_nhanh::{AoNhanh, BoRong, CachDi};
use xuong_vai::kieu::{Da, LoaiManh, TruongKc, Vec3};
use xuong_vai::mac_khung::DT;
use xuong_vai::mac_nghi::mac_nghi_co_da;
use xuong_vai::rong_khung::RongSong;
use xuong_vai::rong_nhanh::RongNhanh;

const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];
const N_KHUNG: usize = 120;

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

/// (trung vị, p95).
fn tk(v: &[f64]) -> (f64, f64) {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    (q(0.5), q(0.95))
}

/// Giãn cạnh tam giác (l − l0)/l0 trên cạnh l0 ≥ `l0_min`: (max, p99). Đỉnh không hữu hạn → ∞.
pub fn gian(dinh: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]], l0_min: f32) -> (f32, f32) {
    let mut v: Vec<f32> = Vec::with_capacity(tam.len() * 3);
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
    if v.is_empty() {
        return (0.0, 0.0);
    }
    v.sort_by(f32::total_cmp);
    (v[v.len() - 1], v[((v.len() - 1) as f32 * 0.99).round() as usize])
}

fn tu_the(nghi: &TuThe, a: &TuThe, b: &TuThe, f: usize) -> TuThe {
    if f <= 60 { khung_chuyen(nghi, a, f, 60) } else { khung_chuyen(a, b, f - 60, 60) }
}

/// Cộng dồn chất lượng một đường: (đỉnh xuyên max qua khung, xuyên max mm, giãn max, giãn p99 max qua khung).
#[derive(Default, Clone, Copy)]
struct ChatLuong(u32, f32, f32, f32);

impl ChatLuong {
    fn them(&mut self, dep: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]], kc: &KcHop) {
        let (n, mm, _) = xuyen_luoi(dep, kc);
        let (g, g99) = gian(dep, goc, tam, 0.0);
        *self = ChatLuong(self.0.max(n), self.1.max(mm), self.2.max(g), self.3.max(g99));
    }
    fn in_ra(&self) -> String {
        format!("xuyên {} đỉnh / {:.1} mm, giãn max {:.1} % p99 {:.1} %", self.0, self.1, self.2 * 100.0, self.3 * 100.0)
    }
}

#[test]
#[ignore = "đo đường nhanh áo theo khung, 3 bộ thật"]
fn ms_khung_duong_nhanh() {
    let t = than_bat_buoc();
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    let (a, b) = (&t.tu_the[0].1, &t.tu_the[1].1);
    println!("chuyển động: nghỉ → {} → {} ({N_KHUNG} khung, dt {DT}), thân {} đỉnh / {} tam giác", t.tu_the[0].0, t.tu_the[1].0, t.nv.dinh.len(), t.nv.tam.len());
    let tam = &t.nv.tam;
    for ten in BA_BO {
        let (bo, cao) = kho.nap(ten).unwrap_or_else(|e| panic!("nạp {ten}: {e}"));
        let (bo, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        let ao = AoNhanh::moi(&bo, &than);
        let t0 = Instant::now();
        let mut br = BoRong::moi(&bo, &than);
        let moi_nhanh = ms(t0);
        let t0 = Instant::now();
        // XN_CU=0: bỏ đường cũ (chỉ đo đường nhanh) khi lặp nhanh.
        let bo_cu = std::env::var("XN_CU").map_or(true, |v| v != "0");
        let mut cu: Vec<RongSong> = br.manh.iter().filter(|_| bo_cu).map(|(i, _)| RongSong::moi(&bo.manh[*i], &than)).collect();
        let moi_cu = ms(t0);
        // Bản SONG SONG trễ một khung (`buoc_tre`): dựng riêng, dãy trả về phải trùng bit dãy `buoc` lùi một khung.
        let mut tre: Vec<RongNhanh> = br.manh.iter().map(|(i, _)| RongNhanh::moi(&bo.manh[*i], &than, &br.vat)).collect();
        let (mut bam_truoc, mut lech_tre) = (vec![0u64; tre.len()], 0usize);
        println!("  [{ten}] vật: {}", br.vat.bo.nhom.iter().map(|(t, h)| format!("{t}:{}", h.len())).collect::<Vec<_>>().join(" "));
        for (i, r) in &br.manh {
            println!("  [{ten}] rộng '{}': {} đỉnh, proxy {}, thân skin {} đỉnh, lỗi {:?}", bo.manh[*i].ten, bo.manh[*i].dinh.len(), r.bo().mp.proxy.dinh.len(), r.so_dinh_than_can(), r.loi);
        }
        let cung: Vec<(usize, &Da)> = ao.cach.iter().enumerate().filter_map(|(i, c)| match c { CachDi::Cung { da, .. } => Some((i, da)), _ => None }).collect();
        for (i, c) in ao.cach.iter().enumerate() {
            if let CachDi::Cung { xuong, .. } = c {
                let ten_x: Vec<&str> = xuong.iter().map(|&x| t.nv.khung.xuong[x as usize].ten.as_str()).collect();
                println!("  [{ten}] cứng '{}' ({} đỉnh, {} mảnh rời) theo xương {:?}", bo.manh[i].ten, bo.manh[i].dinh.len(), xuong.len(), ten_x);
            }
        }
        let om: Vec<usize> = (0..bo.manh.len()).filter(|&i| bo.manh[i].loai == LoaiManh::Om && bo.manh[i].da.is_some()).collect();
        let (mut tm, mut mt, mut ra) = (Vec::new(), Vec::new(), Vec::new());
        let mut so: [Vec<f64>; 8] = Default::default(); // vật, rộng, cứng, [ôm LBS tham khảo], [rộng cũ], [rộng: giải, đẩy], rộng song song
        let mut sau_nhat = vec![(0.0f32, String::new()); br.manh.len()];
        let (mut cl_moi, mut cl_cu) = (vec![ChatLuong::default(); br.manh.len()], vec![ChatLuong::default(); cu.len()]);
        for f in 1..=N_KHUNG {
            than_va_ma_tran(&t.nv, &tu_the(&t.nghi, a, b, f), &mut tm, &mut mt);
            let c = Instant::now();
            br.vat.cap_nhat(&mt);
            so[0].push(ms(c));
            let c = Instant::now();
            let vat = &br.vat;
            br.manh.iter_mut().for_each(|(_, r)| { r.buoc(&mt, vat, DT); });
            so[1].push(ms(c));
            so[5].push(br.manh.iter().map(|x| x.1.ms.0).sum());
            so[6].push(br.manh.iter().map(|x| x.1.ms.1).sum());
            let c = Instant::now();
            tre.iter_mut().for_each(|r| { r.buoc_tre(&mt, vat, DT); });
            so[7].push(ms(c));
            for (k, (r, (_, rn))) in tre.iter().zip(&br.manh).enumerate() {
                lech_tre += (f > 1 && bam_dinh(r.dinh(), 0) != bam_truoc[k]) as usize;
                bam_truoc[k] = bam_dinh(rn.dinh(), 0);
            }
            let c = Instant::now();
            cung.iter().for_each(|&(i, da)| lbs_dinh(&bo.manh[i].dinh, da, &mt, &mut ra));
            so[2].push(ms(c));
            let c = Instant::now();
            om.iter().for_each(|&i| lbs_dinh(&bo.manh[i].dinh, bo.manh[i].da.as_ref().expect("da"), &mt, &mut ra));
            so[3].push(ms(c));
            let c = Instant::now();
            if !br.manh.is_empty() {
                let kch = KcHop::moi(&tm, tam, 1e-6);
                if !cu.is_empty() {
                    let kcl = KcLuoi::moi(&tm, tam);
                    cu.iter_mut().for_each(|r| { r.buoc(&tm, tam, &kcl, &kch, DT); });
                }
                so[4].push(ms(c));
                // Đo (ngoài vòng thời gian): trường chính xác KcHop của thân khung.
                for (k, (i, r)) in br.manh.iter().enumerate() {
                    let m = &bo.manh[*i];
                    cl_moi[k].them(r.dinh(), &m.dinh, &m.tam, &kch);
                    let sau = r.dinh().iter().map(|p| kch.kc(*p).0).enumerate().min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((j, d)) = sau.filter(|x| x.1 < sau_nhat[k].0) {
                        let p = r.dinh()[j];
                        let v = (0..tm.len()).min_by(|&x, &y| tm[x].distance_squared(p).total_cmp(&tm[y].distance_squared(p))).unwrap_or(0);
                        let (xs, ws) = t.nv.da.as_ref().expect("da").hang(v);
                        let x = xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |x| *x.0);
                        sau_nhat[k] = (d, format!("khung {f}: sâu {:.1} mm, kc vật {:.1} mm, xương thân {}", -d * 1e3, br.vat.kc(p).0 * 1e3, t.nv.khung.xuong[x as usize].ten));
                    }
                    if let Some(rc) = cu.get(k) { cl_cu[k].them(rc.dinh(), &m.dinh, &m.tam, &kch); }
                }
            } else {
                so[4].push(0.0);
            }
        }
        let tong: Vec<f64> = (0..N_KHUNG).map(|f| so[0][f] + so[1][f] + so[2][f]).collect();
        let tong_ss: Vec<f64> = (0..N_KHUNG).map(|f| so[0][f] + so[7][f] + so[2][f]).collect();
        let p = |v: &[f64]| { let (m, q) = tk(v); format!("{m:.2}/{q:.2}") };
        println!("[{ten}] mảnh Om/Rong/Cung {}/{}/{} | moi ms: BoRong nhanh {moi_nhanh:.0} (vật {} hình), RongSong cũ {moi_cu:.0}",
            om.len(), br.manh.len(), cung.len(), br.vat.so_hinh());
        println!("[{ten}] NHANH ms/khung trung vị/p95: vật {} | rộng {} | cứng (LBS da cứng, GPU trong app) {} | TỔNG CPU {} || rộng = giải {} + đẩy {} || ôm LBS (GPU, tham khảo) {} | rộng CŨ (gồm KcLuoi+KcHop) {}",
            p(&so[0]), p(&so[1]), p(&so[2]), p(&tong), p(&so[5]), p(&so[6]), p(&so[3]), p(&so[4]));
        println!("[{ten}] SONG SONG trễ 1 khung (buoc_tre): rộng {} | TỔNG thời gian thực {} | khung lệch bit so với buoc lùi 1 khung: {lech_tre}",
            p(&so[7]), p(&tong_ss));
        assert_eq!(lech_tre, 0, "[{ten}] buoc_tre lệch bit so với buoc lùi một khung");
        for (i, r) in &br.manh {
            let (m, l, c) = r.do_gioi_han();
            println!("[{ten}] rộng '{}': giới hạn giãn {:.2} ms/khung, {:.1} lượt/khung, {:.0} phép chiếu/khung", bo.manh[*i].ten, m / N_KHUNG as f64, l as f64 / N_KHUNG as f64, c as f64 / N_KHUNG as f64);
        }
        for (k, (i, _)) in br.manh.iter().enumerate() {
            println!("[{ten}] rộng '{}': NHANH {} || CŨ {} || sâu nhất NHANH: {}", bo.manh[*i].ten, cl_moi[k].in_ra(), cl_cu.get(k).map_or("-".into(), |c| c.in_ra()), sau_nhat[k].1);
        }
    }
}
