//! Nạp đáp án `xuong/vang/da/do_*.npz` (DA-0.3) MỘT lần mỗi test binary (OnceLock), dựng NhanVat từ `vao.*`
//! cho hai biến thể: `tat` (không xương phụ — tiêu chuẩn) và `bat` (TẠM). Thiếu file → panic rõ ràng.
#![allow(dead_code)]

use std::sync::OnceLock;

use xuong_kieu::kieu::*;
use xuong_vang::kieu::Vang;
use xuong_vang::nap::{duong_dan, thu_muc_goc};

/// 19 tư thế của DA-0.3 (thiếu file nào là test hỏng).
pub const TEP: [&str; 19] = [
    "co_cui_40", "co_ngua_40", "co_xoay_40", "dui_90", "goi_120", "khuyu_120", "khuyu_dibo_f15", "khuyu_dibo_f31",
    "khuyu_gap_120", "khuyu_gap_140", "khuyu_gap_45", "khuyu_gap_90", "khuyu_nghi", "khuyu_tn_tong110",
    "khuyu_tn_tong135", "khuyu_tn_tong148", "khuyu_tn_tong70", "tay_cao_150", "tay_ngang_90",
];

/// Một vùng thể tích: `vao.vung.<ten>.<bien>.*` + `ra.<bien>.vung.<ten>.V` (= V/V0).
pub struct CaVung {
    pub ten: String,
    pub xuong: usize,
    pub tu: f32,
    pub den: f32,
    pub tam: Vec<u32>,
    pub v: f64,
}

/// Một bán kính: `vao.ban_kinh.<ten>.<bien>.{xuong,dinh,lat}` + `ra.<bien>.ban_kinh.<ten>.{r,r0,r1}`.
pub struct CaBanKinh {
    pub ten: String,
    pub xuong: usize,
    pub dinh: Vec<u32>,
    pub lat: Vec<u32>,
    pub r: f64,
    pub r0: f64,
    pub r1: f64,
}

pub struct BienThe {
    pub nv: NhanVat,
    pub dinh_moi: Vec<Vec3>,
    pub vung: Vec<CaVung>,
    pub ban_kinh: Vec<CaBanKinh>,
}

pub struct Tep {
    pub ten: String,
    pub tat: BienThe,
    pub bat: BienThe,
}

fn u32s(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap_or_else(|e| panic!("{k}: {e}")).into_iter().map(|x| x as u32).collect()
}

fn mot(v: &Vang, k: &str) -> f64 {
    v.f64(k).unwrap_or_else(|e| panic!("{k}: {e}"))[0]
}

fn nhan_vat(v: &Vang, b: &str) -> NhanVat {
    let k = |s: &str| format!("vao.{b}.{s}");
    let ten = v.chuoi(&k("khung.ten")).unwrap();
    let (cha, lop) = (v.i64(&k("khung.cha")).unwrap(), v.chuoi(&k("khung.lop")).unwrap());
    let (nghi, dai) = (v.mat4(&k("khung.nghi")).unwrap(), v.f64(&k("khung.dai")).unwrap());
    let xuong = (0..ten.len())
        .map(|i| Xuong {
            ten: ten[i].clone(),
            cha: (cha[i] >= 0).then_some(cha[i] as usize),
            nghi: nghi[i],
            dai: dai[i] as f32,
            lop: LopXuong::tu_ten(&lop[i]).unwrap_or_else(|| panic!("lớp lạ {}", lop[i])),
        })
        .collect();
    let vrm = v.chuoi(&k("khung.vrm_ten")).unwrap().iter().zip(v.i64(&k("khung.vrm_xuong")).unwrap())
        .filter_map(|(t, i)| Some((TenVrm::tu_ten(t)?, i as usize)))
        .collect();
    let da = Da { con_tro: u32s(v, &k("da.con_tro")), xuong: u32s(v, &k("da.xuong")), trong_so: v.f32(&k("da.trong_so")).unwrap() };
    NhanVat {
        ten: format!("vang_{b}"),
        dinh: v.vec3("vao.dinh_nghi").unwrap(),
        tam: u32s(v, "vao.tam").chunks(3).map(|c| [c[0], c[1], c[2]]).collect(),
        khung: BoKhung::moi(xuong, vrm).unwrap(),
        da: Some(da),
        ..Default::default()
    }
}

/// Tên các vùng `<loai>` của biến thể `b` (từ khoá `ra.<b>.<loai>.<ten>.<duoi>`).
fn ten_vung(v: &Vang, b: &str, loai: &str, duoi: &str) -> Vec<String> {
    let dau = format!("ra.{b}.{loai}.");
    v.khoa().iter().filter_map(|k| k.strip_prefix(&dau)?.strip_suffix(duoi).map(String::from)).collect()
}

fn bien_the(v: &Vang, b: &str) -> BienThe {
    let vung = ten_vung(v, b, "vung", ".V")
        .into_iter()
        .map(|t| {
            let k = |s: &str| format!("vao.vung.{t}.{b}.{s}");
            CaVung {
                xuong: mot(v, &k("xuong")) as usize,
                tu: mot(v, &k("tu")) as f32,
                den: mot(v, &k("den")) as f32,
                tam: u32s(v, &k("tam")),
                v: mot(v, &format!("ra.{b}.vung.{t}.V")),
                ten: t,
            }
        })
        .collect();
    let ban_kinh = ten_vung(v, b, "ban_kinh", ".r")
        .into_iter()
        .map(|t| {
            let (k, r) = (|s: &str| format!("vao.ban_kinh.{t}.{b}.{s}"), |s: &str| format!("ra.{b}.ban_kinh.{t}.{s}"));
            CaBanKinh {
                xuong: mot(v, &k("xuong")) as usize,
                dinh: u32s(v, &k("dinh")),
                lat: u32s(v, &k("lat")),
                r: mot(v, &r("r")),
                r0: mot(v, &r("r0")),
                r1: mot(v, &r("r1")),
                ten: t,
            }
        })
        .collect();
    BienThe { nv: nhan_vat(v, b), dinh_moi: v.vec3(&format!("vao.{b}.dinh_moi")).unwrap(), vung, ban_kinh }
}

/// Mọi file đáp án, nạp một lần (khoá còn lại của npz bị bỏ ngay sau khi trích).
pub fn tat_ca() -> &'static [Tep] {
    static O: OnceLock<Vec<Tep>> = OnceLock::new();
    O.get_or_init(|| {
        let goc = thu_muc_goc();
        TEP.iter()
            .map(|ten| {
                let p = duong_dan(&goc, "da", &format!("do_{ten}"));
                let v = Vang::mo(&p).unwrap_or_else(|e| panic!("THIẾU/HỎNG đáp án {}: {e}", p.display()));
                assert_eq!(v.truc(), "gltf", "{ten}: _truc");
                Tep { ten: ten.to_string(), tat: bien_the(&v, "tat"), bat: bien_the(&v, "bat") }
            })
            .collect()
    })
}

/// Chọn biến thể theo tên.
pub fn lay<'a>(t: &'a Tep, b: &str) -> &'a BienThe {
    if b == "tat" { &t.tat } else { &t.bat }
}

/// |a/b − 1| (b = 0 → |a|).
pub fn lech_td(a: f64, b: f64) -> f64 {
    if b == 0.0 { a.abs() } else { (a / b - 1.0).abs() }
}
