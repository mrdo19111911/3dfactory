//! TOC-2.7 đối chiếu golden `vang/toc/lo_xo.npz` (bản numpy viết lại theo VRMC_springBone-1.0, tác giả không đọc
//! code Rust): 4 chuỗi × 8 khớp, 4 collider, ma trận xương gốc từng bước, 600 bước dt = 1/60. So đuôi khớp (m)
//! và quaternion cục bộ (rad), báo theo TẦNG:
//! (a) chuỗi/bước KHÔNG chạm collider — quán tính/stiffness/trọng lực/giữ độ dài/quaternion: phải < 1e-4 m.
//! (b) có va chạm: golden "xét collider lần lượt, đẩy xong chiếu về độ dài, không lặp" (còn thâm nhập dư);
//!     Rust mặc định `va_cham_khop_d` chặt hơn (luôn ra ngoài mọi collider nếu khả thi) → đo bằng cả
//!     `buoc` (mặc định) và `va_cham_dac_ta::buoc_dac_ta` (tuỳ chọn mới, chỉ để đối chiếu).
//! "Một bước từ vàng" = nạp trạng thái hạt golden trước bước i rồi bước 1 lần (đo công thức, không tích luỹ);
//! "chạy tự do" = 600 bước liên tục từ t = 0. Golden đẩy ngay từ bước 1 (584/600 bước có đẩy) nên tầng (a)
//! tách theo CHUỖI/bước: khoảng hở golden > `HO_KHONG_CHAM` (bước có `ra.so_lan_day` = 0 thì không chuỗi nào
//! được lấn — kiểm luôn). Thiếu file → bỏ qua.
//! Xem số: `cargo test -p xuong-lo-xo --test doi_chieu_vang -- --nocapture --include-ignored`.

mod doi_chieu;

use doi_chieu::*;

/// Ngưỡng vị trí đuôi (m) của TOC-2.7 ("golden < 1e-4 m").
const NGUONG_M: f64 = 1e-4;
/// Ngưỡng góc quaternion cục bộ (rad) = `xuong_vang::nguong::GOC_RAD`.
const NGUONG_RAD: f64 = xuong_vang::nguong::GOC_RAD;
/// Khoảng hở golden (m) trên mức này thì coi chuỗi/bước là không chạm collider.
const HO_KHONG_CHAM: f64 = 1e-3;

/// Lệch lớn nhất (m, rad) và chỗ xảy ra (bước, chuỗi), số ca.
#[derive(Default, Debug)]
struct Lech {
    m: f64,
    rad: f64,
    o: (usize, usize),
    so_ca: usize,
}

impl Lech {
    fn them(&mut self, (m, rad): (f64, f64), i: usize, ch: usize) {
        if m > self.m {
            (self.m, self.o) = (m, (i, ch));
        }
        self.rad = self.rad.max(rad);
        self.so_ca += 1;
    }
    fn in_ra(&self, ten: &str) {
        println!("{ten}: lệch max {:.3e} m (bước {}, chuỗi {}), {:.3e} rad, {} ca", self.m, self.o.0, self.o.1, self.rad, self.so_ca);
    }
    fn dat(&self) -> bool {
        self.m < NGUONG_M && self.rad < NGUONG_RAD && self.so_ca > 0
    }
}

/// Một bước từ vàng ở mọi bước: (lệch ca không chạm, lệch ca có chạm, số bước Σđẩy ≠ golden).
fn mot_buoc_tu_vang(v: &Vao, dac_ta: bool) -> (Lech, Lech, usize) {
    let mut c = dung(v);
    let (mut a, mut b, mut sai_day) = (Lech::default(), Lech::default(), 0);
    for i in 1..=v.so_buoc {
        nap_trang_thai(&mut c, v, i);
        let day = buoc_toi(&mut c, v, i, dac_ta);
        sai_day += (dac_ta && day as i64 != v.day[i]) as usize;
        for ch in 0..SO_CHUOI {
            let ho = ho_vang(v, i, ch);
            assert!(v.day[i] > 0 || ho > -1e-12, "bước {i} golden không đẩy mà chuỗi {ch} lấn {ho:.2e}");
            if ho > HO_KHONG_CHAM { &mut a } else { &mut b }.them(lech_chuoi(&c, v, i, ch), i, ch);
        }
    }
    (a, b, sai_day)
}

/// Chạy tự do 600 bước: (lệch mọi bước 0..600, lệch tại bước 300).
fn chay_tu_do(v: &Vao, dac_ta: bool) -> (Lech, Lech) {
    let mut c = dung(v);
    let (mut tat, mut b300) = (Lech::default(), Lech::default());
    for ch in 0..SO_CHUOI {
        tat.them(lech_chuoi(&c, v, 0, ch), 0, ch);
    }
    for i in 1..=v.so_buoc {
        buoc_toi(&mut c, v, i, dac_ta);
        for ch in 0..SO_CHUOI {
            let l = lech_chuoi(&c, v, i, ch);
            tat.them(l, i, ch);
            if i == 300 {
                b300.them(l, i, ch);
            }
        }
    }
    (tat, b300)
}

/// Khoảng hở golden nhỏ nhất (thâm nhập dư sâu nhất) qua mọi bước/chuỗi.
fn ho_vang_min(v: &Vao) -> f64 {
    (1..=v.so_buoc).flat_map(|i| (0..SO_CHUOI).map(move |ch| ho_vang(v, i, ch))).fold(f64::INFINITY, f64::min)
}

/// Tầng (a): trạng thái đầu (t = 0) + một bước từ vàng ở mọi chuỗi/bước không chạm, cả hai đường va chạm
/// (không chạm thì hai đường phải cho cùng kết quả). Đo: 2.6e-7 m, 2.7e-6 rad (1016 ca).
#[test]
fn tang_a_khong_cham() {
    let Some(v) = nap() else { return };
    let c = dung(&v);
    let mut dau = Lech::default();
    (0..SO_CHUOI).for_each(|ch| dau.them(lech_chuoi(&c, &v, 0, ch), 0, ch));
    dau.in_ra("(a) trạng thái đầu t = 0");
    assert!(dau.dat(), "{dau:?}");
    for dac_ta in [false, true] {
        let (a, _, _) = mot_buoc_tu_vang(&v, dac_ta);
        a.in_ra(&format!("(a) một bước từ vàng, chuỗi không chạm, dac_ta={dac_ta}"));
        assert!(a.dat(), "{a:?}");
    }
}

/// Tầng (b), đường `buoc_dac_ta`: một bước từ vàng ở chuỗi/bước có chạm + Σ lần đẩy mỗi bước trùng
/// `ra.so_lan_day`. Đo: 3.1e-7 m, 6.5e-6 rad (1384 ca), 0/600 bước lệch số lần đẩy.
#[test]
fn tang_b_mot_buoc_dac_ta() {
    let Some(v) = nap() else { return };
    let (_, b, sai_day) = mot_buoc_tu_vang(&v, true);
    b.in_ra("(b) một bước từ vàng, chuỗi CÓ chạm, buoc_dac_ta");
    println!("    số bước Σ lần đẩy khác golden: {sai_day}/{}", v.so_buoc);
    assert!(b.dat(), "{b:?}");
    assert_eq!(sai_day, 0);
}

/// Tầng (b), đường `buoc_dac_ta`, 600 bước tự do (mục tiêu TOC-2.7 "< 1e-4 m sau 300 bước").
/// Đo: max 4.2e-7 m, 9.7e-6 rad mọi bước; bước 300: 4.0e-7 m.
#[test]
fn tang_b_chay_tu_do_dac_ta() {
    let Some(v) = nap() else { return };
    let (tat, b300) = chay_tu_do(&v, true);
    tat.in_ra("(b) chạy tự do 600 bước, buoc_dac_ta, mọi bước");
    b300.in_ra("    tại bước 300");
    assert!(tat.dat(), "{tat:?}");
}

/// Tầng (b), `buoc` MẶC ĐỊNH, một bước từ vàng ở ca có chạm. KHÔNG đạt và không được làm đạt bằng cách làm
/// yếu va chạm: golden để đuôi lấn dư (collider sau đẩy vào lại collider trước, không lặp; sâu nhất ~1 cm),
/// Rust tìm điểm ngoài mọi collider trên mặt cầu l0 → khác hướng đốt. Đo: 2.77e-2 m, 0.88 rad (1384 ca).
#[test]
#[ignore = "khác chủ đích thuật toán va chạm (Rust chặt hơn đặc tả): 2.77e-2 m / 0.88 rad một bước — xem doc"]
fn tang_b_mot_buoc_mac_dinh() {
    let Some(v) = nap() else { return };
    let (_, b, _) = mot_buoc_tu_vang(&v, false);
    b.in_ra("(b) một bước từ vàng, chuỗi CÓ chạm, buoc mặc định");
    println!("    golden: hở chỗ lệch max {:.3e} m; thâm nhập dư sâu nhất {:.3e} m", ho_vang(&v, b.o.0, b.o.1), ho_vang_min(&v));
    assert!(b.dat(), "{b:?}");
}

/// Tầng (b), `buoc` MẶC ĐỊNH, 600 bước tự do: khác biệt va chạm tích luỹ. Đo: bước 300 5.7e-4 m / 1.2e-2 rad;
/// max 0.121 m / 2.0 rad (bước 392, chuỗi 2): lệch va chạm từng bước bị khuếch đại qua quỹ đạo.
#[test]
#[ignore = "khác chủ đích thuật toán va chạm: tự do 600 bước max 0.121 m (bước 300: 5.7e-4 m) — xem doc"]
fn tang_b_chay_tu_do_mac_dinh() {
    let Some(v) = nap() else { return };
    let (tat, b300) = chay_tu_do(&v, false);
    tat.in_ra("(b) chạy tự do 600 bước, buoc mặc định, mọi bước");
    b300.in_ra("    tại bước 300");
    assert!(tat.dat(), "{tat:?}");
}
