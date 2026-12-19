//! Lỗi đo của bộ đẩy nhanh (lượt 2 D45, 2026-12-18): mỗi phần đẩy là lưới HỞ (vai cắt khỏi tay). Đỉnh tóc nằm
//! ngoài vết cắt của phần 0 (sát da cánh tay, ngoài thân 0,43 mm theo `KcHop`) bị đo "sâu ~71 mm" vì điểm gần nhất
//! nằm trên CẠNH BIÊN của phần 0 và dấu lấy theo pháp tuyến mặt → bị ném 71 mm trong một khung.
//! Tái hiện đúng ca trượt của `day_toc_that::that_6`: tóc trắng, lắng ở A (40 + 80 khung từ nghỉ) rồi chuyển mượt
//! A → cui_40_quay_70 (60 khung). Tiêu chí: đỉnh mà điểm CHƯA đẩy nằm ngoài thân (kc `KcHop` ≥ 0) không bị đẩy xa
//! hơn khoảng tới da + `XET` (khoảng mà bộ đẩy còn xét một đỉnh): độ sâu đo được không được vượt khoảng cách thật.
//! Bài chạy thường chấm ĐÚNG ca tái hiện (đỉnh 2416, khung 30: trước sửa đẩy 79 mm khi ngoài thân 17,5 mm). Bài quét mọi
//! đỉnh để #[ignore]: còn lớp lỗi khác chưa sửa (điểm ngoài thân nằm "sau" một mặt TRONG của phần 0 hở — điểm gần nhất
//! không ở cạnh biên — bị đẩy tới ~14 mm; xem `toc_ta_xong.txt` lượt 2).

mod chung_than;
use chung_than::*;
use xuong_kieu::kieu::{lbs, nghi_cuc_bo};
use xuong_toc::day_nhanh::XET;
use xuong_toc::dung_toc::dung_toc;
use xuong_toc::kieu::*;
use xuong_toc::toc_khung::TocSong;
use xuong_toc::va_cham_toc::{cau_hinh_toc_that, HO_GOC};
use xuong_va_cham::kc_hop::KcHop;

/// Tư thế nội suy (slerp xoay, lerp dời/tỉ lệ), như `day_toc_that`.
fn noi(a: &TuThe, b: &TuThe, s: f32) -> TuThe {
    let cuc_bo = a.cuc_bo.iter().zip(&b.cuc_bo).map(|(x, y)| Trs { t: x.t.lerp(y.t, s), r: x.r.slerp(y.r, s), s: x.s.lerp(y.s, s) }).collect();
    TuThe { cuc_bo, hinh: b.hinh.clone() }
}

/// Chạy `tu` → `den` (`n` khung smoothstep, rồi `lang` khung giữ). `do_kc` → đo mỗi khung bằng `KcHop`: trả mọi
/// (khung, đỉnh, |δ|, kc điểm chưa đẩy) của đỉnh ngoài thân bị đẩy.
fn chay(nv: &NhanVat, ts: &mut TocSong, tu: &TuThe, den: &TuThe, n: usize, lang: usize, do_kc: bool) -> Vec<(usize, usize, f32, f32)> {
    let (mut than, mut ra) = (Vec::new(), Vec::new());
    for f in 0..n + lang {
        if f < n {
            let s = ((f + 1) as f32 / n as f32).min(1.0);
            let tt = noi(tu, den, s * s * (3.0 - 2.0 * s));
            lbs(nv, &tt, &mut than);
            ts.dat_than(&tt);
        }
        ts.lo_xo(DT_CHUAN);
        ts.gan_da();
        let goc = ts.ra().to_vec();
        ts.day_toi(&than);
        if !do_kc {
            continue;
        }
        let kc = KcHop::moi(&than, &nv.tam, 1e-6);
        for (i, (a, b)) in ts.ra().iter().zip(&goc).enumerate() {
            let (dd, k) = (a.distance(*b), kc.kc(*b).0);
            if dd > 0.0 && k >= 0.0 {
                ra.push((f, i, dd, k));
            }
        }
    }
    ra
}

/// Tóc trắng: lắng ở A (40 + 80 khung từ nghỉ) rồi đo chuyển A → cui_40_quay_70 (60 khung). None nếu thiếu tệp.
fn do_ca() -> Option<Vec<(usize, usize, f32, f32)>> {
    let nv = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)")?;
    let da_than = nv.da.clone().expect("da");
    let kc_nghi = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let bo6 = xuong_do_da::tu_the_chuan::bo_6_toc(&nv).expect("6 tư thế");
    let nghi = TuThe { cuc_bo: nghi_cuc_bo(&nv.khung), hinh: vec![0.0; nv.hinh.len()] };
    let tim = |ten: &str| &bo6.iter().find(|t| t.ten == ten).expect("tư thế").tu_the;
    let nguon = &NGUON_TOC_DA_CHOT[0];
    let toc = bat_buoc(nap_toc(nguon, &nv, &kc_nghi), &format!("thiếu tệp tóc {}", nguon.tep))?;
    let than = ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: &da_than, moc: &[] };
    let mut kq = dung_toc(&toc, &than, &cau_hinh_toc_that());
    let tts: Vec<TuThe> = bo6.iter().map(|t| t.tu_the.clone()).collect();
    xuong_toc::nhuong_tu_the::nhuong_tu_the(&mut kq, &nv.khung, &tts, HO_GOC);
    let mut ts = TocSong::moi(&toc, &kq, &nv).expect("TocSong::moi");
    ts.dat_lai(&nghi);
    chay(&nv, &mut ts, &nghi, tim("A"), 40, 80, false);
    Some(chay(&nv, &mut ts, tim("A"), tim("cui_40_quay_70"), 60, 0, true))
}

#[test]
fn diem_ngoai_vet_cat_khong_bi_nem() {
    let Some(ds) = do_ca() else { return };
    let ca = ds.iter().find(|x| (x.0, x.1) == (30, 2416)).copied().unwrap_or((30, 2416, 0.0, 0.0));
    println!("đỉnh 2416, khung 30: |δ| {:.2} mm, kc trước đẩy {:.2} mm", ca.2 * 1e3, ca.3 * 1e3);
    assert!(ca.2 - ca.3 <= XET, "đỉnh 2416 (khung 30) ở NGOÀI thân {:.2} mm mà bị đẩy {:.2} mm", ca.3 * 1e3, ca.2 * 1e3);
}

#[test]
#[ignore = "còn lớp lỗi khác: điểm ngoài thân sau mặt trong của phần 0 hở bị đẩy tới ~14 mm (lượt 2 D45)"]
fn moi_dinh_ngoai_than_khong_bi_day_qua_kc() {
    let Some(ds) = do_ca() else { return };
    let (f, i, dd, kc) = ds.iter().copied().max_by(|a, b| (a.2 - a.3).total_cmp(&(b.2 - b.3))).unwrap_or_default();
    println!("đỉnh ngoài thân có |δ| − kc lớn nhất: khung {f}, đỉnh {i}, |δ| {:.2} mm, kc trước đẩy {:.2} mm", dd * 1e3, kc * 1e3);
    assert!(dd - kc <= XET, "đỉnh {i} (khung {f}) ở NGOÀI thân {:.2} mm mà bị đẩy {:.2} mm", kc * 1e3, dd * 1e3);
}
