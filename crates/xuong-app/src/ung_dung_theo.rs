//! Tóc/áo theo người khi chuyển động (G5): lưới Toc/Vai (tư thế nghỉ, da ở `du_lieu.da_luoi`) → LBS cứng theo ma
//! trận da của tầng Dong, ngay trước khi đưa lên cảnh. `kho` KHÔNG đổi (vẫn là lưới nghỉ). Không vật lý: tóc cứng
//! theo Head, áo theo da thân; váy dài có thể rách/xuyên giữa hai chân.
//!
//! Tóc vật lý (`TocSong`) đã nối: `ung_dung_toc_song.rs` ghi đè bản LBS của Toc ngay sau hàm này (khi bật + đã dựng).
//! Áo vật lý (mảnh rộng, `AoNhanh`) đã nối: `ung_dung_ao_song.rs` ghi đè bản LBS của Vai sau hàm này (khi bật + đã dựng).
use crate::kieu::{KetQuaTang, TangId};
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use xuong_kieu::kieu::{lbs_dinh, Mat4, Vec3};

/// Bản tạo dáng của `goc` (Toc hoặc Vai) theo ma trận da `mtd`, thế hệ `the_he`: vị trí = `lbs_dinh`, pháp tuyến =
/// pháp tuyến nghỉ quay theo ma trận trộn (giữ hướng/cạnh sắc của lưới gốc). Lưới không có da hợp lệ giữ nguyên.
pub fn tao_dang(goc: &KetQuaTang, mtd: &[Mat4], the_he: u64) -> KetQuaTang {
    let mut kq = KetQuaTang { the_he, ..goc.clone() };
    let Some(da) = goc.du_lieu.da_luoi.as_deref() else { return kq };
    for (l, d) in kq.luoi.iter_mut().zip(da) {
        let Some(d) = d else { continue };
        let n = l.vi_tri.len();
        if d.so_dinh() != n || l.phap.len() != n || d.xuong.iter().any(|&b| b as usize >= mtd.len()) {
            continue;
        }
        let mut p = Vec::with_capacity(n);
        lbs_dinh(&l.vi_tri, d, mtd, &mut p);
        for (i, q) in l.phap.iter_mut().enumerate() {
            let (xs, ws) = d.hang(i);
            let v = xs.iter().zip(ws).fold(Vec3::ZERO, |s, (&b, &w)| s + w * mtd[b as usize].transform_vector3(*q));
            *q = v.normalize_or(*q);
        }
        l.vi_tri = p;
        l.dong = true;
    }
    kq
}

impl UngDungXuong {
    /// Thay `moi[Toc|Vai]` bằng bản tạo dáng khi `moi` có Dong/Toc/Vai và dự án có clip hoặc xoay tay (gọi trong
    /// `khung` trước `canh.cap_nhat`). Lưới lấy từ `moi` (vừa về) hoặc `kho`; thế hệ = max(tầng, Dong) để cảnh nhận.
    /// Không clip/xoay: giữ nguyên; chỉ khi cảnh đang giữ bản đã tạo dáng mới đưa lại lưới nghỉ.
    pub fn tao_dang_toc_vai(&self, moi: &mut BTreeMap<TangId, KetQuaTang>) {
        if ![TangId::Dong, TangId::Toc, TangId::Vai].iter().any(|t| moi.contains_key(t)) {
            return;
        }
        let Some(dong) = moi.get(&TangId::Dong).or_else(|| self.kho.get(&TangId::Dong)) else { return };
        let Some(mtd) = dong.du_lieu.ma_tran_da.clone() else { return };
        let g_dong = dong.the_he;
        let co_dang = self.du_an.clip.is_some() || !self.du_an.xoay_tay.is_empty();
        for t in [TangId::Toc, TangId::Vai] {
            let Some(goc) = moi.get(&t).or_else(|| self.kho.get(&t)) else { continue };
            // Không bao giờ thấp hơn thế hệ đang hiện + 1 (áo đứng yên có thể đã vẽ lại với thế hệ nhỉnh hơn: `ung_dung_ao_song.rs`)
            let g = goc.the_he.max(g_dong).max(self.canh.the_he_tang(t).map_or(0, |c| c + 1));
            if co_dang {
                let kq = tao_dang(goc, &mtd, g);
                moi.insert(t, kq);
            } else if !moi.contains_key(&t) && self.canh.the_he_tang(t).is_some_and(|c| c != goc.the_he) {
                let kq = KetQuaTang { the_he: g, ..goc.clone() };
                moi.insert(t, kq);
            }
        }
    }
}
