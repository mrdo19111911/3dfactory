//! Phần tính toán của luật lọc (MAT-3.2): kề có độ dài cạnh, thành phần (cạnh lưới + hàn), và lan trắc địa
//! đa nguồn có ngưỡng để gộp các thành phần cách nhau một khoảng hở nhỏ.

use crate::kieu::Vec3;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Kề đỉnh CSR kèm độ dài cạnh (m).
pub struct KeDai {
    pub con_tro: Vec<u32>,
    pub ke: Vec<u32>,
    pub dai: Vec<f32>,
}

impl KeDai {
    /// Dựng từ tam giác (chỉ số phải < số đỉnh — gọi sau khi đã kiểm).
    pub fn dung(dinh: &[Vec3], tam: &[[u32; 3]]) -> Self {
        let (con_tro, ke) = xuong_kieu::kieu::ke_dinh(tam, dinh.len());
        let mut dai = Vec::with_capacity(ke.len());
        for i in 0..dinh.len() {
            let (a, b) = (con_tro[i] as usize, con_tro[i + 1] as usize);
            dai.extend(ke[a..b].iter().map(|&j| dinh[i].distance(dinh[j as usize])));
        }
        KeDai { con_tro, ke, dai }
    }
    /// (đỉnh kề, độ dài) của đỉnh `i`.
    pub fn cua(&self, i: usize) -> impl Iterator<Item = (u32, f32)> + '_ {
        let (a, b) = (self.con_tro[i] as usize, self.con_tro[i + 1] as usize);
        self.ke[a..b].iter().copied().zip(self.dai[a..b].iter().copied())
    }
}

/// Union-find nén đường.
pub fn goc(cha: &mut [u32], mut x: u32) -> u32 {
    while cha[x as usize] != x {
        cha[x as usize] = cha[cha[x as usize] as usize];
        x = cha[x as usize];
    }
    x
}

fn noi(cha: &mut [u32], a: u32, b: u32) {
    let (ga, gb) = (goc(cha, a), goc(cha, b));
    if ga != gb {
        cha[ga.max(gb) as usize] = ga.min(gb);
    }
}

/// Nhãn thành phần CỤC BỘ (0..k, theo thứ tự đỉnh) của tập `dinh_nhom` (chỉ số gốc), nối bằng cạnh lưới có cả
/// hai đầu trong tập và cặp đỉnh cách nhau ≤ `han` (lưới ô băm). `vi_tri[g]` = vị trí cục bộ của đỉnh gốc g.
pub fn thanh_phan_han(dinh: &[Vec3], ke: &KeDai, dinh_nhom: &[u32], vi_tri: &[u32], han: f32) -> (Vec<u32>, usize) {
    let m = dinh_nhom.len();
    let mut cha: Vec<u32> = (0..m as u32).collect();
    for (k, &g) in dinh_nhom.iter().enumerate() {
        for (j, _) in ke.cua(g as usize) {
            if vi_tri[j as usize] != u32::MAX {
                noi(&mut cha, k as u32, vi_tri[j as usize]);
            }
        }
    }
    if han > 0.0 {
        let o = |p: Vec3| ((p.x / han).floor() as i64, (p.y / han).floor() as i64, (p.z / han).floor() as i64);
        let mut luoi: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::new();
        for (k, &g) in dinh_nhom.iter().enumerate() {
            luoi.entry(o(dinh[g as usize])).or_default().push(k as u32);
        }
        for (k, &g) in dinh_nhom.iter().enumerate() {
            let (x, y, z) = o(dinh[g as usize]);
            for d in 0..27i64 {
                let Some(ds) = luoi.get(&(x + d % 3 - 1, y + d / 3 % 3 - 1, z + d / 9 - 1)) else { continue };
                for &h in ds.iter().filter(|&&h| h > k as u32) {
                    if dinh[g as usize].distance(dinh[dinh_nhom[h as usize] as usize]) <= han {
                        noi(&mut cha, k as u32, h);
                    }
                }
            }
        }
    }
    let mut nhan = vec![u32::MAX; m];
    let mut so = 0usize;
    let mut ma: HashMap<u32, u32> = HashMap::new();
    for (k, o) in nhan.iter_mut().enumerate() {
        let r = goc(&mut cha, k as u32);
        *o = *ma.entry(r).or_insert_with(|| {
            so += 1;
            so as u32 - 1
        });
    }
    (nhan, so)
}

/// Lan trắc địa đa nguồn từ thành phần `chinh` trên TOÀN lưới, ngưỡng `nguong` (m). Gặp đỉnh của thành phần
/// chưa nhận → nhận cả thành phần (mọi đỉnh của nó thành nguồn khoảng cách 0). Trả cờ "đã nhận" mỗi thành phần.
pub fn gop_theo_ho(ke: &KeDai, dinh_nhom: &[u32], vi_tri: &[u32], nhan: &[u32], so: usize, chinh: u32, nguong: f32) -> Vec<bool> {
    let mut nhan_tp = vec![false; so];
    let mut thanh_vien: Vec<Vec<u32>> = vec![Vec::new(); so];
    for (k, &g) in dinh_nhom.iter().enumerate() {
        thanh_vien[nhan[k] as usize].push(g);
    }
    let mut kc: HashMap<u32, f32> = HashMap::new();
    let mut dong: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    // Khoảng cách ≥ 0 nên thứ tự bit f32 = thứ tự số.
    let nhan_vao = |c: u32, kc: &mut HashMap<u32, f32>, dong: &mut BinaryHeap<Reverse<(u32, u32)>>| {
        for &g in &thanh_vien[c as usize] {
            kc.insert(g, 0.0);
            dong.push(Reverse((0f32.to_bits(), g)));
        }
    };
    nhan_tp[chinh as usize] = true;
    nhan_vao(chinh, &mut kc, &mut dong);
    while let Some(Reverse((bit, v))) = dong.pop() {
        let d = f32::from_bits(bit);
        if d > kc.get(&v).copied().unwrap_or(f32::INFINITY) {
            continue;
        }
        let k = vi_tri[v as usize];
        if k != u32::MAX && !nhan_tp[nhan[k as usize] as usize] {
            nhan_tp[nhan[k as usize] as usize] = true;
            nhan_vao(nhan[k as usize], &mut kc, &mut dong);
            continue;
        }
        for (u, l) in ke.cua(v as usize) {
            let nd = d + l;
            if nd <= nguong && nd < kc.get(&u).copied().unwrap_or(f32::INFINITY) {
                kc.insert(u, nd);
                dong.push(Reverse((nd.to_bits(), u)));
            }
        }
    }
    nhan_tp
}
