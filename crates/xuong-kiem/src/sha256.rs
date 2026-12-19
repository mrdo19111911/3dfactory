//! SHA-256 thuần Rust (FIPS 180-4), không crate ngoài — dùng cho KIEM-1.4 (so băm file nguồn của golden).
//! Xử lý theo khối 64 byte; băm file đọc theo đệm 1 MiB, không nạp cả file.

use std::io::Read;
use std::path::Path;

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01,
    0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
    0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
    0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08,
    0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const H0: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];

/// Một khối 64 byte vào trạng thái `h`.
fn khoi(h: &mut [u32; 8], b: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, c) in b.chunks_exact(4).enumerate() {
        w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let [mut a, mut b_, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ (!e & g);
        let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let t2 = s0.wrapping_add((a & b_) ^ (a & c) ^ (b_ & c));
        (hh, g, f, e, d, c, b_, a) = (g, f, e, d.wrapping_add(t1), c, b_, a, t1.wrapping_add(t2));
    }
    for (x, y) in h.iter_mut().zip([a, b_, c, d, e, f, g, hh]) {
        *x = x.wrapping_add(y);
    }
}

/// Bộ băm theo dòng: `cap_nhat` nhiều lần rồi `xong`.
pub struct Sha256 {
    h: [u32; 8],
    dem: [u8; 64],
    n_dem: usize,
    tong: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Sha256 { h: H0, dem: [0; 64], n_dem: 0, tong: 0 }
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Self::default()
    }

    /// Nạp thêm dữ liệu.
    pub fn cap_nhat(&mut self, mut d: &[u8]) {
        self.tong += d.len() as u64;
        if self.n_dem > 0 {
            let can = (64 - self.n_dem).min(d.len());
            self.dem[self.n_dem..self.n_dem + can].copy_from_slice(&d[..can]);
            self.n_dem += can;
            d = &d[can..];
            if self.n_dem < 64 {
                return;
            }
            let b = self.dem;
            khoi(&mut self.h, &b);
            self.n_dem = 0;
        }
        let (khoi_nguyen, du) = d.as_chunks::<64>();
        for b in khoi_nguyen {
            khoi(&mut self.h, b);
        }
        self.dem[..du.len()].copy_from_slice(du);
        self.n_dem = du.len();
    }

    /// Kết thúc, trả 32 byte băm.
    pub fn xong(mut self) -> [u8; 32] {
        let bit = self.tong.wrapping_mul(8);
        let mut dem_them = [0u8; 72];
        dem_them[0] = 0x80;
        let them = if self.n_dem < 56 { 56 - self.n_dem } else { 120 - self.n_dem };
        dem_them[them..them + 8].copy_from_slice(&bit.to_be_bytes());
        let tong = self.tong;
        self.cap_nhat(&dem_them[..them + 8]);
        self.tong = tong;
        let mut ra = [0u8; 32];
        for (o, x) in ra.chunks_exact_mut(4).zip(self.h) {
            o.copy_from_slice(&x.to_be_bytes());
        }
        ra
    }
}

/// 32 byte → 64 ký tự hex chữ thường.
pub fn hex(b: &[u8; 32]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Băm một mảng byte → hex.
pub fn bam_byte(d: &[u8]) -> String {
    let mut s = Sha256::new();
    s.cap_nhat(d);
    hex(&s.xong())
}

/// Băm một file (đọc theo đệm 1 MiB) → hex.
pub fn bam_tep(duong: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(duong)?;
    let mut dem = vec![0u8; 1 << 20];
    let mut s = Sha256::new();
    loop {
        let n = f.read(&mut dem)?;
        if n == 0 {
            return Ok(hex(&s.xong()));
        }
        s.cap_nhat(&dem[..n]);
    }
}

#[cfg(test)]
#[path = "sha256_thu.rs"]
mod thu;
