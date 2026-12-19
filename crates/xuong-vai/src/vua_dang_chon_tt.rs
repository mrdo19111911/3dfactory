//! Chọn cách đặt tư thế cho một mảnh ôm theo luật "KHÔNG GIÃN THÊM" (2026-12-15, `ke_hoach/bao_cao/
//! chan_doan_hong_hinh_2026-12-15.md` mục 9). Mỗi cách ứng viên (`CachTuThe`) chạy trọn vừa dáng (`vua_manh`) trên
//! bản sao; giữ cách có ÍT cạnh giãn > 2× nhất so với lưới trước đặt tư thế (`dem_gian`), hoà thì p95 |kc| nhỏ hơn,
//! hoà nữa thì cách đứng trước. Không có cách nào xoay được → vừa dáng không xoay. Không thêm ngưỡng mới: chỉ so
//! "xấu hơn" giữa các cách. Với `UNG_VIEN`, mỗi mảnh không bao giờ giãn hơn cách cũ (chỉ theo đỉnh). Tất định.
//! Vì sao: đặt tư thế theo từng đỉnh xé lưới ở ranh giới hai xương (cổ áo yếm công sở bị kéo theo tay, quần
//! dưới 50 → 184 cạnh giãn); theo đảo liên thông giữ đảo nguyên khối; không xoay là mốc.

use crate::bam_mat_than::ThanBam;
use crate::kieu::{Manh, TruongKc, Vec3};
use crate::vua_dang::{vua_manh, SoDoVuaManh, ThamSoVua};
use crate::vua_dang_tron::KeDinh;
use crate::vua_dang_tu_the::{dat_tu_the, ThanXuong};

/// Cách đặt tư thế một mảnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachTuThe {
    /// Không xoay.
    Khong,
    /// Gán xương theo từng đỉnh (cách cũ).
    TheoDinh,
    /// Gán xương theo đảo liên thông.
    TheoDao,
}

/// Ứng viên mặc định của `vua_dang_do` khi `tu_the` bật: theo đảo hoặc theo đỉnh, cách nào ít giãn hơn (hoà → theo
/// đảo); `Khong` chỉ khi cả hai không xoay được. KHÔNG đưa `Khong` vào so: đo 2026-12-15 thì nó thắng ở găng tay
/// đồ chiến (14 so với 63 cạnh giãn) nhưng găng lơ lửng (p95 |kc| 102,6 so với 8,5 mm) — mất lợi ích của `tu_the`.
pub const UNG_VIEN: [CachTuThe; 2] = [CachTuThe::TheoDao, CachTuThe::TheoDinh];

/// Số cạnh (mỗi cạnh tam giác đếm theo tam giác) dài hơn 2 lần ở `sau` so với `goc` (cạnh gốc ≥ 0,1 mm).
pub fn dem_gian(sau: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]]) -> usize {
    tam.iter()
        .flat_map(|t| (0..3).map(move |k| (t[k] as usize, t[(k + 1) % 3] as usize)))
        .filter(|&(a, b)| {
            let l0 = goc[a].distance(goc[b]);
            l0 >= 1e-4 && sau[a].distance(sau[b]) > 2.0 * l0
        })
        .count()
}

fn p95_kc(d: &[Vec3], kc: &dyn TruongKc) -> f32 {
    let mut v: Vec<f32> = d.iter().map(|p| kc.kc(*p).0.abs()).filter(|x| x.is_finite()).collect();
    v.sort_by(f32::total_cmp);
    v.get((v.len().max(1) - 1) * 95 / 100).copied().unwrap_or(f32::INFINITY)
}

/// Vừa dáng mảnh ôm `m` (đã co) với từng cách trong `ung_vien`, giữ cách tốt nhất (luật ở đầu tệp). Trả số đo của cách
/// được giữ và cách đó. Cách xoay mà không xoay xương nào (trùng `Khong`) bị bỏ qua.
pub fn vua_co_tu_the(m: &mut Manh, tb: &ThanBam, tx: &ThanXuong, kc: &dyn TruongKc, ts: &ThamSoVua, ung_vien: &[CachTuThe]) -> (SoDoVuaManh, CachTuThe) {
    let goc = m.dinh.clone();
    let ke = KeDinh::moi(m.dinh.len(), &m.tam);
    let mut tot: Option<((usize, f32), Vec<Vec3>, SoDoVuaManh, CachTuThe)> = None;
    for &cach in ung_vien {
        let mut c = m.clone();
        let so_xoay = match cach {
            CachTuThe::Khong => 0,
            CachTuThe::TheoDinh => dat_tu_the(&mut c.dinh, &ke, tb, tx, kc, false),
            CachTuThe::TheoDao => dat_tu_the(&mut c.dinh, &ke, tb, tx, kc, true),
        };
        if cach != CachTuThe::Khong && so_xoay == 0 {
            continue;
        }
        let mut sd = vua_manh(&mut c, kc, tb, ts);
        sd.so_xoay = so_xoay;
        let khoa = (dem_gian(&c.dinh, &goc, &c.tam), p95_kc(&c.dinh, kc));
        if tot.as_ref().is_none_or(|t| khoa.0 < t.0 .0 || (khoa.0 == t.0 .0 && khoa.1 < t.0 .1)) {
            tot = Some((khoa, c.dinh, sd, cach));
        }
    }
    match tot {
        Some((_, dinh, sd, cach)) => {
            m.dinh = dinh;
            (sd, cach)
        }
        None => (vua_manh(m, kc, tb, ts), CachTuThe::Khong),
    }
}
