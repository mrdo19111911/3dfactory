//! "Nâng mảnh to" (G-10, luật R7 "CHIA NHỎ RỒI NÂNG"): `day_khoi_da` chỉ bảo đảm ĐỈNH cách da ≥ khe; tam giác to và phẳng trên sọ cong
//! thì ruột võng xuống ≈ L²/8R, nằm dưới da dù ba đỉnh ở trên da. Ba bước, hàm thuần, tất định, tuần tự:
//! (1) CHỌN trên hình vào (phân loại pha 1 của G-10): mảnh VÕNG (thiếu khe, không xuyên, cạnh dài nhất ≥ `CANH_BO_QUA`) được đánh dấu;
//! mảnh XUYÊN (vật nhô, vắt qua tấm mỏng, khe hẹp: nâng thử đúng mức cần mà hq < `HIEU_QUA`) và mảnh đủ khe để nguyên.
//! (2) CHIA (`chia_mat`): chia đôi cạnh dài nhất của mảnh đánh dấu tới khi cạnh ≤ `CANH_CHIA` (≤ `VONG_CHIA` vòng); cạnh khoá theo nhóm
//! VỊ TRÍ (đỉnh trùng từng bit = một nhóm, R1) nên hai phía đường may chia cùng chỗ; mảnh kề bị cắt ở cạnh chung.
//! (3) NÂNG (`day_mat_lop`) từng nhóm vị trí của mảnh đánh dấu: muốn = clamp(khe − kc, 0, `NANG_TRAN`) theo pháp tuyến da, trần theo
//! LỚP TÓC TRÊN ở vị trí sau khi lớp ấy được nâng; hai mặt gần trùng (t < `KHE_LOP`, |cos| > `COS_CUNG_LOP`) là một lớp.
//! Hq = min trên mẫu gần da (kc < khe + NANG_TRAN) của Σ b_i(p)·(n_i·g(p)) = kc của mẫu tăng bao nhiêu (bậc một) khi cả ba đỉnh nâng 1 đơn vị.
pub use crate::chia_mat::{Chia, CANH_CHIA, VONG_CHIA};
pub use crate::day_mat_lop::{COS_CUNG_LOP, LUOT_LOP, LUOT_NANG};
use crate::kieu::{TruongKc, Vec3};
use std::hash::Hasher;

/// Cạnh dài nhất < ngưỡng này thì bỏ qua tam giác (m).
pub const CANH_BO_QUA: f32 = 0.008;
/// Bước lấy mẫu mặt tam giác (m).
pub const BUOC_MAU: f32 = 0.010;
/// Số ô chia mỗi cạnh tối đa.
pub const CHIA_TOI_DA: usize = 8;
/// Bán kính cong nhỏ nhất của da trơn (m) trong trần độ võng `L²/(6·BK_CONG)`.
pub const BK_CONG: f32 = 0.050;
/// Trần nâng một đỉnh (m).
pub const NANG_TRAN: f32 = 0.008;
/// Nâng thử phải làm chỗ chìm lên được ít nhất bằng ngần này lần mức nâng.
pub const HIEU_QUA: f32 = 0.7;
/// Khe giữ dưới lớp tóc trên (m).
pub const KHE_LOP: f32 = 0.0003;
/// Thiếu nhỏ hơn mức này (m) coi như đủ khe (sai số f32).
pub(crate) const THIEU_BO: f32 = 1e-5;

/// Số đo (m). Bước 1: `so_tam_xet`, `so_tam_thieu`, `so_tam_bo` (xuyên, để nguyên), `thieu_dau` (thiếu lớn nhất của mảnh võng).
/// Bước 2: `so_tam_chia` (mảnh võng được đánh dấu chia), `so_dinh_them`. Bước 3 (theo nhóm vị trí của mảnh đánh dấu): `so_dinh_nang`
/// (chỉ số đỉnh đã dời), `nang_max`, `so_dinh_lop_chan` (NHÓM bị lớp trên cắt mức muốn > 0,05 mm), `so_tam_lop_chan` / `so_tam_vuot`
/// (tam giác có đỉnh thuộc nhóm bị lớp chặn / cần nâng > `NANG_TRAN`), `thieu_con` (khe còn thiếu lớn nhất ở vị trí mới của nhóm
/// không bị chặn: thước hội tụ), `so_luot` (số vòng lặp trần lớp lớn nhất của các lượt nâng, tối đa `LUOT_NANG` lượt),
/// `so_dinh_tran_chan` (NHÓM đã nâng mà mức còn lại của `NANG_TRAN` không đủ bù khe: đếm riêng, không tính vào `thieu_con`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoMat {
    pub so_tam_xet: usize,
    pub so_tam_thieu: usize,
    pub so_tam_bo: usize,
    pub so_tam_vuot: usize,
    pub so_dinh_nang: usize,
    pub thieu_dau: f32,
    pub nang_max: f32,
    pub thieu_con: f32,
    pub so_luot: usize,
    pub so_dinh_lop_chan: usize,
    pub so_dinh_tran_chan: usize,
    pub so_tam_lop_chan: usize,
    pub so_tam_chia: usize,
    pub so_dinh_them: usize,
}

/// Điểm mẫu (vị trí, toạ độ trọng tâm) của tam giác `v` chia `n` ô, bỏ ba đỉnh.
pub(crate) fn mau(v: &[Vec3; 3], n: usize) -> impl Iterator<Item = (Vec3, [f32; 3])> + '_ {
    (0..=n).flat_map(move |i| (0..=n - i).map(move |j| (i, j, n - i - j))).filter(move |&(i, j, k)| i != n && j != n && k != n).map(move |(i, j, k)| ((v[0] * i as f32 + v[1] * j as f32 + v[2] * k as f32) / n as f32, [i as f32 / n as f32, j as f32 / n as f32, k as f32 / n as f32]))
}

fn canh_dai(v: &[Vec3; 3]) -> f32 {
    v[0].distance(v[1]).max(v[1].distance(v[2])).max(v[2].distance(v[0]))
}

/// Số ô chia mỗi cạnh của lưới mẫu.
fn so_o(v: &[Vec3; 3]) -> usize {
    ((canh_dai(v) / BUOC_MAU).ceil() as usize).clamp(2, CHIA_TOI_DA)
}

/// Phép đo chung: (thieu, hq) của mảnh `v` có pháp tuyến đỉnh `n`, kc ba đỉnh `kv` ở đúng vị trí `v`. Mẫu có cận dưới
/// 1-Lipschitz ≥ khe + NANG_TRAN khỏi đo; hq = 1 nếu không có mẫu gần da.
fn xem(v: &[Vec3; 3], n: &[Vec3; 3], kv: [f32; 3], da: &dyn TruongKc, khe: f32) -> (f32, f32) {
    let nguong = khe + NANG_TRAN;
    let (mut thap, mut hq) = (khe, 1.0f32);
    for (q, b) in mau(v, so_o(v)) {
        if (0..3).map(|j| kv[j] - q.distance(v[j])).fold(f32::MIN, f32::max) >= nguong {
            continue;
        }
        let (d, g) = da.kc(q);
        if d < nguong {
            hq = hq.min((0..3).map(|i| b[i] * n[i].dot(g)).sum());
        }
        thap = thap.min(d);
    }
    (khe - thap, hq)
}

/// Băm nhanh cho khoá số nguyên (bit toạ độ, cặp chỉ số). Chỉ dùng để TRA, không bao giờ duyệt theo thứ tự băm.
#[derive(Default)]
pub(crate) struct Bam(u64);
impl Hasher for Bam {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        b.iter().for_each(|&x| self.0 = (self.0.rotate_left(5) ^ x as u64).wrapping_mul(0x517c_c1b7_2722_0a95));
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_u128(&mut self, x: u128) {
        self.write_u64(x as u64);
        self.write_u64((x >> 64) as u64);
    }
}

/// Bước 1: phân loại MỘT lần trên hình vào → cờ "võng" theo tam giác; ghi số đo bước 1 vào `do_`.
fn phan_loai(dinh: &[Vec3], tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool, do_: &mut DoMat) -> Vec<bool> {
    let mut kcs = vec![None; dinh.len()];
    let mut vong = vec![false; tam.len()];
    for (ti, t) in tam.iter().enumerate() {
        let [Some(a), Some(b), Some(c)] = t.map(|i| dinh.get(i as usize).copied()) else { continue };
        let v = [a, b, c];
        let l = canh_dai(&v);
        if !(l >= CANH_BO_QUA) || !xet((a + b + c) / 3.0) {
            continue;
        }
        let k = t.map(|i| *kcs[i as usize].get_or_insert_with(|| da.kc(dinh[i as usize])));
        if k.iter().any(|x| !x.0.is_finite()) || k[0].0.min(k[1].0).min(k[2].0) - l >= khe_mat {
            continue;
        }
        do_.so_tam_xet += 1;
        let n = k.map(|x| x.1);
        let (thieu, hq) = xem(&v, &n, k.map(|x| x.0), da, khe_mat);
        if !(thieu > THIEU_BO) {
            continue;
        }
        do_.so_tam_thieu += 1;
        let hong = thieu > l * l / (6.0 * BK_CONG) || n.iter().any(|y| !y.is_finite() || *y == Vec3::ZERO) || !(hq >= HIEU_QUA);
        let vong_ = !hong && {
            let a = (thieu / hq).min(NANG_TRAN);
            let moi = [0, 1, 2].map(|j| v[j] + n[j] * a);
            xem(&moi, &n, moi.map(|p| da.kc(p).0), da, khe_mat).1 >= HIEU_QUA
        };
        if vong_ {
            vong[ti] = true;
            do_.thieu_dau = do_.thieu_dau.max(thieu);
        } else {
            do_.so_tam_bo += 1;
        }
    }
    vong
}

/// Lõi chung: chọn → chia (≤ `vong` vòng) → nâng.
fn chay(dinh: &mut Vec<Vec3>, tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool, vong: usize) -> (Chia, DoMat) {
    let mut do_ = DoMat::default();
    let dd = phan_loai(dinh, tam, da, khe_mat, xet, &mut do_);
    do_.so_tam_chia = dd.iter().filter(|&&x| x).count();
    if do_.so_tam_chia == 0 {
        return (Chia { tam: tam.to_vec(), cha: Vec::new(), goc: (0..tam.len() as u32).collect() }, do_);
    }
    let n_cu = dinh.len();
    let (chia, dd, nhom) = crate::chia_mat::chia(dinh, tam, dd, vong);
    do_.so_dinh_them = dinh.len() - n_cu;
    crate::day_mat_lop::nang(dinh, &chia.tam, &dd, &nhom, da, khe_mat, &mut do_);
    (chia, do_)
}

/// R7 ở bước ĐẶT: chọn mảnh võng (trọng tâm thoả `xet`), chia nhỏ, nâng. `dinh` được nối dài bằng đỉnh mới (vị trí đã nâng); trả lưới
/// tam giác mới + bảng `cha` (`cha[k]` = hai đỉnh cha của đỉnh `n_cu + k`) + tam giác gốc của từng tam giác mới. Không có mảnh võng:
/// `cha` rỗng, `tam` nguyên, `dinh` không đổi một bit.
pub fn day_mat(dinh: &mut Vec<Vec3>, tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool) -> (Chia, DoMat) {
    chay(dinh, tam, da, khe_mat, xet, VONG_CHIA)
}

/// R7 ở thanh "Chân tóc" (lưới đã chia lúc đặt, KHÔNG chia lại): chỉ chọn + nâng nhóm vị trí của mảnh võng. Số đỉnh / tam giác không đổi.
pub fn nang_mat(dinh: &mut [Vec3], tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool) -> DoMat {
    let mut v = dinh.to_vec();
    let (_, d) = chay(&mut v, tam, da, khe_mat, xet, 0);
    dinh.copy_from_slice(&v);
    d
}
