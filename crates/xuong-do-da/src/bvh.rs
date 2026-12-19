//! Cây hộp bao (BVH) cho tam giác: tìm cặp hộp chồng nhau để đo tự xuyên nhanh.
//! Thay pha rộng của Python `_sinh_da_do_chi_so._cap_hop_chong` (quét-sắp-xếp; bản gốc `soi_do.cap_tu_xuyen` vét cạn
//! chia khúc 400). Cùng phép so hộp BAO GỒM biên (`lo <= hi`) → cùng tập cặp; bản vét cạn giữ làm đối chiếu.
//! Dựng tất định (chia đôi theo trung vị trên trục trải rộng nhất của tâm hộp, hoà thì theo chỉ số); truy vấn chạy
//! song song bằng `std::thread::scope`, kết quả ghép theo thứ tự nên vẫn tất định.

use std::sync::atomic::{AtomicUsize, Ordering};
use xuong_kieu::kieu::*;

/// Số tam giác tối đa trong một lá.
pub const LA_TOI_DA: usize = 4;
/// Dưới ngưỡng này truy vấn chạy một luồng.
const NGUONG_SONG_SONG: usize = 2048;
/// Số tam giác mỗi khúc việc khi chạy song song.
const KHUC_VIEC: usize = 1024;

/// Hộp bao thẳng trục.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hop {
    pub min: Vec3,
    pub max: Vec3,
}

impl Hop {
    /// Hộp rỗng (min = +∞, max = −∞): phần tử trung hoà của `gop`.
    pub const RONG: Hop = Hop { min: Vec3::INFINITY, max: Vec3::NEG_INFINITY };

    /// Hai hộp chồng nhau (kể cả chạm biên, như `lo <= hi` của Python).
    pub fn chong(&self, k: &Hop) -> bool {
        self.min.cmple(k.max).all() && self.max.cmpge(k.min).all()
    }

    /// Hộp của ba đỉnh.
    pub fn cua_tam(a: Vec3, b: Vec3, c: Vec3) -> Hop {
        Hop { min: a.min(b).min(c), max: a.max(b).max(c) }
    }

    /// Hộp nhỏ nhất chứa cả hai.
    pub fn gop(&self, k: &Hop) -> Hop {
        Hop { min: self.min.min(k.min), max: self.max.max(k.max) }
    }

    /// Hộp f32 BỌC NGOÀI hộp f64 (làm tròn min xuống, max lên): dùng làm pha rộng cho phép thử f64.
    pub fn bao_f64(min: DVec3, max: DVec3) -> Hop {
        let xuong = |x: f64| {
            let f = x as f32;
            if f as f64 > x { f.next_down() } else { f }
        };
        let len = |x: f64| {
            let f = x as f32;
            if (f as f64) < x { f.next_up() } else { f }
        };
        Hop {
            min: Vec3::new(xuong(min.x), xuong(min.y), xuong(min.z)),
            max: Vec3::new(len(max.x), len(max.y), len(max.z)),
        }
    }
}

/// Hộp bao từng tam giác.
pub fn hop_cac_tam(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Hop> {
    tam.iter().map(|t| Hop::cua_tam(dinh[t[0] as usize], dinh[t[1] as usize], dinh[t[2] as usize])).collect()
}

/// Nút cây: hộp + (con trái, con phải) nếu `so` = 0, hoặc lá = khoảng `thu_tu[dau .. dau + so]`.
#[derive(Clone, Debug, PartialEq)]
pub struct NutBvh {
    pub hop: Hop,
    pub trai: u32,
    pub phai: u32,
    pub dau: u32,
    pub so: u32,
}

/// Cây hộp bao của một tập tam giác. Nút 0 là gốc (cây rỗng khi không có tam giác).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bvh {
    pub nut: Vec<NutBvh>,
    /// Thứ tự tam giác ở lá.
    pub thu_tu: Vec<u32>,
    /// Hộp của từng tam giác (theo chỉ số tam giác gốc).
    pub hop_tam: Vec<Hop>,
}

impl Bvh {
    /// Dựng cây từ lưới.
    pub fn dung(dinh: &[Vec3], tam: &[[u32; 3]]) -> Bvh {
        Bvh::dung_tu_hop(hop_cac_tam(dinh, tam))
    }

    /// Dựng cây từ hộp từng tam giác (tất định: cùng đầu vào → cùng cây).
    pub fn dung_tu_hop(hop_tam: Vec<Hop>) -> Bvh {
        let n = hop_tam.len();
        let mut thu_tu: Vec<u32> = (0..n as u32).collect();
        let mut nut = Vec::with_capacity(2 * n / LA_TOI_DA + 2);
        if n == 0 {
            return Bvh { nut, thu_tu, hop_tam };
        }
        let tam_hop: Vec<Vec3> = hop_tam.iter().map(|h| (h.min + h.max) * 0.5).collect();
        let cho = NutBvh { hop: Hop::RONG, trai: 0, phai: 0, dau: 0, so: 0 };
        nut.push(cho.clone());
        let mut ngan = vec![(0usize, 0usize, n)];
        while let Some((k, dau, cuoi)) = ngan.pop() {
            let (mut hop, mut tb) = (Hop::RONG, Hop::RONG);
            for &i in &thu_tu[dau..cuoi] {
                hop = hop.gop(&hop_tam[i as usize]);
                let c = tam_hop[i as usize];
                tb = tb.gop(&Hop { min: c, max: c });
            }
            if cuoi - dau <= LA_TOI_DA {
                nut[k] = NutBvh { hop, trai: 0, phai: 0, dau: dau as u32, so: (cuoi - dau) as u32 };
                continue;
            }
            let r = tb.max - tb.min;
            let truc = if r.x >= r.y && r.x >= r.z { 0 } else if r.y >= r.z { 1 } else { 2 };
            let giua = (dau + cuoi) / 2;
            thu_tu[dau..cuoi].select_nth_unstable_by(giua - dau, |&a, &b| {
                tam_hop[a as usize][truc].total_cmp(&tam_hop[b as usize][truc]).then(a.cmp(&b))
            });
            let (t, p) = (nut.len(), nut.len() + 1);
            nut.push(cho.clone());
            nut.push(cho.clone());
            nut[k] = NutBvh { hop, trai: t as u32, phai: p as u32, dau: 0, so: 0 };
            ngan.push((p, giua, cuoi));
            ngan.push((t, dau, giua));
        }
        Bvh { nut, thu_tu, hop_tam }
    }

    /// Mọi cặp (i < j) tam giác có hộp bao chồng nhau, sắp từ điển.
    pub fn cap_chong(&self) -> Vec<(u32, u32)> {
        self.cap_chong_loc(|_, _| true)
    }

    /// Như `cap_chong` nhưng chỉ giữ cặp `loc(i, j)` = true (pha hẹp chạy ngay trong luồng truy vấn).
    pub fn cap_chong_loc<F: Fn(u32, u32) -> bool + Sync>(&self, loc: F) -> Vec<(u32, u32)> {
        let n = self.hop_tam.len();
        if n < NGUONG_SONG_SONG {
            return self.cap_trong_khoang(0, n, &loc);
        }
        let so_khuc = n.div_ceil(KHUC_VIEC);
        let so_luong = std::thread::available_parallelism().map_or(1, |x| x.get()).clamp(1, 32).min(so_khuc);
        let ke_tiep = AtomicUsize::new(0);
        let mut phan: Vec<(usize, Vec<(u32, u32)>)> = std::thread::scope(|s| {
            let tay: Vec<_> = (0..so_luong)
                .map(|_| {
                    s.spawn(|| {
                        let mut kq = Vec::new();
                        loop {
                            let k = ke_tiep.fetch_add(1, Ordering::Relaxed);
                            if k >= so_khuc {
                                break kq;
                            }
                            let (tu, den) = (k * KHUC_VIEC, ((k + 1) * KHUC_VIEC).min(n));
                            kq.push((k, self.cap_trong_khoang(tu, den, &loc)));
                        }
                    })
                })
                .collect();
            tay.into_iter().flat_map(|h| h.join().expect("luồng BVH hỏng")).collect()
        });
        phan.sort_unstable_by_key(|p| p.0);
        phan.into_iter().flat_map(|p| p.1).collect()
    }

    /// Cặp (i, j > i) với i ∈ [tu, den), đã sắp.
    fn cap_trong_khoang<F: Fn(u32, u32) -> bool>(&self, tu: usize, den: usize, loc: &F) -> Vec<(u32, u32)> {
        let mut kq = Vec::new();
        if self.nut.is_empty() {
            return kq;
        }
        let (mut ngan, mut mot) = (Vec::with_capacity(64), Vec::new());
        for i in tu..den {
            let h = self.hop_tam[i];
            mot.clear();
            ngan.push(0u32);
            while let Some(k) = ngan.pop() {
                let nd = &self.nut[k as usize];
                if !nd.hop.chong(&h) {
                    continue;
                }
                if nd.so == 0 {
                    ngan.push(nd.phai);
                    ngan.push(nd.trai);
                    continue;
                }
                for &j in &self.thu_tu[nd.dau as usize..(nd.dau + nd.so) as usize] {
                    if j as usize > i && self.hop_tam[j as usize].chong(&h) && loc(i as u32, j) {
                        mot.push(j);
                    }
                }
            }
            mot.sort_unstable();
            kq.extend(mot.iter().map(|&j| (i as u32, j)));
        }
        kq
    }
}

/// Bản vét cạn O(n²) để đối chiếu (cùng phép so `Hop::chong`), sắp từ điển.
pub fn cap_chong_vet_can(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let hop = hop_cac_tam(dinh, tam);
    let mut kq = Vec::new();
    for i in 0..hop.len() {
        for j in i + 1..hop.len() {
            if hop[i].chong(&hop[j]) {
                kq.push((i as u32, j as u32));
            }
        }
    }
    kq
}
