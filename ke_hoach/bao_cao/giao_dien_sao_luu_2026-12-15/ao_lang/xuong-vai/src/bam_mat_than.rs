//! Thân NGHỈ đã chuẩn bị cho bám mặt (`bam_mat`, `bam_mat_chon`): cây hộp `OThan`, tam giác tính sẵn, kề cạnh,
//! pháp tuyến đỉnh. Hai truy vấn: tam giác gần nhất CÓ LỌC (duyệt sâu, con gần trước, cắt tỉa hộp; hoà → chỉ số
//! nhỏ) và đi bộ tham lam qua cạnh kề tới cực tiểu cục bộ. Thuần, xác định.

use crate::ke_tam::ke_canh;
use crate::kieu::Vec3;
use crate::mat_tam::{dung_mat, MatTam};
use crate::o_than::{kc2_hop, OThan};
use xuong_kieu::lbs::phap_tuyen;
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Số bước đi bộ tối đa.
const BUOC_DI: usize = 64;

/// Thân nghỉ đã chuẩn bị.
pub struct ThanBam {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub pt: Vec<Vec3>,
    pub mat: Vec<MatTam>,
    pub ke: Vec<[u32; 3]>,
    pub o: OThan,
}

impl ThanBam {
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> ThanBam {
        let (mut mat, mut pt) = (Vec::new(), Vec::new());
        dung_mat(dinh, tam, &mut mat);
        phap_tuyen(dinh, tam, &mut pt);
        let mut o = OThan::moi(dinh, tam);
        o.khop(dinh, tam, &mat);
        ThanBam { dinh: dinh.to_vec(), tam: tam.to_vec(), pt, mat, ke: ke_canh(tam), o }
    }

    /// Bình phương kc từ p tới tam giác t.
    pub fn kc2(&self, p: Vec3, t: u32) -> f32 {
        let [a, b, c] = self.tam[t as usize].map(|i| self.dinh[i as usize]);
        (diem_gan_tam_giac(p, a, b, c).0 - p).length_squared()
    }

    /// Tam giác gần p nhất trong bán kính r thoả `nhan`: (kc², tam giác).
    pub fn gan_nhat_loc(&self, p: Vec3, r: f32, nhan: impl Fn(u32) -> bool) -> Option<(f32, u32)> {
        let o = &self.o;
        if o.nut.is_empty() {
            return None;
        }
        let (mut tot, mut bi) = (r * r, u32::MAX);
        let mut ngan = vec![(0u32, kc2_hop(p, o.nut[0].lo, o.nut[0].hi))];
        while let Some((i, k2)) = ngan.pop() {
            if k2 > tot {
                continue;
            }
            let n = o.nut[i as usize];
            if n.so == 0 {
                let (a, b) = (o.nut[n.con as usize], o.nut[n.con as usize + 1]);
                let (ka, kb) = (kc2_hop(p, a.lo, a.hi), kc2_hop(p, b.lo, b.hi));
                if ka <= kb {
                    ngan.extend([(n.con + 1, kb), (n.con, ka)]);
                } else {
                    ngan.extend([(n.con, ka), (n.con + 1, kb)]);
                }
                continue;
            }
            for &t in &o.la[n.con as usize..(n.con + n.so) as usize] {
                if !nhan(t) {
                    continue;
                }
                let d = self.kc2(p, t);
                if d < tot || (d == tot && t < bi) {
                    (tot, bi) = (d, t);
                }
            }
        }
        (bi != u32::MAX).then_some((tot, bi))
    }

    /// Đi bộ tham lam từ `t` qua cạnh kề tới tam giác gần p hơn (thoả `nhan`), dừng ở cực tiểu cục bộ: (kc², tam giác).
    pub fn di_bo(&self, p: Vec3, mut t: u32, nhan: impl Fn(u32) -> bool) -> (f32, u32) {
        let mut d = self.kc2(p, t);
        for _ in 0..BUOC_DI {
            let mut tot: Option<(f32, u32)> = None;
            for &s in &self.ke[t as usize] {
                if s == u32::MAX || !nhan(s) {
                    continue;
                }
                let ds = self.kc2(p, s);
                if ds < d && tot.is_none_or(|x| (ds, s) < x) {
                    tot = Some((ds, s));
                }
            }
            let Some((ds, s)) = tot else { break };
            (d, t) = (ds, s);
        }
        (d, t)
    }
}
