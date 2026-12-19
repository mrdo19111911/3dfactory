//! Phép đo ĐỘC LẬP cho test mày/mũi/má trên dữ liệu thật (không gọi mã dựng vùng): mốc = đỉnh da gần khớp,
//! pháp tuyến đỉnh tự tính, cặp gương bằng lưới băm riêng, cặp tam giác da cắt nhau (cạnh–tam giác).
#![allow(dead_code, unused_imports)] // module đo dùng chung qua #[path]/mod: mỗi test chỉ dùng một phần

use std::collections::{HashMap, HashSet};
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::KhopRigify;

/// Đỉnh thuộc tam giác da.
pub fn la_da(n: usize, tam: &[[u32; 3]]) -> Vec<bool> {
    let mut l = vec![false; n];
    tam.iter().flatten().for_each(|&v| l[v as usize] = true);
    l
}

/// Đỉnh da gần khớp `ten` nhất.
pub fn moc(khop: &KhopRigify, dinh: &[Vec3], da: &[bool], ten: &str) -> u32 {
    let p = khop.tim(ten).unwrap_or_else(|| panic!("thiếu khớp {ten}")).vi_tri(dinh);
    (0..dinh.len()).filter(|&i| da[i]).min_by(|&a, &b| dinh[a].distance(p).total_cmp(&dinh[b].distance(p))).unwrap() as u32
}

/// Pháp tuyến đỉnh (trung bình theo diện tích), hướng ra xa tâm hộp bao các đỉnh da.
pub fn phap(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; dinh.len()];
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let f = (b - a).cross(c - a);
        t.iter().for_each(|&i| n[i as usize] += f);
    }
    n.iter().map(|v| v.normalize_or_zero()).collect()
}

fn o(p: Vec3, c: f32) -> (i32, i32, i32) {
    ((p.x / c).floor() as i32, (p.y / c).floor() as i32, (p.z / c).floor() as i32)
}

/// Cặp gương (đỉnh gần ảnh gương nhất, cách < `ng` m) bằng lưới băm ô `ng`.
pub fn guong(dinh: &[Vec3], ng: f32) -> Vec<Option<usize>> {
    let mut bam: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    dinh.iter().enumerate().for_each(|(i, p)| bam.entry(o(*p, ng)).or_default().push(i));
    dinh.iter()
        .map(|p| {
            let q = Vec3::new(-p.x, p.y, p.z);
            let (x, y, z) = o(q, ng);
            let mut tot: Option<(usize, f32)> = None;
            for a in x - 1..=x + 1 {
                for b in y - 1..=y + 1 {
                    for c in z - 1..=z + 1 {
                        for &j in bam.get(&(a, b, c)).map(|v| v.as_slice()).unwrap_or(&[]) {
                            let d = dinh[j].distance(q);
                            if d < ng && tot.is_none_or(|t| d < t.1) {
                                tot = Some((j, d));
                            }
                        }
                    }
                }
            }
            tot.map(|t| t.0)
        })
        .collect()
}

/// Đoạn pq cắt tam giác abc (Möller–Trumbore, t ∈ [0, 1], kể cả biên).
fn doan_cat(p: Vec3, q: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let (e1, e2, d) = (b - a, c - a, q - p);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-18 {
        return false;
    }
    let s = p - a;
    let u = s.dot(h) / det;
    let qv = s.cross(e1);
    let v = d.dot(qv) / det;
    let t = e2.dot(qv) / det;
    (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)
}

fn cat_nhau(dinh: &[Vec3], t: [u32; 3], u: [u32; 3]) -> bool {
    let (a, b) = (t.map(|i| dinh[i as usize]), u.map(|i| dinh[i as usize]));
    (0..3).any(|k| doan_cat(a[k], a[(k + 1) % 3], b[0], b[1], b[2]) || doan_cat(b[k], b[(k + 1) % 3], a[0], a[1], a[2]))
}

/// Các cặp tam giác da cắt nhau (không chung đỉnh) có ít nhất một tam giác chứa đỉnh trong `dong`.
pub fn cap_cat(dinh: &[Vec3], tam: &[[u32; 3]], dong: &[bool]) -> HashSet<(usize, usize)> {
    const C: f32 = 0.003;
    let hop = |t: &[u32; 3]| t.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &i| (lo.min(dinh[i as usize]), hi.max(dinh[i as usize])));
    let mut bam: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    for (k, t) in tam.iter().enumerate() {
        let (lo, hi) = hop(t);
        let (a, b) = (o(lo, C), o(hi, C));
        for x in a.0..=b.0 {
            for y in a.1..=b.1 {
                for z in a.2..=b.2 {
                    bam.entry((x, y, z)).or_default().push(k);
                }
            }
        }
    }
    let mut ra = HashSet::new();
    for (k, t) in tam.iter().enumerate().filter(|(_, t)| t.iter().any(|&i| dong[i as usize])) {
        let (lo, hi) = hop(t);
        let (a, b) = (o(lo, C), o(hi, C));
        for x in a.0..=b.0 {
            for y in a.1..=b.1 {
                for z in a.2..=b.2 {
                    for &m in bam.get(&(x, y, z)).map(|v| v.as_slice()).unwrap_or(&[]) {
                        let u = tam[m];
                        if m != k && !t.iter().any(|i| u.contains(i)) && cat_nhau(dinh, *t, u) {
                            ra.insert((k.min(m), k.max(m)));
                        }
                    }
                }
            }
        }
    }
    ra
}

/// Độ sâu (m) của một cặp cắt nhau: với mỗi tam giác, phần đỉnh lấn sang phía bên kia mặt phẳng tam giác kia
/// (lấy phía lấn ít hơn); độ sâu cặp = nhỏ hơn của hai chiều — quãng tối thiểu phải đẩy để tách.
pub fn do_sau(dinh: &[Vec3], t: [u32; 3], u: [u32; 3]) -> f32 {
    let lan = |a: [u32; 3], b: [u32; 3]| {
        let [p, q, r] = b.map(|i| dinh[i as usize]);
        let n = (q - p).cross(r - p).normalize_or_zero();
        let s = a.map(|i| (dinh[i as usize] - p).dot(n));
        let (duong, am) = s.iter().fold((0.0f32, 0.0f32), |(d, m), &x| (d.max(x), m.max(-x)));
        duong.min(am)
    };
    lan(t, u).min(lan(u, t))
}
