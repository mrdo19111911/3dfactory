//! Đồ đã may sẵn lên Antonia mặc định (`ke_hoach/do_da_may_2026-12-16.md`): mỗi món là cặp `<id>.glb` + `<id>.gan`.
//! Mỗi đỉnh đồ nghe `K` đỉnh thân: đỉnh = đỉnh trong GLB + Σ w·(thân mới − thân mặc định); da = Σ w·da đỉnh thân.
//! Không tìm điểm gần nhất, không đẩy áo: kéo thanh chỉ còn một phép nhân thưa (`DoMay::dinh_moi`).

use crate::chuyen_trong_so::SO_XUONG_TOI_DA;
use crate::kieu::{BoDo, Da, DocGlb, LoaiManh, Vec3};
use std::path::Path;

const DAU: &[u8; 8] = b"GANDO001";
/// Dấu + n_manh, n_do, n_than, k (u32) + de_giay (f32).
const DAU_TEP: usize = 28;
/// Số đỉnh thân mà mỗi đỉnh đồ nghe.
pub const K: usize = 64;

/// Nội dung tệp `.gan` đã kiểm.
#[derive(Clone, Debug, PartialEq)]
pub struct Gan {
    /// Bề dày đế giày dưới lòng bàn chân (m): nâng người lên chừng này.
    pub de_giay: f32,
    /// Loại từng mảnh, cùng thứ tự mảnh trong GLB.
    pub loai: Vec<LoaiManh>,
    /// Mỗi đỉnh thân: nằm hẳn dưới vải đục.
    pub da_an: Vec<bool>,
    /// `K` ô liền nhau mỗi đỉnh đồ.
    dinh_than: Vec<u16>,
    /// Cùng chỗ với `dinh_than`, mỗi hàng cộng lại bằng 1.
    w: Vec<f32>,
}

/// Đọc byte của tệp `.gan`; sai dấu, sai cỡ, chỉ số ngoài khoảng… → Err nói rõ chỗ hỏng.
pub fn doc_gan(b: &[u8]) -> Result<Gan, String> {
    if b.get(..8) != Some(DAU) {
        return Err("không phải tệp .gan (thiếu dấu GANDO001)".into());
    }
    if b.len() < DAU_TEP {
        return Err(format!("tệp .gan cụt: chỉ có {} byte", b.len()));
    }
    let o4 = |i: usize| [b[i], b[i + 1], b[i + 2], b[i + 3]];
    let [n_manh, n_do, n_than, k] = [8, 12, 16, 20].map(|i| u32::from_le_bytes(o4(i)) as usize);
    let de_giay = f32::from_le_bytes(o4(24));
    if k != K {
        return Err(format!("tệp .gan có k = {k}, app cần {K}"));
    }
    let can = DAU_TEP + n_manh + n_than + 4 * n_do * K;
    if b.len() != can {
        return Err(format!("tệp .gan dài {} byte, phải là {can} ({n_manh} mảnh, {n_do} đỉnh đồ, {n_than} đỉnh thân)", b.len()));
    }
    if !(de_giay.is_finite() && de_giay >= 0.0) {
        return Err(format!("bề dày đế giày sai: {de_giay}"));
    }
    let (loai, b) = b[DAU_TEP..].split_at(n_manh);
    let (da_an, b) = b.split_at(n_than);
    let (cot, w) = b.split_at(2 * n_do * K);
    let loai = loai.iter().map(|&l| match l {
        0 => Ok(LoaiManh::Om),
        1 => Ok(LoaiManh::Rong),
        2 => Ok(LoaiManh::Cung),
        _ => Err(format!("loại mảnh lạ: {l} (chỉ có 0, 1, 2)")),
    });
    if let Some(i) = da_an.iter().position(|&a| a > 1) {
        return Err(format!("da_an của đỉnh thân {i} là {} (chỉ có 0, 1)", da_an[i]));
    }
    let u16_le = |b: &[u8]| b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>();
    let dinh_than = u16_le(cot);
    if let Some(i) = dinh_than.iter().position(|&c| c as usize >= n_than) {
        return Err(format!("đỉnh đồ {} nghe đỉnh thân {}, thân chỉ có {n_than} đỉnh", i / K, dinh_than[i]));
    }
    let mut so = Vec::with_capacity(n_do * K);
    for (i, h) in u16_le(w).chunks_exact(K).enumerate() {
        let tong: u32 = h.iter().map(|&x| x as u32).sum();
        if tong == 0 {
            return Err(format!("đỉnh đồ {i} có tổng trọng số bằng 0"));
        }
        so.extend(h.iter().map(|&x| x as f32 / tong as f32));
    }
    Ok(Gan { de_giay, loai: loai.collect::<Result<_, _>>()?, da_an: da_an.iter().map(|&a| a == 1).collect(), dinh_than, w: so })
}

/// Một món đồ đã may.
#[derive(Clone, Debug)]
pub struct DoMay {
    /// Bộ đồ trên thân mặc định, đủ `loai` và `da` (da không đổi theo thanh kéo).
    pub bo: BoDo,
    pub gan: Gan,
    /// Đỉnh của mọi mảnh nối liền, theo thứ tự mảnh.
    dinh: Vec<Vec3>,
}

impl DoMay {
    /// Đọc `<id>.glb` + `<id>.gan` trong `thu_muc`; `da_than` = trọng số xương của thân.
    pub fn mo(thu_muc: &Path, id: &str, doc: &dyn DocGlb, da_than: &Da) -> Result<DoMay, String> {
        let tep = thu_muc.join(format!("{id}.gan"));
        let b = std::fs::read(&tep).map_err(|e| format!("{}: {e}", tep.display()))?;
        let gan = doc_gan(&b).map_err(|e| format!("{}: {e}", tep.display()))?;
        let mut bo = doc.doc(&thu_muc.join(format!("{id}.glb")))?;
        bo.ten = id.into();
        DoMay::moi(bo, gan, da_than)
    }

    /// Ghép bộ đồ đọc từ GLB với phần gắn kết; gán `loai` và `da` cho từng mảnh.
    pub fn moi(mut bo: BoDo, gan: Gan, da_than: &Da) -> Result<DoMay, String> {
        let dinh: Vec<Vec3> = bo.manh.iter().flat_map(|m| &m.dinh).copied().collect();
        if bo.manh.len() != gan.loai.len() || dinh.len() * K != gan.w.len() {
            return Err(format!("{}: GLB có {} mảnh, {} đỉnh; .gan có {} mảnh, {} đỉnh", bo.ten, bo.manh.len(), dinh.len(), gan.loai.len(), gan.w.len() / K));
        }
        if da_than.so_dinh() != gan.da_an.len() {
            return Err(format!("{}: thân có {} đỉnh, .gan may cho thân {} đỉnh", bo.ten, da_than.so_dinh(), gan.da_an.len()));
        }
        let mut dau = 0;
        for (m, &loai) in bo.manh.iter_mut().zip(&gan.loai) {
            m.loai = loai;
            m.da = Some(da_do(&gan, dau..dau + m.dinh.len(), da_than));
            dau += m.dinh.len();
        }
        Ok(DoMay { bo, gan, dinh })
    }

    /// Đỉnh đồ (mọi mảnh nối liền) khi thân từ `than_goc` (mặc định) thành `than_moi`. Hai thân phải đủ số đỉnh của `.gan`.
    pub fn dinh_moi(&self, than_moi: &[Vec3], than_goc: &[Vec3]) -> Vec<Vec3> {
        let n = self.gan.da_an.len();
        assert!(than_moi.len() == n && than_goc.len() == n, "thân có {} và {} đỉnh, đồ may cho thân {n} đỉnh", than_moi.len(), than_goc.len());
        let doi: Vec<Vec3> = than_moi.iter().zip(than_goc).map(|(m, g)| *m - *g).collect();
        let mut ra = self.dinh.clone();
        // 6 luồng: đo trên máy 24 luồng, nhiều hơn thì phí mở luồng lớn hơn phần tính
        let co = ra.len().div_ceil(std::thread::available_parallelism().map_or(1, |n| n.get()).min(6)).max(1);
        std::thread::scope(|s| {
            for ((khuc, cot), w) in ra.chunks_mut(co).zip(self.gan.dinh_than.chunks(co * K)).zip(self.gan.w.chunks(co * K)) {
                let doi = &doi;
                s.spawn(move || {
                    for ((p, cot), w) in khuc.iter_mut().zip(cot.chunks_exact(K)).zip(w.chunks_exact(K)) {
                        *p += cot.iter().zip(w).fold(Vec3::ZERO, |t, (&c, &w)| t + doi[c as usize] * w);
                    }
                });
            }
        });
        ra
    }

    /// `bo` với đỉnh `dinh` (từ `dinh_moi`).
    pub fn bo_o(&self, dinh: &[Vec3]) -> BoDo {
        let (mut bo, mut con) = (self.bo.clone(), dinh);
        for m in &mut bo.manh {
            let (a, b) = con.split_at(m.dinh.len());
            m.dinh.copy_from_slice(a);
            con = b;
        }
        bo
    }
}

/// Da của các đỉnh đồ `hang` = Σ w·da đỉnh thân, giữ `SO_XUONG_TOI_DA` xương lớn nhất, tổng 1.
fn da_do(gan: &Gan, hang: std::ops::Range<usize>, da_than: &Da) -> Da {
    let mut ra = Da { con_tro: vec![0], ..Da::default() };
    let mut tong = vec![0.0f32; da_than.xuong.iter().max().map_or(0, |&x| x as usize + 1)];
    for i in hang {
        tong.fill(0.0);
        for j in i * K..(i + 1) * K {
            let (xuong, w) = da_than.hang(gan.dinh_than[j] as usize);
            xuong.iter().zip(w).for_each(|(&x, v)| tong[x as usize] += gan.w[j] * v);
        }
        for (x, &w) in tong.iter().enumerate().filter(|t| *t.1 > 0.0) {
            ra.xuong.push(x as u32);
            ra.trong_so.push(w);
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    ra.cat_k(SO_XUONG_TOI_DA).0
}

/// Tam giác da còn vẽ: bỏ tam giác có CẢ BA đỉnh bị ẩn (đỉnh ngoài `da_an` không phải da thân: không ẩn). Mặc nhiều món:
/// `da_an` = hợp của các món.
pub fn tam_da(tam: &[[u32; 3]], da_an: &[bool]) -> Vec<[u32; 3]> {
    tam.iter().filter(|t| !t.iter().all(|&i| da_an.get(i as usize) == Some(&true))).copied().collect()
}
