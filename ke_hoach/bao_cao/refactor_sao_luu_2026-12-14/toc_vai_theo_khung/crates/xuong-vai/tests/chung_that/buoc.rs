//! Mô phỏng MỘT tư thế cho nhiều mảnh (của một hay nhiều bộ) trên CÙNG thân A (tối ưu 2026-12-12): mỗi khung LBS
//! thân + phần chỉ phụ thuộc thân (`ThanKhung` cho mảnh ôm, `KcLuoi` cho mảnh rộng) tính MỘT lần, rồi các mảnh chạy
//! song song (`std::thread::scope`, mỗi mảnh một luồng). Mảnh độc lập nhau → trùng bit với chạy tuần tự từng mảnh.

use super::bo::{ThanThat, OM_CHUYEN, OM_LANG, RONG_CHUYEN, RONG_LANG};
use super::om::{OmChay, OmGoc};
use super::rong::{RongChay, RongGoc};
use super::tu_the::{khung_chuyen, than_va_ma_tran};
use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_kieu::kieu::TuThe;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::kieu::{ThanMac, Vec3, KHOANG_HO};
use xuong_vai::than_khung::ThanKhung;

/// Chuỗi lý do của một panic.
pub fn loi_panic(e: Box<dyn Any + Send>) -> String {
    e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
}

/// `f` cho từng phần tử, mỗi phần tử một luồng; panic của phần tử k → `Some(lý do)` ở vị trí k.
pub fn song_song<T: Send>(ds: &mut [T], f: impl Fn(&mut T) + Sync) -> Vec<Option<String>> {
    if ds.len() <= 1 {
        return ds.iter_mut().map(|x| catch_unwind(AssertUnwindSafe(|| f(x))).err().map(loi_panic)).collect();
    }
    let f = &f;
    std::thread::scope(|s| {
        let tay: Vec<_> = ds.iter_mut().map(|x| s.spawn(move || catch_unwind(AssertUnwindSafe(|| f(x))).err().map(loi_panic))).collect();
        tay.into_iter().map(|h| h.join().unwrap_or_else(|e| Some(loi_panic(e)))).collect()
    })
}

/// Map song song (mỗi phần tử một luồng), giữ thứ tự.
pub fn map_song_song<T: Sync, R: Send>(ds: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let f = &f;
    std::thread::scope(|s| {
        let tay: Vec<_> = ds.iter().map(|x| s.spawn(move || f(x))).collect();
        tay.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// Mảnh ôm qua `OM_CHUYEN + OM_LANG` khung từ nghỉ tới `den`; `tk` = thân khung (bản sao `ThanThat::tk`).
pub fn buoc_om(t: &ThanThat, tk: &mut ThanKhung, oc: &mut [OmChay], den: &TuThe) {
    buoc_om_n(t, tk, oc, den, OM_CHUYEN, OM_LANG);
}

/// Như `buoc_om` với số khung chuyển / lắng tuỳ chọn.
pub fn buoc_om_n(t: &ThanThat, tk: &mut ThanKhung, oc: &mut [OmChay], den: &TuThe, chuyen: usize, lang: usize) {
    if oc.is_empty() {
        return;
    }
    let nv = &t.nv;
    let (mut tm, mut mt) = (Vec::new(), Vec::new());
    for f in 1..=chuyen + lang {
        than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(chuyen), chuyen), &mut tm, &mut mt);
        tk.chuan_bi(&tm, &nv.tam, KHOANG_HO);
        let tk = &*tk;
        let loi = song_song(oc, |o| o.khung_voi(&mt, tk, &tm, &nv.tam));
        oc.iter_mut().zip(loi).filter_map(|(o, l)| l.map(|l| (o, l))).for_each(|(o, l)| o.dat_loi(format!("panic: {l}")));
    }
}

/// Mảnh rộng qua `RONG_CHUYEN + RONG_LANG` khung XPBD từ nghỉ tới `den` (`KcLuoi` thân dựng một lần mỗi khung).
pub fn buoc_rong(t: &ThanThat, rc: &mut [RongChay], den: &TuThe) {
    if rc.is_empty() {
        return;
    }
    let nv = &t.nv;
    let (mut tm, mut mt) = (Vec::new(), Vec::new());
    for f in 1..=RONG_CHUYEN + RONG_LANG {
        than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
        let kc = KcLuoi::moi(&tm, &nv.tam);
        let loi = song_song(rc, |r| r.khung(&tm, &nv.tam, &kc));
        rc.iter_mut().zip(loi).filter_map(|(r, l)| l.map(|l| (r, l))).for_each(|(r, l)| r.dat_loi(format!("panic: {l}")));
    }
}

/// Mô phỏng MỘT tư thế `den` từ nghỉ: mảnh ôm (đẩy áo) rồi mảnh rộng (XPBD). Trả trạng thái cuối để đo.
pub fn chay_tu_the<'a>(t: &ThanThat, than: &ThanMac, oms: &'a [OmGoc<'a>], rongs: &'a [RongGoc<'a>], den: &TuThe)
    -> (Vec<OmChay<'a>>, Vec<RongChay<'a>>) {
    let mut oc: Vec<OmChay> = oms.iter().map(|g| OmChay::moi(g, than)).collect();
    let mut rc: Vec<RongChay> = rongs.iter().map(RongChay::moi).collect();
    buoc_om(t, &mut t.tk.clone(), &mut oc, den);
    buoc_rong(t, &mut rc, den);
    (oc, rc)
}

/// Thân LBS ở tư thế `den` (khung cuối).
pub fn than_cuoi(t: &ThanThat, den: &TuThe) -> Vec<Vec3> {
    let (mut fin, mut mt) = (Vec::new(), Vec::new());
    than_va_ma_tran(&t.nv, den, &mut fin, &mut mt);
    fin
}
