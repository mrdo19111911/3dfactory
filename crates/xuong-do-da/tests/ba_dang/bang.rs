//! DA-5.1: gom kết quả cổng (67 ô tư thế × vùng) thành bảng 17 tư thế × 10 chỉ số cho một dáng; kiểm số hữu hạn và
//! trong khoảng hợp lý; in Markdown; so ô đạt với dáng mặc định.

use super::chung_cong::vrm_cua_ten;
use xuong_do_da::cong::ban_kinh_vung::{cao, ti_le_co};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::nguong_o;
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::TEN_17;
use xuong_kieu::kieu::*;

/// 10 chỉ số (cột) và tên trượt của `nguong::kiem` thuộc từng cột.
pub const COT: [&str; 10] = ["V/V0", "r/r0", "lat", "xuyen", "nep", "gian2", "bep05", "canh", "loi mm", "lom mm"];
const TRUOT: [&[&str]; 10] =
    [&["v_min", "v_max"], &["r_min"], &["lat"], &["xuyen"], &["nep"], &["gian2"], &["bep05"], &["canh_max", "canh_min"], &["loi"], &["lom"]];

/// Một ô bảng: giá trị tệ nhất trên các vùng của tư thế (NaN bỏ qua), đạt N / P ở mọi vùng, số vùng NaN.
#[derive(Clone, Copy, Debug, Default)]
pub struct OBang {
    pub gia_tri: f64,
    pub dat_n: bool,
    pub dat_p: bool,
    pub nan: u32,
}

/// Bảng một dáng: 17 hàng (thứ tự `TEN_17`) × 10 cột + toàn cục.
#[derive(Clone, Debug)]
pub struct BangDang {
    pub ten: String,
    pub cao_m: f32,
    pub s: f32,
    pub so_o: usize,
    pub hang: Vec<[OBang; 10]>,
    pub chung_n: Vec<String>,
    pub lech_tp_mm: f32,
    pub the_tich_than: f32,
    /// Cắt k: (w bỏ khỏi hàng lớn nhất, lệch mm so với da không cắt).
    pub cat_k: Option<(f32, f32)>,
}

impl BangDang {
    /// (ô đạt N, ô đạt P, tổng ô NaN) trên 17 × 10.
    pub fn dem(&self) -> (usize, usize, u32) {
        let o = || self.hang.iter().flatten();
        (o().filter(|x| x.dat_n).count(), o().filter(|x| x.dat_p).count(), o().map(|x| x.nan).sum())
    }
}

/// 10 giá trị của một ô cổng, theo thứ tự `COT` (cạnh = tỉ lệ cạnh dài nhất).
pub fn gia_tri(c: &ChiSo) -> [f64; 10] {
    let n = [c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05].map(f64::from);
    [c.v_v0 as f64, c.r_r0 as f64, n[0], n[1], n[2], n[3], n[4], c.canh_max as f64, c.loi_mm as f64, c.lom_mm as f64]
}

/// `a` tệ hơn `b` ở cột `j`? (V: xa 1 hơn; r, lõm: nhỏ hơn; còn lại: lớn hơn.)
fn te_hon(j: usize, a: f64, b: f64) -> bool {
    match j {
        0 => (a - 1.0).abs() > (b - 1.0).abs(),
        1 | 9 => a < b,
        _ => a > b,
    }
}

/// Gom kết quả cổng N `kq` của `nv` (đã có xương phụ) thành bảng; ngưỡng P tính lại cùng tỉ lệ cỡ `s`.
pub fn dung_bang(ten: &str, nv: &NhanVat, kq: &KetQuaCong) -> BangDang {
    let s = ti_le_co(&nv.dinh);
    let mut hang = vec![[OBang { gia_tri: f64::NAN, dat_n: true, dat_p: true, nan: 0 }; 10]; TEN_17.len()];
    for o in &kq.o {
        let i = TEN_17.iter().position(|t| *t == o.tu_the).unwrap_or_else(|| panic!("tư thế lạ {}", o.tu_the));
        let tp = kiem(&o.chi_so, &nhan_mm(&nguong_o(&o.tu_the, &vrm_cua_ten(&nv.khung, &o.vung), CapCong::P), s));
        for (j, x) in gia_tri(&o.chi_so).into_iter().enumerate() {
            let c = &mut hang[i][j];
            c.dat_n &= !o.truot.iter().any(|t| TRUOT[j].contains(&t.as_str()));
            c.dat_p &= !tp.iter().any(|t| TRUOT[j].contains(&t.as_str()));
            if x.is_nan() {
                c.nan += 1;
            } else if c.gia_tri.is_nan() || te_hon(j, x, c.gia_tri) {
                c.gia_tri = x;
            }
        }
    }
    BangDang {
        ten: ten.into(),
        cao_m: cao(&nv.dinh),
        s,
        so_o: kq.o.len(),
        hang,
        chung_n: kq.chung.truot.clone(),
        lech_tp_mm: kq.chung.lech_trai_phai_mm,
        the_tich_than: kq.chung.the_tich_than,
        cat_k: kq.chung.cat_k.as_ref().map(|k| (k.w_cat_max, k.lech_mm)),
    }
}

/// Lỗi số của một ô cổng: vô cực ở mọi chỉ số; NaN ở V/r/cạnh; NaN lồi/lõm khi `nan_ok` không cho; ngoài khoảng
/// hợp lý (V 0,2–5; r 0–5; cạnh max 0,5–50, min 0–2; đếm ≤ số tam giác; |lồi|, |lõm| ≤ 300 mm — dấu không cố định:
/// cả vùng có thể cùng lùi vào, vd `van_than_45` lồi −0,56 mm).
pub fn loi_o(o: &KetQuaTuThe, so_tam: usize, nan_ok: (bool, bool)) -> Vec<String> {
    let c = &o.chi_so;
    let mut l = Vec::new();
    let mut xet = |ten: &str, x: f32, lo: f32, hi: f32, nan_duoc: bool| {
        if x.is_infinite() || (x.is_nan() && !nan_duoc) || (!x.is_nan() && !(lo..=hi).contains(&x)) {
            l.push(format!("{} {}: {ten} = {x}", o.tu_the, o.vung));
        }
    };
    xet("v_v0", c.v_v0, 0.2, 5.0, false);
    xet("r_r0", c.r_r0, 0.0, 5.0, false);
    xet("canh_max", c.canh_max, 0.5, 50.0, false);
    xet("canh_min", c.canh_min, 0.0, 2.0, false);
    xet("loi_mm", c.loi_mm, -300.0, 300.0, nan_ok.0);
    xet("lom_mm", c.lom_mm, -300.0, 300.0, nan_ok.1);
    for (ten, n) in [("lat", c.lat), ("xuyen", c.xuyen_them), ("nep", c.nep_moi), ("gian2", c.gian2), ("bep05", c.bep05)] {
        if n as usize > so_tam {
            l.push(format!("{} {}: {ten} = {n} > {so_tam} tam giác", o.tu_the, o.vung));
        }
    }
    l
}

/// Lỗi số toàn cục (lệch T/P 0–100 mm, |V thân − 1| 0–0,5, lệch cắt k hữu hạn).
pub fn loi_chung(kq: &KetQuaCong) -> Vec<String> {
    let c = &kq.chung;
    let mut l = Vec::new();
    if !(0.0..=100.0).contains(&c.lech_trai_phai_mm) {
        l.push(format!("lệch T/P = {} mm", c.lech_trai_phai_mm));
    }
    if !(0.0..=0.5).contains(&c.the_tich_than) {
        l.push(format!("|V thân − 1| = {}", c.the_tich_than));
    }
    if let Some(k) = &c.cat_k {
        if !(k.lech_mm.is_finite() && k.w_cat_max.is_finite()) {
            l.push(format!("cắt k: {k:?}"));
        }
    }
    l
}

fn o_md(j: usize, o: &OBang) -> String {
    let v = match (o.gia_tri.is_nan(), j) {
        (true, _) => "–".to_string(),
        (_, 0 | 1 | 7) => format!("{:.3}", o.gia_tri),
        (_, 8 | 9) => format!("{:+.1}", o.gia_tri),
        _ => format!("{}", o.gia_tri),
    };
    let dau = if !o.dat_n { " ‡" } else if !o.dat_p { " †" } else { "" };
    format!("{v}{dau}")
}

/// Bảng Markdown 17 × 10 (+ dòng tóm tắt) của một dáng.
pub fn md(b: &BangDang) -> String {
    let (n, p, nan) = b.dem();
    let mut s = format!(
        "**{}** — cao {:.4} m, s = {:.4}; {} ô cổng; 17 × 10: đạt N {n}/170, đạt P {p}/170, ô-vùng NaN {nan}; toàn cục N trượt {:?}, lệch T/P {:.3} mm, |V thân − 1| {:.4}, cắt k (w bỏ, lệch mm) {:?}\n\n",
        b.ten, b.cao_m, b.s, b.so_o, b.chung_n, b.lech_tp_mm, b.the_tich_than, b.cat_k
    );
    s += &format!("| tư thế | {} |\n|---|{}\n", COT.join(" | "), "---|".repeat(10));
    for (t, h) in TEN_17.iter().zip(&b.hang) {
        let o: Vec<String> = h.iter().enumerate().map(|(j, o)| o_md(j, o)).collect();
        s += &format!("| {t} | {} |\n", o.join(" | "));
    }
    s
}

/// Ô (tư thế, chỉ số) đạt N (hoặc P) ở dáng `goc` nhưng trượt ở `b`.
pub fn truot_them(goc: &BangDang, b: &BangDang) -> Vec<String> {
    let mut l = Vec::new();
    for (i, t) in TEN_17.iter().enumerate() {
        for (j, ten) in COT.iter().enumerate() {
            let (a, c) = (goc.hang[i][j], b.hang[i][j]);
            if (a.dat_n && !c.dat_n) || (a.dat_p && !c.dat_p) {
                l.push(format!("{t} {ten}: {} → {}", o_md(j, &a), o_md(j, &c)));
            }
        }
    }
    l
}
