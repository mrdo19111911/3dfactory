//! Khâu phụ của `buoc`: ghim (gọi `ghim::giai_ghim`) và lượt uốn (nhóm luồng, theo màu → cùng bit với một luồng).

use crate::kieu::{Ghim, ThamSoVai, TruongKc, Vec3};
use crate::nhan::GoiKeo;
use crate::nhan_uon::quet_uon;
use crate::uon_bon::quet_uon_bon;
use crate::goi::Goi;
use crate::nhom_luong::{NhomLuong, Rao};
use crate::{ghim, nhan, va_cham_vai, vi_tri};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;

/// Ghim cứng: đặt thẳng về đích (không đếm — cuối vòng đếm).
pub fn dat_ghim_cung(x: &mut [Vec3], g: &[Ghim]) {
    for r in g.iter().filter(|r| r.mem == 0.0 && r.dich.is_finite()) {
        if let Some(p) = x.get_mut(r.dinh as usize) {
            *p = r.dich;
        }
    }
}

/// Giải các ghim có `(mem == 0) == cung` theo thứ tự; trả số lần bỏ qua.
pub fn giai_ghim(x: &mut [Vec3], w: &[f32], g: &[Ghim], lg: &mut [f32], dt: f32, cung: bool) -> u64 {
    g.iter()
        .zip(lg.iter_mut())
        .filter(|(r, _)| (r.mem == 0.0) == cung)
        .map(|(r, l)| !ghim::giai_ghim(x, w, r, l, dt) as u64)
        .sum()
}

/// KÉO SAU VA CHẠM (VAI-3.6 vòng 3, `ThamSoVai::keo_sau` = so): thứ tự vòng cũ kết thúc bằng uốn + va chạm nên
/// giãn đo được là phần uốn/va chạm vừa đẩy mà kéo chưa kịp sửa; 1 vòng/bước con không hội tụ (váy thật lắng
/// nghỉ còn giãn 65–213 %). Thêm `so` lượt kéo xuôi + ngược (rẻ: O(cạnh), không truy vấn trường kc) rồi va
/// chạm LẠI MỘT lần (kéo vừa sửa có thể kéo đỉnh vào thân: không va chạm lại thì xuyên 38–46 mm khi ngồi xổm).
/// Đo (dáng đứng A, mảnh rộng 3 bộ chuẩn): so = 0 → 24–232 %; 4 → 5–48 %; 16 → 3,6–20 %. Trả (kéo bỏ qua, va chạm hỏng).
#[allow(clippy::too_many_arguments)]
pub fn keo_sau_va_cham(x: &mut [Vec3], goi: &[GoiKeo], lk: &mut [f32], x_cu: &[Vec3], w: &[f32], vc: &dyn TruongKc, ts: &ThamSoVai, so: u32) -> (u64, u64) {
    if so == 0 {
        return (0, 0);
    }
    let mut keo = 0;
    for _ in 0..so {
        keo += nhan::quet_keo(x, goi, lk) + nhan::quet_keo_nguoc(x, goi, lk);
    }
    (keo, va_cham_vai::va_cham(x, x_cu, w, vc, ts.day, ts.ma_sat) as u64)
}

/// Số lượt tối đa của giới hạn giãn mỗi vòng (dừng sớm khi không còn cạnh vượt).
pub const LUOT_GIOI_HAN: u32 = 64;

/// GIỚI HẠN GIÃN (Provot 1995; `ThamSoVai::gioi_han_gian` = g): một vòng Gauss–Seidel 1–2 lượt kéo không hội tụ trên
/// lưới thật (vải treo xa ghim lắng 60 khung vẫn giãn 6,4 %). Chỉ cạnh VƯỢT l0·(1 + g) bị chiếu về đúng l0·(1 + g)
/// (theo w hiệu dụng của gói: đỉnh ghim cứng không dời); quét xuôi rồi ngược theo thứ tự gói (từ ghim ra), lặp tới
/// khi một cặp lượt không còn cạnh vượt hoặc hết `LUOT_GIOI_HAN`. Cạnh không vượt không bị chạm (không đổi bit).
/// Không có λ (không phải ràng buộc XPBD: là phép chiếu cứng một phía). Trả số lượt đã chạy.
/// Gọi SAU va chạm cuối vòng (ưu tiên độ dài): ở chỗ hình học thân buộc vải hoặc giãn hoặc xuyên (nếp háng thân
/// tự chồng khi ngồi xổm) thì lưới MÔ PHỎNG được phép chìm vào thân một chút; lưới hiển thị sau đó được đẩy ra
/// (`xuong_vai::day_dep`). Cạnh có hai đầu cố định (w = 0) không sửa được.
pub fn gioi_han_gian(x: &mut [Vec3], goi: &[GoiKeo], g: f32) -> u32 {
    if !(g > 0.0) {
        return 0;
    }
    let he = (1.0 + g) * (1.0 + g);
    let mot = |x: &mut [Vec3], r: &GoiKeo| -> bool {
        let (a, b) = (r.a as usize, r.b as usize);
        let d = x[a] - x[b];
        let (l2, lim2) = (d.length_squared(), r.l0 * r.l0 * he);
        let w = r.wa + r.wb;
        if !(l2 > lim2) || !(w > 0.0) || !l2.is_finite() {
            return false;
        }
        let l = l2.sqrt();
        let k = (l - lim2.sqrt()) / (l * w);
        x[a] -= d * (k * r.wa);
        x[b] += d * (k * r.wb);
        true
    };
    for luot in 0..LUOT_GIOI_HAN {
        let mut vuot = false;
        for r in goi {
            vuot |= mot(x, r);
        }
        for r in goi.iter().rev() {
            vuot |= mot(x, r);
        }
        if !vuot {
            return luot + 1;
        }
    }
    LUOT_GIOI_HAN
}

/// Một lượt uốn trên `x` (λ của `goi.uon[k]` là bit f32 ở `lu[k]`); `dat_lai` = đặt λ = 0 trước. Mỗi màu chia đều theo
/// chỉ số cho các luồng, xong màu thì qua rào; nhóm tuần tự (quá số màu) giải sau ở luồng gọi. Trả (bỏ qua, kẹp).
pub fn luot_uon(x: &mut [Vec3], goi: &Goi, lu: &[AtomicU32], nhom: &mut NhomLuong, kep: f32, dat_lai: bool) -> (u64, u64) {
    if dat_lai {
        lu.iter().for_each(|l| l.store(0, Relaxed));
    }
    let (so, so_mau) = (nhom.so_luong(), goi.so_mau_song_song());
    let (mut x, rao, dem) = (vi_tri::chung(x), Rao::default(), Mutex::new((0, 0)));
    nhom.chay(&|t| {
        let (mut x, mut d) = (x, (0, 0));
        for m in goi.dau_uon.windows(2).take(so_mau) {
            let (s, e) = (m[0] + (m[1] - m[0]) * t / so, m[0] + (m[1] - m[0]) * (t + 1) / so);
            quet_uon_bon(&mut x, &goi.uon[s..e], &lu[s..e], kep, &mut d);
            rao.qua(so);
        }
        let mut c = dem.lock().unwrap_or_else(|e| e.into_inner());
        *c = (c.0 + d.0, c.1 + d.1);
    });
    let mut dem = dem.into_inner().unwrap_or_else(|e| e.into_inner());
    if goi.uon_tuan_tu {
        let a = goi.dau_uon[so_mau];
        quet_uon(&mut x, &goi.uon[a..], &lu[a..], kep, &mut dem);
    }
    dem
}
