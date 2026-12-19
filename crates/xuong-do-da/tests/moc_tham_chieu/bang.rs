//! In kết quả mốc: tóm tắt từng dòng, ô trượt, bảng 18 ô × chỉ số bị ngưỡng chặn, đối chiếu ô.

use xuong_do_da::kieu::*;
use xuong_kieu::kieu::BoKhung;

pub const CHI_SO: [&str; 12] = ["v_min", "v_max", "r_min", "lat", "xuyen", "nep", "gian2", "bep05", "canh_max", "canh_min", "loi", "lom"];

/// 18 ô app đang trượt (tư thế, tên VRM).
pub const O_18: [(&str, &str); 18] = [
    ("hang_90", "leftUpperLeg"), ("hang_90", "rightUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("ngoi_xom", "rightUpperLeg"),
    ("vai_150", "leftUpperArm"), ("vai_150", "rightUpperArm"),
    ("nam_tay", "leftIndexProximal"), ("nam_tay", "leftMiddleProximal"), ("nam_tay", "leftRingProximal"), ("nam_tay", "leftLittleProximal"),
    ("nam_tay", "leftThumbMetacarpal"), ("nam_tay", "leftThumbProximal"),
    ("nam_tay", "rightIndexProximal"), ("nam_tay", "rightMiddleProximal"), ("nam_tay", "rightRingProximal"), ("nam_tay", "rightLittleProximal"),
    ("nam_tay", "rightThumbMetacarpal"), ("nam_tay", "rightThumbProximal"),
];

pub struct Dong {
    pub ma: String,
    pub mo_ta: String,
    pub kq: KetQuaCong,
    pub khung: BoKhung,
}

pub fn vrm(k: &BoKhung, ten: &str) -> String {
    k.vi_tri(ten).and_then(|i| k.vrm_cua(i)).map(|t| t.ten().to_string()).unwrap_or_else(|| ten.to_string())
}

/// Giá trị đo của chỉ số `t` (v_min/v_max cùng là V/V0).
pub fn gia(c: &ChiSo, t: &str) -> f32 {
    match t {
        "v_min" | "v_max" => c.v_v0,
        "r_min" => c.r_r0,
        "lat" => c.lat as f32,
        "xuyen" => c.xuyen_them as f32,
        "nep" => c.nep_moi as f32,
        "gian2" => c.gian2 as f32,
        "bep05" => c.bep05 as f32,
        "canh_max" => c.canh_max,
        "canh_min" => c.canh_min,
        "loi" => c.loi_mm,
        "lom" => c.lom_mm,
        _ => f32::NAN,
    }
}

/// Ngưỡng của chỉ số `t` ("≥ x" / "≤ x"); None = không xét.
pub fn nguong(n: &Nguong, t: &str) -> Option<String> {
    let u = |x: Option<u32>| x.map(|x| format!("≤ {x}"));
    let lo = |x: Option<f32>| x.map(|x| format!("≥ {x:.3}"));
    let hi = |x: Option<f32>| x.map(|x| format!("≤ {x:.3}"));
    match t {
        "v_min" => lo(n.v_min),
        "v_max" => hi(n.v_max),
        "r_min" => lo(n.r_min),
        "lat" => u(n.lat_max),
        "xuyen" => u(n.xuyen_max),
        "nep" => u(n.nep_max),
        "gian2" => u(n.gian2_max),
        "bep05" => u(n.bep05_max),
        "canh_max" => hi(n.canh_max_max),
        "canh_min" => lo(n.canh_min_min),
        "loi" => hi(n.loi_max_mm),
        "lom" => lo(n.lom_min_mm),
        _ => None,
    }
}

pub fn dat(kq: &KetQuaCong, tu_the: Option<&str>) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty() && tu_the.is_none_or(|t| o.tu_the == t)).count()
}

pub fn tim<'a>(d: &'a Dong, tu_the: &str, v: &str) -> Option<&'a KetQuaTuThe> {
    d.kq.o.iter().find(|o| o.tu_the == tu_the && vrm(&d.khung, &o.vung) == v)
}

fn so(x: f32) -> String {
    if x.fract() == 0.0 && x.abs() < 1e6 { format!("{x:.0}") } else { format!("{x:.3}") }
}

/// Dòng tóm tắt + ô trượt (kèm chỉ số = giá trị).
pub fn tom_tat(d: &Dong) -> String {
    let kq = &d.kq;
    let mut s = format!("\n### [{}] {}\n\nP {}/67 · nắm tay {}/30 · lệch T/P {:.3} mm · |V thân−1| {:.5} · toàn cục trượt {:?}\n\n",
        d.ma, d.mo_ta, dat(kq, None), dat(kq, Some("nam_tay")), kq.lech_trai_phai_mm, kq.the_tich_than, kq.chung.truot);
    for o in kq.o.iter().filter(|o| !o.truot.is_empty()) {
        let ct: Vec<String> = o.truot.iter().map(|t| format!("{t} {} ({})", so(gia(&o.chi_so, t)), nguong(&o.nguong, t).unwrap_or_default())).collect();
        s += &format!("- {}/{}: {}\n", o.tu_the, vrm(&d.khung, &o.vung), ct.join(", "));
    }
    s
}

/// Bảng 18 ô × chỉ số có ngưỡng P: ngưỡng | giá trị từng dòng (`*` = trượt).
pub fn bang_18(ds: &[Dong]) -> String {
    let mut s = format!("\n| ô | chỉ số | ngưỡng | {} |\n|---|---|---|{}\n", ds.iter().map(|d| d.ma.as_str()).collect::<Vec<_>>().join(" | "), "---|".repeat(ds.len()));
    for (t, v) in O_18 {
        let Some(o0) = tim(&ds[0], t, v) else { continue };
        for c in CHI_SO {
            let Some(ng) = nguong(&o0.nguong, c) else { continue };
            let cot: Vec<String> = ds.iter().map(|d| match tim(d, t, v) {
                Some(o) => format!("{}{}", so(gia(&o.chi_so, c)), if o.truot.iter().any(|x| x == c) { " *" } else { "" }),
                None => "–".into(),
            }).collect();
            s += &format!("| {t}/{v} | {c} | {ng} | {} |\n", cot.join(" | "));
        }
    }
    s
}

/// Đối chiếu 67 ô: ô không mốc nào (dòng từ chỉ số `tu`) đạt; ô có mốc đạt mà dòng 0 (app) trượt.
pub fn doi_chieu(ds: &[Dong], tu: usize) -> String {
    let (mut khong_ai, mut loi_app) = (Vec::new(), Vec::new());
    for o in &ds[0].kq.o {
        let v = vrm(&ds[0].khung, &o.vung);
        let moc: Vec<(&str, Vec<String>)> = ds[tu..].iter().filter_map(|d| tim(d, &o.tu_the, &v).map(|x| (d.ma.as_str(), x.truot.clone()))).collect();
        let dat_moc: Vec<&str> = moc.iter().filter(|m| m.1.is_empty()).map(|m| m.0).collect();
        if dat_moc.is_empty() {
            let chung: Vec<String> = CHI_SO.iter().filter(|c| moc.iter().all(|m| m.1.iter().any(|x| x == *c))).map(|c| c.to_string()).collect();
            khong_ai.push(format!("- {}/{v}: mọi mốc trượt; chỉ số mọi mốc cùng trượt: {chung:?}; app trượt {:?}", o.tu_the, o.truot));
        } else if !o.truot.is_empty() {
            loi_app.push(format!("- {}/{v}: app trượt {:?}; mốc đạt: {}", o.tu_the, o.truot, dat_moc.join(", ")));
        }
    }
    format!("\n#### Ô không mốc nào đạt ({})\n\n{}\n\n#### Ô mốc đạt mà app (dòng `{}`) trượt ({})\n\n{}\n",
        khong_ai.len(), khong_ai.join("\n"), ds[0].ma, loi_app.len(), loi_app.join("\n"))
}
