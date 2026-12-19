//! Phụ trợ chẩn đoán xuyên/giãn sau căn cứng (2026-12-15, CHỈ đo): đường mặc CŨ (trước `can_cung`, giống bản sao lưu
//! `mac_nghi`), chạy 6 tư thế qua ĐÚNG các bước của `chung_that::phien` nhưng GIỮ đỉnh cuối từng mảnh, vùng thân
//! (xương trọng số lớn nhất của đỉnh thân gần nhất), phân vị, cạnh giãn nhất.
#![allow(dead_code)]

use crate::chung_that::bo::ThanThat;
use crate::chung_that::buoc::{buoc_om, buoc_rong, map_song_song, than_cuoi};
use crate::chung_that::cung::{do_cung, CungGoc};
use crate::chung_that::om::{OmChay, OmGoc};
use crate::chung_that::rong::{RongChay, RongGoc};
use crate::chung_that::SoManh;
use xuong_kieu::kieu::Da;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::kiem_dau_vao::loc_manh_hong;
use xuong_vai::kieu::{BoDo, LoaiManh, Manh, ThamSoAn, ThanMac, TruongKc, Vec3};
use xuong_vai::mat_na_an::thu_mat_na_an;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

/// Đường `mac_nghi` CŨ (trước 2026-12-15): phân loại trên hình thô → lọc hỏng (co) → vừa dáng (co, `tu_the` tắt).
pub fn mac_cu(mut bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>) {
    phan_loai_bo(&mut bo, than, kc, &[]);
    let (bo, hong) = loc_manh_hong(&bo, kc, ti_le_cao(than, cao));
    let (moi, _) = vua_dang_do(&bo, than, kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    (moi, hong)
}

/// Một mảnh ở cuối một tư thế: đỉnh cuối, số đo chính thức (cùng hàm với `ba_bo`), xương chính của da mảnh (Om).
pub struct KqManh {
    pub ten: String,
    pub loai: LoaiManh,
    pub dinh: Vec<Vec3>,
    pub so: SoManh,
    pub da_ao: Option<Da>,
}

/// Một giai đoạn ("nghi" = dáng nghỉ sau mặc, hoặc tên tư thế): thân của giai đoạn + các mảnh.
pub struct KqTuThe {
    pub ten: String,
    pub than: Vec<Vec3>,
    pub manh: Vec<KqManh>,
}

/// Chạy bộ ĐÃ MẶC `bo` qua nghỉ + 6 tư thế (giống `phien::chay_nhieu` một bộ; Rong lấy lưới proxy dựng lại).
pub fn chay_bo(t: &ThanThat, than: &ThanMac, bo: &BoDo) -> Vec<KqTuThe> {
    let loai = |l: LoaiManh| bo.manh.iter().filter(move |m| m.loai == l).collect::<Vec<&Manh>>();
    let (om, rong, cung) = (loai(LoaiManh::Om), loai(LoaiManh::Rong), loai(LoaiManh::Cung));
    let an = if om.is_empty() { Vec::new() } else { thu_mat_na_an(than, &om, &ThamSoAn::default()).unwrap_or_default() };
    let og: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, than)).collect();
    let rg: Vec<RongGoc> = map_song_song(&rong, |m| RongGoc::moi(m, than));
    let kcn = KcLuoi::moi(than.dinh, than.tam);
    let cg: Vec<CungGoc> = cung.iter().map(|m| CungGoc::moi(m, than, &kcn)).collect();
    let mut ra = vec![nghi(t, than, &og, &rg, &cg, &an, &kcn)];
    ra.extend(map_song_song(&t.tu_the, |(ten, den)| {
        let mut oc: Vec<OmChay> = og.iter().map(|g| OmChay::moi(g, than)).collect();
        let mut rc: Vec<RongChay> = rg.iter().map(RongChay::moi).collect();
        buoc_om(t, &mut t.tk.clone(), &mut oc, den);
        buoc_rong(t, &mut rc, den);
        let fin = than_cuoi(t, den);
        let nv = &t.nv;
        let tp = ThanMac { dinh: &fin, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
        let kch = KcHop::moi(&fin, &nv.tam, 1e-6);
        let kcl = KcLuoi::moi(&fin, &nv.tam);
        let mut manh = Vec::new();
        for o in &oc {
            manh.push(KqManh { ten: o.g.m.ten.clone(), loai: LoaiManh::Om, dinh: o.dinh.clone(), so: o.do_cuoi(&tp, &kch, &an), da_ao: Some(o.g.da.clone()) });
        }
        for r in &rc {
            manh.push(KqManh { ten: r.g.m.ten.clone(), loai: LoaiManh::Rong, dinh: r.dinh_dep(), so: r.do_cuoi(&kch), da_ao: None });
        }
        for c in &cg {
            let mut d = Vec::new();
            c.ct.dat(&fin, &kcl, &mut d);
            manh.push(KqManh { ten: c.m.ten.clone(), loai: LoaiManh::Cung, dinh: d, so: do_cung(c, &tp, &kcl, &kch, &an, ten), da_ao: None });
        }
        KqTuThe { ten: ten.clone(), than: fin, manh }
    }));
    ra
}

/// Giai đoạn dáng nghỉ: Om = lưới đã vừa, Rong = proxy đã lắng, Cung = đặt cứng lên thân nghỉ; xuyên đo như tư thế.
fn nghi(t: &ThanThat, than: &ThanMac, og: &[OmGoc], rg: &[RongGoc], cg: &[CungGoc], an: &[bool], kcn: &KcLuoi) -> KqTuThe {
    let mut manh = Vec::new();
    let so = |d: &[Vec3], m: &Manh, a: &[bool]| {
        let x = xuong_vai::do_xuyen::thu_do_xuyen_than(d, &m.tam, than, &t.kc, a).ok();
        SoManh { so_dinh: d.len() as u32, dinh_xuyen: x.map_or(0, |x| x.so_dinh_xuyen), xuyen_max_mm: x.map_or(f32::NAN, |x| x.xuyen_max_mm), ..Default::default() }
    };
    for g in og {
        manh.push(KqManh { ten: g.m.ten.clone(), loai: LoaiManh::Om, dinh: g.m.dinh.clone(), so: so(&g.m.dinh, g.m, an), da_ao: Some(g.da.clone()) });
    }
    for g in rg {
        let d = RongChay::moi(g).dinh_dep();
        manh.push(KqManh { ten: g.m.ten.clone(), loai: LoaiManh::Rong, so: so(&d, g.m, &[]), dinh: d, da_ao: None });
    }
    for g in cg {
        let mut d = Vec::new();
        g.ct.dat(than.dinh, kcn, &mut d);
        manh.push(KqManh { ten: g.m.ten.clone(), loai: LoaiManh::Cung, so: so(&d, g.m, an), dinh: d, da_ao: None });
    }
    KqTuThe { ten: "nghi".into(), than: than.dinh.to_vec(), manh }
}

/// Xương trọng số lớn nhất của đỉnh `i` trong `da`.
pub fn xuong_chinh(da: &Da, i: usize) -> Option<u32> {
    let (a, b) = (*da.con_tro.get(i)? as usize, *da.con_tro.get(i + 1)? as usize);
    (a..b).max_by(|&x, &y| da.trong_so[x].total_cmp(&da.trong_so[y])).map(|k| da.xuong[k])
}

/// Vùng thân của điểm `p`: tên xương chính của đỉnh thân gần nhất (`than` = đỉnh thân giai đoạn đó).
pub fn vung(t: &ThanThat, than: &[Vec3], p: Vec3) -> String {
    let i = than.iter().enumerate().min_by(|a, b| a.1.distance_squared(p).total_cmp(&b.1.distance_squared(p))).map_or(0, |x| x.0);
    let da = t.nv.da.as_ref().expect("da");
    xuong_chinh(da, i).map_or(String::from("?"), |b| ten_xuong(t, b))
}

pub fn ten_xuong(t: &ThanThat, b: u32) -> String {
    t.nv.khung.xuong.get(b as usize).map_or(String::from("?"), |x| x.ten.clone())
}

/// (|kc| p50, |kc| p95, kc có dấu min, số đỉnh kc < 0) — mm.
pub fn phan_vi(d: &[Vec3], kc: &dyn TruongKc) -> (f32, f32, f32, usize) {
    let ky: Vec<f32> = d.iter().filter(|p| p.is_finite()).map(|p| kc.kc(*p).0).filter(|x| x.is_finite()).collect();
    if ky.is_empty() {
        return (f32::NAN, f32::NAN, f32::NAN, 0);
    }
    let mut ab: Vec<f32> = ky.iter().map(|x| x.abs()).collect();
    ab.sort_by(|a, b| a.total_cmp(b));
    let q = |f: f32| ab[((ab.len() - 1) as f32 * f) as usize] * 1e3;
    let mn = ky.iter().copied().fold(f32::INFINITY, f32::min) * 1e3;
    (q(0.5), q(0.95), mn, ky.iter().filter(|x| **x < 0.0).count())
}

/// Cạnh giãn thô lớn nhất (l0 ≥ 1 mm): (a, b, l0 m, giãn tỉ lệ).
pub fn canh_gian_max(dinh: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]]) -> Option<(usize, usize, f32, f32)> {
    let mut m: Option<(usize, usize, f32, f32)> = None;
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = goc[a].distance(goc[b]);
            if l0 >= 1e-3 {
                let g = dinh[a].distance(dinh[b]) / l0 - 1.0;
                if m.is_none_or(|x| g > x.3) {
                    m = Some((a, b, l0, g));
                }
            }
        }
    }
    m
}

/// Đếm theo khoá, sắp giảm dần, chuỗi "khoá n; ...", tối đa `k` mục.
pub fn dem_top(ds: impl Iterator<Item = String>, k: usize) -> String {
    let mut m: std::collections::BTreeMap<String, usize> = Default::default();
    ds.for_each(|s| *m.entry(s).or_default() += 1);
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().take(k).map(|(s, n)| format!("{s} {n}")).collect::<Vec<_>>().join("; ")
}

/// Tên mảnh ngắn (trước '|').
pub fn ngan(s: &str) -> &str {
    s.split('|').next().unwrap_or(s)
}
