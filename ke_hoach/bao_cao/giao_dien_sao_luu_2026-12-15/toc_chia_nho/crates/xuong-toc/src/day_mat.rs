//! "Nâng mảnh to" (G-10): `day_khoi_da` chỉ bảo đảm ĐỈNH cách da ≥ khe; tam giác to và phẳng trên sọ cong thì ruột võng
//! xuống ≈ L²/8R, nằm dưới da dù ba đỉnh ở trên da. `day_mat` lấy mẫu MẶT tam giác và nâng CẢ BA đỉnh của mảnh VÕNG theo pháp tuyến da đo
//! MỘT lần trên hình gốc. Phép đo `xem` cho (thieu, hq): hq = min trên mẫu gần da (kc < khe + NANG_TRAN) của Σ b_i(p)·(n_i·g(p)) = kc của mẫu
//! tăng bao nhiêu (bậc một) khi cả ba đỉnh nâng 1 đơn vị. Ba pha: (1) phân loại MỘT lần trên hình gốc: XUYÊN (vật nhô, vắt qua tấm mỏng,
//! khe hẹp: nâng thử đúng mức cần mà hq < `HIEU_QUA`) để NGUYÊN; (2) nâng ≤ `LUOT_TOI_DA` lượt chỉ mảnh võng, `bu = thieu / hq`; mảnh đụng mặt
//! da đối diện (hq < `HIEU_QUA`) thôi đòi nâng; (3) đo lần cuối. Hàm thuần, tất định, tuần tự; đỉnh không được nâng: không đổi MỘT BIT.
//! Đỉnh TRÙNG VỊ TRÍ từng bit (GLB tách đỉnh ở đường may UV) là MỘT đỉnh: mức nâng mỗi lượt của cả nhóm = lớn nhất trong nhóm, nên sau `day_mat` các bản sao vẫn trùng bit.
//! R6b: tổng nâng của nhóm đỉnh ≤ trần theo LỚP TÓC TRÊN ở vị trí SAU khi lớp ấy được nâng (`day_mat_lop`: tia dò một lần trên hình trước
//! khi nâng, khe `KHE_LOP`, lặp ≤ `LUOT_LOP` vòng mỗi lượt), để lớp lót không trồi lên trên lớp ngoài mà vẫn theo được lớp ngoài ra khỏi da.
use crate::day_mat_lop::{do_lop, tran_lap};
pub use crate::day_mat_lop::LUOT_LOP;
use crate::kieu::{TruongKc, Vec3};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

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
/// Số lượt nâng tối đa (sau đó một lượt chỉ đo).
pub const LUOT_TOI_DA: usize = 3;
/// Nâng thử phải làm chỗ chìm lên được ít nhất bằng ngần này lần mức nâng.
pub const HIEU_QUA: f32 = 0.7;
/// R6: khe giữ dưới lớp tóc trên (m).
pub const KHE_LOP: f32 = 0.0003;
/// Thiếu nhỏ hơn mức này (m) coi như đủ khe (sai số f32).
const THIEU_BO: f32 = 1e-5;

/// Số đo (m). Pha 1: `so_tam_xet`, `so_tam_thieu`, `so_tam_bo`, `thieu_dau` (mảnh võng). Pha 3: `so_tam_vuot` (mảnh võng còn thiếu mà có
/// đỉnh chạm trần HOẶC bị da đối diện chặn), `so_tam_lop_chan` (còn thiếu vì lớp trên chặn), `thieu_con` (thiếu lớn nhất của mảnh võng
/// còn lại, không bị trần / da đối diện / lớp trên chặn: thước hội tụ).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoMat {
    pub so_tam_xet: usize,
    pub so_tam_thieu: usize,
    /// Mảnh xuyên, để nguyên.
    pub so_tam_bo: usize,
    /// Mảnh võng bị trần hoặc da đối diện chặn.
    pub so_tam_vuot: usize,
    pub so_dinh_nang: usize,
    pub thieu_dau: f32,
    pub nang_max: f32,
    pub thieu_con: f32,
    pub so_luot: usize,
    /// R6: đỉnh có trần lớp trên < mức cần nâng.
    pub so_dinh_lop_chan: usize,
    /// R6: mảnh võng còn thiếu khe vì lớp trên chặn.
    pub so_tam_lop_chan: usize,
}

/// Điểm mẫu (vị trí, toạ độ trọng tâm) của tam giác `v` chia `n` ô, bỏ ba đỉnh.
pub(crate) fn mau(v: &[Vec3; 3], n: usize) -> impl Iterator<Item = (Vec3, [f32; 3])> + '_ {
    (0..=n).flat_map(move |i| (0..=n - i).map(move |j| (i, j, n - i - j))).filter(move |&(i, j, k)| i != n && j != n && k != n).map(move |(i, j, k)| ((v[0] * i as f32 + v[1] * j as f32 + v[2] * k as f32) / n as f32, [i as f32 / n as f32, j as f32 / n as f32, k as f32 / n as f32]))
}

fn canh_dai(v: &[Vec3; 3]) -> f32 {
    v[0].distance(v[1]).max(v[1].distance(v[2])).max(v[2].distance(v[0]))
}

/// Số ô chia mỗi cạnh của lưới mẫu.
pub(crate) fn chia(v: &[Vec3; 3]) -> usize {
    ((canh_dai(v) / BUOC_MAU).ceil() as usize).clamp(2, CHIA_TOI_DA)
}

/// Phép đo chung: (thieu, hq) của mảnh `v` có pháp tuyến đỉnh `n` (đo một lần trên hình gốc), kc ba đỉnh `kv` ở đúng vị trí `v`. Mẫu có cận dưới
/// 1-Lipschitz ≥ khe + NANG_TRAN khỏi đo; hq = 1 nếu không có mẫu gần da.
fn xem(v: &[Vec3; 3], n: &[Vec3; 3], kv: [f32; 3], da: &dyn TruongKc, khe: f32) -> (f32, f32) {
    let nguong = khe + NANG_TRAN;
    let (mut thap, mut hq) = (khe, 1.0f32);
    for (q, b) in mau(v, chia(v)) {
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

/// Băm nhanh cho khoá `u128` (bit ba toạ độ).
#[derive(Default)]
struct Bam(u64);
impl Hasher for Bam {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        b.iter().for_each(|&x| self.0 = (self.0.rotate_left(5) ^ x as u64).wrapping_mul(0x517c_c1b7_2722_0a95));
    }
    fn write_u128(&mut self, x: u128) {
        self.0 = ((self.0.rotate_left(5) ^ x as u64).wrapping_mul(0x517c_c1b7_2722_0a95).rotate_left(5) ^ (x >> 64) as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

/// Đỉnh có ≥ 2 bản sao trùng vị trí từng bit, với nhóm chứa một đỉnh của mảnh võng `vong_dinh`: (chỉ số đỉnh, nhóm) + số nhóm.
/// Pháp tuyến `n0` (chỉ phụ thuộc vị trí) lan sang mọi bản sao.
fn nhom_ban_sao(dinh: &[Vec3], vong_dinh: impl Iterator<Item = u32>, n0: &mut [Vec3]) -> (Vec<(u32, usize)>, usize) {
    let khoa = |p: Vec3| p.to_array().iter().fold(0u128, |a, x| a << 32 | x.to_bits() as u128);
    let mut tim: HashMap<u128, usize, BuildHasherDefault<Bam>> = HashMap::default();
    let mut ng: Vec<Vec3> = Vec::new();
    for i in vong_dinh {
        tim.entry(khoa(dinh[i as usize])).or_insert_with(|| (ng.push(n0[i as usize]), ng.len() - 1).1);
    }
    let mut dem = vec![0u32; ng.len()];
    let cu: Vec<(u32, usize)> = dinh.iter().enumerate().filter_map(|(i, p)| tim.get(&khoa(*p)).map(|&g| (i as u32, g))).collect();
    cu.iter().for_each(|&(_, g)| dem[g] += 1);
    let cu: Vec<(u32, usize)> = cu.into_iter().filter(|&(_, g)| dem[g] >= 2).collect();
    cu.iter().for_each(|&(i, g)| n0[i as usize] = ng[g]);
    (cu, ng.len())
}

/// Pha 1: phân loại MỘT lần trên hình gốc → tập võng cố định (chỉ số tam giác, thiếu, hq đo trên hình gốc); ghi `n0` của đỉnh đã xét.
fn phan_loai(dinh: &[Vec3], tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool, n0: &mut [Vec3], do_: &mut DoMat) -> Vec<(usize, f32, f32)> {
    let mut kcs = vec![None; dinh.len()];
    let mut vong: Vec<(usize, f32, f32)> = Vec::new();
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
        t.iter().zip(n).for_each(|(&i, ni)| n0[i as usize] = ni);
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
            vong.push((ti, thieu, hq));
            do_.thieu_dau = do_.thieu_dau.max(thieu);
        } else {
            do_.so_tam_bo += 1;
        }
    }
    vong
}

/// Mọi bản sao trong một nhóm nhận giá trị gộp `f` của nhóm (khởi `dau`).
pub(crate) fn dong_bo(x: &mut [f32], nhom: &[(u32, usize)], so_nhom: usize, dau: f32, f: fn(f32, f32) -> f32) {
    if nhom.is_empty() {
        return;
    }
    let mut g = vec![dau; so_nhom];
    nhom.iter().for_each(|&(i, k)| g[k] = f(g[k], x[i as usize]));
    nhom.iter().for_each(|&(i, k)| x[i as usize] = g[k]);
}

/// Pha 2, áp một lượt: đỉnh += n0 · min(nang, tran − tong). Đánh dấu `lop` đỉnh mà trần LỚP (< NANG_TRAN) cắt mức cần. Trả đỉnh đã dời.
fn nang_dinh(dinh: &mut [Vec3], n0: &[Vec3], nang: &[f32], tran: &[f32], tong: &mut [f32], lop: &mut [bool]) -> Vec<bool> {
    let mut act = vec![false; dinh.len()];
    for i in 0..dinh.len() {
        if nang[i] > 0.0 && tran[i] < NANG_TRAN && nang[i] > tran[i] - tong[i] {
            lop[i] = true;
        }
        let d = nang[i].min(tran[i] - tong[i]);
        if d > 0.0 && n0[i].is_finite() && n0[i] != Vec3::ZERO {
            dinh[i] += n0[i] * d;
            tong[i] += d;
            act[i] = true;
        }
    }
    act
}

/// Pha 3: mảnh võng còn thiếu — đỉnh chạm trần 8 mm hoặc bị da đối diện chặn ⇒ "vượt"; đỉnh chạm trần lớp ⇒ "lớp chặn"; còn lại vào thước hội tụ.
fn tong_ket(do_: &mut DoMat, vong: &[(usize, f32, f32)], tam: &[[u32; 3]], thieu_cuoi: &[f32], chan: &[bool], tong: &[f32], tran: &[f32], lop: &[bool]) {
    for (j, &(ti, ..)) in vong.iter().enumerate().filter(|&(j, _)| thieu_cuoi[j] > THIEU_BO) {
        if chan[j] || tam[ti].iter().any(|&i| tong[i as usize] >= NANG_TRAN - 1e-7) {
            do_.so_tam_vuot += 1;
        } else if tam[ti].iter().any(|&i| tran[i as usize] < NANG_TRAN && tong[i as usize] >= tran[i as usize] - 1e-7) {
            do_.so_tam_lop_chan += 1;
        } else {
            do_.thieu_con = do_.thieu_con.max(thieu_cuoi[j]);
        }
    }
    do_.so_dinh_nang = tong.iter().filter(|&&x| x > 0.0).count();
    do_.nang_max = tong.iter().copied().fold(0.0, f32::max);
    do_.so_dinh_lop_chan = lop.iter().filter(|&&x| x).count();
}

/// Nâng đỉnh `dinh` của lưới `tam` để mọi điểm mẫu trên mặt mảnh võng cách da ≥ `khe_mat`, chỉ ở tam giác có trọng tâm
/// thoả `xet`. Xem tài liệu đầu tệp và G-10.
pub fn day_mat(dinh: &mut [Vec3], tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool) -> DoMat {
    let mut do_ = DoMat::default();
    let mut n0 = vec![Vec3::ZERO; dinh.len()];
    let vong = phan_loai(dinh, tam, da, khe_mat, xet, &mut n0, &mut do_);
    let (nhom, so_nhom) = if vong.is_empty() { (Vec::new(), 0) } else { nhom_ban_sao(dinh, vong.iter().flat_map(|&(ti, ..)| tam[ti]), &mut n0) };
    // R6b: tia lớp trên dò MỘT lần trên hình TRƯỚC khi nâng; trần tính lại mỗi lượt theo mức nâng hiện tại của lớp trên
    let gap = if vong.is_empty() { Vec::new() } else { do_lop(dinh, tam, vong.iter().map(|v| v.0), &n0) };
    let song: Vec<bool> = n0.iter().map(|n| n.is_finite() && *n != Vec3::ZERO).collect();
    let mut tran = vec![NANG_TRAN; dinh.len()];
    // Pha 2: nâng; lượt sau chỉ đo lại mảnh có đỉnh vừa nâng hoặc từng bị lớp trên chặn (lớp trên có thể đã lên thêm; kể cả mảnh đã bị
    // chặn: chỉ thôi đòi nâng). `thieu_cuoi` = lần đo gần nhất.
    let mut kcs = vec![None; dinh.len()];
    let mut tong = vec![0.0f32; dinh.len()];
    let mut lop = vec![false; dinh.len()];
    let mut thieu_cuoi = vec![0.0f32; vong.len()];
    let mut chan = vec![false; vong.len()];
    let mut act: Vec<bool> = Vec::new();
    for luot in 0..=LUOT_TOI_DA {
        if luot > 0 {
            kcs.fill(None);
        }
        let mut nang = vec![0.0f32; dinh.len()];
        for (j, &(ti, th0, hq0)) in vong.iter().enumerate() {
            if luot > 0 && !tam[ti].iter().any(|&i| act[i as usize] || lop[i as usize]) {
                continue;
            }
            let (thieu, hq) = if luot == 0 {
                (th0, hq0)
            } else {
                let v = tam[ti].map(|i| dinh[i as usize]);
                let kv = tam[ti].map(|i| kcs[i as usize].get_or_insert_with(|| da.kc(dinh[i as usize])).0);
                xem(&v, &tam[ti].map(|i| n0[i as usize]), kv, da, khe_mat)
            };
            thieu_cuoi[j] = thieu.max(0.0);
            if thieu_cuoi[j] > THIEU_BO && !chan[j] {
                if !(hq >= HIEU_QUA) {
                    chan[j] = true;
                } else {
                    tam[ti].iter().for_each(|&i| nang[i as usize] = nang[i as usize].max(thieu_cuoi[j] / hq));
                }
            }
        }
        dong_bo(&mut nang, &nhom, so_nhom, 0.0, f32::max);
        if luot == LUOT_TOI_DA || nang.iter().all(|&x| x <= 0.0) {
            break;
        }
        // bản sao lấy trần NHỎ nhất của nhóm
        tran = tran_lap(&gap, &nang, &tong, &song, &|x: &mut [f32]| dong_bo(x, &nhom, so_nhom, f32::INFINITY, f32::min)).0;
        act = nang_dinh(dinh, &n0, &nang, &tran, &mut tong, &mut lop);
        if !act.iter().any(|&x| x) {
            break;
        }
        do_.so_luot += 1;
    }
    tong_ket(&mut do_, &vong, tam, &thieu_cuoi, &chan, &tong, &tran, &lop);
    do_
}
