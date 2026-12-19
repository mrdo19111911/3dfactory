//! MẢNH CỨNG ĐI THEO THÂN (VAI-3.5/3.6): mảnh loại `Cung` (giày, khoá, giáp, đồ kim loại) đi qua các tư thế mà
//! KHÔNG biến dạng — mọi cạnh giữ nguyên độ dài (chỉ sai số làm tròn f32).
//!
//! Luật chung (không theo tên mảnh):
//! 1. Chia mảnh thành KHỐI: thành phần liên thông qua tam giác, gộp các thành phần có hộp bao cách nhau ≤ `gop`
//!    (khoá + lẫy là một khối; hai chiếc giày trong một lưới cách nhau > 1 cm là hai khối — mỗi chân đi riêng).
//!    Cạnh không bao giờ nối hai khối nên cứng từng khối = không cạnh nào đổi độ dài.
//! 2. Nghỉ: mỗi khối lấy mẫu bước đều ≤ `so_mau` đỉnh, mỗi mẫu → tam giác thân gần nhất; NEO = các đỉnh thân của
//!    những tam giác đó (sắp, bỏ trùng). Ba đỉnh một tam giác không thẳng hàng → luôn đủ xác định phép quay.
//! 3. Mỗi khung: khớp cứng neo nghỉ → neo khung (`cung_khop::ung_vien`: khớp BỀN Horn + IRLS Cauchy theo vùng da
//!    cứng nhất, khớp bền trên vùng da phía bên kia chỗ gập, khớp thường; f64, tất định). Neo không hữu hạn hoặc
//!    < 3 neo → khối giữ vị trí nghỉ.
//! 4. Mỗi ứng viên: đẩy CỨNG ra khỏi thân (`cung_day`: khớp hình cứng có xoay, rồi tịnh tiến theo hướng thoát
//!    ngắn nhất); chọn ứng viên còn sâu ít nhất, rồi dời ít nhất. Còn xuyên thì thước đo báo thật.
//!    (Bản đầu đẩy theo Σ nᵢ·(khe − dᵢ) + khớp thường: đẩy tới 175 mm ở squat.)
//! Đã cân nhắc: gắn trọn một xương (khoá giữa hông/bụng phải chọn một xương, lệch khi gập) → neo theo da gần mảnh.

use crate::cung_day::{day_khoi, day_tong, KetQuaDay};
use crate::cung_khop::ung_vien;
use crate::kieu::{TruongKc, Vec3};
use xuong_va_cham::kc_luoi::KcLuoi;

/// Tham số bám cứng.
#[derive(Clone, Copy, Debug)]
pub struct ThamSoCung {
    /// Số đỉnh mẫu tối đa mỗi khối để chọn neo.
    pub so_mau: usize,
    /// Khoảng hộp bao (m) để gộp hai thành phần liên thông thành một khối.
    pub gop: f32,
    /// Khe đích (m) khi đẩy khối ra khỏi thân.
    pub khe: f32,
}

impl Default for ThamSoCung {
    fn default() -> Self {
        ThamSoCung { so_mau: 128, gop: 0.01, khe: 0.001 }
    }
}

/// Một khối cứng: đỉnh của mảnh, đỉnh thân làm neo và vị trí nghỉ của neo.
#[derive(Clone, Debug, Default)]
struct Khoi {
    dinh: Vec<u32>,
    neo: Vec<u32>,
    neo_nghi: Vec<Vec3>,
}

/// Mảnh cứng đã dựng neo ở dáng nghỉ.
#[derive(Clone, Debug, Default)]
pub struct CungTheo {
    goc: Vec<Vec3>,
    khoi: Vec<Khoi>,
    ts: ThamSoCung,
}

/// Báo cáo một lần đặt (max qua khối): số khối, tịnh tiến đẩy (m), số vòng đẩy, đỉnh còn trong thân (kc < 0),
/// độ sâu ngay sau khớp (trước đẩy, m), ứng viên đã chọn (0 bền, 1 mode hai, 2 thường; max qua khối).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KetQuaCung {
    pub so_khoi: u32,
    pub doi_day_max: f32,
    pub vong_max: u32,
    pub con_duoi: u32,
    pub sau_khop: f32,
    pub chon: u32,
}

fn goc_dsu(c: &mut [u32], mut x: u32) -> u32 {
    while c[x as usize] != x {
        c[x as usize] = c[c[x as usize] as usize];
        x = c[x as usize];
    }
    x
}

fn noi_dsu(c: &mut [u32], a: u32, b: u32) {
    let (a, b) = (goc_dsu(c, a), goc_dsu(c, b));
    if a != b {
        c[a.max(b) as usize] = a.min(b);
    }
}

/// Chia đỉnh thành khối (xem đầu tệp, bước 1); thứ tự khối theo đỉnh nhỏ nhất, đỉnh trong khối tăng dần.
fn chia_khoi(dinh: &[Vec3], tam: &[[u32; 3]], gop: f32) -> Vec<Vec<u32>> {
    let n = dinh.len();
    let mut cha: Vec<u32> = (0..n as u32).collect();
    for t in tam.iter().filter(|t| t.iter().all(|&i| (i as usize) < n)) {
        (noi_dsu(&mut cha, t[0], t[1]), noi_dsu(&mut cha, t[1], t[2]));
    }
    let mut hop = vec![(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)); n];
    for i in 0..n as u32 {
        let r = goc_dsu(&mut cha, i) as usize;
        hop[r] = (hop[r].0.min(dinh[i as usize]), hop[r].1.max(dinh[i as usize]));
    }
    let re: Vec<u32> = (0..n as u32).filter(|&i| cha[i as usize] == i).collect();
    for a in 0..re.len() {
        for b in a + 1..re.len() {
            let (p, q) = (hop[re[a] as usize], hop[re[b] as usize]);
            let khe = (p.0 - q.1).max(q.0 - p.1).max(Vec3::ZERO);
            if khe.length() <= gop {
                noi_dsu(&mut cha, re[a], re[b]);
            }
        }
    }
    let mut so = vec![u32::MAX; n];
    let mut ra: Vec<Vec<u32>> = Vec::new();
    for i in 0..n as u32 {
        let r = goc_dsu(&mut cha, i) as usize;
        if so[r] == u32::MAX {
            so[r] = ra.len() as u32;
            ra.push(Vec::new());
        }
        ra[so[r] as usize].push(i);
    }
    ra
}

impl CungTheo {
    /// Dựng ở dáng nghỉ: `dinh` = đỉnh mảnh (đã vừa dáng), `tam` = tam giác mảnh, thân nghỉ (`than_dinh`,
    /// `than_tam`) và `kc_nghi` = `KcLuoi` của thân nghỉ (dựng một lần, dùng chung cho mọi mảnh).
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]], than_dinh: &[Vec3], than_tam: &[[u32; 3]], kc_nghi: &KcLuoi, ts: ThamSoCung) -> CungTheo {
        let khoi = chia_khoi(dinh, tam, ts.gop)
            .into_iter()
            .map(|ds| {
                let buoc = ds.len().div_ceil(ts.so_mau.max(1)).max(1);
                let mut neo: Vec<u32> = Vec::new();
                for &i in ds.iter().step_by(buoc) {
                    let ti = kc_nghi.diem_gan(dinh[i as usize]).1;
                    if let Some(t) = than_tam.get(ti as usize) {
                        neo.extend_from_slice(t);
                    }
                }
                (neo.sort_unstable(), neo.dedup());
                let neo_nghi = neo.iter().map(|&v| than_dinh[v as usize]).collect();
                Khoi { dinh: ds, neo, neo_nghi }
            })
            .collect();
        CungTheo { goc: dinh.to_vec(), khoi, ts }
    }

    /// Số khối cứng.
    pub fn so_khoi(&self) -> usize {
        self.khoi.len()
    }

    /// Đặt mảnh lên thân khung hiện tại `than` (cùng chỉ số đỉnh với thân nghỉ); `kc` = trường kc của thân đó (để
    /// đẩy ra). Ghi đỉnh vào `ra` (cùng thứ tự `dinh` nghỉ).
    pub fn dat(&self, than: &[Vec3], kc: &dyn TruongKc, ra: &mut Vec<Vec3>) -> KetQuaCung {
        (ra.clear(), ra.extend_from_slice(&self.goc));
        let mut kq = KetQuaCung { so_khoi: self.khoi.len() as u32, ..Default::default() };
        for k in &self.khoi {
            let q: Vec<Vec3> = k.neo.iter().map(|&v| than.get(v as usize).copied().unwrap_or(Vec3::NAN)).collect();
            let uv = if q.len() >= 3 && q.iter().all(|p| p.is_finite()) { ung_vien(&k.neo_nghi, &q) } else { Vec::new() };
            // Mỗi ứng viên × hai cách đẩy (`cung_day`: có xoay; dự phòng Σn). Chọn theo khoá (số đỉnh còn trong thân,
            // sâu còn lại, dời đẩy) nhỏ nhất — HẾT XUYÊN trước, rồi mới dời ít; hoà → thứ tự.
            let mut tot: Option<((u32, f32, f32), usize, Vec<Vec3>, KetQuaDay)> = None;
            for j in 0..uv.len().max(1) {
                let x0: Vec<Vec3> = k.dinh.iter().map(|&i| uv.get(j).map_or(self.goc[i as usize], |c| c.ap(self.goc[i as usize]))).collect();
                for cach in 0..2 {
                    let mut x = x0.clone();
                    let d = if cach == 0 { day_khoi(&mut x, kc, self.ts.khe) } else { day_tong(&mut x, kc, self.ts.khe) };
                    let kcs: Vec<f32> = x.iter().map(|p| kc.kc(*p).0).collect();
                    let khoa = (kcs.iter().filter(|&&d| d < 0.0).count() as u32, kcs.iter().map(|d| -d).fold(0.0f32, f32::max), d.doi_max);
                    if tot.as_ref().is_none_or(|t| khoa.partial_cmp(&t.0) == Some(std::cmp::Ordering::Less)) {
                        tot = Some((khoa, j, x, d));
                    }
                }
            }
            let (_, j, x, d) = tot.expect("ít nhất một ứng viên");
            k.dinh.iter().zip(&x).for_each(|(&i, p)| ra[i as usize] = *p);
            kq.chon = kq.chon.max(if uv.len() > 1 && j + 1 == uv.len() { 2 } else { j as u32 });
            kq.doi_day_max = kq.doi_day_max.max(d.doi_max);
            kq.vong_max = kq.vong_max.max(d.vong);
            kq.sau_khop = kq.sau_khop.max(d.sau_vao);
            kq.con_duoi += x.iter().filter(|p| kc.kc(**p).0 < 0.0).count() as u32;
        }
        kq
    }
}
