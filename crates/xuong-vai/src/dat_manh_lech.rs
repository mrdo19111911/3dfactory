//! Đặt lại mảnh ÔM bị LỆCH CỨNG (cả mảnh nằm cạnh thân trong tệp, `kiem_dau_vao::NhomLech::LechCung`) thay vì loại
//! ngay (2026-12-15, `ke_hoach/bao_cao/chan_doan_hong_hinh_2026-12-15.md`). Vì sao: kho có tệp mà mảnh CHÍNH (áo ngực,
//! quần lót, quần tất của đồ chiến) bị đặt cạnh thân 40–50 cm nhưng vẫn đúng dáng mặc; loại chúng làm bộ mất gần
//! 2/3 đỉnh. Phép dời của `lech_cung` bị chặn ≤ 1,5 × trung vị nên không với tới, và ICP cục bộ kẹt.
//!
//! Luật (chỉ hình học, không theo tên): gom các mảnh lệch cứng có hộp bao chồng nhau (nới `NOI_HOP`) thành CỤM, dời
//! cứng cả cụm (một phép tịnh tiến cho mọi mảnh của cụm, giữ khớp giữa các mảnh). Tìm toàn cục: lưới tịnh tiến bước
//! `BUOC_LUOI` sao cho tâm cụm nằm trong hộp thân, chấm trung vị |kc| trên ≤ `MAU_THO` đỉnh mẫu; lấy `SO_HAT` hạt tốt
//! nhất cách nhau ≥ 1,5 bước, tìm theo mẫu 26 hướng (`tinh_chinh`) rồi tinh chỉnh hạt tốt nhất tới 1 mm. Chỉ NHẬN khi
//! trung vị |kc| của MỌI đỉnh cụm sau dời < `lech_cung::SAU_DOI_MAX` (2 cm: "đặt sai chỗ" chứ không "sai dáng") và
//! dời ≥ `lech_cung::DOI_MIN`; không nhận thì cụm giữ nguyên chỗ (bước lọc sau sẽ loại + báo). Không đổi tam giác.
//! Tất định, tuần tự. Chi phí ≈ số ô lưới · `MAU_THO` + `SO_LOC` · `MAU_LOC` + vòng · 26 · (`SO_HAT` · `MAU_HAT` + `MAU_TINH`) truy vấn kc/cụm.
//! Thêm thời gian chỉ khi có mảnh lệch cứng (bộ không có thì chỉ tốn một lượt `do_lech`).

use crate::kiem_dau_vao::{do_lech, NhomLech};
use crate::kieu::{BoDo, TruongKc, Vec3};
use crate::lech_cung::{BUOC_TIM, BUOC_TIM_MIN, DOI_MIN, SAU_DOI_MAX};

/// Nới hộp bao khi gom cụm (m); bước lưới (m); số đỉnh mẫu chấm lưới / tinh chỉnh hạt / tinh chỉnh cuối; số hạt.
pub const NOI_HOP: f32 = 0.01;
pub const BUOC_LUOI: f32 = 0.05;
pub const MAU_THO: usize = 8;
pub const MAU_LOC: usize = 32;
pub const SO_LOC: usize = 256;
pub const MAU_HAT: usize = 64;
pub const MAU_TINH: usize = 128;
pub const SO_HAT: usize = 4;

/// Kết quả một cụm: tên mảnh, độ dời (m), trung vị |kc| (m) trước/sau dời, có nhận không.
#[derive(Clone, Debug, PartialEq)]
pub struct DatCum {
    pub ten: Vec<String>,
    pub doi: Vec3,
    pub truoc: f32,
    pub sau: f32,
    pub nhan: bool,
}

fn trung_vi_kc(p: &[Vec3], t: Vec3, kc: &dyn TruongKc) -> f32 {
    let mut v: Vec<f32> = p.iter().map(|&x| kc.kc(x + t).0.abs()).filter(|d| d.is_finite()).collect();
    if v.is_empty() {
        return f32::INFINITY;
    }
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

fn mau(p: &[Vec3], n: usize) -> Vec<Vec3> {
    p.iter().step_by(p.len().div_ceil(n).max(1)).copied().collect()
}

fn hop(p: &[Vec3]) -> (Vec3, Vec3) {
    p.iter().filter(|x| x.is_finite()).fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, x| (a.0.min(*x), a.1.max(*x)))
}

/// Gom chỉ số mảnh `ds` thành cụm theo hộp bao chồng nhau (nới `NOI_HOP`); thứ tự tất định theo chỉ số nhỏ nhất.
fn gom_cum(bo: &BoDo, ds: &[usize]) -> Vec<Vec<usize>> {
    let h: Vec<(Vec3, Vec3)> = ds.iter().map(|&i| hop(&bo.manh[i].dinh)).collect();
    let mut cha: Vec<usize> = (0..ds.len()).collect();
    fn goc(c: &[usize], mut i: usize) -> usize {
        while c[i] != i {
            i = c[i];
        }
        i
    }
    let noi = Vec3::splat(NOI_HOP);
    for a in 0..ds.len() {
        for b in a + 1..ds.len() {
            if (h[a].0 - noi).cmple(h[b].1).all() && (h[b].0 - noi).cmple(h[a].1).all() {
                let (x, y) = (goc(&cha, a), goc(&cha, b));
                cha[x.max(y)] = x.min(y);
            }
        }
    }
    let r: Vec<usize> = (0..ds.len()).map(|a| goc(&cha, a)).collect();
    (0..ds.len()).filter(|&a| r[a] == a).map(|a| (0..ds.len()).filter(|&b| r[b] == a).map(|b| ds[b]).collect()).collect()
}

/// Tìm theo mẫu 26 hướng trên trung vị |kc| của `p`: bước `b` giảm nửa tới `b_min`.
fn tinh_chinh(p: &[Vec3], mut t: Vec3, mut b: f32, b_min: f32, kc: &dyn TruongKc) -> (Vec3, f32) {
    let mut f = trung_vi_kc(p, t, kc);
    while b >= b_min {
        let mut tot = false;
        for k in (0..27).filter(|&k| k != 13) {
            let h = Vec3::new((k % 3) as f32 - 1.0, ((k / 3) % 3) as f32 - 1.0, (k / 9) as f32 - 1.0);
            let ft = trung_vi_kc(p, t + b * h, kc);
            if ft < f {
                (f, t, tot) = (ft, t + b * h, true);
            }
        }
        if !tot {
            b *= 0.5;
        }
    }
    (t, f)
}

/// Tìm phép dời toàn cục của đám đỉnh `p` về thân có hộp `(lo, hi)`: lưới (`MAU_THO` đỉnh) → chấm lại `SO_LOC` ô tốt
/// nhất (`MAU_LOC` đỉnh) → `SO_HAT` hạt tinh chỉnh (`MAU_HAT` đỉnh, 4 → 1 cm) → hạt tốt nhất tới 1 mm (`MAU_TINH`).
fn tim_doi(p: &[Vec3], lo: Vec3, hi: Vec3, kc: &dyn TruongKc) -> Vec3 {
    let (a, b) = hop(p);
    let tam = (a + b) * 0.5;
    let tho = mau(p, MAU_THO);
    let so = |x: f32, y: f32| ((y - x) / BUOC_LUOI).floor().max(0.0) as i32 + 1;
    let (nx, ny, nz) = (so(lo.x, hi.x), so(lo.y, hi.y), so(lo.z, hi.z));
    let mut o: Vec<(f32, Vec3)> = Vec::with_capacity((nx * ny * nz) as usize + 1);
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                let t = lo + BUOC_LUOI * Vec3::new(i as f32, j as f32, k as f32) - tam;
                o.push((trung_vi_kc(&tho, t, kc), t));
            }
        }
    }
    o.push((trung_vi_kc(&tho, Vec3::ZERO, kc), Vec3::ZERO));
    o.sort_by(|x, y| x.0.total_cmp(&y.0));
    // Chấm lại `SO_LOC` ô tốt nhất bằng `MAU_LOC` đỉnh (8 đỉnh chỉ để lọc thô, trung vị còn nhiễu).
    let loc = mau(p, MAU_LOC);
    let mut o: Vec<(f32, Vec3)> = o.into_iter().take(SO_LOC).map(|(_, t)| (trung_vi_kc(&loc, t, kc), t)).collect();
    o.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut hat: Vec<Vec3> = Vec::new();
    for (_, t) in o {
        if hat.len() == SO_HAT {
            break;
        }
        if hat.iter().all(|h| (*h - t).length() >= 1.5 * BUOC_LUOI) {
            hat.push(t);
        }
    }
    let vua = mau(p, MAU_HAT);
    let tot = hat.into_iter().map(|h| tinh_chinh(&vua, h, BUOC_TIM, 0.01, kc)).min_by(|x, y| x.1.total_cmp(&y.1)).map_or(Vec3::ZERO, |x| x.0);
    tinh_chinh(&mau(p, MAU_TINH), tot, 0.01, BUOC_TIM_MIN, kc).0
}

/// Đặt lại các cụm mảnh lệch cứng của `bo` (đã phân loại, đã co) lên thân `than_dinh` (trường `kc`). Mảnh của cụm
/// được nhận bị dời tại chỗ; trả kết quả từng cụm (người gọi phải BÁO, kể cả cụm không nhận).
pub fn dat_lai_manh_lech(bo: &mut BoDo, than_dinh: &[Vec3], kc: &dyn TruongKc) -> Vec<DatCum> {
    let ds: Vec<usize> = do_lech(bo, kc, 1.0).iter().enumerate().filter(|(_, l)| l.nhom == NhomLech::LechCung).map(|(i, _)| i).collect();
    if ds.is_empty() {
        return Vec::new();
    }
    let (lo, hi) = hop(than_dinh);
    let mut ra = Vec::new();
    for c in gom_cum(bo, &ds) {
        let p: Vec<Vec3> = c.iter().flat_map(|&i| bo.manh[i].dinh.iter().copied()).filter(|x| x.is_finite()).collect();
        let doi = tim_doi(&p, lo, hi, kc);
        let (truoc, sau) = (trung_vi_kc(&p, Vec3::ZERO, kc), trung_vi_kc(&p, doi, kc));
        let nhan = sau < SAU_DOI_MAX && doi.length() >= DOI_MIN;
        if nhan {
            c.iter().for_each(|&i| bo.manh[i].dinh.iter_mut().for_each(|x| *x += doi));
        }
        ra.push(DatCum { ten: c.iter().map(|&i| bo.manh[i].ten.clone()).collect(), doi, truoc, sau, nhan });
    }
    ra
}
