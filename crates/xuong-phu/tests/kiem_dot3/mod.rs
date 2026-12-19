//! Hàm dùng chung của `tests/kiem_da_2_dot3.rs` — agent KIỂM ĐỘC LẬP (không dùng chung_a / chung_b của tác giả).
//! Đọc npz thẳng bằng `xuong-npz`; so riêng; không sửa gì ngoài thư mục này.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use glam::{DMat4, DVec3};
use xuong_kieu::kieu::{lbs, tu_the_khung, BoKhung, ChuyenDong, Da, LopXuong, NhanVat, Quat, TenVrm, TuThe, Vec3,
                       Xuong};
use xuong_npz::npz::Npz;

pub mod chay;
mod t_a;
mod t_b;

pub struct G(pub Npz);

impl G {
    pub fn mo(ca: &str) -> G {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vang/da").join(format!("{ca}.npz"));
        G(Npz::mo(&p).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", p.display())))
    }
    /// Tệp riêng của agent kiểm (sinh bằng `tests/kiem_dot3/sinh_f32.py`).
    pub fn rieng(ten: &str) -> G {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/kiem_dot3").join(ten);
        G(Npz::mo(&p).unwrap_or_else(|e| panic!("thiếu {}: {e}", p.display())))
    }
    pub fn co(&self, k: &str) -> bool {
        self.0.co(k)
    }
    pub fn f(&mut self, k: &str) -> Vec<f64> {
        self.0.doc(k).unwrap_or_else(|e| panic!("{k}: {e}")).f64().unwrap()
    }
    pub fn i(&mut self, k: &str) -> Vec<i64> {
        self.0.doc(k).unwrap_or_else(|e| panic!("{k}: {e}")).i64().unwrap()
    }
    pub fn s(&mut self, k: &str) -> Vec<String> {
        self.0.doc(k).unwrap_or_else(|e| panic!("{k}: {e}")).chuoi().unwrap().to_vec()
    }
    pub fn mot(&mut self, k: &str) -> String {
        self.0.doc(k).unwrap_or_else(|e| panic!("{k}: {e}")).mot_chuoi().unwrap()
    }
    pub fn ten_tu_the(&mut self) -> Vec<String> {
        self.s("vao.tu_the.ten")
    }
}

pub fn mat4(v: &[f64]) -> glam::Mat4 {
    let a: [f64; 16] = v.try_into().unwrap();
    DMat4::from_cols_array(&a).transpose().as_mat4()
}

pub fn vec3s(v: &[f64]) -> Vec<Vec3> {
    v.chunks(3).map(|c| Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32)).collect()
}

/// Khung từ `<tt>.ten/cha/nghi/dai/lop/vrm_ten/vrm_xuong` ("vao.khung" | "ra.khung_phu").
pub fn khung(g: &mut G, tt: &str) -> BoKhung {
    let k = |s: &str| format!("{tt}.{s}");
    let (ten, cha, nghi) = (g.s(&k("ten")), g.i(&k("cha")), g.f(&k("nghi")));
    let (dai, lop) = (g.f(&k("dai")), g.s(&k("lop")));
    let xuong = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then_some(cha[i] as usize),
                         nghi: mat4(&nghi[i * 16..i * 16 + 16]), dai: dai[i] as f32,
                         lop: LopXuong::tu_ten(&lop[i]).unwrap() })
        .collect();
    let vrm = g.s(&k("vrm_ten")).iter().zip(g.i(&k("vrm_xuong")))
        .filter(|(t, i)| !t.is_empty() && *i >= 0)
        .map(|(t, i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    BoKhung::moi(xuong, vrm).unwrap()
}

pub fn da_csr(g: &mut G, tt: &str) -> Da {
    let u = |g: &mut G, s: &str| g.i(&format!("{tt}.{s}")).iter().map(|&x| x as u32).collect::<Vec<_>>();
    let (con_tro, xuong) = (u(g, "con_tro"), u(g, "xuong"));
    Da { con_tro, xuong, trong_so: g.f(&format!("{tt}.trong_so")).iter().map(|&x| x as f32).collect() }
}

/// Nhân vật gốc `vao.*` (chưa có phụ).
pub fn nv_goc(g: &mut G) -> NhanVat {
    let tam = g.i("vao.tam").chunks(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let dinh = vec3s(&g.f("vao.dinh"));
    NhanVat { ten: "vang".into(), dinh, tam, khung: khung(g, "vao.khung"), da: Some(da_csr(g, "vao.da")),
              ..Default::default() }
}

/// Nhân vật có phụ của Python (`ra.khung_phu` + `ra.da_phu`).
pub fn nv_phu_py(g: &mut G) -> NhanVat {
    NhanVat { khung: khung(g, "ra.khung_phu"), da: Some(da_csr(g, "ra.da_phu")), ..nv_goc(g) }
}

/// Chuyển động của các tư thế `ds` (khung f = ds[f]); `dau` = "vao" | "ra".
pub fn chuyen_dong(g: &mut G, dau: &str, ds: &[String]) -> ChuyenDong {
    let (mut xoay, mut tt) = (Vec::<Quat>::new(), Vec::<Vec3>::new());
    for t in ds {
        let q = g.f(&format!("{dau}.xoay.{t}"));
        xoay.extend(q.chunks(4).map(|c| Quat::from_xyzw(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32)));
        tt.extend(vec3s(&g.f(&format!("{dau}.tinh_tien.{t}"))));
    }
    let b = xoay.len() / ds.len();
    ChuyenDong { ten: dau.into(), fps: 30.0, so_khung: ds.len(), so_xuong: b, xoay, tinh_tien: tt,
                 ..Default::default() }
}

pub type Hang = BTreeMap<u32, f64>;

pub fn hang_da(d: &Da) -> Vec<Hang> {
    (0..d.so_dinh()).map(|i| { let (x, w) = d.hang(i); x.iter().zip(w).map(|(&a, &b)| (a, b as f64)).collect() })
        .collect()
}

/// Hàng da từ bộ ba (đỉnh, xương, w) — bỏ w ≤ 0.
pub fn hang_ba(h: &[i64], x: &[i64], w: &[f64], n: usize) -> Vec<Hang> {
    let mut ra = vec![Hang::new(); n];
    for i in 0..h.len() {
        if w[i] > 0.0 {
            ra[h[i] as usize].insert(x[i] as u32, w[i]);
        }
    }
    ra
}

/// (lệch w lớn nhất, số đỉnh khác tập xương) — chỉ đỉnh `chon` (None = mọi đỉnh).
pub fn so_hang(a: &[Hang], b: &[Hang], chon: Option<&[bool]>) -> (f64, usize) {
    assert_eq!(a.len(), b.len());
    let (mut m, mut khac) = (0.0f64, 0);
    for i in (0..a.len()).filter(|&i| chon.is_none_or(|c| c[i])) {
        if a[i].keys().ne(b[i].keys()) {
            khac += 1;
            continue;
        }
        m = a[i].iter().fold(m, |m, (k, x)| m.max((x - b[i][k]).abs()));
    }
    (m, khac)
}

/// max |Σw − 1| mọi đỉnh (f64 cộng từ f32).
pub fn lech_tong(d: &Da) -> f64 {
    (0..d.so_dinh()).map(|i| (d.hang(i).1.iter().map(|&w| w as f64).sum::<f64>() - 1.0).abs()).fold(0.0, f64::max)
}

pub fn lech(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "khác độ dài");
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// Lệch quaternion (bỏ dấu) giữa hai dãy.
pub fn lech_q(a: &[Quat], b: &[Quat]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (if x.dot(*y) < 0.0 { *x + *y } else { *x - *y }).length() as f64).fold(0.0, f64::max)
}

/// Đỉnh LBS (f32) của `nv` ở khung `f` của `cd` (cd viết cho `nv`).
pub fn dinh_lbs(nv: &NhanVat, cd: &ChuyenDong, f: usize) -> Vec<Vec3> {
    let mut tt = TuThe::default();
    tu_the_khung(nv, cd, f, &mut tt);
    let mut ra = Vec::new();
    lbs(nv, &tt, &mut ra);
    ra
}

pub fn lech_dinh(d: &[Vec3], gold: &[f64]) -> f64 {
    d.iter().flat_map(|p| p.to_array()).zip(gold).map(|(a, b)| (a as f64 - b).abs()).fold(0.0, f64::max)
}

/// Thể tích đo như Python `do_da._the_tich_kin`: gốc ở tâm đỉnh dùng, đóng nắp quạt mọi vòng biên, |V|/6.
pub fn the_tich_kin(x: &[DVec3], tam: &[[u32; 3]]) -> f64 {
    let mut dung: Vec<usize> = tam.iter().flatten().map(|&i| i as usize).collect();
    dung.sort_unstable();
    dung.dedup();
    let o = dung.iter().map(|&i| x[i]).sum::<DVec3>() / dung.len() as f64;
    let mut v: f64 = tam.iter().map(|t| { let [a, b, c] = t.map(|i| x[i as usize] - o); a.dot(b.cross(c)) }).sum();
    let canh: Vec<(u32, u32)> = tam.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
    let co: std::collections::HashSet<_> = canh.iter().copied().collect();
    let bien: Vec<_> = canh.iter().copied().filter(|&(a, b)| !co.contains(&(b, a))).collect();
    let mut cha: BTreeMap<u32, u32> = BTreeMap::new();
    fn goc(c: &mut BTreeMap<u32, u32>, a: u32) -> u32 {
        let p = *c.entry(a).or_insert(a);
        if p == a { a } else { let r = goc(c, p); c.insert(a, r); r }
    }
    for &(a, b) in &bien {
        let (ra, rb) = (goc(&mut cha, a), goc(&mut cha, b));
        cha.insert(ra, rb);
    }
    let mut vong: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for &(a, b) in &bien {
        vong.entry(goc(&mut cha, a)).or_default().push((a, b));
    }
    for e in vong.values() {
        let m = e.iter().map(|&(a, _)| x[a as usize]).sum::<DVec3>() / e.len() as f64 - o;
        v += e.iter().map(|&(a, b)| (x[b as usize] - o).dot((x[a as usize] - o).cross(m))).sum::<f64>();
    }
    v.abs() / 6.0
}

pub fn d3(p: &[Vec3]) -> Vec<DVec3> {
    p.iter().map(|v| v.as_dvec3()).collect()
}

/// Đoạn JSON tách theo `{"tren": "` : (tren, khoá-thứ-hai, giá trị, nguyên đoạn).
pub fn muc_json(s: &str, phan: &str) -> Vec<(String, String, String, String)> {
    let i = s.find(&format!("\"{phan}\": [")).unwrap_or_else(|| panic!("phu_json thiếu {phan}"));
    let mut r = &s[i..];
    if phan == "xoan" {
        r = &r[..r.find("\"sua\"").unwrap_or(r.len())];
    }
    r.split("{\"tren\": \"").skip(1).map(|m| {
        let (tren, sau) = m.split_once("\", \"").unwrap();
        let (k, v) = sau.split_once("\": \"").unwrap();
        (tren.to_string(), k.to_string(), v[..v.find('"').unwrap()].to_string(), m.to_string())
    }).collect()
}

/// Các số sau `"khoa": ` (vô hướng hoặc mảng lồng).
pub fn so_json(m: &str, khoa: &str) -> Vec<f64> {
    let i = m.find(&format!("\"{khoa}\": ")).unwrap() + khoa.len() + 4;
    let r = &m[i..];
    let het = if r.starts_with('[') {
        let mut d = 0;
        r.char_indices().find(|&(_, c)| { d += (c == '[') as i32 - (c == ']') as i32; d == 0 }).unwrap().0
    } else {
        r.find([',', '}']).unwrap()
    };
    r[..het].split(['[', ']', ',']).filter_map(|x| x.trim().parse().ok()).collect()
}
