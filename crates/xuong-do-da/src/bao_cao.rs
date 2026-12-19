//! Báo cáo cổng: bảng chữ (như `do_da.BaoCao.bang`) và JSON tự viết (không serde), đọc lại được.
//! Chuyển từ Python: `do_da.BaoCao.bang`. Số f32 ghi dạng ngắn nhất đọc lại đúng từng bit; NaN/∞ và `None` → null
//! (đọc lại: chỉ số → NaN, ngưỡng → None).

mod json_doc;

use crate::kieu::{CapCong, ChiSo, KetQuaCatK, KetQuaChung, KetQuaCong, KetQuaTuThe, Nguong, NguongChung};
use json_doc::{chuoi_json as cj, doc, Gt};

fn so(x: f32) -> String {
    if x.is_finite() { format!("{x:?}") } else { "null".into() }
}
fn tuy<T: ToString>(x: Option<T>) -> String {
    x.map(|v| v.to_string()).unwrap_or_else(|| "null".into())
}
fn tuy_f(x: Option<f32>) -> String {
    x.map(so).unwrap_or_else(|| "null".into())
}
fn ds(v: &[String]) -> String {
    format!("[{}]", v.iter().map(|s| cj(s)).collect::<Vec<_>>().join(","))
}
fn cap_chu(c: CapCong) -> &'static str {
    if c == CapCong::P { "P" } else { "N" }
}

fn json_chi_so(c: &ChiSo) -> String {
    format!(
        "{{\"v_v0\":{},\"r_r0\":{},\"lat\":{},\"xuyen_them\":{},\"nep_moi\":{},\"gian2\":{},\"bep05\":{},\"canh_max\":{},\"canh_min\":{},\"loi_mm\":{},\"lom_mm\":{}}}",
        so(c.v_v0), so(c.r_r0), c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, so(c.canh_max), so(c.canh_min), so(c.loi_mm), so(c.lom_mm)
    )
}

fn json_nguong(n: &Nguong) -> String {
    format!(
        "{{\"v_min\":{},\"v_max\":{},\"r_min\":{},\"lat_max\":{},\"xuyen_max\":{},\"nep_max\":{},\"gian2_max\":{},\"bep05_max\":{},\"canh_max_max\":{},\"canh_min_min\":{},\"loi_max_mm\":{},\"lom_min_mm\":{}}}",
        tuy_f(n.v_min), tuy_f(n.v_max), tuy_f(n.r_min), tuy(n.lat_max), tuy(n.xuyen_max), tuy(n.nep_max), tuy(n.gian2_max),
        tuy(n.bep05_max), tuy_f(n.canh_max_max), tuy_f(n.canh_min_min), tuy_f(n.loi_max_mm), tuy_f(n.lom_min_mm)
    )
}

fn json_chung(c: &KetQuaChung) -> String {
    let n = &c.nguong;
    let ng = format!(
        "{{\"lech_trai_phai_mm\":{},\"the_tich_than\":{},\"cat_k\":{},\"cat_k_w_max\":{},\"cat_k_lech_mm\":{}}}",
        tuy_f(n.lech_trai_phai_mm), tuy_f(n.the_tich_than), tuy(n.cat_k), tuy_f(n.cat_k_w_max), tuy_f(n.cat_k_lech_mm)
    );
    let ck = c.cat_k.as_ref().map(|k| format!("{{\"k\":{},\"w_cat_max\":{},\"lech_mm\":{}}}", k.k, so(k.w_cat_max), so(k.lech_mm)));
    format!(
        "{{\"lech_trai_phai_mm\":{},\"the_tich_than\":{},\"cat_k\":{},\"nguong\":{ng},\"truot\":{}}}",
        so(c.lech_trai_phai_mm), so(c.the_tich_than), ck.unwrap_or_else(|| "null".into()), ds(&c.truot)
    )
}

/// JSON của kết quả cổng (mỗi ô một dòng).
pub fn json(kq: &KetQuaCong) -> String {
    let o: Vec<String> = kq.o.iter().map(|o| {
        format!(
            "  {{\"tu_the\":{},\"vung\":{},\"chi_so\":{},\"nguong\":{},\"truot\":{}}}",
            cj(&o.tu_the), cj(&o.vung), json_chi_so(&o.chi_so), json_nguong(&o.nguong), ds(&o.truot)
        )
    }).collect();
    format!(
        "{{\"cap\":\"{}\",\"dat\":{},\"lech_trai_phai_mm\":{},\"the_tich_than\":{},\"chung\":{},\"o\":[\n{}\n]}}\n",
        cap_chu(kq.cap), kq.dat, so(kq.lech_trai_phai_mm), so(kq.the_tich_than), json_chung(&kq.chung), o.join(",\n")
    )
}

/// Bảng chữ: mỗi dòng một ô (tư thế, vùng, các chỉ số, ĐẠT/TRƯỢT) + dòng toàn cục + kết luận.
pub fn bang_chu(kq: &KetQuaCong) -> String {
    let mut s = format!(
        "Cổng {} — {} ô\n{:<16} {:<16} {:>6} {:>6} {:>4} {:>5} {:>4} {:>5} {:>5} {:>5} {:>5} {:>6} {:>6}  kết\n",
        cap_chu(kq.cap), kq.o.len(), "tư thế", "vùng", "V/V0", "r/r0", "lật", "xuyên", "nếp", "giãn2", "bẹp", "c.max", "c.min", "lồi", "lõm"
    );
    for o in &kq.o {
        let c = &o.chi_so;
        let ket = if o.truot.is_empty() { "ĐẠT".to_string() } else { format!("TRƯỢT {}", o.truot.join(",")) };
        s += &format!(
            "{:<16} {:<16} {:>6.3} {:>6.3} {:>4} {:>5} {:>4} {:>5} {:>5} {:>5.2} {:>5.2} {:>6.1} {:>6.1}  {ket}\n",
            o.tu_the, o.vung, c.v_v0, c.r_r0, c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max, c.canh_min, c.loi_mm, c.lom_mm
        );
    }
    let c = &kq.chung;
    s += &format!("toàn cục: lệch T/P {:.4} mm · |V/V0−1| thân {:.4}", c.lech_trai_phai_mm, c.the_tich_than);
    if let Some(k) = &c.cat_k {
        s += &format!(" · cắt k={} w cắt {:.3}, lệch {:.2} mm", k.k, k.w_cat_max, k.lech_mm);
    }
    let tr = if c.truot.is_empty() { String::new() } else { format!(" — TRƯỢT {}", c.truot.join(",")) };
    s + &format!("{tr}\nKết luận: {} {}\n", if kq.dat { "ĐẠT" } else { "TRƯỢT" }, cap_chu(kq.cap))
}

fn f(g: &Gt, k: &str) -> Option<f32> {
    g.lay(k)?.so().map(|x| x as f32)
}
fn u(g: &Gt, k: &str) -> Option<u32> {
    let x = g.lay(k)?.so()?;
    (x >= 0.0 && x.fract() == 0.0 && x <= u32::MAX as f64).then_some(x as u32)
}
/// Ô tuỳ chọn: null → Some(None); sai kiểu → None.
fn of(g: &Gt, k: &str) -> Option<Option<f32>> {
    match g.lay(k)? { Gt::Null => Some(None), x => x.so().map(|v| Some(v as f32)) }
}
fn ou(g: &Gt, k: &str) -> Option<Option<u32>> {
    match g.lay(k)? { Gt::Null => Some(None), _ => u(g, k).map(Some) }
}
fn chuoi_ds(g: &Gt) -> Option<Vec<String>> {
    g.mang()?.iter().map(|x| x.chuoi().map(String::from)).collect()
}

fn doc_chi_so(g: &Gt) -> Option<ChiSo> {
    Some(ChiSo {
        v_v0: f(g, "v_v0")?, r_r0: f(g, "r_r0")?, lat: u(g, "lat")?, xuyen_them: u(g, "xuyen_them")?, nep_moi: u(g, "nep_moi")?,
        gian2: u(g, "gian2")?, bep05: u(g, "bep05")?, canh_max: f(g, "canh_max")?, canh_min: f(g, "canh_min")?,
        loi_mm: f(g, "loi_mm")?, lom_mm: f(g, "lom_mm")?,
    })
}

fn doc_nguong(g: &Gt) -> Option<Nguong> {
    Some(Nguong {
        v_min: of(g, "v_min")?, v_max: of(g, "v_max")?, r_min: of(g, "r_min")?, lat_max: ou(g, "lat_max")?,
        xuyen_max: ou(g, "xuyen_max")?, nep_max: ou(g, "nep_max")?, gian2_max: ou(g, "gian2_max")?,
        bep05_max: ou(g, "bep05_max")?, canh_max_max: of(g, "canh_max_max")?, canh_min_min: of(g, "canh_min_min")?,
        loi_max_mm: of(g, "loi_max_mm")?, lom_min_mm: of(g, "lom_min_mm")?,
    })
}

fn doc_chung(g: &Gt) -> Option<KetQuaChung> {
    let n = g.lay("nguong")?;
    let nguong = NguongChung {
        lech_trai_phai_mm: of(n, "lech_trai_phai_mm")?, the_tich_than: of(n, "the_tich_than")?,
        cat_k: ou(n, "cat_k")?.map(|k| k as usize), cat_k_w_max: of(n, "cat_k_w_max")?, cat_k_lech_mm: of(n, "cat_k_lech_mm")?,
    };
    let cat_k = match g.lay("cat_k")? {
        Gt::Null => None,
        c => Some(KetQuaCatK { k: u(c, "k")? as usize, w_cat_max: f(c, "w_cat_max")?, lech_mm: f(c, "lech_mm")? }),
    };
    let (lech_trai_phai_mm, the_tich_than) = (f(g, "lech_trai_phai_mm")?, f(g, "the_tich_than")?);
    Some(KetQuaChung { lech_trai_phai_mm, the_tich_than, cat_k, nguong, truot: chuoi_ds(g.lay("truot")?)? })
}

/// Đọc lại JSON do `json` ghi; None nếu sai dạng.
pub fn doc_json(s: &str) -> Option<KetQuaCong> {
    let g = doc(s)?;
    let cap = match g.lay("cap")?.chuoi()? { "N" => CapCong::N, "P" => CapCong::P, _ => return None };
    let o = g.lay("o")?.mang()?.iter().map(|x| {
        Some(KetQuaTuThe {
            tu_the: x.lay("tu_the")?.chuoi()?.into(),
            vung: x.lay("vung")?.chuoi()?.into(),
            chi_so: doc_chi_so(x.lay("chi_so")?)?,
            nguong: doc_nguong(x.lay("nguong")?)?,
            truot: chuoi_ds(x.lay("truot")?)?,
        })
    }).collect::<Option<Vec<_>>>()?;
    let dat = match g.lay("dat")? { Gt::Bool(b) => *b, _ => return None };
    let (lech_trai_phai_mm, the_tich_than) = (f(&g, "lech_trai_phai_mm")?, f(&g, "the_tich_than")?);
    Some(KetQuaCong { cap, o, lech_trai_phai_mm, the_tich_than, dat, chung: doc_chung(g.lay("chung")?)? })
}
