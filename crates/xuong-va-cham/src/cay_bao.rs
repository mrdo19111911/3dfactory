//! Cây hộp bao (BVH nhị phân, hộp AABB) cho truy vấn tam giác gần nhất của `KcLuoi` (TOC-1.4, gói sửa).
//! Thay lưới băm đều: cận dưới là khoảng cách 3D THẬT tới hộp nút, duyệt nút gần trước, cắt tỉa khi cận
//! dưới² > tốt nhất² (có biên an toàn làm tròn). Kết quả trùng từng bit với vét cạn: mọi tam giác có d² ≤
//! tốt nhất đều được xét, hoà → chỉ số tam giác nhỏ hơn. Dựng xác định: chia trung vị theo trục dài nhất
//! của hộp trọng tâm, so sánh (toạ độ, chỉ số) — thứ tự toàn phần, không phụ thuộc HashMap.

use crate::kieu::Vec3;
use crate::tam_giac::diem_gan_tam_giac;

/// Số tam giác tối đa mỗi lá.
const LA_TOI_DA: usize = 4;

/// Nút: `so > 0` → lá chứa tam giác [dau, dau + so) (theo thứ tự lá); `so = 0` → con là `dau`, `dau + 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Nut {
    lo: Vec3,
    hi: Vec3,
    dau: u32,
    so: u32,
}

/// Kết quả gần nhất: (khoảng cách², tam giác gốc, điểm, toạ độ trọng tâm).
pub(crate) type GanNhat = (f32, u32, Vec3, Vec3);

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CayBao {
    nut: Vec<Nut>,
    /// Ba đỉnh mỗi tam giác, chép theo thứ tự lá (đọc liền, không gián tiếp qua chỉ số).
    ba_dinh: Vec<[Vec3; 3]>,
    /// Chỉ số tam giác gốc theo thứ tự lá.
    goc: Vec<u32>,
}

impl CayBao {
    pub(crate) fn dung(dinh: &[Vec3], tam: &[[u32; 3]]) -> CayBao {
        let ba: Vec<[Vec3; 3]> = tam.iter().map(|t| t.map(|i| dinh[i as usize])).collect();
        let trong: Vec<Vec3> = ba.iter().map(|b| (b[0] + b[1] + b[2]) / 3.0).collect();
        let mut ds: Vec<u32> = (0..tam.len() as u32).collect();
        let mut cay = CayBao::default();
        if !ds.is_empty() {
            cay.nut.push(Nut::default());
            cay.dung_nut(0, &mut ds, 0, &ba, &trong);
        }
        cay.ba_dinh = ds.iter().map(|&i| ba[i as usize]).collect();
        cay.goc = ds;
        cay
    }

    /// Dựng nút `i` cho đoạn `ds` (bắt đầu ở vị trí `dau` trong thứ tự lá).
    fn dung_nut(&mut self, i: usize, ds: &mut [u32], dau: usize, ba: &[[Vec3; 3]], trong: &[Vec3]) {
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        let (mut tlo, mut thi) = (lo, hi);
        for &t in ds.iter() {
            for v in ba[t as usize] {
                lo = lo.min(v);
                hi = hi.max(v);
            }
            tlo = tlo.min(trong[t as usize]);
            thi = thi.max(trong[t as usize]);
        }
        if ds.len() <= LA_TOI_DA {
            self.nut[i] = Nut { lo, hi, dau: dau as u32, so: ds.len() as u32 };
            return;
        }
        let co = thi - tlo;
        let truc = if co.x >= co.y && co.x >= co.z { 0 } else if co.y >= co.z { 1 } else { 2 };
        let giua = ds.len() / 2;
        ds.select_nth_unstable_by(giua, |&a, &b| {
            trong[a as usize][truc].total_cmp(&trong[b as usize][truc]).then(a.cmp(&b))
        });
        let con = self.nut.len();
        self.nut.extend([Nut::default(); 2]);
        self.nut[i] = Nut { lo, hi, dau: con as u32, so: 0 };
        let (trai, phai) = ds.split_at_mut(giua);
        self.dung_nut(con, trai, dau, ba, trong);
        self.dung_nut(con + 1, phai, dau + giua, ba, trong);
    }

    /// Cận dưới khoảng cách² từ `p` tới hộp nút.
    fn kc2_hop(&self, p: Vec3, i: u32) -> f32 {
        let n = &self.nut[i as usize];
        (n.lo - p).max(p - n.hi).max(Vec3::ZERO).length_squared()
    }

    /// Tam giác gần `p` nhất (None khi cây rỗng). Hoà khoảng cách² → chỉ số gốc nhỏ hơn (như vét cạn).
    pub(crate) fn gan_nhat(&self, p: Vec3) -> Option<GanNhat> {
        if self.nut.is_empty() {
            return None;
        }
        let mut tot: Option<GanNhat> = None;
        let mut t2 = f32::INFINITY;
        let mut ngan: Vec<(f32, u32)> = Vec::with_capacity(64);
        ngan.push((self.kc2_hop(p, 0), 0));
        while let Some((d2, i)) = ngan.pop() {
            if bi_cat(d2, t2) {
                continue;
            }
            let n = self.nut[i as usize];
            if n.so > 0 {
                for k in n.dau..n.dau + n.so {
                    let [a, b, c] = self.ba_dinh[k as usize];
                    let (q, w) = diem_gan_tam_giac(p, a, b, c);
                    let d2 = (p - q).length_squared();
                    let ti = self.goc[k as usize];
                    if d2 < t2 || (d2 == t2 && tot.is_some_and(|(_, tj, ..)| ti < tj)) {
                        tot = Some((d2, ti, q, w));
                        t2 = d2;
                    }
                }
                continue;
            }
            let (a, b) = (n.dau, n.dau + 1);
            let (da, db) = (self.kc2_hop(p, a), self.kc2_hop(p, b));
            // Đẩy con xa trước để con gần được duyệt trước (tìm sớm ứng viên tốt → cắt tỉa nhiều).
            let (gan, xa) = if db < da { ((db, b), (da, a)) } else { ((da, a), (db, b)) };
            if !bi_cat(xa.0, t2) {
                ngan.push(xa);
            }
            if !bi_cat(gan.0, t2) {
                ngan.push(gan);
            }
        }
        tot
    }
}

/// Bỏ nút khi cận dưới² chắc chắn > tốt nhất² (biên tương đối 1e-5 + tuyệt đối 1e-12 m² che sai số làm
/// tròn giữa khoảng cách hộp và khoảng cách tam giác tính ở f32; KHÔNG bỏ khi bằng → giữ luật hoà).
#[inline]
fn bi_cat(d2_hop: f32, t2: f32) -> bool {
    d2_hop > t2 * (1.0 + 1e-5) + 1e-12
}
