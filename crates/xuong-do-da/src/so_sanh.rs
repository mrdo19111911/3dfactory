//! DA-1.8: so sánh các cách gắn da (LBS / DQS / CoR, có/không xương phụ) bằng CÙNG bộ đo của cổng.
//!
//! Mỗi "cách" = (tên, nhân vật đã/không thêm xương phụ, hàm dựng bộ gắn da, danh sách xương phụ). `so_sanh_cach`
//! chạy `cong::chay_cong_k` ở cấp N và P (cùng k, cùng ngưỡng, cùng thước như nền) rồi đo thời gian gắn da một
//! khung trên 17 tư thế chuẩn. Không đổi gì của cổng: chỉ gọi hàm công khai. Bảng chữ: `so_sanh::bang`.
//! `do_bo` / `ms_khung` nhận bộ tư thế bất kỳ (chạy được trên dữ liệu giả không đủ khung VRM).

pub mod bang;

use crate::cong::{cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use crate::kieu::{CapCong, ChiSo, KetQuaCong};
use crate::tu_the_chuan::{bo_17, TuTheChuan};
use std::time::Instant;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

/// Hàm dựng bộ gắn da đã `chuan_bi` trên đúng nhân vật được truyền.
pub type TaoGan<'a> = &'a dyn Fn(&NhanVat) -> Box<dyn GanDa>;

/// Kết quả một cách gắn da.
#[derive(Clone, Debug, Default)]
pub struct DongSoSanh {
    pub ten: String,
    pub so_xuong: usize,
    pub n: KetQuaCong,
    pub p: KetQuaCong,
    /// Thời gian gắn da trung bình một khung (ms, chỉ `GanDa::gan`, trên 17 tư thế).
    pub ms_khung: f64,
    /// Thời gian `chuan_bi` (ms; CoR = tính tâm xoay).
    pub ms_chuan_bi: f64,
}

/// Số tóm tắt của một `KetQuaCong` (cộng/lấy cực trị trên mọi ô).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TomTat {
    pub so_o: usize,
    pub o_dat: usize,
    pub lat: u32,
    pub xuyen: u32,
    pub nep: u32,
    pub gian2: u32,
    pub bep05: u32,
    /// V/V0 xa 1 nhất (giữ dấu), bán kính nhỏ nhất, lồi lớn nhất (mm), lõm sâu nhất (mm), cạnh giãn lớn nhất.
    pub v_xau: f32,
    pub r_min: f32,
    pub loi_max: f32,
    pub lom_min: f32,
    pub canh_max: f32,
}

/// Gộp các ô `o` (vd mọi ô, hoặc các ô của một tư thế).
pub fn tom_tat<'a>(o: impl IntoIterator<Item = (&'a ChiSo, bool)>) -> TomTat {
    let mut t = TomTat { v_xau: 1.0, r_min: f32::INFINITY, loi_max: f32::NEG_INFINITY, lom_min: f32::INFINITY, ..Default::default() };
    for (c, dat) in o {
        t.so_o += 1;
        t.o_dat += dat as usize;
        (t.lat, t.xuyen, t.nep) = (t.lat + c.lat, t.xuyen + c.xuyen_them, t.nep + c.nep_moi);
        (t.gian2, t.bep05) = (t.gian2 + c.gian2, t.bep05 + c.bep05);
        if (c.v_v0 - 1.0).abs() > (t.v_xau - 1.0).abs() {
            t.v_xau = c.v_v0;
        }
        t.r_min = t.r_min.min(c.r_r0);
        t.loi_max = t.loi_max.max(c.loi_mm);
        t.lom_min = t.lom_min.min(c.lom_mm);
        t.canh_max = t.canh_max.max(c.canh_max);
    }
    t
}

/// Tóm tắt toàn bộ ô của một kết quả cổng; `tu_the` = Some(tên) → chỉ các ô của tư thế đó.
pub fn tom_tat_cong(kq: &KetQuaCong, tu_the: Option<&str>) -> TomTat {
    tom_tat(kq.o.iter().filter(|o| tu_the.is_none_or(|t| o.tu_the == t)).map(|o| (&o.chi_so, o.truot.is_empty())))
}

/// Chạy cổng N và P cho một cách gắn da + đo thời gian một khung (lặp `lap` lần mỗi tư thế, ≥ 1).
/// `nv` đã có xương phụ khi `phu` không rỗng (hợp đồng `chay_cong`).
pub fn so_sanh_cach(ten: &str, nv: &NhanVat, tao: TaoGan, phu: &[Box<dyn XuongPhu>], ch: &CauHinhCong, lap: usize) -> DongSoSanh {
    let n = chay_cong_k(nv, tao, phu, CapCong::N, ch);
    let p = chay_cong_k(nv, tao, phu, CapCong::P, ch);
    let nvk = cat_nhan_vat(nv, ch.k);
    let t0 = Instant::now();
    let gan = tao(&nvk);
    let ms_chuan_bi = t0.elapsed().as_secs_f64() * 1e3;
    let ms_khung = bo_17(&nvk).map(|bo| ms_khung(&nvk, gan.as_ref(), phu, &bo, lap)).unwrap_or(f64::NAN);
    DongSoSanh { ten: ten.into(), so_xuong: nv.khung.so_xuong(), n, p, ms_khung, ms_chuan_bi }
}

/// Thời gian trung bình (ms) một lần `gan.gan` trên các tư thế `bo` (ma trận da dựng sẵn, kể cả xương phụ);
/// tư thế lỗi bị bỏ; không tư thế nào → NaN.
pub fn ms_khung(nv: &NhanVat, gan: &dyn GanDa, phu: &[Box<dyn XuongPhu>], bo: &[TuTheChuan], lap: usize) -> f64 {
    let m: Vec<Vec<Mat4>> = bo.iter().filter_map(|t| gan_tu_the(nv, gan, phu, t).ok().map(|x| x.2)).collect();
    if m.is_empty() {
        return f64::NAN;
    }
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    gan.gan(&m[0], &nv.dinh, &mut ra); // làm nóng bộ đệm
    let lap = lap.max(1);
    let t0 = Instant::now();
    for _ in 0..lap {
        for mt in &m {
            gan.gan(mt, &nv.dinh, &mut ra);
            std::hint::black_box(&ra);
        }
    }
    t0.elapsed().as_secs_f64() * 1e3 / (lap * m.len()) as f64
}

/// Đo mọi ô (thước cổng) của bộ tư thế `bo` với bộ gắn `gan`: (tư thế, tên xương vùng, chỉ số). Tư thế lỗi bị bỏ.
pub fn do_bo(nv: &NhanVat, gan: &dyn GanDa, phu: &[Box<dyn XuongPhu>], bo: &[TuTheChuan]) -> Vec<(String, String, ChiSo)> {
    let mut ra = Vec::new();
    for t in bo {
        let Ok((dinh, tg, m)) = gan_tu_the(nv, gan, phu, t) else { continue };
        for v in &t.vung {
            let cs = do_mot_o(nv, &chuan_bi_vung(nv, v), &m, &tg, &dinh);
            ra.push((t.ten.clone(), nv.khung.xuong[v.xuong].ten.clone(), cs));
        }
    }
    ra
}
