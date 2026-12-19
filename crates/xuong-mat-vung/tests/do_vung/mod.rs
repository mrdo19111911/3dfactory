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

/// Ô 3 mm (gốc) của tam giác: [lo, hi] theo trục.
type HopO = ([i64; 3], [i64; 3]);

/// Lưới ô phẳng chỉ để TĂNG TỐC dò ứng viên: mỗi ô gộp `s`³ ô gốc (gộp khi hộp quá lớn); tam giác trải > 64 ô gốc
/// (dữ liệu bay xa) để riêng `lon` và xét với mọi tam giác. Điều kiện "chung ô gốc" vẫn xét đúng ở `cap_cat`.
struct LuoiO {
    lo: [i64; 3],
    s: i64,
    n: [i64; 3],
    dau: Vec<u32>,
    muc: Vec<u32>,
    lon: Vec<u32>,
}

impl LuoiO {
    fn moi(ho: &[HopO]) -> Self {
        let la_lon = |h: &HopO| (0..3).any(|k| h.1[k] - h.0[k] > 64);
        let (mut lo, mut hi) = ([i64::MAX; 3], [i64::MIN; 3]);
        for h in ho.iter().filter(|h| !la_lon(h)) {
            (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(h.0[k]), hi[k].max(h.1[k])));
        }
        let d: [i64; 3] = std::array::from_fn(|k| if lo[k] <= hi[k] { hi[k] - lo[k] + 1 } else { 0 });
        let mut s = 1i64;
        while (0..3).map(|k| (d[k] + s - 1) / s).product::<i64>() > 1 << 22 {
            s *= 2;
        }
        let mut l = LuoiO { lo, s, n: d.map(|x| (x + s - 1) / s), dau: Vec::new(), muc: Vec::new(), lon: Vec::new() };
        let nc = (l.n[0] * l.n[1] * l.n[2]) as usize;
        let mut dau = vec![0u32; nc + 1];
        let mut chon = Vec::new();
        for (k, h) in ho.iter().enumerate() {
            if la_lon(h) { l.lon.push(k as u32) } else { chon.push((k as u32, l.o(h.0), l.o(h.1))) }
        }
        for (_, a, b) in &chon {
            l.moi_o(*a, *b, |i| dau[i + 1] += 1);
        }
        (0..nc).for_each(|i| dau[i + 1] += dau[i]);
        let (mut dien, mut muc) = (dau.clone(), vec![0u32; dau[nc] as usize]);
        for (k, a, b) in &chon {
            l.moi_o(*a, *b, |i| { muc[dien[i] as usize] = *k; dien[i] += 1; });
        }
        (l.dau, l.muc) = (dau, muc);
        l
    }

    /// Ô gộp của ô gốc `v`, kẹp vào lưới.
    fn o(&self, v: [i64; 3]) -> [i64; 3] {
        std::array::from_fn(|k| ((v[k] - self.lo[k]).max(0) / self.s).min(self.n[k] - 1))
    }

    fn moi_o(&self, a: [i64; 3], b: [i64; 3], mut f: impl FnMut(usize)) {
        for z in a[2]..=b[2] { for y in a[1]..=b[1] { for x in a[0]..=b[0] {
            f(((z * self.n[1] + y) * self.n[0] + x) as usize);
        } } }
    }
}

/// Các cặp tam giác da cắt nhau (không chung đỉnh) có ít nhất một tam giác chứa đỉnh trong `dong`.
/// Cặp xét = hai tam giác chung ít nhất một ô gốc 3 mm (hộp bao theo ô giao nhau), như bản băm HashMap cũ; lưới ô
/// phẳng + khử trùng chỉ để nhanh. Loại nhanh thêm bằng hộp bao thực nới 10 µm (≫ sai số f32 ở cỡ mặt) trước phép
/// thử cắt: hai tam giác cắt nhau luôn có hộp bao giao nhau.
pub fn cap_cat(dinh: &[Vec3], tam: &[[u32; 3]], dong: &[bool]) -> HashSet<(usize, usize)> {
    const C: f32 = 0.003;
    const NOI: f32 = 1e-5;
    let hf: Vec<(Vec3, Vec3)> = tam.iter().map(|t| t.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &i| (lo.min(dinh[i as usize]), hi.max(dinh[i as usize])))).collect();
    let goc = |p: Vec3| { let v = o(p, C); [v.0 as i64, v.1 as i64, v.2 as i64] };
    let ho: Vec<HopO> = hf.iter().map(|&(lo, hi)| (goc(lo), goc(hi))).collect();
    let ch: Vec<bool> = tam.iter().map(|t| t.iter().any(|&i| dong[i as usize])).collect();
    let luoi = LuoiO::moi(&ho);
    let mut thay = vec![u32::MAX; tam.len()];
    let mut ra = HashSet::new();
    for (k, t) in tam.iter().enumerate().filter(|(k, _)| ch[*k]) {
        let (hk, (lk, gk)) = (ho[k], hf[k]);
        let (lk, gk) = (lk - Vec3::splat(NOI), gk + Vec3::splat(NOI));
        let mut xet = |m: usize| {
            // Cả hai chạm `dong` thì xét một lần (từ tam giác chỉ số nhỏ); cat_nhau đối xứng.
            if m == k || ch[m] && m < k || thay[m] == k as u32 {
                return;
            }
            thay[m] = k as u32;
            let (hm, (lm, gm)) = (ho[m], hf[m]);
            let chung_o = (0..3).all(|a| hm.0[a] <= hk.1[a] && hk.0[a] <= hm.1[a]);
            let u = tam[m];
            if chung_o && !lm.cmpgt(gk).any() && !gm.cmplt(lk).any() && !t.iter().any(|i| u.contains(i)) && cat_nhau(dinh, *t, u) {
                ra.insert((k.min(m), k.max(m)));
            }
        };
        if luoi.n.iter().all(|&x| x > 0) {
            let (a, b) = (luoi.o(hk.0), luoi.o(hk.1));
            luoi.moi_o(a, b, |i| luoi.muc[luoi.dau[i] as usize..luoi.dau[i + 1] as usize].iter().for_each(|&m| xet(m as usize)));
        }
        luoi.lon.iter().for_each(|&m| xet(m as usize));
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
