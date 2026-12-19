//! Chung cho test DA-3.7/3.8/3.11/3.12: nạp đáp án DA-0.3 (`vang/da/do_*.npz`, MỖI file một lần mỗi binary test,
//! song song) và sinh số ngẫu nhiên tự viết có hạt cố định. Thiếu file đáp án → panic (HỎNG rõ ràng, không bỏ qua).
#![allow(dead_code)]

use std::sync::OnceLock;
use xuong_kieu::kieu::*;
use xuong_vang::kieu::Vang;
use xuong_vang::nap;

/// 19 tư thế có đáp án bộ đo.
pub const CA: [&str; 19] = [
    "co_cui_40", "co_ngua_40", "co_xoay_40", "dui_90", "goi_120", "khuyu_120", "khuyu_dibo_f15", "khuyu_dibo_f31",
    "khuyu_gap_120", "khuyu_gap_140", "khuyu_gap_45", "khuyu_gap_90", "khuyu_nghi", "khuyu_tn_tong110",
    "khuyu_tn_tong135", "khuyu_tn_tong148", "khuyu_tn_tong70", "tay_cao_150", "tay_ngang_90",
];
/// Biến thể: 0 = tat (đã chốt), 1 = bat (TẠM).
pub const BIEN: [&str; 2] = ["tat", "bat"];

/// Một nhóm tam giác (vùng cắt) và đáp án của nó.
pub struct NhomDo {
    pub ten: String,
    /// Chỉ số tam giác toàn cục (tăng dần).
    pub tam: Vec<u32>,
    pub tam_khop_nghi: DVec3,
    /// Tâm khớp mới của biến thể BẬT (dùng cho cả hai biến thể).
    pub tam_khop_moi: DVec3,
    pub xuyen_nghi: Vec<(u32, u32)>,
    /// Theo biến thể [tat, bat].
    pub xuyen_moi: [Vec<(u32, u32)>; 2],
    pub xuyen_them: [i64; 2],
    pub loi_mm: [f64; 2],
    pub lom_mm: [f64; 2],
}

/// Một tư thế.
pub struct CaDo {
    pub ten: String,
    pub dinh_nghi: Vec<DVec3>,
    pub tam: Vec<[u32; 3]>,
    pub doi_xung: Vec<u32>,
    pub dinh_lech_tp: Vec<u32>,
    pub dinh_moi: [Vec<DVec3>; 2],
    pub lech_tp_mm: [f64; 2],
    pub nhom: Vec<NhomDo>,
}

fn hong<T, E: std::fmt::Display>(r: Result<T, E>, ca: &str, k: &str) -> T {
    r.unwrap_or_else(|e| panic!("HỎNG: đáp án do_{ca}, khoá {k}: {e}"))
}

pub fn dv3(v: &Vang, ca: &str, k: &str) -> Vec<DVec3> {
    hong(v.f64(k), ca, k).chunks_exact(3).map(|c| DVec3::new(c[0], c[1], c[2])).collect()
}

pub fn u32s(v: &Vang, ca: &str, k: &str) -> Vec<u32> {
    hong(v.i64(k), ca, k).iter().map(|&x| x as u32).collect()
}

fn cap(v: &Vang, ca: &str, k: &str) -> Vec<(u32, u32)> {
    hong(v.i64(k), ca, k).chunks_exact(2).map(|c| (c[0] as u32, c[1] as u32)).collect()
}

fn so(v: &Vang, ca: &str, k: &str) -> f64 {
    hong(v.f64(k), ca, k)[0]
}

/// Mở `vang/da/do_<ca>.npz`; thiếu → panic.
pub fn mo(ca: &str) -> Vang {
    match nap::nap_voi(&nap::thu_muc_goc(), "da", &format!("do_{ca}"), true) {
        Ok(Some(v)) => v,
        Ok(None) => panic!("HỎNG: thiếu đáp án do_{ca}.npz"),
        Err(e) => panic!("HỎNG: không nạp được đáp án do_{ca}.npz: {e}"),
    }
}

fn doc_ca(ca: &str) -> CaDo {
    let v = mo(ca);
    let tam: Vec<[u32; 3]> = u32s(&v, ca, "vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let the_gioi = hong(v.f64("vao.bat.the_gioi"), ca, "vao.bat.the_gioi");
    let mut ten_nhom: Vec<String> = v
        .khoa()
        .into_iter()
        .filter_map(|k| k.strip_prefix("vao.nhom.").and_then(|r| r.strip_suffix(".tam")).map(str::to_string))
        .collect();
    ten_nhom.sort();
    assert!(!ten_nhom.is_empty(), "HỎNG: do_{ca} không có nhóm nào");
    let nhom = ten_nhom
        .into_iter()
        .map(|g| {
            let x = hong(v.i64(&format!("vao.nhom.{g}.xuong")), ca, "xuong")[0] as usize * 16;
            let p = |b: &str, s: &str| format!("ra.{b}.nhom.{g}.{s}");
            let theo = |s: &str| BIEN.map(|b| so(&v, ca, &p(b, s)));
            NhomDo {
                tam: u32s(&v, ca, &format!("vao.nhom.{g}.tam")),
                tam_khop_nghi: dv3(&v, ca, &format!("vao.nhom.{g}.tam_khop_nghi"))[0],
                tam_khop_moi: DVec3::new(the_gioi[x + 3], the_gioi[x + 7], the_gioi[x + 11]),
                xuyen_nghi: cap(&v, ca, &format!("ra.nhom.{g}.xuyen_nghi")),
                xuyen_moi: BIEN.map(|b| cap(&v, ca, &p(b, "xuyen_moi"))),
                xuyen_them: BIEN.map(|b| hong(v.i64(&p(b, "xuyen_them")), ca, "xuyen_them")[0]),
                loi_mm: theo("loi_mm"),
                lom_mm: theo("lom_mm"),
                ten: g,
            }
        })
        .collect();
    CaDo {
        ten: ca.to_string(),
        dinh_nghi: dv3(&v, ca, "vao.dinh_nghi"),
        doi_xung: u32s(&v, ca, "vao.doi_xung"),
        dinh_lech_tp: u32s(&v, ca, "vao.dinh_lech_tp"),
        dinh_moi: BIEN.map(|b| dv3(&v, ca, &format!("vao.{b}.dinh_moi"))),
        lech_tp_mm: BIEN.map(|b| so(&v, ca, &format!("ra.{b}.lech_tp_mm"))),
        tam,
        nhom,
    }
}

/// Cả 19 tư thế (nạp song song, một lần).
pub fn tat_ca() -> &'static [CaDo] {
    static KQ: OnceLock<Vec<CaDo>> = OnceLock::new();
    KQ.get_or_init(|| {
        std::thread::scope(|s| {
            let tay: Vec<_> = CA.iter().map(|ca| s.spawn(move || doc_ca(ca))).collect();
            tay.into_iter().map(|h| h.join().expect("HỎNG khi nạp đáp án")).collect()
        })
    })
}

/// Tam giác con của nhóm.
pub fn tam_nhom(ca: &CaDo, g: &NhomDo) -> Vec<[u32; 3]> {
    g.tam.iter().map(|&k| ca.tam[k as usize]).collect()
}

/// Số ngẫu nhiên xorshift64* (hạt cố định → tất định).
pub struct Ngau(pub u64);

impl Ngau {
    pub fn u(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// [0, 1).
    pub fn f(&mut self) -> f32 {
        (self.u() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn duoi(&mut self, n: usize) -> usize {
        (self.u() % n as u64) as usize
    }
}

/// Lưới ngẫu nhiên kiểu `kieu` (0 thường, 1 diện tích 0, 2 dẹt z, 3 toạ độ nguyên (chạm biên), 4 trùng lặp,
/// 5 điểm, 6 kim, khác: trộn). `co` = cỡ tam giác.
pub fn luoi_ngau(hat: u64, n: usize, kieu: u32, co: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut r = Ngau(hat.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (mut dinh, mut tam) = (Vec::new(), Vec::new());
    for k in 0..n {
        let kk = if kieu > 6 { r.duoi(7) as u32 } else { kieu };
        let g = Vec3::new(r.f(), r.f(), r.f());
        let mut p = [0; 3].map(|_| g + (Vec3::new(r.f(), r.f(), r.f()) - 0.5) * co);
        match kk {
            1 => p[2] = if r.duoi(2) == 0 { p[0] } else { p[0].lerp(p[1], r.f()) },
            2 => p.iter_mut().for_each(|x| x.z = 0.0),
            3 | 5 => p.iter_mut().for_each(|x| *x = (*x * 10.0).round() / 10.0),
            6 => p.iter_mut().for_each(|x| (x.y, x.z) = (g.y, g.z)),
            _ => {}
        }
        if kk == 5 {
            p = [p[0]; 3];
        }
        if kk == 4 && k % 2 == 1 && !tam.is_empty() {
            tam.push(tam[r.duoi(tam.len())]);
            continue;
        }
        let o = dinh.len() as u32;
        dinh.extend(p);
        // đôi khi dùng chung đỉnh với tam giác cũ
        let a = if o > 0 && r.duoi(4) == 0 { r.duoi(o as usize) as u32 } else { o };
        tam.push([a, o + 1, o + 2]);
    }
    (dinh, tam)
}
