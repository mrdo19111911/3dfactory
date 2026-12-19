//! 12 ô theo dõi (8 gốc 4 ngón + thumb.01/.02 hai tay) đo bằng thước + ngưỡng P của cổng (`thu::do_nam`), in bảng
//! ô × dòng: "V·lật·lồi" (+ `✗` = trượt, kèm chỉ số trượt ở cuối).
use crate::ctx::{Ca, Dang};
use xuong_do_da::kieu::ChiSo;

pub const O_12: [&str; 12] = [
    "leftIndexProximal", "leftMiddleProximal", "leftRingProximal", "leftLittleProximal", "leftThumbMetacarpal",
    "leftThumbProximal", "rightIndexProximal", "rightMiddleProximal", "rightRingProximal", "rightLittleProximal",
    "rightThumbMetacarpal", "rightThumbProximal",
];

pub struct Dong {
    pub ma: String,
    /// (ô VRM, chỉ số, trượt) theo thứ tự `O_12`.
    pub o: Vec<(String, ChiSo, Vec<String>)>,
    /// Lật thực tay T/P (tam giác tay).
    pub lat: [usize; 2],
    /// Ô nắm tay đạt /30.
    pub nam: usize,
}

fn vrm(ca: &Ca, ten: &str) -> String {
    let k = &ca.nv.khung;
    k.vi_tri(ten).and_then(|i| k.vrm_cua(i)).map(|t| t.ten().to_string()).unwrap_or_default()
}

/// Đo một dòng ở dáng `d`.
pub fn do_dong(ma: &str, ca: &Ca, d: &Dang) -> Dong {
    let tat = crate::thu::do_nam(ca, d);
    let nam = tat.iter().filter(|x| x.2.is_empty()).count();
    let o = O_12.iter().filter_map(|v| tat.iter().find(|x| vrm(ca, &x.0) == *v).map(|x| (v.to_string(), x.1.clone(), x.2.clone())))
        .collect();
    let lat = [0, 1].map(|s| ca.lat_tam(d, &ca.tam_tay[s]).len());
    Dong { ma: ma.into(), o, lat, nam }
}

fn o_ngan(c: &ChiSo, tr: &[String]) -> String {
    format!("{:.3}·{}·{:.2}{}", c.v_v0, c.lat, c.loi_mm, if tr.is_empty() { "" } else { " ✗" })
}

/// Bảng markdown: hàng = ô, cột = dòng; thêm hàng tổng (đạt /12, nắm /30, lật thực).
pub fn in_bang(tieu_de: &str, ds: &[Dong]) {
    println!("\n### {tieu_de}\n\nô (V·lật·lồi mm) | {} |\n---|{}", ds.iter().map(|d| d.ma.as_str()).collect::<Vec<_>>().join(" | "),
             "---|".repeat(ds.len()));
    for (i, v) in O_12.iter().enumerate() {
        let cot: Vec<String> = ds.iter().map(|d| d.o.get(i).map_or("–".into(), |x| o_ngan(&x.1, &x.2))).collect();
        println!("{v} | {} |", cot.join(" | "));
    }
    let dat = |d: &Dong| d.o.iter().filter(|x| x.2.is_empty()).count();
    println!("đạt /12 | {} |", ds.iter().map(|d| dat(d).to_string()).collect::<Vec<_>>().join(" | "));
    println!("nắm /30 | {} |", ds.iter().map(|d| d.nam.to_string()).collect::<Vec<_>>().join(" | "));
    println!("lật thực T/P | {} |", ds.iter().map(|d| format!("{}/{}", d.lat[0], d.lat[1])).collect::<Vec<_>>().join(" | "));
    for d in ds {
        let tr: Vec<String> = d.o.iter().filter(|x| !x.2.is_empty()).map(|x| format!("{} {:?}", x.0, x.2)).collect();
        println!("- {}: trượt {}", d.ma, tr.join("; "));
    }
}
