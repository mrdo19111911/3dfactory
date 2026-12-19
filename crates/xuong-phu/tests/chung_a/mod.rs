//! Hàm dùng chung cho test nhóm A (trong_so, luat, xoan, chuoi): nạp golden `xuong/vang/da/phu_*.npz` thành
//! `NhanVat` / `ChuyenDong`, so da theo tập ô.
#![allow(dead_code)]

use std::collections::BTreeMap;

use xuong_kieu::kieu::{BoKhung, ChuyenDong, Da, LopXuong, NhanVat, Quat, TenVrm, Vec3, Xuong};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::{nap_voi, thu_muc_goc};

/// Nạp golden bắt buộc (thiếu file → panic).
pub fn nap(ca: &str) -> Vang {
    nap_voi(&thu_muc_goc(), "da", ca, true).expect("nạp golden").expect("có golden")
}

/// Hai bản đáp án của `ca`, theo thứ tự (tên file, là_bản_f32):
/// 1. CHÍNH `<ca>_f32` — Python chạy với đầu vào ép f32 (đỉnh, khung nghỉ, độ dài: đúng cái `NhanVat` lưu) → so ở
///    ngưỡng gốc của `xuong/ke_hoach/02_da.md`;
/// 2. PHỤ `<ca>` — đầu vào f64: Rust lệch thêm do làm tròn đầu vào f32 (da tới 1,01e-6 xoắn, 2,6e-6 cả chuỗi) → ngưỡng
///    nới 2e-6 / 5e-6 (kiem/bien_ban/DA-2.4.toml, DA-2.7.toml: Rust trùng 0 so Python ép f32).
pub fn hai_ban(ca: &str) -> [(String, bool); 2] {
    [(format!("{ca}_f32"), true), (ca.to_string(), false)]
}

/// Khung từ các khoá `<tien_to>.ten/cha/nghi/dai/lop/vrm_ten/vrm_xuong` ("vao.khung" hoặc "ra.khung_phu").
pub fn khung(v: &Vang, tt: &str) -> BoKhung {
    let k = |s: &str| format!("{tt}.{s}");
    let ten = v.chuoi(&k("ten")).unwrap();
    let cha = v.i64(&k("cha")).unwrap();
    let nghi = v.mat4(&k("nghi")).unwrap();
    let dai = v.f64(&k("dai")).unwrap();
    let lop = v.chuoi(&k("lop")).unwrap();
    let xuong = (0..ten.len())
        .map(|i| Xuong {
            ten: ten[i].clone(),
            cha: (cha[i] >= 0).then_some(cha[i] as usize),
            nghi: nghi[i],
            dai: dai[i] as f32,
            lop: LopXuong::tu_ten(&lop[i]).unwrap(),
        })
        .collect();
    let vrm = v.chuoi(&k("vrm_ten")).unwrap().iter().zip(v.i64(&k("vrm_xuong")).unwrap())
        .filter(|(t, i)| !t.is_empty() && *i >= 0)
        .map(|(t, i)| (TenVrm::tu_ten(t).unwrap(), i as usize))
        .collect();
    BoKhung::moi(xuong, vrm).unwrap()
}

/// Da CSR từ `<tien_to>.con_tro/xuong/trong_so`.
pub fn da_csr(v: &Vang, tt: &str) -> Da {
    Da {
        con_tro: v.i64(&format!("{tt}.con_tro")).unwrap().iter().map(|&x| x as u32).collect(),
        xuong: v.i64(&format!("{tt}.xuong")).unwrap().iter().map(|&x| x as u32).collect(),
        trong_so: v.f32(&format!("{tt}.trong_so")).unwrap(),
    }
}

/// Nhân vật gốc (chưa có xương phụ) của golden.
pub fn nv_goc(v: &Vang) -> NhanVat {
    let tam = v.i64("vao.tam").unwrap().chunks(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    NhanVat { ten: "vang".into(), dinh: v.vec3("vao.dinh").unwrap(), tam, khung: khung(v, "vao.khung"),
              da: Some(da_csr(v, "vao.da")), ..Default::default() }
}

/// Tên các tư thế.
pub fn tu_the(v: &Vang) -> Vec<String> {
    v.chuoi("vao.tu_the.ten").unwrap()
}

/// Chuyển động: khung f = tư thế f; `vao.*` cho bộ xương gốc, `ra.*` cho bộ xương có phụ.
pub fn chuyen_dong(v: &Vang, dau: &str) -> ChuyenDong {
    let ds = tu_the(v);
    let (mut xoay, mut tinh_tien) = (Vec::<Quat>::new(), Vec::<Vec3>::new());
    for t in &ds {
        xoay.extend(v.quat(&format!("{dau}.xoay.{t}")).unwrap());
        tinh_tien.extend(v.vec3(&format!("{dau}.tinh_tien.{t}")).unwrap());
    }
    let b = xoay.len() / ds.len();
    ChuyenDong { ten: dau.into(), fps: 30.0, so_khung: ds.len(), so_xuong: b, xoay, tinh_tien, ..Default::default() }
}

/// Hàng da dạng (xương → w).
pub type Hang = BTreeMap<u32, f64>;

pub fn hang_da(da: &Da) -> Vec<Hang> {
    (0..da.so_dinh()).map(|i| { let (x, w) = da.hang(i); x.iter().zip(w).map(|(&a, &b)| (a, b as f64)).collect() })
        .collect()
}

/// Hàng da của golden từ bộ ba `ra.da.dinh/xuong/w`.
pub fn hang_vang(v: &Vang, so_dinh: usize) -> Vec<Hang> {
    let mut ra = vec![Hang::new(); so_dinh];
    let (d, x, w) = (v.i64("ra.da.dinh").unwrap(), v.i64("ra.da.xuong").unwrap(), v.f64("ra.da.w").unwrap());
    for i in 0..d.len() {
        ra[d[i] as usize].insert(x[i] as u32, w[i]);
    }
    ra
}

/// (lệch w lớn nhất, số đỉnh khác tập xương) trên các đỉnh `chon` (None = mọi đỉnh).
pub fn so_hang(a: &[Hang], b: &[Hang], chon: Option<&[bool]>) -> (f64, usize) {
    assert_eq!(a.len(), b.len(), "khác số đỉnh");
    let (mut m, mut khac) = (0.0f64, 0usize);
    for i in 0..a.len() {
        if chon.is_some_and(|c| !c[i]) {
            continue;
        }
        if a[i].keys().ne(b[i].keys()) {
            khac += 1;
            continue;
        }
        m = a[i].iter().fold(m, |m, (k, x)| m.max((x - b[i][k]).abs()));
    }
    (m, khac)
}

/// |Σw − 1| lớn nhất trên mọi hàng.
pub fn lech_tong(da: &Da) -> f64 {
    (0..da.so_dinh()).map(|i| (da.hang(i).1.iter().map(|&w| w as f64).sum::<f64>() - 1.0).abs()).fold(0.0, f64::max)
}

/// Đọc `ra.phu_json` thô.
pub fn phu_json(v: &Vang) -> String {
    v.chuoi("ra.phu_json").unwrap().concat()
}

/// Lấy mọi giá trị chuỗi của khoá `"khoa": "..."` trong một đoạn JSON (đủ cho JSON phẳng của golden).
pub fn chuoi_json(s: &str, khoa: &str) -> Vec<String> {
    let mau = format!("\"{khoa}\": \"");
    s.match_indices(&mau).map(|(i, _)| {
        let r = &s[i + mau.len()..];
        r[..r.find('"').unwrap()].to_string()
    }).collect()
}

/// Lấy mọi số của khoá `"khoa": <số>` trong JSON.
pub fn so_json(s: &str, khoa: &str) -> Vec<f64> {
    let mau = format!("\"{khoa}\": ");
    s.match_indices(&mau).map(|(i, _)| {
        let r = &s[i + mau.len()..];
        let e = r.find([',', '}']).unwrap();
        r[..e].trim().parse().unwrap()
    }).collect()
}

/// Mảng phẳng `"khoa": [a, b, …]` đầu tiên trong đoạn JSON, dạng chuỗi từng phần tử (bỏ ngoặc kép).
pub fn mang_json(s: &str, khoa: &str) -> Vec<String> {
    let mau = format!("\"{khoa}\": [");
    let Some(i) = s.find(&mau) else { return Vec::new() };
    let r = &s[i + mau.len()..];
    let r = &r[..r.find(']').unwrap()];
    r.split(',').map(|x| x.trim().trim_matches('"').to_string()).filter(|x| !x.is_empty()).collect()
}

/// Các mục của mảng `"xoan"` / `"sua"` trong phu_json (mỗi mục là chuỗi `{...}` phẳng tới `}` khớp).
pub fn muc_json(s: &str, nhom: &str) -> Vec<String> {
    let Some(i) = s.find(&format!("\"{nhom}\": [")) else { return Vec::new() };
    let mut r = &s[i + nhom.len() + 5..];
    let mut ra = Vec::new();
    while let Some(a) = r.find('{') {
        if r[..a].contains(']') && !r[..a].contains('[') {
            break;
        }
        let (mut sau, mut j) = (0i32, a);
        for (k, c) in r[a..].char_indices() {
            match c {
                '{' | '[' => sau += 1,
                '}' | ']' => sau -= 1,
                _ => {}
            }
            if sau == 0 {
                j = a + k;
                break;
            }
        }
        ra.push(r[a..=j].to_string());
        r = &r[j + 1..];
        if r.trim_start().starts_with(']') {
            break;
        }
    }
    ra
}
