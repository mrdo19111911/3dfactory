//! Gói sửa VAI-3.5 cho proxy (VAI-3.2): (1) proxy CHUYỂN ĐỘNG CỨNG → lưới đẹp phải theo đúng (< 1 mm; lỗi cũ
//! 8,56 mm ở một bộ thật do pháp tuyến đỉnh proxy triệt tiêu ở chỗ gập kín — tái hiện bằng "sách khép");
//! (2) lưới trước đây trả Err "kẹt": lưới gập/chồng bất đối xứng, lưới nhiều mảnh vụn → nay có proxy, lệch nghỉ
//! < 1 mm. Dữ liệu tổng hợp, xác định.

use xuong_kieu::kieu::{Mat4, Quat, Vec3};
use xuong_vai::kieu::{LoaiManh, Manh};
use xuong_vai::proxy::{ap_proxy, lech_nghi, thu_dung_proxy};

/// Lưới chữ nhật (nu × nv ô, 2 tam giác/ô) theo hàm tham số.
fn tam_luoi(nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vec3) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = vec![];
    for j in 0..=nv {
        for i in 0..=nu {
            d.push(f(i as f32 / nu as f32, j as f32 / nv as f32));
        }
    }
    let (mut t, w) = (vec![], nu as u32 + 1);
    for j in 0..nv as u32 {
        for i in 0..nu as u32 {
            let a = j * w + i;
            t.push([a, a + 1, a + w]);
            t.push([a + 1, a + w + 1, a + w]);
        }
    }
    (d, t)
}

/// Sách khép: hai trang chung gáy, trang 2 mở góc `goc` rất nhỏ (gáy: pháp tuyến hai trang gần triệt tiêu),
/// gợn 6 mm dưới cỡ ô proxy (lưới đẹp cách proxy vài mm), đặt xa gốc ~2 m.
fn sach(goc: f32) -> Manh {
    let o = Vec3::new(1.2, 1.4, 0.5);
    let gon = |x: f32, z: f32| 0.006 * (x * 420.0).sin() * (z * 380.0).cos() * (x * 30.0).min(1.0);
    let (mut d, t1) = tam_luoi(100, 50, |u, v| o + Vec3::new(u * 0.3, gon(u * 0.3, v * 0.3), v * 0.3));
    let mut map = vec![0u32; d.len()];
    for j in 0..=50u32 {
        for i in 0..=100u32 {
            let k = (j * 101 + i) as usize;
            map[k] = if i == 0 { k as u32 } else { d.len() as u32 };
            if i > 0 {
                let (x, z) = (i as f32 / 100.0 * 0.3, j as f32 / 50.0 * 0.3);
                d.push(o + Vec3::new(x, -goc * x + gon(x, z), z));
            }
        }
    }
    let mut tam = t1.clone();
    tam.extend(t1.iter().map(|x| [map[x[0] as usize], map[x[2] as usize], map[x[1] as usize]]));
    Manh { ten: "sach".into(), dinh: d, tam, loai: LoaiManh::Rong, ..Default::default() }
}

/// Sai lớn nhất (m) giữa lưới đẹp dựng từ proxy xoay + dời và xoay + dời của lưới đẹp nghỉ.
fn sai_cung(m: &Manh) -> f32 {
    let (p, _) = thu_dung_proxy(m, 5000).unwrap();
    let nghi = ap_proxy(&p, &p.dinh);
    let mut sai = 0f32;
    for (k, q) in [Quat::from_rotation_y(1.0), Quat::from_axis_angle(Vec3::new(0.3, -0.8, 0.52).normalize(), 2.3), Quat::from_rotation_x(3.0)].iter().enumerate() {
        let h = Mat4::from_rotation_translation(*q, Vec3::new(0.3, -0.2 * k as f32, 0.5));
        let pd: Vec<Vec3> = p.dinh.iter().map(|&x| h.transform_point3(x)).collect();
        for (a, b) in ap_proxy(&p, &pd).iter().zip(&nghi) {
            let l = a.distance(h.transform_point3(*b));
            sai = if l.is_nan() { f32::NAN } else { sai.max(l) };
        }
    }
    sai
}

#[test]
fn proxy_chuyen_dong_cung_luoi_dep_theo_dung() {
    // Trước sửa: 1,76 / 0,87 / 1,24 / 1,55 mm.
    for goc in [1.2e-4f32, 1e-4, 8e-5, 6e-5] {
        let s = sai_cung(&sach(goc));
        assert!(s < 1e-4, "sách góc {goc}: sai {} mm", s * 1e3);
    }
}

struct R(u64);
impl R {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Lưới phẳng bất đối xứng (u³, √v) rung ±0,4 ô theo tham số → ~16 % tam giác lật (gập/chồng), như ca kiểm.
fn gap_chong(nx: usize, ny: usize) -> Manh {
    let mut r = R(0x3232_99);
    let (mut d, mut t) = tam_luoi(nx, ny, |u, v| Vec3::new(u * u * u, v.sqrt(), 0.0));
    let w = nx + 1;
    for (k, p) in d.iter_mut().enumerate() {
        let (i, j) = (k % w, k / w);
        if i > 0 && i < nx && j > 0 && j < ny {
            (p.x, p.y) = (p.x + (r.f() - 0.5) * 0.8 / nx as f32, p.y + (r.f() - 0.5) * 0.8 / ny as f32);
        }
        p.z = 0.05 * (6.0 * p.x).sin() * (5.0 * p.y).cos();
    }
    for (q, x) in t.chunks_mut(2).enumerate() {
        if q % 3 == 0 {
            let (a, b, c, e) = (x[0][0], x[0][1], x[0][2], x[1][1]);
            (x[0], x[1]) = ([a, b, e], [a, e, c]);
        }
    }
    Manh { ten: "gap_chong".into(), dinh: d, tam: t, ..Default::default() }
}

/// Tấm 120 × 60 + `so` tam giác vụn rời (mỗi cái một mảnh, cạnh 2 mm) rải phía trên.
fn tam_va_vun(so: usize) -> Manh {
    let (mut d, mut t) = tam_luoi(120, 60, |u, v| Vec3::new(u * 0.6, 0.0, v * 0.3));
    let mut r = R(77);
    for _ in 0..so {
        let o = Vec3::new(r.f() * 0.6, 0.01 + r.f() * 0.02, r.f() * 0.3);
        let n = d.len() as u32;
        d.extend([o, o + Vec3::new(0.002, 0.0, 0.0), o + Vec3::new(0.0, 0.0, 0.002)]);
        t.push([n, n + 2, n + 1]);
    }
    Manh { ten: "vun".into(), dinh: d, tam: t, ..Default::default() }
}

#[test]
fn luoi_truoc_day_ket_nay_co_proxy() {
    for m in [gap_chong(220, 160), tam_va_vun(400), tam_va_vun(1800)] {
        let (p, bc) = thu_dung_proxy(&m, 5000).unwrap_or_else(|e| panic!("{}: {e}", m.ten));
        assert!(p.dinh.len() <= 5000, "{}: proxy {} đỉnh", m.ten, p.dinh.len());
        let l = lech_nghi(&m, &p);
        assert!(l < 1e-3, "{}: lệch nghỉ {} mm", m.ten, l * 1e3);
        println!("{}: {} đỉnh → proxy {}; lệch nghỉ {:.4} mm; {:?}", m.ten, m.dinh.len(), p.dinh.len(), l * 1e3, bc.canh_bao());
    }
    // Lưới lặp lại từng bit.
    let (a, b) = (thu_dung_proxy(&tam_va_vun(1800), 5000).unwrap().0, thu_dung_proxy(&tam_va_vun(1800), 5000).unwrap().0);
    assert_eq!((a.dinh, a.tam), (b.dinh, b.tam));
}
