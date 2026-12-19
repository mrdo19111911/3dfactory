//! "Nâng mảnh to" (G-10): `day_khoi_da` chỉ bảo đảm ĐỈNH cách da ≥ khe; tam giác to và phẳng trên sọ cong thì ruột võng
//! xuống ≈ L²/8R, nằm dưới da dù ba đỉnh ở trên da. `day_mat` lấy mẫu MẶT tam giác; chỗ thiếu khe `khe_mat` mà là mảnh VÕNG
//! (thiếu ≤ L²/(6·BK_CONG) và nâng thử lên được ≥ `HIEU_QUA`) thì nâng CẢ BA đỉnh theo pháp tuyến da tại từng đỉnh. Mảnh XUYÊN
//! vật nhô (vành tai, …) để NGUYÊN. Ba pha: (1) phân loại MỘT lần trên hình gốc (tập võng cố định, nhớ hq); (2) nâng ≤ `LUOT_TOI_DA`
//! lượt chỉ mảnh võng, `bu = thieu / hq`; (3) đo lần cuối. Hàm thuần, tất định, tuần tự; đỉnh không được nâng: không đổi MỘT BIT.
//! BẢN SAO có vết của `xuong_toc::day_mat` lượt 4 (chỉ để tra bằng chứng; KHÔNG dùng ở `src/`).
#![allow(dead_code)]
use std::sync::Mutex;
use xuong_toc::kieu::{TruongKc, Vec3};

pub static CHON: Mutex<Vec<usize>> = Mutex::new(Vec::new());
/// Mỗi dòng: lượt, tam giác, thiếu hiện tại, hq, nang yêu cầu 3 đỉnh, tổng nâng 3 đỉnh SAU khi áp, loại (võng/vượt)
pub static VET: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Mảnh võng tính vào thieu_con (thiếu > 0,1 mm, không đỉnh nào chạm trần): chỉ số tam giác.
pub static CON: Mutex<Vec<usize>> = Mutex::new(Vec::new());
/// Mảnh võng ở pha 1 (chỉ số tam giác, hq).
pub static VONG: Mutex<Vec<(usize, f32)>> = Mutex::new(Vec::new());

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
/// Thiếu nhỏ hơn mức này (m) coi như đủ khe (sai số f32).
const THIEU_BO: f32 = 1e-5;

/// Số đo (m). Pha 1: `so_tam_xet`, `so_tam_thieu`, `so_tam_bo`, `thieu_dau` (mảnh võng). Pha 3: `so_tam_vuot` (mảnh võng còn thiếu mà có
/// đỉnh chạm trần), `thieu_con` (thiếu lớn nhất của mảnh võng KHÔNG bị trần chặn: thước hội tụ).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoMat {
    pub so_tam_xet: usize,
    pub so_tam_thieu: usize,
    /// Mảnh xuyên, để nguyên.
    pub so_tam_bo: usize,
    /// Mảnh võng bị trần chặn.
    pub so_tam_vuot: usize,
    pub so_dinh_nang: usize,
    pub thieu_dau: f32,
    pub nang_max: f32,
    pub thieu_con: f32,
    pub so_luot: usize,
}

/// Điểm mẫu của tam giác `[a, b, c]` chia `n` ô: lưới trọng tâm, bỏ ba đỉnh.
fn mau(a: Vec3, b: Vec3, c: Vec3, n: usize) -> impl Iterator<Item = Vec3> {
    (0..=n).flat_map(move |i| (0..=n - i).map(move |j| (i, j, n - i - j))).filter(move |&(i, j, k)| i != n && j != n && k != n).map(move |(i, j, k)| (a * i as f32 + b * j as f32 + c * k as f32) / n as f32)
}

fn canh_dai(v: &[Vec3; 3]) -> f32 {
    v[0].distance(v[1]).max(v[1].distance(v[2])).max(v[2].distance(v[0]))
}

/// kc nhỏ nhất (≤ `khe`) trên các điểm mẫu; điểm có cận dưới 1-Lipschitz từ ba đỉnh ≥ mức thấp nhất đang có thì khỏi đo.
fn min_mau(v: [Vec3; 3], k: [f32; 3], da: &dyn TruongKc, khe: f32) -> f32 {
    let n = ((canh_dai(&v) / BUOC_MAU).ceil() as usize).clamp(2, CHIA_TOI_DA);
    let mut thap = khe;
    for p in mau(v[0], v[1], v[2], n) {
        let can = (0..3).map(|j| k[j] - p.distance(v[j])).fold(f32::MIN, f32::max);
        if can < thap {
            thap = thap.min(da.kc(p).0);
        }
    }
    thap
}

/// Một tam giác theo chỉ số: đỉnh hiện tại, kc + pháp tuyến ba đỉnh (đo lười, một lần mỗi lượt).
fn tam_giac(dinh: &[Vec3], t: &[u32; 3], da: &dyn TruongKc, kcs: &mut [Option<(f32, Vec3)>]) -> Option<([Vec3; 3], [(f32, Vec3); 3])> {
    let [Some(a), Some(b), Some(c)] = t.map(|i| dinh.get(i as usize).copied()) else { return None };
    Some(([a, b, c], t.map(|i| *kcs[i as usize].get_or_insert_with(|| da.kc(dinh[i as usize])))))
}

/// Pha 1 cho một tam giác đã qua lọc: `Some((thieu, hq))` nếu VÕNG (hq ≥ `HIEU_QUA`), `None` nếu xuyên. Thiếu ≤ `THIEU_BO` được lọc trước.
fn la_vong(v: [Vec3; 3], k: [(f32, Vec3); 3], thieu: f32, da: &dyn TruongKc, khe: f32) -> Option<f32> {
    if thieu > canh_dai(&v).powi(2) / (6.0 * BK_CONG) || k.iter().any(|x| !x.1.is_finite() || x.1 == Vec3::ZERO) {
        return None;
    }
    let a = thieu.min(NANG_TRAN);
    let moi = [0, 1, 2].map(|j| v[j] + k[j].1 * a);
    let kn = moi.map(|p| da.kc(p).0);
    let hq = (thieu - (khe - min_mau(moi, kn, da, khe))) / a;
    (hq >= HIEU_QUA && kn.iter().all(|x| x.is_finite())).then_some(hq)
}

/// Nâng đỉnh `dinh` của lưới `tam` để mọi điểm mẫu trên mặt mảnh võng cách da ≥ `khe_mat`, chỉ ở tam giác có trọng tâm
/// thoả `xet`. Xem tài liệu đầu tệp và G-10.
pub fn day_mat(dinh: &mut [Vec3], tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool) -> DoMat {
    let mut do_ = DoMat::default();
    let mut kcs = vec![None; dinh.len()];
    // Pha 1: phân loại một lần trên hình gốc → tập võng cố định (chỉ số tam giác, hq)
    let mut vong: Vec<(usize, f32)> = Vec::new();
    for (ti, t) in tam.iter().enumerate() {
        let Some((v, k)) = tam_giac(dinh, t, da, &mut kcs) else { continue };
        let l = canh_dai(&v);
        if !(l >= CANH_BO_QUA) || !xet((v[0] + v[1] + v[2]) / 3.0) || k.iter().any(|x| !x.0.is_finite()) || k[0].0.min(k[1].0).min(k[2].0) - l >= khe_mat {
            continue;
        }
        do_.so_tam_xet += 1;
        let thieu = khe_mat - min_mau(v, k.map(|x| x.0), da, khe_mat);
        if !(thieu > THIEU_BO) {
            continue;
        }
        do_.so_tam_thieu += 1;
        match la_vong(v, k, thieu, da, khe_mat) {
            Some(hq) => {
                vong.push((ti, hq));
                do_.thieu_dau = do_.thieu_dau.max(thieu);
            }
            None => do_.so_tam_bo += 1,
        }
    }
    *VONG.lock().unwrap() = vong.clone();
    // Pha 2: nâng; lượt sau chỉ đo lại mảnh có đỉnh vừa nâng. `thieu_cuoi` giữ lần đo gần nhất (= hiện tại) của từng mảnh võng.
    let mut tong = vec![0.0f32; dinh.len()];
    let mut thieu_cuoi = vec![0.0f32; vong.len()];
    let mut act: Vec<bool> = Vec::new();
    for luot in 0..=LUOT_TOI_DA {
        kcs.fill(None);
        let mut nang = vec![0.0f32; dinh.len()];
        for (j, &(ti, hq)) in vong.iter().enumerate() {
            if luot > 0 && !tam[ti].iter().any(|&i| act[i as usize]) {
                continue;
            }
            let Some((v, k)) = tam_giac(dinh, &tam[ti], da, &mut kcs) else { continue };
            thieu_cuoi[j] = (khe_mat - min_mau(v, k.map(|x| x.0), da, khe_mat)).max(0.0);
            if thieu_cuoi[j] > THIEU_BO {
                tam[ti].iter().for_each(|&i| nang[i as usize] = nang[i as usize].max(thieu_cuoi[j] / hq));
            }
        }
        if luot == LUOT_TOI_DA || nang.iter().all(|&x| x <= 0.0) {
            break;
        }
        act = vec![false; dinh.len()];
        let chon = CHON.lock().unwrap().clone();
        let yc: Vec<(usize, [f32; 3])> = vong.iter().filter(|(ti, _)| chon.contains(ti)).map(|&(ti, _)| (ti, tam[ti].map(|i| nang[i as usize]))).collect();
        for i in 0..dinh.len() {
            let n = kcs[i].map_or(Vec3::ZERO, |k| k.1);
            let d = nang[i].min(NANG_TRAN - tong[i]);
            if d > 0.0 && n.is_finite() && n != Vec3::ZERO {
                dinh[i] += n * d;
                tong[i] += d;
                act[i] = true;
            }
        }
        for (ti, y) in &yc {
            let (j, hq) = vong.iter().enumerate().find(|(_, v)| v.0 == *ti).map(|(j, v)| (j, v.1)).unwrap();
            let tg = tam[*ti].map(|i| tong[i as usize]);
            VET.lock().unwrap().push(format!("{luot}\t{ti}\t{:.3}\t{hq:.3}\t{:.3}/{:.3}/{:.3}\t{:.3}/{:.3}/{:.3}", thieu_cuoi[j] * 1e3, y[0] * 1e3, y[1] * 1e3, y[2] * 1e3, tg[0] * 1e3, tg[1] * 1e3, tg[2] * 1e3));
        }
        if !act.iter().any(|&x| x) {
            break;
        }
        do_.so_luot += 1;
    }
    // Pha 3: mảnh võng còn thiếu — có đỉnh chạm trần thì "bị trần chặn", không thì tính vào thước hội tụ
    for (j, &(ti, _)) in vong.iter().enumerate().filter(|&(j, _)| thieu_cuoi[j] > THIEU_BO) {
        if tam[ti].iter().any(|&i| tong[i as usize] >= NANG_TRAN - 1e-7) {
            do_.so_tam_vuot += 1;
        } else {
            do_.thieu_con = do_.thieu_con.max(thieu_cuoi[j]);
        }
    }
    *CON.lock().unwrap() = vong.iter().enumerate().filter(|&(j, &(ti, _))| thieu_cuoi[j] > 1e-4 && !tam[ti].iter().any(|&i| tong[i as usize] >= NANG_TRAN - 1e-7)).map(|(_, v)| v.0).collect();
    {
        let chon = CHON.lock().unwrap().clone();
        for (j, &(ti, hq)) in vong.iter().enumerate().filter(|(_, v)| chon.contains(&v.0)) {
            let tg = tam[ti].map(|i| tong[i as usize]);
            VET.lock().unwrap().push(format!("cuoi\t{ti}\t{:.3}\t{hq:.3}\t-\t{:.3}/{:.3}/{:.3}", thieu_cuoi[j] * 1e3, tg[0] * 1e3, tg[1] * 1e3, tg[2] * 1e3));
        }
    }
    do_.so_dinh_nang = tong.iter().filter(|&&x| x > 0.0).count();
    do_.nang_max = tong.iter().copied().fold(0.0, f32::max);
    do_
}
