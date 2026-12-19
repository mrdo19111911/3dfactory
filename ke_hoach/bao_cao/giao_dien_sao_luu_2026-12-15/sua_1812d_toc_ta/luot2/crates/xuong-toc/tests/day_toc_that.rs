//! TIÊU CHÍ TOC-3.6 trên ĐƯỜNG TRONG APP: lò xo + đẩy đỉnh NHANH mỗi khung (`day_nhanh::DayTocNhanh`) trên
//! thân A thật + 2 tệp tóc đã chốt (`NGUON_TOC_DA_CHOT`) × bộ 6 tư thế DA-3.13: 0 đỉnh xuyên đầu/cổ/vai > 3 mm
//! ("vai" gồm cánh tay trên — người dùng chốt 2026-12-11; đẩy theo phần `cac_vung`: đầu/cổ/vai + từng xương tay).
//! Mỗi tư thế: từ nghỉ (T) chuyển MƯỢT sang tư thế trong `N_CHUYEN` khung rồi lắng `N_LANG` khung; mỗi khung
//! đặt thân (LBS) → bước lò xo → gắn da tóc → đẩy. Đo xuyên ĐỘC LẬP ở khung cuối: `KcHop` dựng riêng trên
//! thân của khung đó (ngoài vòng đo thời gian), không dùng cấu trúc của đường đẩy. Thêm: tóc không giật khi
//! chuyển mượt A → cui_40_quay_70 (độ dời đẩy giữa hai khung liên tiếp bị chặn), và lặp lại từng bit.
//! Thời gian chỉ có nghĩa ở `--release`.

mod chung_than;
use chung_than::*;
use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, lbs, nghi_cuc_bo};
use xuong_toc::dung_toc::dung_toc;
use xuong_toc::kieu::*;
use xuong_toc::va_cham_toc::{cau_hinh_toc_that, HO_GOC};
use xuong_toc::vung_than::cac_vung;
use xuong_toc::toc_khung::{TocSong, GIOI_HAN};
use xuong_va_cham::kc_hop::KcHop;

const N_CHUYEN: usize = 40;
const N_LANG: usize = 80;
/// Chặn độ giật (đổi theo D43 ngày 2026-12-18; trước đó đo |δ(t) − δ(t−1)| ≤ 3 mm cả khi đẩy thêm): δ = độ dời do
/// đẩy của một đỉnh. Chỉ khi NHẢ (|δ| giảm) mới chặn: |δ(t−1)| − |δ(t)| ≤ 3 mm/khung; và hướng đẩy không đổi dấu
/// giữa hai khung liền nhau (δ(t)·δ(t−1) ≥ 0). Đẩy thêm ra ngoài không bị giới hạn.
/// NGOẠI LỆ (D45, 2026-12-18): đỉnh mà vị trí GIỮ LẠI (độ đẩy cũ hãm 3 mm, như `day_nhanh`) nằm trong thân thì được đẩy
/// ngay. Mỗi ngoại lệ được kiểm độc lập bằng `KcHop` của thân khung đó: vị trí giữ phải có kc < 0, không thì trượt.
const GIAT_MAX: f32 = GIOI_HAN * 1.001;

/// Thời gian mỗi khung (ms) + đếm.
#[derive(Default)]
struct Do {
    day: Vec<f64>,
    lo_xo: Vec<f64>,
    /// Khung đầu sau khi dựng/đặt lại bộ đẩy (mọi đỉnh phải đo): tách riêng.
    khoi: Vec<f64>,
    gan_da: Vec<f64>,
    dem: DemDay,
}

/// Tư thế nội suy (slerp xoay, lerp dời/tỉ lệ), `s` ∈ [0, 1]; `hinh` lấy của `b`.
fn noi(a: &TuThe, b: &TuThe, s: f32) -> TuThe {
    let cuc_bo = a.cuc_bo.iter().zip(&b.cuc_bo).map(|(x, y)| Trs { t: x.t.lerp(y.t, s), r: x.r.slerp(y.r, s), s: x.s.lerp(y.s, s) }).collect();
    TuThe { cuc_bo, hinh: b.hinh.clone() }
}

struct Phien<'a> {
    nv: &'a NhanVat,
}

/// Chuyển mượt `tu` → `den` (`n_chuyen` khung, smoothstep) rồi giữ `n_lang` khung. Trả (tóc đã đẩy, tóc chưa
/// đẩy, thân) của khung cuối và Giat. `kiem` = tách ngoại lệ D45 (vị trí giữ lại trong thân, kiểm bằng `KcHop`).
fn chay(ph: &Phien, ts: &mut TocSong, tu: &TuThe, den: &TuThe, n_chuyen: usize, n_lang: usize, d: &mut Do, kiem: bool) -> (Vec<Vec3>, Vec<Vec3>, Vec<Vec3>, Giat) {
    let (mut than, mut ra, mut goc) = (Vec::new(), Vec::new(), Vec::new());
    let mut delta_truoc: Vec<Vec3> = Vec::new();
    let mut g = Giat::default();
    for f in 0..n_chuyen + n_lang {
        if f < n_chuyen || than.is_empty() {
            let s = ((f + 1) as f32 / n_chuyen.max(1) as f32).min(1.0);
            let tt = noi(tu, den, s * s * (3.0 - 2.0 * s));
            lbs(ph.nv, &tt, &mut than);
            ts.dat_than(&tt);
        }
        let t0 = Instant::now();
        let dem = ts.lo_xo(DT_CHUAN);
        let t1 = Instant::now();
        ts.gan_da();
        let t2 = Instant::now();
        goc.clear();
        goc.extend_from_slice(ts.ra());
        let k = ts.day_toi(&than);
        let t3 = Instant::now();
        assert_eq!((dem.khong_huu_han, k.khong_huu_han), (0, 0));
        d.lo_xo.push((t1 - t0).as_secs_f64() * 1e3);
        d.gan_da.push((t2 - t1).as_secs_f64() * 1e3);
        d.day.push((t3 - t2).as_secs_f64() * 1e3);
        (d.dem.so_xet, d.dem.so_day, d.dem.so_bo_sau, d.dem.so_nhay) = (d.dem.so_xet + k.so_xet, d.dem.so_day + k.so_day, d.dem.so_bo_sau + k.so_bo_sau, d.dem.so_nhay + k.so_nhay);
        ra.clear();
        ra.extend_from_slice(ts.ra());
        let delta: Vec<Vec3> = ra.iter().zip(&goc).map(|(a, b)| *a - *b).collect();
        if !delta_truoc.is_empty() {
            let mut kc: Option<KcHop> = None;
            for ((a, b), p) in delta.iter().zip(&delta_truoc).zip(&goc) {
                let (na, nb) = (a.length(), b.length());
                let (nha, dao) = (nb - na, a.dot(*b) < 0.0);
                g.tho = g.tho.max(nha);
                g.doi = g.doi.max(a.distance(*b));
                if kiem && (nha > GIAT_MAX || dao) {
                    // Vị trí giữ lại theo luật hãm một chiều (D43) — phải nằm trong thân thì mới là ngoại lệ hợp lệ.
                    let giu = if dao || na < 1e-9 { *b * ((nb - GIOI_HAN).max(0.0) / nb) } else { *a * ((nb - GIOI_HAN) / na) };
                    let kc = kc.get_or_insert_with(|| KcHop::moi(&than, &ph.nv.tam, 1e-6));
                    g.ngoai_le += 1;
                    if kc.kc(*p + giu).0 < 0.0 {
                        continue;
                    }
                    g.khong_cm += 1;
                }
                g.nha = g.nha.max(nha);
                g.dao += dao as u32;
            }
        }
        delta_truoc = delta;
    }
    (ra, goc, than, g)
}

/// Số đo giật của một lần `chay`: nhả lớn nhất (m) ngoài ngoại lệ, nhả thô (mọi đỉnh), số đổi dấu ngoài ngoại lệ,
/// |Δδ| max, số ngoại lệ D45 đã dùng, số ngoại lệ KHÔNG chứng minh được (vị trí giữ không nằm trong thân).
#[derive(Default)]
struct Giat {
    nha: f32,
    tho: f32,
    dao: u32,
    doi: f32,
    ngoai_le: u32,
    khong_cm: u32,
}

/// (trung bình, phân vị 99 %, max) ms.
fn tb_max(v: &[f64]) -> (f64, f64, f64) {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let p99 = s.get((s.len() * 99 / 100).min(s.len().saturating_sub(1))).copied().unwrap_or(0.0);
    (v.iter().sum::<f64>() / v.len().max(1) as f64, p99, s.last().copied().unwrap_or(0.0))
}

#[test]
fn that_6_tu_the_tieu_chi_app() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)") else { return };
    let da_than = nv.da.clone().expect("da");
    let kc_nghi = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let bo6 = xuong_do_da::tu_the_chuan::bo_6_toc(&nv).expect("6 tư thế");
    let nghi = TuThe { cuc_bo: nghi_cuc_bo(&nv.khung), hinh: vec![0.0; nv.hinh.len()] };
    let vung = cac_vung(&nv.dinh, &nv.tam, &da_than, &nv.khung);
    let ds: Vec<(usize, usize)> = vung.iter().map(|v| (v.goc.len(), v.tam.len())).collect();
    println!("thân {} đỉnh / {} tam giác; phần đẩy (đỉnh, tam giác): {ds:?}", nv.dinh.len(), nv.tam.len());
    let tim = |ten: &str| &bo6.iter().find(|t| t.ten == ten).expect("tư thế").tu_the;
    let (mut tong, mut giat_max, mut dao_tong, mut d) = (0u32, 0.0f32, 0u32, Do::default());
    let (mut nl_tong, mut kcm_tong) = (0u32, 0u32);
    for nguon in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(nguon, &nv, &kc_nghi), &format!("thiếu tệp tóc {}", nguon.tep)) else { continue };
        let than = ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: &da_than, moc: &[] };
        let mut kq = dung_toc(&toc, &than, &cau_hinh_toc_that());
        let tts: Vec<TuThe> = bo6.iter().map(|t| t.tu_the.clone()).collect();
        xuong_toc::nhuong_tu_the::nhuong_tu_the(&mut kq, &nv.khung, &tts, HO_GOC);
        let t0 = Instant::now();
        let mut ts = TocSong::moi(&toc, &kq, &nv).expect("TocSong::moi");
        let day0 = ts.day.clone();
        println!("{}: {} đỉnh tóc, dựng TocSong {:.1} ms (một lần), {} tam giác nghi ngờ", nguon.ten, toc.dinh.len(), t0.elapsed().as_secs_f64() * 1e3, day0.so_tam_nghi_ngo());
        let ph = Phien { nv: &nv };
        for t in &bo6 {
            ts.dat_lai(&nghi);
            ts.day = day0.clone();
            let i0 = d.day.len();
            let (ra, goc, than_c, _) = chay(&ph, &mut ts, &nghi, &t.tu_the, N_CHUYEN, N_LANG, &mut d, false);
            d.khoi.push(d.day.remove(i0));
            // Đo ĐỘC LẬP (ngoài vòng thời gian).
            let kc = KcHop::moi(&than_c, &nv.tam, 1e-6);
            let (lo, sau) = (do_xuyen(&goc, &kc, &nv, &than_c), do_xuyen(&ra, &kc, &nv, &than_c));
            println!("  {:16} chỉ lò xo: đầu/cổ/vai {:4} (max {:5.1} mm) khác {:4} | +ĐẨY NHANH: đầu/cổ/vai {} (max {:.1} mm), khác {} (max {:.1})",
                t.ten, lo.xuyen_dcv, lo.max_dcv_mm, lo.xuyen_khac, sau.xuyen_dcv, sau.max_dcv_mm, sau.xuyen_khac, sau.max_khac_mm);
            tong += sau.xuyen_dcv;
        }
        // Giật: lắng ở A rồi chuyển mượt A → cui_40_quay_70 (60 khung). Chạy hai lần từ cùng trạng thái → so bit.
        ts.dat_lai(&nghi);
        ts.day = day0.clone();
        let i0 = d.day.len();
        chay(&ph, &mut ts, &nghi, tim("A"), N_CHUYEN, N_LANG, &mut d, false);
        d.khoi.push(d.day.remove(i0));
        let (mut ts2, mut ts3) = (ts.clone(), ts.clone());
        ts3.day.gioi_han_buoc = f32::INFINITY;
        let (ra, _, than_c, g) = chay(&ph, &mut ts, tim("A"), tim("cui_40_quay_70"), 60, 0, &mut d, true);
        let (ra2, ..) = chay(&ph, &mut ts2, tim("A"), tim("cui_40_quay_70"), 60, 0, &mut Do::default(), false);
        let bit = |v: &[Vec3]| bam_f32(&v.iter().flat_map(|p| p.to_array()).collect::<Vec<_>>());
        assert_eq!(bit(&ra), bit(&ra2), "lặp lại từng bit");
        let (.., g3) = chay(&ph, &mut ts3, tim("A"), tim("cui_40_quay_70"), 60, 0, &mut Do::default(), false);
        let x = do_xuyen(&ra, &KcHop::moi(&than_c, &nv.tam, 1e-6), &nv, &than_c);
        println!("  nhả A → cui_40_quay_70: max {:.2} mm/khung ngoài ngoại lệ (thô {:.2}; không giới hạn: {:.2}), đổi dấu {}, ngoại lệ D45 {} (không chứng minh được {}), |Δδ| max {:.2} mm (chỉ đo, không chặn); ngay khung cuối chuyển (chưa lắng): đầu/cổ/vai {} (max {:.1} mm)",
            g.nha * 1e3, g.tho * 1e3, g3.tho * 1e3, g.dao, g.ngoai_le, g.khong_cm, g.doi * 1e3, x.xuyen_dcv, x.max_dcv_mm);
        (giat_max, dao_tong) = (giat_max.max(g.nha), dao_tong + g.dao);
        (nl_tong, kcm_tong) = (nl_tong + g.ngoai_le, kcm_tong + g.khong_cm);
    }
    let (dd, ll, gg) = (tb_max(&d.day), tb_max(&d.lo_xo), tb_max(&d.gan_da));
    println!("ms/khung (tb/p99/max): đẩy {:.3}/{:.3}/{:.3}, lò xo {:.3}/{:.3}/{:.3}, gắn da tóc {:.3}/{:.3}/{:.3}; khung đầu sau đặt lại max {:.3}; {} khung, xét tb {:.0} đỉnh/khung, đẩy tb {:.0}, bỏ sâu {}, nhảy mặt {}",
        dd.0, dd.1, dd.2, ll.0, ll.1, ll.2, gg.0, gg.1, gg.2, tb_max(&d.khoi).2,
        d.day.len(), d.dem.so_xet as f64 / d.day.len().max(1) as f64, d.dem.so_day as f64 / d.day.len().max(1) as f64, d.dem.so_bo_sau, d.dem.so_nhay);
    assert_eq!(tong, 0, "lò xo + đẩy nhanh: đỉnh xuyên đầu/cổ/vai > 3 mm");
    assert!(giat_max <= GIAT_MAX, "nhả {:.2} mm/khung", giat_max * 1e3);
    assert_eq!(dao_tong, 0, "hướng đẩy đổi dấu giữa hai khung liền nhau");
    println!("ngoại lệ D45 (vị trí giữ lại trong thân → đẩy ngay): {nl_tong}, không chứng minh được: {kcm_tong}");
    assert_eq!(kcm_tong, 0, "ngoại lệ D45 mà vị trí giữ lại KHÔNG nằm trong thân (KcHop)");
}

/// `toc_co_xuong` phải trùng BIT với cách ghép tay (nap_toc → dung_toc → nhuong_tu_the) trên 2 tệp tóc.
#[test]
#[ignore = "cần model thật: toc_co_xuong"]
fn toc_co_xuong_trung_bit_cach_ghep_cu() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)") else { return };
    let da = nv.da.clone().expect("da");
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let tts: Vec<TuThe> = xuong_do_da::tu_the_chuan::bo_6_toc(&nv).expect("6 tư thế").iter().map(|t| t.tu_the.clone()).collect();
    for nguon in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(nguon, &nv, &kc), &format!("thiếu tệp tóc {}", nguon.tep)) else { continue };
        let than = ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: &da, moc: &[] };
        let mut cu = dung_toc(&toc, &than, &cau_hinh_toc_that());
        xuong_toc::nhuong_tu_the::nhuong_tu_the(&mut cu, &nv.khung, &tts, HO_GOC);
        let goc = xuong_glb::kieu::doc_tep(&goc_du_an().join(nguon.tep)).expect("đọc GLB").nhan_vat;
        let tho = xuong_toc::nguon_toc::tu_nhom(&goc, |_| true);
        let t0 = Instant::now();
        let moi = xuong_toc::nguon_toc::toc_co_xuong(&tho, &nv, hop_dau(&nv), &tts).expect("toc_co_xuong");
        println!("{}: toc_co_xuong {:.1} ms", nguon.ten, t0.elapsed().as_secs_f64() * 1e3);
        let bit = |v: &[Vec3]| bam_f32(&v.iter().flat_map(|p| p.to_array()).collect::<Vec<_>>());
        assert_eq!(bit(&moi.luoi.dinh), bit(&toc.dinh), "lưới tóc khác bit");
        assert_eq!(moi.ket_qua, cu, "KetQuaToc khác");
    }
}

/// Đo chi phí `TocSong::buoc` (lò xo + gắn da + đẩy) trên chuyển động nghỉ → 6 tư thế (6 × 50 = 300 khung), 2 tóc thật.
#[test]
#[ignore = "đo ms/khung TocSong, 2 tóc thật"]
fn do_ms_khung_toc_song() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)") else { return };
    let da_than = nv.da.clone().expect("da");
    let kc_nghi = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let bo6 = xuong_do_da::tu_the_chuan::bo_6_toc(&nv).expect("6 tư thế");
    let nghi = TuThe { cuc_bo: nghi_cuc_bo(&nv.khung), hinh: vec![0.0; nv.hinh.len()] };
    let tts: Vec<TuThe> = bo6.iter().map(|t| t.tu_the.clone()).collect();
    for nguon in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(nguon, &nv, &kc_nghi), &format!("thiếu tệp tóc {}", nguon.tep)) else { continue };
        let than_toc = ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: &da_than, moc: &[] };
        let mut kq = dung_toc(&toc, &than_toc, &cau_hinh_toc_that());
        xuong_toc::nhuong_tu_the::nhuong_tu_the(&mut kq, &nv.khung, &tts, HO_GOC);
        let t0 = Instant::now();
        let mut ts = TocSong::moi(&toc, &kq, &nv).expect("TocSong::moi");
        let ms_moi = t0.elapsed().as_secs_f64() * 1e3;
        let (mut tu, mut than, mut ms) = (nghi.clone(), Vec::new(), Vec::new());
        for t in &tts {
            for f in 0..50 {
                let s = (f + 1) as f32 / 50.0;
                let tt = noi(&tu, t, s * s * (3.0 - 2.0 * s));
                lbs(&nv, &tt, &mut than);
                let t1 = Instant::now();
                let ra = ts.buoc(&tt, &than, DT_CHUAN);
                assert!(ra.iter().all(|p| p.is_finite()));
                ms.push(t1.elapsed().as_secs_f64() * 1e3);
            }
            tu = t.clone();
        }
        ms.sort_by(f64::total_cmp);
        println!("{}: TocSong::moi {:.0} ms; {} khung: trung vị {:.3} ms, p95 {:.3} ms, max {:.3} ms", nguon.ten, ms_moi, ms.len(), ms[ms.len() / 2], ms[ms.len() * 95 / 100], ms[ms.len() - 1]);
    }
}
