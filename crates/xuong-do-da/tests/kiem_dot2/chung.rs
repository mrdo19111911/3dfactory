//! Dùng chung: nạp đáp án DA-0.3 (`vang/da/do_*.npz`), sinh số ngẫu nhiên, lưới ngẫu nhiên. Thiếu file → panic.
#![allow(dead_code)]

use xuong_kieu::kieu::*;
use xuong_vang::kieu::Vang;
use xuong_vang::nap::{duong_dan, thu_muc_goc};

pub const CA: [&str; 19] = [
    "co_cui_40", "co_ngua_40", "co_xoay_40", "dui_90", "goi_120", "khuyu_120", "khuyu_dibo_f15", "khuyu_dibo_f31",
    "khuyu_gap_120", "khuyu_gap_140", "khuyu_gap_45", "khuyu_gap_90", "khuyu_nghi", "khuyu_tn_tong110",
    "khuyu_tn_tong135", "khuyu_tn_tong148", "khuyu_tn_tong70", "tay_cao_150", "tay_ngang_90",
];

pub fn mo(ten: &str) -> Vang {
    let p = duong_dan(&thu_muc_goc(), "da", ten);
    Vang::mo(&p).unwrap_or_else(|e| panic!("HỎNG đáp án {}: {e}", p.display()))
}

pub fn u32s(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap_or_else(|e| panic!("{k}: {e}")).into_iter().map(|x| x as u32).collect()
}

pub fn f64s(v: &Vang, k: &str) -> Vec<f64> {
    v.f64(k).unwrap_or_else(|e| panic!("{k}: {e}"))
}

pub fn so(v: &Vang, k: &str) -> f64 {
    f64s(v, k)[0]
}

pub fn dvec3s(v: &Vang, k: &str) -> Vec<DVec3> {
    f64s(v, k).chunks_exact(3).map(|c| DVec3::new(c[0], c[1], c[2])).collect()
}

pub fn cap(v: &Vang, k: &str) -> Vec<(u32, u32)> {
    u32s(v, k).chunks_exact(2).map(|c| (c[0], c[1])).collect()
}

pub fn mat4s(v: &Vang, k: &str) -> Vec<DMat4> {
    f64s(v, k).chunks_exact(16).map(|c| DMat4::from_cols_slice(c).transpose()).collect()
}

pub fn mat_na(v: &Vang, k: &str) -> Vec<bool> {
    v.i64(k).unwrap_or_else(|e| panic!("{k}: {e}")).into_iter().map(|x| x != 0).collect()
}

pub fn tam_cua(v: &Vang) -> Vec<[u32; 3]> {
    u32s(v, "vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// Khung từ khoá `<t>.{ten,cha,nghi,dai,lop,vrm_ten,vrm_xuong}`.
pub fn khung_tu(v: &Vang, t: &str) -> BoKhung {
    let k = |s: &str| format!("{t}.{s}");
    let (ten, cha) = (v.chuoi(&k("ten")).unwrap(), v.i64(&k("cha")).unwrap());
    let (nghi, dai, lop) = (v.mat4(&k("nghi")).unwrap(), v.f64(&k("dai")).unwrap(), v.chuoi(&k("lop")).unwrap());
    let xuong = (0..ten.len())
        .map(|i| Xuong {
            ten: ten[i].clone(),
            cha: (cha[i] >= 0).then(|| cha[i] as usize),
            nghi: nghi[i],
            dai: dai[i] as f32,
            lop: LopXuong::tu_ten(&lop[i]).expect("lớp lạ"),
        })
        .collect();
    let vrm = v.chuoi(&k("vrm_ten")).unwrap().iter().zip(v.i64(&k("vrm_xuong")).unwrap())
        .filter_map(|(a, i)| Some((TenVrm::tu_ten(a)?, i as usize)))
        .collect();
    BoKhung::moi(xuong, vrm).expect("khung")
}

pub fn da_tu(v: &Vang, t: &str) -> Da {
    Da { con_tro: u32s(v, &format!("{t}.con_tro")), xuong: u32s(v, &format!("{t}.xuong")), trong_so: v.f32(&format!("{t}.trong_so")).unwrap() }
}

/// NhanVat của biến thể `b` ("tat"/"bat") của file `do_*`: đỉnh nghỉ (f32), tam giác, khung, da.
pub fn nhan_vat(v: &Vang, b: &str) -> NhanVat {
    NhanVat {
        ten: format!("kiem_{b}"),
        dinh: v.vec3("vao.dinh_nghi").unwrap(),
        tam: tam_cua(v),
        khung: khung_tu(v, &format!("vao.{b}.khung")),
        da: Some(da_tu(v, &format!("vao.{b}.da"))),
        ..Default::default()
    }
}

/// Tên các nhóm đo ("trai", "phai", ...), đã sắp.
pub fn ten_nhom(v: &Vang) -> Vec<String> {
    let mut t: Vec<String> =
        v.khoa().into_iter().filter_map(|k| k.strip_prefix("vao.nhom.")?.strip_suffix(".tam").map(String::from)).collect();
    t.sort();
    assert!(!t.is_empty());
    t
}

/// Tên `<g>` của các khoá `<tien_to><g><hau_to>`, đã sắp (vd vung: "vao.vung." + g + ".tat.xuong").
pub fn ten_theo(v: &Vang, tien_to: &str, hau_to: &str) -> Vec<String> {
    let mut t: Vec<String> = v.khoa().into_iter().filter_map(|k| k.strip_prefix(tien_to)?.strip_suffix(hau_to).map(String::from)).collect();
    t.sort();
    t
}

pub fn tam_nhom(tam: &[[u32; 3]], v: &Vang, g: &str) -> Vec<[u32; 3]> {
    u32s(v, &format!("vao.nhom.{g}.tam")).iter().map(|&k| tam[k as usize]).collect()
}

/// Số ngẫu nhiên xorshift64* (tự viết, hạt cố định).
pub struct Ngau(pub u64);

impl Ngau {
    pub fn u(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// [0, 1).
    pub fn f(&mut self) -> f64 {
        (self.u() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn duoi(&mut self, n: usize) -> usize {
        (self.u() % n as u64) as usize
    }
}

/// Soup tam giác ngẫu nhiên (đỉnh riêng, đôi khi dùng chung đỉnh): `kieu` 0 thường, 1 toạ độ lưới 0,1 (chạm biên,
/// đồng phẳng), 2 dẹt z = 0 (đồng phẳng), 3 tam giác thoái hoá (điểm/đoạn).
pub fn soup(hat: u64, n: usize, kieu: u32, co: f64) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut r = Ngau(hat.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (mut d, mut t) = (Vec::new(), Vec::new());
    for _ in 0..n {
        let g = DVec3::new(r.f(), r.f(), r.f());
        let mut p = [0; 3].map(|_| g + (DVec3::new(r.f(), r.f(), r.f()) - 0.5) * co);
        match kieu {
            1 => p.iter_mut().for_each(|x| *x = (*x * 10.0).round() / 10.0),
            2 => p.iter_mut().for_each(|x| x.z = 0.0),
            3 => {
                p[1] = p[0].lerp(p[2], r.f());
                if r.duoi(3) == 0 {
                    p[2] = p[0];
                }
            }
            _ => {}
        }
        let o = d.len() as u32;
        d.extend(p.iter().map(|x| x.as_vec3()));
        let a = if o > 0 && r.duoi(4) == 0 { r.duoi(o as usize) as u32 } else { o };
        t.push([a, o + 1, o + 2]);
    }
    (d, t)
}

/// Phép biến đổi cứng ngẫu nhiên (xoay + dời) ở f64.
pub fn cung_ngau(hat: u64, dich: f64) -> DMat4 {
    let mut r = Ngau(hat | 1);
    let truc = DVec3::new(r.f() - 0.5, r.f() - 0.5, r.f() - 0.5).normalize();
    DMat4::from_rotation_translation(DQuat::from_axis_angle(truc, r.f() * 6.0), DVec3::new(r.f() - 0.5, r.f() - 0.5, r.f() - 0.5) * dich)
}
