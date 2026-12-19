//! R7 bước 2 CHIA (G-10): chia đôi CẠNH DÀI NHẤT của tam giác đánh dấu, lặp tới khi cạnh dài nhất ≤ `CANH_CHIA` hoặc đủ `VONG_CHIA` vòng.
//! Cạnh khoá theo cặp NHÓM VỊ TRÍ (đỉnh trùng từng bit = một nhóm, R1) ⇒ hai phía đường may UV chia cùng chỗ. Mọi tam giác có cạnh trong
//! bảng đều bị cắt (kể cả mảnh kề không đánh dấu): 1 cạnh → 2, 2 cạnh → 3 (tứ giác cắt theo đường chéo ngắn), 3 cạnh → 4; con của tam
//! giác đánh dấu vẫn đánh dấu. Đỉnh mới = trung điểm hai đỉnh CHA (theo chỉ số): mỗi cặp chỉ số một đỉnh mới, mỗi cạnh (cặp nhóm) một
//! nhóm mới. Tất định: bảng băm chỉ để tra, đỉnh / tam giác sinh theo thứ tự chỉ số. Đối chiếu: `ngoai/_cong_cu_toc/chia_nho/chia.py`.
use crate::day_mat::Bam;
use crate::kieu::Vec3;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasherDefault;

/// Số vòng chia tối đa.
pub const VONG_CHIA: usize = 14;
/// Tam giác đánh dấu có cạnh dài nhất > ngưỡng này (m) thì chia tiếp.
pub const CANH_CHIA: f32 = 0.008;

type Bang<K, V> = HashMap<K, V, BuildHasherDefault<Bam>>;

/// Lưới sau chia: `tam` mới, `cha[k]` = hai đỉnh cha (chỉ số nhỏ trước) của đỉnh `n_cu + k` (cha có thể là đỉnh mới sinh trước nó),
/// `goc[t]` = tam giác GỐC (chỉ số trong lưới vào) chứa tam giác mới `t`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chia {
    pub tam: Vec<[u32; 3]>,
    pub cha: Vec<[u32; 2]>,
    pub goc: Vec<u32>,
}

/// Nhóm vị trí của từng đỉnh: trùng TỪNG BIT thì cùng nhóm; số nhóm đánh theo lần xuất hiện đầu tiên (tất định).
pub fn nhom_vi_tri(dinh: &[Vec3]) -> Vec<u32> {
    let mut tim: Bang<u128, u32> = Bang::with_capacity_and_hasher(dinh.len(), Default::default());
    let khoa = |p: &Vec3| p.to_array().iter().fold(0u128, |a, x| a << 32 | x.to_bits() as u128);
    dinh.iter().map(|p| {
        let n = tim.len() as u32;
        *tim.entry(khoa(p)).or_insert(n)
    }).collect()
}

/// Trạng thái sinh đỉnh mới.
struct Sinh<'a> {
    dinh: &'a mut Vec<Vec3>,
    nhom: Vec<u32>,
    so_nhom: u32,
    cha: Vec<[u32; 2]>,
    /// (chỉ số nhỏ, chỉ số lớn) → đỉnh mới.
    moi: Bang<u64, u32>,
    /// khoá cạnh (cặp nhóm) → nhóm của trung điểm.
    canh: Bang<u64, u32>,
}

impl Sinh<'_> {
    fn khoa(&self, a: u32, b: u32) -> u64 {
        let (x, y) = (self.nhom[a as usize], self.nhom[b as usize]);
        (x.min(y) as u64) << 32 | x.max(y) as u64
    }

    /// Trung điểm của cạnh (a, b): đỉnh mới (sinh lần đầu) cho cặp chỉ số.
    fn giua(&mut self, a: u32, b: u32) -> u32 {
        let (a, b) = (a.min(b), a.max(b));
        if let Some(&i) = self.moi.get(&((a as u64) << 32 | b as u64)) {
            return i;
        }
        let k = self.khoa(a, b);
        let g = match self.canh.get(&k) {
            Some(&g) => g,
            None => {
                self.so_nhom += 1;
                self.canh.insert(k, self.so_nhom - 1);
                self.so_nhom - 1
            }
        };
        let i = self.dinh.len() as u32;
        self.dinh.push((self.dinh[a as usize] + self.dinh[b as usize]) * 0.5);
        self.nhom.push(g);
        self.cha.push([a, b]);
        self.moi.insert((a as u64) << 32 | b as u64, i);
        i
    }
}

/// Con của tam giác `t` khi các cạnh `m[i]` (cạnh i = t[i]→t[i+1]) có trung điểm; thứ tự và đường chéo như `chia.py`.
fn cat(t: [u32; 3], m: [Option<u32>; 3], dinh: &[Vec3], ra: &mut Vec<[u32; 3]>) {
    let dem = m.iter().filter(|x| x.is_some()).count();
    let xoay = |r: usize| [t[r], t[(r + 1) % 3], t[(r + 2) % 3]];
    match dem {
        1 => {
            let r = (0..3).find(|&i| m[i].is_some()).unwrap_or(0);
            let ([v0, v1, v2], c) = (xoay(r), m[r].unwrap_or(0));
            ra.extend([[v0, c, v2], [c, v1, v2]]);
        }
        2 => {
            let r = ((0..3).find(|&i| m[i].is_none()).unwrap_or(0) + 1) % 3;
            let [v0, v1, v2] = xoay(r);
            let (m0, m1) = (m[r].unwrap_or(0), m[(r + 1) % 3].unwrap_or(0));
            let p = |i: u32| dinh[i as usize];
            if p(m0).distance(p(v2)) <= p(v0).distance(p(m1)) {
                ra.extend([[v0, m0, v2], [m0, m1, v2]]);
            } else {
                ra.extend([[v0, m0, m1], [v0, m1, v2]]);
            }
            ra.push([m0, v1, m1]);
        }
        3 => {
            let [m0, m1, m2] = m.map(|x| x.unwrap_or(0));
            ra.extend([[t[0], m0, m2], [m0, t[1], m1], [m2, m1, t[2]], [m0, m1, m2]]);
        }
        _ => ra.push(t),
    }
}

/// Chia lưới (`dinh` được nối dài). `dd` = cờ đánh dấu theo tam giác vào. Trả (lưới chia, cờ đánh dấu theo tam giác mới, nhóm vị trí
/// theo đỉnh đã nối dài). `vong = 0`: không chia, chỉ lập nhóm.
pub fn chia(dinh: &mut Vec<Vec3>, tam: &[[u32; 3]], mut dd: Vec<bool>, vong: usize) -> (Chia, Vec<bool>, Vec<u32>) {
    let nhom = nhom_vi_tri(dinh);
    let so_nhom = nhom.iter().max().map_or(0, |&x| x + 1);
    let mut s = Sinh { dinh, nhom, so_nhom, cha: Vec::new(), moi: Bang::default(), canh: Bang::default() };
    let (mut t, mut goc): (Vec<[u32; 3]>, Vec<u32>) = (tam.to_vec(), (0..tam.len() as u32).collect());
    for _ in 0..vong {
        let mut xin: HashSet<u64, BuildHasherDefault<Bam>> = HashSet::default();
        for (tr, _) in t.iter().zip(&dd).filter(|x| *x.1) {
            let l = [0, 1, 2].map(|i| s.dinh[tr[i] as usize].distance(s.dinh[tr[(i + 1) % 3] as usize]));
            let i = if l[0] >= l[1] && l[0] >= l[2] { 0 } else if l[1] >= l[2] { 1 } else { 2 };
            if l[i] > CANH_CHIA {
                xin.insert(s.khoa(tr[i], tr[(i + 1) % 3]));
            }
        }
        if xin.is_empty() {
            break;
        }
        let (mut t2, mut goc2, mut dd2) = (Vec::with_capacity(t.len() * 2), Vec::with_capacity(t.len() * 2), Vec::with_capacity(t.len() * 2));
        for k in 0..t.len() {
            let tr = t[k];
            let m = [0, 1, 2].map(|i| xin.contains(&s.khoa(tr[i], tr[(i + 1) % 3])).then(|| s.giua(tr[i], tr[(i + 1) % 3])));
            cat(tr, m, &s.dinh[..], &mut t2);
            goc2.resize(t2.len(), goc[k]);
            dd2.resize(t2.len(), dd[k]);
        }
        (t, goc, dd) = (t2, goc2, dd2);
    }
    (Chia { tam: t, cha: s.cha, goc }, dd, s.nhom)
}
