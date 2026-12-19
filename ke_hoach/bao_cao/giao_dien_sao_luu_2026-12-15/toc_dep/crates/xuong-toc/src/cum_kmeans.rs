//! k-means tất định dùng cho chia cụm (TOC-3.3, phần trong của `cum_soi`).

/// Điểm đặc trưng 6 chiều.
pub(crate) type Diem = [f64; 6];
const VONG_MAX: usize = 100;

/// Xorshift64 (seed 0 → hằng khác 0).
struct Xs(u64);
impl Xs {
    fn so(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn thuc(&mut self) -> f64 {
        (self.so() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn kc2(a: &Diem, b: &Diem) -> f64 {
    (0..6).map(|j| (a[j] - b[j]) * (a[j] - b[j])).sum()
}

/// k-means tất định (yêu cầu 1 ≤ k ≤ số điểm): k-means++ rồi Lloyd ≤ `VONG_MAX` vòng; trả nhãn 0..k−1,
/// mọi cụm khác rỗng (cụm rỗng nhận điểm xa tâm cụm mình nhất trong các cụm > 1 điểm).
pub(crate) fn k_means(diem: &[Diem], k: usize, seed: u64) -> Vec<u32> {
    let n = diem.len();
    let mut ng = Xs(if seed == 0 { 0x2545_F491_4F6C_DD1D } else { seed });
    let mut tam = vec![diem[(ng.so() % n as u64) as usize]];
    let mut d2: Vec<f64> = diem.iter().map(|p| kc2(p, &tam[0])).collect();
    while tam.len() < k {
        let tong: f64 = d2.iter().sum();
        let chon = if tong > 0.0 {
            let r = ng.thuc() * tong;
            let mut s = 0.0;
            (0..n).find(|&i| { s += d2[i]; s >= r && d2[i] > 0.0 }).unwrap_or_else(|| (0..n).rev().find(|&i| d2[i] > 0.0).unwrap())
        } else {
            tam.len() // toàn điểm trùng: lấy tuần tự, sửa rỗng ở dưới lo phần còn lại
        };
        tam.push(diem[chon]);
        (0..n).for_each(|i| d2[i] = d2[i].min(kc2(&diem[i], &diem[chon])));
    }
    let mut gan = vec![u32::MAX; n];
    for _ in 0..VONG_MAX {
        let mut doi = false;
        for (i, p) in diem.iter().enumerate() {
            let g = (0..k).fold(0, |b, j| if kc2(p, &tam[j]) < kc2(p, &tam[b]) { j } else { b }) as u32;
            doi |= gan[i] != g;
            gan[i] = g;
        }
        sua_rong(diem, &tam, &mut gan, k);
        if !doi {
            break;
        }
        let mut tong = vec![([0.0f64; 6], 0usize); k];
        for (p, &g) in diem.iter().zip(&gan) {
            let e = &mut tong[g as usize];
            (0..6).for_each(|j| e.0[j] += p[j]);
            e.1 += 1;
        }
        for (j, (s, c)) in tong.into_iter().enumerate() {
            tam[j] = s.map(|x| x / c as f64);
        }
    }
    gan
}

/// Cụm rỗng j (theo thứ tự) nhận điểm xa tâm cụm của nó nhất trong các cụm còn > 1 điểm (hoà → chỉ số nhỏ).
fn sua_rong(diem: &[Diem], tam: &[Diem], gan: &mut [u32], k: usize) {
    let mut dem = vec![0usize; k];
    gan.iter().for_each(|&g| dem[g as usize] += 1);
    for j in 0..k {
        if dem[j] > 0 {
            continue;
        }
        let xa = (0..diem.len()).filter(|&i| dem[gan[i] as usize] > 1).fold(None, |b: Option<(f64, usize)>, i| {
            let d = kc2(&diem[i], &tam[gan[i] as usize]);
            if b.is_none_or(|(bd, _)| d > bd) { Some((d, i)) } else { b }
        });
        let i = xa.expect("k ≤ số điểm").1;
        dem[gan[i] as usize] -= 1;
        gan[i] = j as u32;
        dem[j] = 1;
    }
}
