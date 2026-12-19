//! KIỂM ĐỘC LẬP (hạt riêng): `xuong_da::cat_k` mới so với bản tham chiếu cũ `cu`, từng bit (w, xương, CSR, thống kê).
//! Ca: 1…20 xương/đỉnh, k 1…8, w trùng nhau / 1e-30 / 0 / ngẫu nhiên. Thêm: chạy lại, chạy từ nhiều luồng ngoài,
//! và in băm kết quả (để so giữa các số lõi CPU khác nhau, xem `bam_tat_dinh`).
#[path = "cat_k_trung_bit/cu.rs"]
mod cu;

use xuong_da::cat_k as moi;
use xuong_kieu::khung::{LopXuong, Xuong};
use xuong_kieu::kieu::{BoKhung, Da, Mat4, Vec3};

struct R(u64);
impl R {
    fn u(&mut self) -> u64 { // xorshift64* (khác splitmix của tác giả)
        self.0 ^= self.0 >> 12; self.0 ^= self.0 << 25; self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn f(&mut self) -> f32 { (self.u() >> 40) as f32 / 16777216.0 }
    fn r(&mut self, n: usize) -> usize { ((self.u() >> 11) % n as u64) as usize }
}

fn khung(n: usize, g: &mut R) -> BoKhung {
    let lops = [LopXuong::Chinh, LopXuong::Chinh, LopXuong::Chinh, LopXuong::Xoan, LopXuong::Sua, LopXuong::Mem];
    let xs = (0..n).map(|i| {
        let q = glam::Quat::from_xyzw(g.f() - 0.4, g.f() - 0.6, g.f() - 0.5, g.f() + 0.5).normalize();
        let t = Vec3::new(g.f() * 0.2 - 0.1, 0.03 + g.f() * 0.1, g.f() * 0.2 - 0.1);
        Xuong { ten: format!("b{i}"), cha: if i == 0 { None } else { Some(g.r(i)) }, nghi: Mat4::from_rotation_translation(q, t), dai: 0.03 + g.f() * 0.3, lop: lops[g.r(6)] }
    }).collect();
    BoKhung::moi(xs, Vec::new()).unwrap()
}

fn da(n: usize, so_dinh: usize, g: &mut R) -> Da {
    let mut d = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for _ in 0..so_dinh {
        let m = 1 + g.r(20.min(n + 3));
        let mut xs: Vec<u32> = Vec::new();
        while xs.len() < m {
            let b = g.r(n + 3) as u32;
            if !xs.contains(&b) { xs.push(b); }
        }
        let mut ws: Vec<f32> = match g.r(5) {
            0 => vec![1.0; m],
            1 => (0..m).map(|i| if i == 0 { 1.0 } else { 1e-30 }).collect(),
            2 => (0..m).map(|_| if g.r(3) == 0 { 0.0 } else { 0.01 + g.f() }).collect(),
            3 => (0..m).map(|_| 1e-30 * (1.0 + g.f())).collect(),
            _ => (0..m).map(|_| 0.001 + g.f()).collect(),
        };
        let t: f32 = ws.iter().sum();
        if t > 0.0 { ws.iter_mut().for_each(|w| *w /= t); } else { ws.iter_mut().for_each(|w| *w = 1.0 / m as f32); }
        let mut ix: Vec<usize> = (0..m).collect();
        ix.sort_by(|&a, &b| ws[b].total_cmp(&ws[a]));
        for i in ix { d.xuong.push(xs[i]); d.trong_so.push(ws[i]); }
        d.con_tro.push(d.xuong.len() as u32);
    }
    d
}

type Ra = (Da, moi::ThongKeCat);
fn bam(r: &Ra) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut dua = |v: u64| { h = (h ^ v).wrapping_mul(0x100_0000_01b3); };
    r.0.con_tro.iter().for_each(|&c| dua(c as u64));
    r.0.xuong.iter().for_each(|&c| dua(c as u64));
    r.0.trong_so.iter().for_each(|w| dua(w.to_bits() as u64));
    [r.1.mat_max, r.1.don_max, r.1.bo_max].iter().for_each(|w| dua(w.to_bits() as u64));
    h
}

fn cung(a: &Ra, b: &(Da, cu::ThongKeCat), ten: &str) {
    assert_eq!(a.0.con_tro, b.0.con_tro, "{ten}: CSR");
    assert_eq!(a.0.xuong, b.0.xuong, "{ten}: xuong");
    assert_eq!(a.0.trong_so.len(), b.0.trong_so.len(), "{ten}: số w");
    for (i, (x, y)) in a.0.trong_so.iter().zip(&b.0.trong_so).enumerate() {
        assert_eq!(x.to_bits(), y.to_bits(), "{ten}: w[{i}]");
    }
    let (s, t) = (&a.1, &b.1);
    assert_eq!([s.mat_max.to_bits(), s.don_max.to_bits(), s.bo_max.to_bits()], [t.mat_max.to_bits(), t.don_max.to_bits(), t.bo_max.to_bits()], "{ten}: thống kê");
}

fn ch_cu(c: &moi::CauHinh) -> cu::CauHinh {
    cu::CauHinh { so_mau: c.so_mau, goc: c.goc, doi: c.doi, ban_kinh_do: c.ban_kinh_do, lech_f: c.lech_f, ti_le_hoat: c.ti_le_hoat, minimax: c.minimax, hat: c.hat }
}

/// 240 ca: mỗi ca = 1 khung + 4 đỉnh, k = 1…8 xoay vòng, cấu hình đổi theo ca.
fn cac_ca() -> Vec<(BoKhung, Da, usize, moi::CauHinh)> {
    let mut g = R(0xD1CE_F00D_1234_5678);
    (0..240).map(|c| {
        let n = 1 + g.r(24);
        let kh = khung(n, &mut g);
        let d = da(n, 4, &mut g);
        let ch = moi::CauHinh { so_mau: 1 + g.r(14), hat: g.u(), minimax: c % 5 != 4, ban_kinh_do: if c % 7 == 0 { 0.0 } else { 0.05 }, ..Default::default() };
        (kh, d, 1 + c % 8, ch)
    }).collect()
}

#[test]
fn ngau_hat_rieng_trung_bit_240_ca() {
    let ca = cac_ca();
    let mut co_cat = 0;
    for (i, (kh, d, k, ch)) in ca.iter().enumerate() {
        let a = moi::cat_k_voi_dinh(d, kh, *k, ch, None);
        let b = cu::cat_k_voi_dinh(d, kh, *k, &ch_cu(ch), None);
        cung(&a, &b, &format!("ca{i} k{k}"));
        co_cat += (0..d.so_dinh()).filter(|&v| d.hang(v).0.len() > *k).count();
    }
    println!("KIEM ca={} hang_bi_cat={co_cat}", ca.len());
    assert!(co_cat > 300, "quá ít hàng thật sự bị cắt: {co_cat}");
}

#[test]
fn chay_lai_va_nhieu_luong_ngoai_trung_bit() {
    let ca = std::sync::Arc::new(cac_ca());
    let tham: Vec<u64> = ca.iter().map(|(kh, d, k, ch)| bam(&moi::cat_k_voi_dinh(d, kh, *k, ch, None))).collect();
    let hs: Vec<_> = (0..4).map(|_| { let ca = ca.clone(); std::thread::spawn(move || ca.iter().map(|(kh, d, k, ch)| bam(&moi::cat_k_voi_dinh(d, kh, *k, ch, None))).collect::<Vec<u64>>()) }).collect();
    for h in hs { assert_eq!(h.join().unwrap(), tham); }
}

/// In băm tổng; chạy dưới số lõi khác nhau (ProcessorAffinity) → phải ra cùng số.
#[test]
fn bam_tat_dinh() {
    let h = cac_ca().iter().fold(0u64, |a, (kh, d, k, ch)| a.rotate_left(7) ^ bam(&moi::cat_k_voi_dinh(d, kh, *k, ch, None)));
    println!("BAM_TONG={h:016x}");
}

/// Lưới lớn (300 đỉnh) để bể luồng thật sự chia khối: mới (song song) vs cũ (tuần tự).
#[test]
fn luoi_lon_song_song_trung_bit() {
    let mut g = R(0xFACE_B00C_0000_0001);
    let kh = khung(30, &mut g);
    let d = da(30, 300, &mut g);
    for k in [2, 4, 6] {
        let ch = moi::CauHinh { so_mau: 6, ..Default::default() };
        cung(&moi::cat_k_voi_dinh(&d, &kh, k, &ch, None), &cu::cat_k_voi_dinh(&d, &kh, k, &ch_cu(&ch), None), &format!("lon k{k}"));
    }
}
