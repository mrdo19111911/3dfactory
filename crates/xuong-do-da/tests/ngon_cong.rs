//! DA-2.10: xương sửa đốt ngón (`xuong_phu::ngon`) đo qua cổng (nhân vật + xương phụ, LBS, cắt k = 6, thước v4).
//! Tiêu chuẩn (02_da.md bảng A, cổng P nắm tay): mỗi đốt V∈[0,93;1,05], lồi ≤ 2 mm, lật 0; tắt = y nguyên.
//! Ô N mất khi bật được chia hai loại: TỆ THẬT (chỉ số trượt là lật/xuyên/nếp/giãn/bẹp/cạnh, hoặc lồi > ngưỡng P,
//! hoặc V xa 1 hơn lúc tắt) và CHỈ KHÁC NỀN (chỉ trượt lồi/lõm, lồi vẫn ≤ ngưỡng P, V và lật không tệ hơn lúc tắt).
//! Chạy: `cargo test -p xuong-do-da --release --test ngon_cong -- --ignored --nocapture --test-threads=1`.
//! Quét: biến môi trường `NGON_QUET="vòng,rong,trần,K,gốc,chỉ_dưới,vành,giãn_K[,α,β,γ[,phần_họ[,gốc_gọn,k_đỉnh[,K_gốc[,hai_phía_gốc[,kẽ_gốc[,số_kẽ,trộn_kẽ[,nút_kẽ]]]]]]]];..."`.

mod chung_cong;

use std::time::Instant;

use chung_cong::{antonia, chay_phu as chay, co_phu, nap_nv, so_o_dat};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::GhiPhu;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

fn nam(kq: &KetQuaCong) -> Vec<&KetQuaTuThe> {
    kq.o.iter().filter(|o| o.tu_the == "nam_tay").collect()
}

fn so_dat(kq: &KetQuaCong, chi_nam: bool) -> usize {
    so_o_dat(kq, chi_nam.then_some("nam_tay"))
}

/// Tóm tắt nắm tay: V min/tb, Σ lật, Σ xuyên, Σ giãn2, lồi max, ô P nắm tay, ô đạt toàn bộ.
fn tom_tat(kq: &KetQuaCong) -> String {
    let o = nam(kq);
    let v: Vec<f32> = o.iter().map(|x| x.chi_so.v_v0).collect();
    let s = |f: &dyn Fn(&ChiSo) -> u32| o.iter().map(|x| f(&x.chi_so)).sum::<u32>();
    format!("V min {:.3} tb {:.3} · lật {} · xuyên {} · giãn2 {} · lồi max {:.2} · nắm đạt {}/{} · tổng đạt {}/{}",
            v.iter().cloned().fold(f32::INFINITY, f32::min), v.iter().sum::<f32>() / v.len().max(1) as f32,
            s(&|c| c.lat), s(&|c| c.xuyen_them), s(&|c| c.gian2),
            o.iter().map(|x| x.chi_so.loi_mm).fold(f32::NEG_INFINITY, f32::max),
            so_dat(kq, true), o.len(), so_dat(kq, false), kq.o.len())
}

fn in_bang(ten: &str, kq: &KetQuaCong) {
    println!("{ten}: {}", tom_tat(kq));
    for x in nam(kq).iter().filter(|x| !x.truot.is_empty()) {
        let c = &x.chi_so;
        println!("  {:<24} V {:.3} lật {:>3} xuyên {:>4} giãn2 {:>3} lồi {:>5.2} {:?}", x.vung, c.v_v0, c.lat, c.xuyen_them,
                 c.gian2, c.loi_mm, x.truot);
    }
}

/// Ô N mất khi bật (đạt lúc tắt, trượt lúc bật), chia (tệ thật, chỉ khác nền). `p` = cổng P lúc bật (ngưỡng lồi P).
fn phan_loai_n(tat: &KetQuaCong, bat: &KetQuaCong, p: &KetQuaCong) -> (Vec<String>, Vec<String>) {
    let (mut that, mut nen) = (Vec::new(), Vec::new());
    for ((a, b), q) in tat.o.iter().zip(&bat.o).zip(&p.o) {
        if !a.truot.is_empty() || b.truot.is_empty() {
            continue;
        }
        let (x, y) = (&a.chi_so, &b.chi_so);
        let chi_mom = b.truot.iter().all(|t| t == "loi" || t == "lom");
        let loi_p = q.nguong.loi_max_mm.is_none_or(|m| y.loi_mm <= m);
        let khong_te = (y.v_v0 - 1.0).abs() <= (x.v_v0 - 1.0).abs() + 1e-4 && y.lat <= x.lat;
        let mo_ta = format!("{} {} {:?} (tắt→bật: V {:.3}→{:.3} lồi {:.2}→{:.2} lõm {:.2}→{:.2} lật {}→{} xuyên {}→{} \
                             nếp {}→{} giãn2 {}→{} bẹp {}→{})", b.tu_the, b.vung, b.truot, x.v_v0, y.v_v0, x.loi_mm,
                            y.loi_mm, x.lom_mm, y.lom_mm, x.lat, y.lat, x.xuyen_them, y.xuyen_them, x.nep_moi, y.nep_moi,
                            x.gian2, y.gian2, x.bep05, y.bep05);
        if chi_mom && loi_p && khong_te { nen.push(mo_ta) } else { that.push(mo_ta) }
    }
    (that, nen)
}

/// ms/khung của bước tính xương phụ (`tinh_ghi`) trên tư thế nghỉ, trung bình `lap` lần.
fn ms_phu(nv: &NhanVat, lap: usize) -> f64 {
    let ghi = GhiPhu::doc_tu(nv).unwrap();
    let ds = xuong_phu::chuoi::mac_dinh();
    let t = Instant::now();
    for _ in 0..lap {
        let so_chinh = nv.khung.xuong.iter().filter(|x| x.lop == LopXuong::Chinh).count();
        let cuc_bo = (0..so_chinh).map(|b| xuong_phu::xoan_tinh::nghi_mot(&nv.khung, b)).collect();
        let mut tt = TuThe { cuc_bo, ..Default::default() };
        xuong_phu::chuoi::tinh_ghi(&nv.khung, &ghi, &ds, &mut tt).unwrap();
    }
    t.elapsed().as_secs_f64() * 1e3 / lap as f64
}

/// Bật `ch` trên `nvp` (đã có phụ): in P / N nắm tay, số xương, ms dựng, ms/khung, ô N mất theo hai loại.
/// Trả (ô P nắm tay, Σ giãn2 nắm tay, số ô N mất tệ thật, số ô N mất chỉ khác nền).
fn do_cau_hinh(ten: &str, nvp: &NhanVat, n0: &KetQuaCong, ch: &CauHinhNgon, chi_tiet: bool) -> (usize, u32, usize, usize) {
    let t = Instant::now();
    let nvn = them_vao(nvp, ch).unwrap();
    let dt = t.elapsed().as_secs_f64() * 1e3;
    let (p, n) = (chay(&nvn, CapCong::P), chay(&nvn, CapCong::N));
    let (that, nen) = phan_loai_n(n0, &n, &p);
    println!("{ten} {ch:?}\n  {} → {} xương, dựng {dt:.0} ms, phụ/khung {:.3} → {:.3} ms; chung P {:?} N {:?}",
             nvp.khung.so_xuong(), nvn.khung.so_xuong(), ms_phu(nvp, 100), ms_phu(&nvn, 100), p.chung.truot, n.chung.truot);
    in_bang("  P", &p);
    println!("  N đạt {}/{}; mất: tệ thật {}, chỉ khác nền {}", so_dat(&n, false), n.o.len(), that.len(), nen.len());
    if chi_tiet {
        that.iter().for_each(|s| println!("    tệ thật: {s}"));
        nen.iter().for_each(|s| println!("    khác nền: {s}"));
    }
    let g2 = nam(&p).iter().map(|o| o.chi_so.gian2).sum();
    (so_dat(&p, true), g2, that.len(), nen.len())
}

/// Tắt (cấu hình mặc định) = y nguyên nhân vật có phụ (từng bit, kể cả ghi chú) ⇒ cổng N như nền.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn tat_la_y_nguyen() {
    let nvp = co_phu(&antonia());
    assert_eq!(them_vao(&nvp, &CauHinhNgon::default()).unwrap(), nvp);
    let n = chay(&nvp, CapCong::N);
    println!("tắt: N đạt {}/{}, chung {:?}", so_dat(&n, false), n.o.len(), n.chung.truot);
}

/// Bảng tắt / vòng 1 / vòng 2 (`KHUYEN_DUNG`) trên nhân vật `nvp` (đã có phụ). Trả (P tắt, P vòng 1, P vòng 2).
fn ba_cot(ten: &str, nvp: &NhanVat) -> [KetQuaCong; 3] {
    let (p0, n0) = (chay(nvp, CapCong::P), chay(nvp, CapCong::N));
    println!("{ten} tắt: {} · N đạt {}/{}", tom_tat(&p0), so_dat(&n0, false), n0.o.len());
    do_cau_hinh(&format!("{ten} vòng 1"), nvp, &n0, &CauHinhNgon::VONG_1, false);
    do_cau_hinh(&format!("{ten} vòng 2"), nvp, &n0, &CauHinhNgon::KHUYEN_DUNG, true);
    let p = |ch| chay(&them_vao(nvp, ch).unwrap(), CapCong::P);
    [p0, p(&CauHinhNgon::VONG_1), p(&CauHinhNgon::KHUYEN_DUNG)]
}

/// Σ một chỉ số đếm trên các ô nắm tay.
fn tong(kq: &KetQuaCong, f: fn(&ChiSo) -> u32) -> u32 {
    nam(kq).iter().map(|o| f(&o.chi_so)).sum()
}

/// Antonia: khoá phần đã đạt của vòng 2 — P nắm tay tăng so với vòng 1, giãn>2 nắm tay không tăng so với tắt, lật
/// không tệ hơn vòng 1, không ô P nào ngoài nắm tay đổi. (Ô N mất "tệ thật" còn — in ra, xem `phan_loai_n`.)
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn dat_tieu_chuan_da_2_10() {
    let [p0, p1, p2] = ba_cot("antonia", &co_phu(&antonia()));
    assert!(so_dat(&p2, true) > so_dat(&p1, true), "P nắm tay vòng 1 {} → {}", so_dat(&p1, true), so_dat(&p2, true));
    assert!(tong(&p2, |c| c.gian2) <= tong(&p0, |c| c.gian2), "giãn2 nắm tay tăng");
    assert!(tong(&p2, |c| c.lat) <= tong(&p1, |c| c.lat), "lật nắm tay tệ hơn vòng 1");
    let doi = p0.o.iter().zip(&p2.o).filter(|(a, b)| a.tu_the != "nam_tay" && a.truot.is_empty() != b.truot.is_empty());
    assert_eq!(doi.count(), 0, "ô P ngoài nắm tay đổi");
}

/// Hai dáng cực trị (golden `dang_cuc_tri_{1,2}`): cùng bảng như Antonia; không NaN, P nắm tay không giảm.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cuc_tri() {
    for ca in ["dang_cuc_tri_1", "dang_cuc_tri_2"] {
        let nvp = co_phu(&nap_nv(ca, ca).unwrap().expect("golden dáng cực trị"));
        let [p0, _, p2] = ba_cot(ca, &nvp);
        assert!(p2.o.iter().all(|o| o.chi_so.v_v0.is_finite()), "{ca}: NaN");
        let p5 = chay(&them_vao(&nvp, &CauHinhNgon::GOC_GON).unwrap(), CapCong::P);
        println!("{ca} GOC_GON: {}", tom_tat(&p5));
        assert!(p5.o.iter().all(|o| o.chi_so.v_v0.is_finite()), "{ca}: GOC_GON NaN");
        assert!(so_dat(&p2, true) >= so_dat(&p0, true), "{ca}: P nắm tay giảm");
    }
}
/// Đọc `NGON_QUET` (mặc định: một vài cấu hình đối chứng) thành danh sách cấu hình.
fn ds_quet() -> Vec<CauHinhNgon> {
    let s = std::env::var("NGON_QUET").unwrap_or_else(|_| "3,2,0.5,0.15,0,1,0,0;3,3,0.6,0.15,0,0,0,0;2,3,0.7,0.15,0,0,0,0".into());
    s.split(';').filter(|x| !x.trim().is_empty()).map(|c| {
        let f: Vec<f64> = c.split(',').map(|x| x.trim().parse().expect("số")).collect();
        CauHinhNgon { so_vong: f[0] as usize, rong: f[1], tran_dai: f[2], k_tran: f[3], goc: f[4] != 0.0,
                      chi_duoi: f[5] != 0.0, vanh: f[6], gian_k: f[7],
                      hinh: (f.len() >= 11 && f[8..11] != [0.0; 3]).then(|| [f[8], f[9], f[10]]),
                      phan_ho: f.get(11).is_some_and(|&x| x != 0.0), goc_gon: f.get(12).is_some_and(|&x| x != 0.0),
                      k_dinh: f.get(13).map_or(0, |&x| x as usize), goc_k: f.get(14).copied().unwrap_or(-1.0),
                      goc_hai_phia: f.get(15).copied().unwrap_or(0.0),
                      goc_ke: f.get(16).copied().unwrap_or(0.0), ke: f.get(17).map_or(0, |&x| x as usize),
                      ke_tron: f.get(18).copied().unwrap_or(0.0), ke_nut: f.get(19).map_or(0, |&x| x as usize) }
    }).collect()
}

/// Quét cấu hình (`NGON_QUET`; `NGON_DANG` = golden dáng, mặc định Antonia) để chọn `KHUYEN_DUNG`.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn quet_cau_hinh() {
    let nvp = co_phu(&match std::env::var("NGON_DANG") {
        Ok(ca) => nap_nv(&ca, &ca).unwrap().expect("golden"),
        Err(_) => antonia(),
    });
    let (p0, n0) = (chay(&nvp, CapCong::P), chay(&nvp, CapCong::N));
    println!("tắt: {} · N đạt {}/{}", tom_tat(&p0), so_dat(&n0, false), n0.o.len());
    let chi_tiet = std::env::var("NGON_CHI_TIET").is_ok();
    for ch in ds_quet() {
        let t = Instant::now();
        let kq = do_cau_hinh("cấu hình", &nvp, &n0, &ch, chi_tiet);
        println!("  => P nắm {} giãn2 {} N mất thật {} nền {} ({:.1} s)", kq.0, kq.1, kq.2, kq.3, t.elapsed().as_secs_f32());
    }
}

// ---- Cấu hình phụ MẶC ĐỊNH #14 (DA-5.2: `them_mac_dinh`, 206 xương, nền N v5) — số chính thức của DA-2.10 vòng 3 ----

/// Cổng trên cấu hình mặc định (như `cong_da_99.rs`): LBS, cắt k = 6, `CauHinhCong::default()` (nền v5).
fn chay14(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    xuong_do_da::cong::chay_cong_k(nv, &chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), cap,
                                   &xuong_do_da::cong::CauHinhCong::default())
}

/// In ĐỦ 30 ô nắm tay (cả ô đạt) của `kq`.
fn in_du(ten: &str, kq: &KetQuaCong) {
    println!("{ten}: {}", tom_tat(kq));
    for x in nam(kq) {
        let c = &x.chi_so;
        println!("  {:<24} V {:.3} lật {:>3} xuyên {:>4} giãn2 {:>3} cạnh {:.2} lồi {:>5.2} lõm {:>6.2} {:?}", x.vung,
                 c.v_v0, c.lat, c.xuyen_them, c.gian2, c.canh_max, c.loi_mm, c.lom_mm, x.truot);
    }
}

/// #14: tắt (= y nguyên từng bit) và bật (`KHUYEN_DUNG`, `GOC_GON`, hoặc các cấu hình `NGON_QUET`): đủ 30 ô nắm tay,
/// Σ nắm tay, ô N (nền v5) mất theo hai loại, số xương, `cat_k_w_max`. In `DO nam_tay_o_p_thieu=` của cấu hình đầu;
/// khoá `GOC_GON` (vòng 5): cổng chung không trượt `cat_k_*`, thiếu ≤ 10, không ô P ngoài nắm tay đổi.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn mac_dinh_14() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    assert_eq!(them_vao(&nvp, &CauHinhNgon::default()).unwrap(), nvp, "tắt phải y nguyên");
    let (p0, n0) = (chay14(&nvp, CapCong::P), chay14(&nvp, CapCong::N));
    in_du("#14 tắt", &p0);
    println!("  N đạt {}/{}; chung P {:?} N {:?}", so_dat(&n0, false), n0.o.len(), p0.chung.truot, n0.chung.truot);
    let quet = std::env::var("NGON_QUET").is_ok();
    let ds = if quet { ds_quet() } else { vec![CauHinhNgon::KHUYEN_DUNG, CauHinhNgon::GOC_GON, CauHinhNgon::GOC_KE] };
    for (i, ch) in ds.iter().enumerate() {
        let t = Instant::now();
        let nvn = them_vao(&nvp, ch).unwrap();
        let dt = t.elapsed().as_secs_f64() * 1e3;
        let (p, n) = (chay14(&nvn, CapCong::P), chay14(&nvn, CapCong::N));
        let (that, nen) = phan_loai_n(&n0, &n, &p);
        let w_cat = p.chung.cat_k.as_ref().map(|c| c.w_cat_max);
        println!("#14 bật {ch:?}\n  {} → {} xương, dựng {dt:.0} ms; cat_k_w_max {w_cat:?}; chung P {:?} N {:?}",
                 nvp.khung.so_xuong(), nvn.khung.so_xuong(), p.chung.truot, n.chung.truot);
        in_du("  P", &p);
        println!("  N đạt {}/{}; mất: tệ thật {}, chỉ khác nền {}", so_dat(&n, false), n.o.len(), that.len(), nen.len());
        that.iter().for_each(|s| println!("    tệ thật: {s}"));
        let doi = p0.o.iter().zip(&p.o).filter(|(a, b)| a.tu_the != "nam_tay" && a.truot.is_empty() != b.truot.is_empty());
        let (doi, thieu) = (doi.count(), nam(&p).len() - so_dat(&p, true));
        println!("  ô P ngoài nắm tay đổi: {doi}");
        if i == 0 {
            println!("DO nam_tay_o_p_thieu={thieu}");
        } else if !quet && i == 2 {
            println!("DO nam_tay_o_p_thieu_goc_ke={thieu} lat={} (KHUYEN_DUNG 166)", tong(&p, |c| c.lat));
            assert!(doi == 0, "GOC_KE: ô ngoài đổi {doi}");
        } else if !quet {
            println!("DO nam_tay_o_p_thieu_goc_gon={thieu}");
            assert!(!p.chung.truot.iter().chain(&n.chung.truot).any(|t| t.starts_with("cat_k")), "GOC_GON trượt cắt k");
            assert!(thieu <= 10 && doi == 0, "GOC_GON: thiếu {thieu}, ô ngoài đổi {doi}");
        }
    }
}

/// Chẩn đoán (`NGON_QUET`, mặc định `KHUYEN_DUNG`; #14): mỗi ô nắm tay TRÁI còn lật — tam giác lật gom theo đầu xương
/// chính gần nhất (lúc nghỉ), để biết lật thuộc khớp nào.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn chan_doan_lat_14() {
    use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the};
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let ds = if std::env::var("NGON_QUET").is_ok() { ds_quet() } else { vec![CauHinhNgon::KHUYEN_DUNG] };
    for ch in ds {
        let nv = cat_nhan_vat(&them_vao(&nvp, &ch).unwrap(), 6);
        let gan = chung_cong::lbs(&nv);
        let tt = xuong_do_da::tu_the_chuan::bo_ten(&nv, &["nam_tay"], Default::default()).unwrap().remove(0);
        let (dinh, _, mtd) = gan_tu_the(&nv, gan.as_ref(), &xuong_phu::chuoi::mac_dinh(), &tt).unwrap();
        let kh = &nv.khung;
        let dau: Vec<(usize, Vec3)> = (0..kh.so_xuong()).filter(|&i| kh.xuong[i].lop == LopXuong::Chinh)
            .map(|i| (i, kh.dau(i))).collect();
        println!("{ch:?}");
        let phai = std::env::var("NGON_BEN").is_ok_and(|b| b == "R");
        for vg in tt.vung.iter().filter(|v| (kh.dau(v.xuong).x > 0.0) != phai) {
            let vd = chuan_bi_vung(&nv, vg);
            let m = xuong_do_da::lat::mat_na_lat(&nv, &mtd, &dinh, &vd.tam_nhom);
            let mut dem: std::collections::BTreeMap<String, u32> = Default::default();
            for (t, _) in vd.tam_nhom.iter().zip(&m).filter(|(_, &l)| l) {
                let c = t.iter().map(|&v| nv.dinh[v as usize]).sum::<Vec3>() / 3.0;
                let g = dau.iter().min_by(|a, b| a.1.distance(c).total_cmp(&b.1.distance(c))).unwrap().0;
                *dem.entry(kh.xuong[g].ten.clone()).or_default() += 1;
                if std::env::var("NGON_LAT_CHI_TIET").is_ok_and(|o| o == kh.xuong[vg.xuong].ten) {
                    let da = if std::env::var("NGON_LAT_GOC").is_ok() { nvp.da.as_ref() } else { nv.da.as_ref() }.unwrap();
                    let w: Vec<String> = t.iter().map(|&v| {
                        let (x, w) = da.hang(v as usize);
                        x.iter().zip(w).map(|(b, w)| format!("{}:{w:.2}", kh.xuong[*b as usize].ten)).collect::<Vec<_>>()
                            .join(",")
                    }).collect();
                    println!("    {} {:?}", kh.xuong[g].ten, w);
                }
            }
            if !dem.is_empty() {
                println!("  {:<16} lật {:?}", kh.xuong[vg.xuong].ten, dem);
            }
        }
    }
}
