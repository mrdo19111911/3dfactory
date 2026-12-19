//! Chẩn đoán bám mặt thân (VAI-3.6, `#[ignore]`): CHỈ mảnh ôm của `do_chien` và `bo_cong_so` (lọc qua tên bộ của
//! `nap_kho`), đúng đường ống `ba_bo` (vừa dáng → `OmGoc` → `buoc_om` → `do_cuoi`), 6 tư thế. In số đo mảnh ôm gộp
//! (vượt p99/max, thô, xuyên) và 20 cạnh vượt nhất: tư thế, mảnh, kc nghỉ tới thân, hệ số pha, độ dời của bước đẩy.
//! Chạy: `cargo test --release --offline -p xuong-vai --test chan_doan_bam -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::{ThanThat, OM_CHUYEN, OM_LANG};
use chung_that::buoc::{buoc_om, map_song_song, than_cuoi};
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_vua::mac;
use xuong_kieu::kieu::TuThe;
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::bam_om::NhoBamOm;
use xuong_vai::bam_poisson::NhoPoisson;
use xuong_vai::gian_vuot::{do_canh, do_vuot, ThamSoVuot, ThanNghi};
use xuong_vai::kieu::{DayAoNhanh, LoaiManh, Manh, ThamSoAn, ThanMac, Vec3, KHOANG_HO};
use xuong_vai::mat_na_an::thu_mat_na_an;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

const BO: [&str; 2] = ["do_chien", "bo_cong_so"];

#[test]
#[ignore = "chẩn đoán GLB thật: --release --test chan_doan_bam -- --ignored --nocapture"]
fn chan_doan_bam_mat() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let ten_kho = kho.ten();
    let (nv, than) = (&t.nv, mac(&t.nv));
    let tn = ThanNghi::moi(&nv.dinh, &nv.tam);
    let kcn = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    for bo in BO {
        assert!(ten_kho.iter().any(|c| c == bo), "{bo} không có trong nap_kho");
        let (mut b, cao) = kho.nap(bo).expect("nạp");
        phan_loai_bo(&mut b, &than, &t.kc, &[]);
        let (moi, _) = vua_dang_do(&b, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om).collect();
        let an = thu_mat_na_an(&than, &om, &ThamSoAn::default()).unwrap_or_default();
        let goc: Vec<OmGoc> = map_song_song(&om, |m| OmGoc::moi(m, &than));
        for g in &goc {
            let xx = g.bo.bam.pha.iter().filter(|&&a| a > 0.0).count();
            let rong = (0..g.m.dinh.len()).filter(|&i| g.bo.bam.da.hang(i).0.is_empty()).count();
            let (mut tm, mut mt, mut l, mut pt) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            than_va_ma_tran(nv, &t.nghi, &mut tm, &mut mt);
            g.bo.bam.dung(&g.m.dinh, &mt, &tm, &nv.tam, &mut pt, &mut l);
            let lech = l.iter().zip(&g.m.dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
            println!("  {bo}/{}: {} đỉnh, bám {} (pha 1: {}), Newton xấp xỉ {}, hàng da rỗng {rong}, lệch ở nghỉ {:.3} mm", g.m.ten, g.m.dinh.len(), xx,
                g.bo.bam.pha.iter().filter(|&&a| a >= 1.0).count(), g.bo.bam.so_xap_xi, lech * 1e3);
        }
        let kq = map_song_song(&t.tu_the, |(ten, den)| {
            let mut oc: Vec<OmChay> = goc.iter().map(|g| OmChay::moi(g, &than)).collect();
            buoc_om(&t, &mut t.tk.clone(), &mut oc, den);
            let fin = than_cuoi(&t, den);
            let tp = ThanMac { dinh: &fin, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
            let kch = KcHop::moi(&fin, &nv.tam, 1e-6);
            let (mut tm, mut mt, mut l) = (Vec::new(), Vec::new(), Vec::new());
            than_va_ma_tran(nv, den, &mut tm, &mut mt);
            let mut dong = Vec::new();
            let mut so = Vec::new();
            let khung_p: Vec<(u32, f32)> = goc.iter().map(|g| dem_khung_p(&t, g, &than, den)).collect();
            for o in &oc {
                so.push(o.do_cuoi(&tp, &kch, &an));
                let sx = so.last().unwrap();
                if sx.phu.vuot_p99 > 0.5 {
                    println!("    mảnh {ten} {}: vượt p99 {:.1} % max {:.1} %", o.g.m.ten.chars().take(22).collect::<String>(), sx.phu.vuot_p99 * 100.0, sx.gian * 100.0);
                }
                if sx.dinh_xuyen > 0 {
                    // Đỉnh xuyên sâu nhất: kc nghỉ, pha.
                    let (mut sau, mut im) = (0.0f32, 0usize);
                    for (i, &p) in o.dinh.iter().enumerate() {
                        let d = xuong_vai::kieu::TruongKc::kc(&kch, p).0;
                        if d < sau { (sau, im) = (d, i); }
                    }
                    println!("    xuyên {ten} {}: {} đỉnh max {:.2} mm | sâu nhất #{im} {:.2} mm pha {:.2} kc nghỉ {:.1} mm tại ({:.3},{:.3},{:.3})", o.g.m.ten.chars().take(22).collect::<String>(),
                        sx.dinh_xuyen, sx.xuyen_max_mm, -sau * 1e3, o.g.bo.bam.pha[im], kcn.diem_gan(o.g.m.dinh[im]).distance(o.g.m.dinh[im]) * 1e3, o.g.m.dinh[im].x, o.g.m.dinh[im].y, o.g.m.dinh[im].z);
                }
                let g = o.g;
                let mut pt = Vec::new();
                g.bo.bam.dung(&g.m.dinh, &mt, &tm, &nv.tam, &mut pt, &mut l);
                let ts = ThamSoVuot { l0_toi_thieu: 1e-3, ..Default::default() };
                in_poisson(ten, g, &tn, &fin, &tm, &nv.tam, &l, &ts);
                let (c, _, _) = do_canh(&tn, &fin, &g.m.dinh, &o.dinh, &g.m.tam, &ts);
                let (p99m, dau) = (so.last().unwrap().phu.vuot_p99, dong.len());
                for e in c.into_iter().filter(|e| e.vuot > 0.05) {
                    let (a, bb) = (e.a as usize, e.b as usize);
                    let d = |i: usize| kcn.diem_gan(g.m.dinh[i]).distance(g.m.dinh[i]) * 1e3;
                    let s = format!("{:>14} {:>22} vượt {:8.1} % thô {:7.1} % da {:6.1} % l0 {:5.2} | kc nghỉ {:5.1}/{:5.1} mm pha {:.2}/{:.2} | dời đẩy {:5.1}/{:5.1} mm | tam {}/{} | giữa ({:.3},{:.3},{:.3})",
                        ten, g.m.ten.chars().take(22).collect::<String>(), e.vuot * 100.0, e.gian_tho * 100.0, e.gian_da * 100.0, e.l0 * 1e3, d(a), d(bb),
                        g.bo.bam.pha[a], g.bo.bam.pha[bb], (o.dinh[a] - l[a]).length() * 1e3, (o.dinh[bb] - l[bb]).length() * 1e3,
                        g.bo.bam.cho[a].tam, g.bo.bam.cho[bb].tam, (g.m.dinh[a].x + g.m.dinh[bb].x) * 0.5, (g.m.dinh[a].y + g.m.dinh[bb].y) * 0.5, (g.m.dinh[a].z + g.m.dinh[bb].z) * 0.5);
                    let xg = |t: u32| { let v = nv.tam[t as usize][0] as usize; let (xs, ws) = nv.da.as_ref().unwrap().hang(v);
                        xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map_or(String::new(), |(&x, _)| nv.khung.xuong[x as usize].ten.clone()) };
                    let mat = |x: &[xuong_vai::kieu::Vec3], i: usize| { let c = g.bo.bam.cho[i]; let t = nv.tam[c.tam as usize].map(|k| x[k as usize]); c.bary.x * t[0] + c.bary.y * t[1] + c.bary.z * t[2] };
                    let s = format!("{s} | xương {}/{} | mặt bám nghỉ {:.1} → {:.1} mm, cao {:.1}/{:.1} | bám-only {:.2} mm", xg(g.bo.bam.cho[a].tam), xg(g.bo.bam.cho[bb].tam),
                        mat(&nv.dinh, a).distance(mat(&nv.dinh, bb)) * 1e3, mat(&tm, a).distance(mat(&tm, bb)) * 1e3, g.bo.bam.cho[a].cao * 1e3, g.bo.bam.cho[bb].cao * 1e3, l[a].distance(l[bb]) * 1e3);
                    dong.push((e.vuot, s, g.bo.bam.pha[a] > 0.0 && g.bo.bam.pha[bb] > 0.0));
                }
                if p99m > 0.5 {
                    let mut r: Vec<&(f32, String, bool)> = dong[dau..].iter().collect();
                    r.sort_by(|a, b| b.0.total_cmp(&a.0));
                    r.iter().take(3).for_each(|x| println!("      top {}", x.1));
                }
            }
            (ten.clone(), so, dong, khung_p)
        });
        tong_ket_bo(bo, &goc, kq);
    }
}

/// Tổng kết một bộ: in từng mảnh × tư thế, tổng vượt/xuyên, tổng không găng và cạnh vượt nhất (dời nguyên văn từ
/// thân `chan_doan_bam_mat`).
fn tong_ket_bo(bo: &str, goc: &[OmGoc], kq: Vec<(String, Vec<chung_that::SoManh>, Vec<(f32, String, bool)>, Vec<(u32, f32)>)>) {
    let mut tat = Vec::new();
    let (mut p99, mut vmax, mut tho, mut xmm, mut xd) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0u32);
    // Max không tính găng (chỉ in; lọc theo tên MI_Gloves ngay trong test, không phải luật của mã sản phẩm).
    let (mut vmax_kg, mut p99_kg, mut tong_p, mut tong_khung) = (0.0f32, 0.0f32, 0u32, 0u32);
    for (ten, so, dong, khung_p) in kq {
        for (k, s) in so.iter().enumerate() {
            let (ten_m, (np, vb)) = (&goc[k].m.ten, khung_p[k]);
            let gang = ten_m.to_lowercase().contains("glove");
            if !gang {
                (vmax_kg, p99_kg) = (vmax_kg.max(s.gian), p99_kg.max(s.phu.vuot_p99));
            }
            (tong_p, tong_khung) = (tong_p + np, tong_khung + (OM_CHUYEN + OM_LANG) as u32);
            println!("  MANH {bo} {ten:>16} {:>26}{}: vượt max {:8.2} % p99 {:7.2} % | khung chọn P {np}/{} (v_B max {:.1} %)", ten_m.chars().take(26).collect::<String>(),
                if gang { " [găng]" } else { "" }, s.gian * 100.0, s.phu.vuot_p99 * 100.0, OM_CHUYEN + OM_LANG, vb * 100.0);
        }
        let (mut tp99, mut tmax, mut tx, mut td) = (0.0f32, 0.0f32, 0.0f32, 0u32);
        for s in &so {
            (tp99, tmax, tx, td) = (tp99.max(s.phu.vuot_p99), tmax.max(s.gian), tx.max(s.xuyen_max_mm), td + s.dinh_xuyen);
            tho = tho.max(s.phu.tho);
        }
        println!("  {bo} {ten:>16}: vượt p99 {:.2} % max {:.2} % | xuyên {td} đỉnh max {tx:.2} mm | cạnh >5 %: {}", tp99 * 100.0, tmax * 100.0, dong.len());
        (p99, vmax, xmm, xd) = (p99.max(tp99), vmax.max(tmax), xmm.max(tx), xd.max(td));
        tat.extend(dong);
    }
    println!("== {bo} MẢNH ÔM: vượt p99 {:.2} % max {:.2} % | thô max {:.2} % | xuyên max {xmm:.2} mm, đỉnh xuyên {xd}", p99 * 100.0, vmax * 100.0, tho * 100.0);
    println!("== {bo} MẢNH ÔM KHÔNG tính găng (MI_Gloves): p99 {:.2} % max {:.2} % | CÓ găng: p99 {:.2} % max {:.2} % | khung chọn P {tong_p}/{tong_khung}", p99_kg * 100.0, vmax_kg * 100.0, p99 * 100.0, vmax * 100.0);
    tat.sort_by(|a, b| b.0.total_cmp(&a.0));
    tat.iter().take(10).for_each(|(_, s, _)| println!("    {s}"));
    println!("  -- cạnh có cả hai đầu bám (pha > 0): {} cạnh > 5 %", tat.iter().filter(|x| x.2).count());
    tat.iter().filter(|x| x.2).take(20).for_each(|(_, s, _)| println!("    {s}"));
}

/// Vượt thân của bám thô (`dung`) và của Poisson (không đẩy) giải lạnh 40 / 1000 vòng CG — tách lỗi hội tụ khỏi lỗi
/// công thức. Chỉ in khi mảnh bật Poisson và bám thô có p99 > 5 %.
#[allow(clippy::too_many_arguments)]
fn in_poisson(ten: &str, g: &OmGoc, tn: &ThanNghi, fin: &[Vec3], tm: &[Vec3], tam: &[[u32; 3]], l: &[Vec3], ts: &ThamSoVuot) {
    let Some(p) = &g.bo.poisson else { return };
    let b = do_vuot(tn, fin, &g.m.dinh, l, &g.m.tam, ts);
    if b.vuot_p99 < 0.05 {
        return;
    }
    let mut s = format!("    poisson {ten} {}: bám thô p99 {:.1} % max {:.1} %", g.m.ten.chars().take(22).collect::<String>(), b.vuot_p99 * 100.0, b.vuot_max * 100.0);
    for vg in [40, 1000] {
        let mut q = p.clone();
        q.ts.vong_cg = vg;
        let mut ra = l.to_vec();
        let v = q.khung(tm, tam, l, &g.bo.bam.pha, &mut ra, &mut NhoPoisson::default());
        let t = do_vuot(tn, fin, &g.m.dinh, &ra, &g.m.tam, ts);
        let doi = ra.iter().zip(l).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        s += &format!(" | CG {vg} ({v} vòng): p99 {:.1} % max {:.1} %, dời max {:.1} mm", t.vuot_p99 * 100.0, t.vuot_max * 100.0, doi * 1e3);
    }
    println!("{s}");
}

/// Đếm khung chọn P của mảnh `g` ở tư thế `den` (chạy lại `BamOm::khung` đúng như `buoc_om`, một mảnh): (số khung chọn P,
/// v_B lớn nhất). `(0, 0)` khi chọn tắt.
fn dem_khung_p(t: &ThanThat, g: &OmGoc, than: &ThanMac, den: &TuThe) -> (u32, f32) {
    if !g.bo.chon.bat {
        return (0, 0.0);
    }
    let Ok(mut day) = DayAoNhanh::moi(&g.m.dinh, than.dinh, than.tam) else { return (0, 0.0) };
    let (mut nho, mut ra, mut tk) = (NhoBamOm::default(), Vec::new(), t.tk.clone());
    let (mut tm, mut mt, mut dem, mut vb) = (Vec::new(), Vec::new(), 0u32, 0.0f32);
    for f in 1..=OM_CHUYEN + OM_LANG {
        than_va_ma_tran(&t.nv, &khung_chuyen(&t.nghi, den, f.min(OM_CHUYEN), OM_CHUYEN), &mut tm, &mut mt);
        tk.chuan_bi(&tm, &t.nv.tam, KHOANG_HO);
        let s = g.bo.khung(&g.m.dinh, &mt, &tm, &t.nv.tam, &mut day, &tk, &mut nho, &mut ra);
        (dem, vb) = (dem + s.chon_p as u32, vb.max(s.v_b));
    }
    (dem, vb)
}
