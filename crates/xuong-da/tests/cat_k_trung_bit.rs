//! So `xuong_da::cat_k` (bản tối ưu) với bản THAM CHIẾU cũ (`cat_k_trung_bit/cu.rs`) TỪNG BIT: mọi trọng số (`to_bits`),
//! chỉ số xương, con trỏ CSR và ba số thống kê. Dữ liệu: giả ngẫu nhiên tất định nhiều cỡ + Antonia (k = 4, 6, 8)
//! nếu có golden. Kèm test `#[ignore]` đo thời gian (`-- --ignored --nocapture do_cat_k`).

mod chung_cor;
#[path = "cat_k_trung_bit/cu.rs"]
mod cu;

use chung_cor::*;
use xuong_da::cat_k as moi;
use xuong_kieu::khung::{LopXuong, Xuong};
use xuong_kieu::kieu::{BoKhung, Da, Mat4, Vec3};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f32 {
        (self.u() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn r(&mut self, n: usize) -> usize {
        (self.u() % n as u64) as usize
    }
}

fn khung_ngau(n: usize, g: &mut Rng) -> BoKhung {
    let lops = [LopXuong::Chinh, LopXuong::Chinh, LopXuong::Xoan, LopXuong::Sua, LopXuong::Mat, LopXuong::Mem];
    let xs = (0..n)
        .map(|i| {
            let q = glam::Quat::from_xyzw(g.f() - 0.5, g.f() - 0.5, g.f() - 0.5, g.f() + 0.3).normalize();
            let t = Vec3::new(g.f() * 0.3 - 0.15, i as f32 * 0.05 + g.f() * 0.02, g.f() * 0.1 - 0.05);
            Xuong { ten: format!("x{i}"), cha: if i == 0 { None } else { Some(g.r(i)) }, nghi: Mat4::from_rotation_translation(q, t), dai: 0.05 + g.f() * 0.2, lop: lops[g.r(6)] }
        })
        .collect();
    BoKhung::moi(xs, Vec::new()).unwrap()
}

/// `kieu`: 0 trọng số ngẫu nhiên, 1 bằng nhau, 2 có trọng số 0.
fn da_ngau(n: usize, so_dinh: usize, max_m: usize, g: &mut Rng) -> Da {
    let mut d = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for v in 0..so_dinh {
        let m = if v % 11 == 3 { 0 } else { 1 + g.r(max_m) };
        let mut xs: Vec<u32> = Vec::new();
        while xs.len() < m.min(n + 2) {
            let b = g.r(n + 2) as u32; // n.. = xương ngoài khung
            if !xs.contains(&b) {
                xs.push(b);
            }
        }
        let kieu = v % 3;
        let mut ws: Vec<f32> = xs.iter().map(|_| 0.02 + g.f()).collect();
        if kieu == 1 {
            ws.iter_mut().for_each(|w| *w = 1.0);
        }
        if kieu == 2 && ws.len() > 2 {
            let l = ws.len();
            ws[l - 1] = 0.0;
            ws[l - 2] = 0.0;
        }
        let t: f32 = ws.iter().sum();
        ws.iter_mut().for_each(|w| *w /= t);
        let mut ix: Vec<usize> = (0..xs.len()).collect();
        ix.sort_by(|&a, &b| ws[b].total_cmp(&ws[a]));
        for i in ix {
            d.xuong.push(xs[i]);
            d.trong_so.push(ws[i]);
        }
        d.con_tro.push(d.xuong.len() as u32);
    }
    d
}

fn so_bit(a: &(Da, xuong_da::cat_k::ThongKeCat), b: &(Da, cu::ThongKeCat), ten: &str) {
    assert_eq!(a.0.con_tro, b.0.con_tro, "{ten}: con_tro");
    assert_eq!(a.0.xuong, b.0.xuong, "{ten}: xuong");
    assert_eq!(a.0.trong_so.len(), b.0.trong_so.len(), "{ten}: số w");
    for (i, (x, y)) in a.0.trong_so.iter().zip(&b.0.trong_so).enumerate() {
        assert_eq!(x.to_bits(), y.to_bits(), "{ten}: w[{i}] {x} vs {y}");
    }
    let (s, t) = (&a.1, &b.1);
    assert_eq!((s.mat_max.to_bits(), s.don_max.to_bits(), s.bo_max.to_bits()), (t.mat_max.to_bits(), t.don_max.to_bits(), t.bo_max.to_bits()), "{ten}: thống kê");
}

fn cu_ch(c: &xuong_da::cat_k::CauHinh) -> cu::CauHinh {
    cu::CauHinh { so_mau: c.so_mau, goc: c.goc, doi: c.doi, ban_kinh_do: c.ban_kinh_do, lech_f: c.lech_f, ti_le_hoat: c.ti_le_hoat, minimax: c.minimax, hat: c.hat }
}

fn so(da: &Da, kh: &BoKhung, k: usize, ch: &xuong_da::cat_k::CauHinh, dinh: Option<&[Vec3]>, ten: &str) {
    let a = moi::cat_k_voi_dinh(da, kh, k, ch, dinh);
    let b = cu::cat_k_voi_dinh(da, kh, k, &cu_ch(ch), dinh);
    so_bit(&a, &b, ten);
}

/// Dữ liệu giả: số xương 1…16/đỉnh, k = 1…8, w bằng nhau/0/hàng rỗng, nhiều cỡ khung.
#[test]
fn gia_ngau_trung_bit() {
    let mut ca = 0;
    for (si, &(n, so_dinh, max_m)) in [(6usize, 30usize, 6usize), (20, 40, 10), (40, 40, 16), (12, 25, 16), (3, 12, 5)].iter().enumerate() {
        let mut g = Rng(0xABC0 + si as u64);
        let kh = khung_ngau(n, &mut g);
        let da = da_ngau(n, so_dinh, max_m, &mut g);
        let ch = xuong_da::cat_k::CauHinh { so_mau: 12, ..Default::default() };
        for k in 0..=8 {
            so(&da, &kh, k, &ch, None, &format!("gia{si} k{k}"));
            ca += 1;
        }
    }
    println!("trùng bit {ca} ca");
}

/// Cấu hình khác: trung bình (minimax = false), số mẫu/hạt khác, có toạ độ đỉnh thật.
#[test]
fn cau_hinh_khac_trung_bit() {
    let mut g = Rng(77);
    let kh = khung_ngau(24, &mut g);
    let da = da_ngau(24, 36, 14, &mut g);
    let dinh: Vec<Vec3> = (0..36).map(|_| Vec3::new(g.f() * 0.4 - 0.2, g.f() * 1.2, g.f() * 0.2)).collect();
    let d0 = xuong_da::cat_k::CauHinh::default();
    for (i, ch) in [
        xuong_da::cat_k::CauHinh { so_mau: 7, minimax: false, ..d0 },
        xuong_da::cat_k::CauHinh { so_mau: 20, hat: 12345, ti_le_hoat: 0.9, ..d0 },
        xuong_da::cat_k::CauHinh { so_mau: 1, ..d0 },
        xuong_da::cat_k::CauHinh { so_mau: 0, ..d0 },
        xuong_da::cat_k::CauHinh { so_mau: 9, ban_kinh_do: 0.0, lech_f: 0.0, ..d0 },
    ]
    .iter()
    .enumerate()
    {
        for k in [1, 3, 4, 6] {
            so(&da, &kh, k, ch, None, &format!("ch{i} k{k}"));
            so(&da, &kh, k, ch, Some(&dinh), &format!("ch{i} dinh k{k}"));
        }
    }
}

/// Antonia + phụ (174 xương): k = 4, 6, 8, cấu hình mặc định.
#[test]
fn antonia_trung_bit() {
    let Some(a) = antonia_phu() else {
        println!("BỎ QUA: thiếu golden phu_antonia");
        return;
    };
    let da = a.nv.da.as_ref().unwrap();
    for k in [4, 6, 8] {
        so(da, &a.nv.khung, k, &Default::default(), None, &format!("antonia k{k}"));
    }
}

fn nhanh_nhat(mut f: impl FnMut()) -> f64 {
    (0..5).map(|_| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 }).fold(f64::INFINITY, f64::min)
}

/// Đo (release): `cargo test --release -p xuong-da --test cat_k_trung_bit -- --ignored --nocapture do_cat_k`.
#[test]
#[ignore = "đo thời gian cat_k, chạy tay: --release -- --ignored --nocapture"]
fn do_cat_k() {
    let mut g = Rng(0x77);
    let kh = khung_ngau(40, &mut g);
    let da = da_ngau(40, 77, 12, &mut g);
    let ms = nhanh_nhat(|| { std::hint::black_box(xuong_da::cat_k::cat_k(&da, &kh, 4)); });
    println!("DO cat_k_ms_77_dinh={ms:.3}");
    if let Some(a) = antonia_phu() {
        let da = a.nv.da.as_ref().unwrap();
        let ms = nhanh_nhat(|| { std::hint::black_box(xuong_da::cat_k::cat_k(da, &a.nv.khung, 4)); });
        println!("DO cat_k_ms_antonia_k4={ms:.3}");
    }
}
