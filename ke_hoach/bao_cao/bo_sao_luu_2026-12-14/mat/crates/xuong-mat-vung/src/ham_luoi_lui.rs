//! KHÔNG DÙNG (không có trong `lib.rs`; thử 2026-12-12: không f nào hết cặp — lưỡi lùi thì răng dưới cắt vào thân
//! lưỡi, giữ lại để tham khảo; người dùng quyết xoá). Lưỡi khi hàm TRƯỢT (jawForward/Left/Right, MAT-5.7, áp A + B 2026-12-12): lưỡi là MỘT khối cứng đi theo hàm
//! một phần f ∈ [`F_MIN`, 1] của chuyển động trượt (cộng đủ độ hạ tách khớp B). Luật chung, dò lúc dựng:
//! - dáng thử ở w = 1: răng dưới theo hàm đủ, răng trên đứng yên, lưỡi theo f;
//! - đếm cặp cắt MỚI (so lưới nghỉ) giữa lưỡi và lưới răng (trên, dưới, tam giác nối hai hàm), hai chiều cạnh–tam giác,
//!   sâu > `SAU`; f giảm từ 1 theo bước `BUOC`, lấy f đầu tiên không còn cặp (không có thì f ít cặp nhất);
//! - jawLeft và jawRight dùng chung f nhỏ hơn (đối xứng gương).
//! Lý do: lưng lưỡi nằm cao hơn mặt nhai, lọt trong cung răng trên; đi cứng đủ 6 mm / 7° theo hàm thì đầu lưỡi đâm
//! mặt trong răng cửa trên. Lưỡi thật là khối cơ bám xương móng, không trượt hết theo hàm.
//! Chi phí: mỗi lần thử một lần dò cắt trên tập tam giác răng quanh lưỡi (hộp bao nới `NOI`).

use crate::go_cai_bam::{canh_cua, cat_cap, hop};
use crate::kieu::Vec3;
use xuong_mat::kieu::Quat;
use std::collections::HashSet;

/// Ngưỡng sâu (m) của cặp được tính; nhỏ hơn ngưỡng đo 0,1 mm để có biên.
const SAU: f32 = 5e-5;
const BUOC: f32 = 0.05;
pub const F_MIN: f32 = 0.5;
/// Nới hộp bao lưỡi khi chọn tam giác răng (m).
const NOI: f32 = 0.012;

/// Dữ liệu dò: lưới nghỉ, đỉnh răng dưới, đỉnh lưỡi, tam giác răng (gần lưỡi) và lưỡi.
pub struct DoLuoi<'a> {
    pub nen: &'a [Vec3],
    pub duoi: &'a [u32],
    pub luoi: &'a [u32],
    pub tam_rang: Vec<[u32; 3]>,
    pub tam_luoi: Vec<[u32; 3]>,
}

type Khoa = (bool, usize, usize);

impl<'a> DoLuoi<'a> {
    /// Chọn tam giác răng có hộp bao chạm hộp bao lưỡi đã nới.
    pub fn moi(nen: &'a [Vec3], duoi: &'a [u32], luoi: &'a [u32], tam_rang: &[[u32; 3]], tam_luoi: Vec<[u32; 3]>) -> Self {
        let (lo, hi) = hop(nen, luoi);
        let (lo, hi) = (lo - Vec3::splat(NOI), hi + Vec3::splat(NOI));
        let gan = |t: &&[u32; 3]| {
            let (a, b) = hop(nen, &t[..]);
            a.cmple(hi).all() && b.cmpge(lo).all()
        };
        DoLuoi { nen, duoi, luoi, tam_rang: tam_rang.iter().filter(gan).copied().collect(), tam_luoi }
    }

    fn cap(&self, p: &[Vec3]) -> Vec<(Khoa, f32)> {
        let a = cat_cap(p, &canh_cua(&self.tam_luoi), &self.tam_rang).into_iter().map(|(e, t, s)| ((true, e, t), s));
        let b = cat_cap(p, &canh_cua(&self.tam_rang), &self.tam_luoi).into_iter().map(|(e, t, s)| ((false, e, t), s));
        a.chain(b).collect()
    }

    /// Số cặp mới sâu > `SAU` khi răng dưới theo `ham`, lưỡi theo `luoi`.
    fn dem(&self, nghi: &HashSet<Khoa>, ham: &dyn Fn(Vec3) -> Vec3, luoi: &dyn Fn(Vec3) -> Vec3) -> usize {
        let mut p = self.nen.to_vec();
        self.duoi.iter().for_each(|&i| p[i as usize] = ham(self.nen[i as usize]));
        self.luoi.iter().for_each(|&i| p[i as usize] = luoi(self.nen[i as usize]));
        self.cap(&p).into_iter().filter(|(k, s)| *s > SAU && !nghi.contains(k)).count()
    }

    /// f cho từng nhóm núm: [jawForward, jawLeft/Right]. `ban_le` = đầu xương hàm; `ha` = độ hạ B (m).
    pub fn phan_theo(&self, ban_le: Vec3, dua_truoc: f32, goc_ngang: f32, ha: f32) -> [f32; 2] {
        if self.tam_luoi.is_empty() || self.tam_rang.is_empty() {
            return [1.0, 1.0];
        }
        let nghi: HashSet<Khoa> = self.cap(self.nen).into_iter().map(|x| x.0).collect();
        let d = -Vec3::Y * ha;
        let truoc = |f: f32| move |p: Vec3| p + Vec3::Z * dua_truoc * f + d;
        let ngang = |g: f32, f: f32| move |p: Vec3| ban_le + Quat::from_rotation_y(g * f) * (p - ban_le) + d;
        let chon = |dem: &dyn Fn(f32) -> usize| {
            let mut tot = (usize::MAX, 1.0f32);
            let mut f = 1.0f32;
            while f >= F_MIN - 1e-6 {
                let n = dem(f);
                if n < tot.0 {
                    tot = (n, f);
                }
                if n == 0 {
                    break;
                }
                f -= BUOC;
            }
            tot.1
        };
        let f_truoc = chon(&|f| self.dem(&nghi, &truoc(1.0), &truoc(f)));
        let f_trai = chon(&|f| self.dem(&nghi, &ngang(goc_ngang, 1.0), &ngang(goc_ngang, f)));
        let f_phai = chon(&|f| self.dem(&nghi, &ngang(-goc_ngang, 1.0), &ngang(-goc_ngang, f)));
        [f_truoc, f_trai.min(f_phai)]
    }
}
