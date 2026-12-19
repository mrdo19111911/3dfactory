//! Mipmap CPU và thu nhỏ ảnh bằng lọc hộp theo diện tích.
//!
//! Lọc trên giá trị byte đã lưu (không đổi sRGB → tuyến tính, không nhân trước alpha). Cạnh lẻ: mỗi điểm
//! đích lấy trung bình có trọng số theo phần diện tích phủ lên điểm nguồn, nên trung bình toàn ảnh được giữ
//! ở mọi mức. Giữa các mức giữ số thực, chỉ làm tròn khi xuất ra byte.

use xuong_kieu::vat_lieu::AnhRgba8;

/// Trọng số lấy mẫu lại 1 chiều từ `n` xuống `m` điểm (m ≤ n): mỗi điểm đích là danh sách (nguồn, trọng số).
fn trong_so(n: usize, m: usize) -> Vec<Vec<(usize, f32)>> {
    let s = n as f64 / m as f64;
    (0..m)
        .map(|i| {
            let (a, b) = (i as f64 * s, (i + 1) as f64 * s);
            let (dau, cuoi) = (a.floor() as usize, (b.ceil() as usize).min(n));
            (dau..cuoi)
                .filter_map(|j| {
                    let phu = b.min(j as f64 + 1.0) - a.max(j as f64);
                    (phu > 1e-12).then_some((j, (phu / s) as f32))
                })
                .collect()
        })
        .collect()
}

/// Lấy mẫu lại ảnh số thực 4 kênh (w×h) về nw×nh (nw ≤ w, nh ≤ h): ngang trước rồi dọc.
fn lay_mau(src: &[f32], w: usize, h: usize, nw: usize, nh: usize) -> Vec<f32> {
    let tsx = trong_so(w, nw);
    let mut ngang = vec![0f32; nw * h * 4];
    for y in 0..h {
        let dong = &src[y * w * 4..(y + 1) * w * 4];
        for (x, ts) in tsx.iter().enumerate() {
            let o = &mut ngang[(y * nw + x) * 4..(y * nw + x) * 4 + 4];
            for &(j, t) in ts {
                for k in 0..4 {
                    o[k] += dong[j * 4 + k] * t;
                }
            }
        }
    }
    let tsy = trong_so(h, nh);
    let mut ra = vec![0f32; nw * nh * 4];
    for (y, ts) in tsy.iter().enumerate() {
        let o = &mut ra[y * nw * 4..(y + 1) * nw * 4];
        for &(j, t) in ts {
            let d = &ngang[j * nw * 4..(j + 1) * nw * 4];
            for (oi, di) in o.iter_mut().zip(d) {
                *oi += di * t;
            }
        }
    }
    ra
}

fn ra_byte(f: &[f32], rong: u32, cao: u32, srgb: bool) -> AnhRgba8 {
    let dl = f.iter().map(|v| v.round().clamp(0.0, 255.0) as u8).collect();
    AnhRgba8 { rong, cao, dl, srgb }
}

/// Chuỗi mipmap: mức 0 là ảnh gốc, mỗi mức sau cạnh = max(1, cạnh/2) tới 1×1.
/// Số mức = floor(log2(max(W,H))) + 1. Ảnh rỗng hoặc sai bất biến → chỉ trả lại bản sao ảnh gốc.
pub fn mipmap(a: &AnhRgba8) -> Vec<AnhRgba8> {
    let mut ra = vec![a.clone()];
    let (mut w, mut h) = (a.rong as usize, a.cao as usize);
    if w == 0 || h == 0 || a.dl.len() != w * h * 4 {
        return ra;
    }
    let mut f: Vec<f32> = a.dl.iter().map(|&v| v as f32).collect();
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        f = lay_mau(&f, w, h, nw, nh);
        (w, h) = (nw, nh);
        ra.push(ra_byte(&f, w as u32, h as u32, a.srgb));
    }
    ra
}

/// Thu nhỏ để cạnh dài ≤ `canh_toi_da` (giữ tỉ lệ, mỗi cạnh ≥ 1). Ảnh đã nhỏ hơn → bản sao.
pub fn thu_nho(a: &AnhRgba8, canh_toi_da: u32) -> AnhRgba8 {
    let canh = canh_toi_da.max(1) as u64;
    let lon = a.rong.max(a.cao) as u64;
    if lon <= canh || a.dl.len() != a.rong as usize * a.cao as usize * 4 {
        return a.clone();
    }
    let co = |v: u32| ((v as u64 * canh + lon / 2) / lon).clamp(1, canh) as usize;
    let (nw, nh) = (co(a.rong), co(a.cao));
    let f: Vec<f32> = a.dl.iter().map(|&v| v as f32).collect();
    let g = lay_mau(&f, a.rong as usize, a.cao as usize, nw, nh);
    ra_byte(&g, nw as u32, nh as u32, a.srgb)
}
