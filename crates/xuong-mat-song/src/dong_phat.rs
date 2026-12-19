//! Đồng phát âm (MAT-8.4): âm vị có thời gian → TrongNut theo khung, có nhìn trước/nhìn sau.
//!
//! Cách làm (mỗi kênh độc lập, O(khung + âm vị)):
//! 1. Chuẩn hoá âm vị thành đoạn liền nhau (khoảng trống → im lặng); mỗi đoạn một KHUNG KHOÁ = khung gần tâm đoạn.
//! 2. Giá trị khoá = bảng viseme (MAT-8.3), chỉnh tối thiểu cho mọi cặp khoá kề nhau đi được dưới giới hạn tốc độ
//!    (minimax có trọng số, `dong_phat_giai`); âm khép môi (PP, rồi FF) ưu tiên cao → giữ gần đủ đỉnh.
//! 3. Giữa hai khoá: giữ giá trị khoá trước, đổi tuyến tính với đúng tốc độ tối đa, đoạn đổi đặt giữa biên hai âm vị
//!    nhưng bị kẹp trong [khoá trước, khoá sau] → âm ngắn được "chuẩn bị" từ âm dài bên cạnh (nhìn trước).
//!
//! Mọi kênh vì vậy có |Δw|·fps ≤ `toc_do`, và jawOpen vẫn chỉ đến từ bảng viseme (không cộng hàm lần hai).

use crate::am_vi::sang_viseme;
use crate::dong_phat_giai::{buoc_an_toan, giai_khoa, BoDem};
use crate::kieu::{AmVi, TrongNut, Viseme};
use crate::viseme::trong_nut_viseme;

/// Tham số đồng phát âm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoDongPhat {
    /// Tốc độ đổi tối đa mỗi kênh (trọng số/giây). Tiêu chuẩn ≤ 25; mặc định chừa 2 % cho sai số làm tròn.
    pub toc_do: f32,
    /// Ưu tiên giữ đỉnh khi hai khoá kề nhau xung đột: PP (P/B/M), FF (F/V), im lặng; các viseme khác 1.
    pub uu_tien_pp: f32,
    pub uu_tien_ff: f32,
    /// Im lặng nhường trước (khoảng lặng đuôi bị cắt ở khung cuối không được kéo âm cuối xuống).
    pub uu_tien_sil: f32,
}

impl ThamSoDongPhat {
    pub const MAC_DINH: ThamSoDongPhat = ThamSoDongPhat { toc_do: 24.5, uu_tien_pp: 4.0, uu_tien_ff: 2.0, uu_tien_sil: 0.25 };
}

/// Một khoá: viseme, khung khoá, biên phải của đoạn (đơn vị khung, số thực), ưu tiên.
#[derive(Clone, Copy, Debug)]
struct Khoa {
    vis: Viseme,
    khung: usize,
    bien: f32,
    uu: f32,
}

fn uu_tien(v: Viseme, ts: &ThamSoDongPhat) -> f32 {
    match v {
        Viseme::Pp => ts.uu_tien_pp,
        Viseme::Ff => ts.uu_tien_ff,
        Viseme::Sil => ts.uu_tien_sil,
        _ => 1.0,
    }
}

/// Đoạn liền nhau (viseme, đầu s, cuối s): sắp theo lúc bắt đầu (ổn định), chồng lấn → âm sau bắt đầu khi âm trước
/// hết, khoảng trống và phần đuôi tới khung cuối → im lặng.
fn chia_doan(am_vi: &[(AmVi, f32, f32)], het: f32) -> Vec<(Viseme, f32, f32)> {
    let mut ds: Vec<(AmVi, f32, f32)> = am_vi.to_vec();
    if ds.windows(2).any(|a| a[1].1 < a[0].1) {
        ds.sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    let mut ra = Vec::with_capacity(2 * ds.len() + 1);
    let mut t = 0.0f32;
    for (a, s, e) in ds {
        let s = s.max(t);
        if e <= s {
            continue;
        }
        if s > t {
            ra.push((Viseme::Sil, t, s));
        }
        ra.push((sang_viseme(a), s, e));
        t = e;
    }
    if het > t {
        ra.push((Viseme::Sil, t, het));
    }
    ra
}

/// Khung đầu tiên f (≤ `so`) có f/fps ≥ t — đúng phép so của `viseme::viseme`.
pub(crate) fn khung_dau(t: f32, fps: f32, so: usize) -> usize {
    let mut f = ((t * fps).floor().max(0.0) as usize).min(so);
    while f < so && (f as f32 / fps) < t {
        f += 1;
    }
    f
}

/// Cửa sổ khung của đoạn [s, e): các khung nằm trong đoạn; không có khung nào (đoạn ngắn hơn một khung) → hai khung
/// kẹp hai bên.
pub(crate) fn cua_so(s: f32, e: f32, fps: f32, so: usize) -> (usize, usize) {
    let (a, b) = (khung_dau(s, fps, so), khung_dau(e, fps, so));
    if a < b { (a, b - 1) } else { (a.saturating_sub(1), a.min(so - 1)) }
}

/// Khoá của các đoạn: khung gần tâm trong cửa sổ, đẩy sau khoá trước nếu trùng; hết chỗ trong cửa sổ → gộp với khoá
/// trước, giữ đoạn ưu tiên cao hơn (bằng nhau: đoạn dài hơn).
fn dung_khoa(doan: &[(Viseme, f32, f32)], fps: f32, so: usize, ts: &ThamSoDongPhat) -> Vec<Khoa> {
    let mut ra: Vec<Khoa> = Vec::with_capacity(doan.len());
    let mut dai_truoc = 0.0f32;
    for &(vis, s, e) in doan {
        let (a, b) = cua_so(s, e, fps, so);
        let mut khung = ((0.5 * (s + e) * fps).round().max(0.0) as usize).clamp(a, b);
        if let Some(p) = ra.last() {
            khung = khung.max(p.khung + 1);
        }
        let k = Khoa { vis, khung, bien: e * fps, uu: uu_tien(vis, ts) };
        match ra.last_mut() {
            Some(p) if khung > b => {
                if (k.uu, e - s) > (p.uu, dai_truoc) {
                    *p = Khoa { khung: p.khung, ..k };
                    dai_truoc = e - s;
                } else {
                    p.bien = k.bien;
                }
            }
            _ => {
                ra.push(k);
                dai_truoc = e - s;
            }
        }
    }
    ra
}

/// Đồng phát âm: `am_vi` = (âm vị, bắt đầu s, kết thúc s) → TrongNut mỗi khung (khung f ở f/fps; số khung như
/// `viseme::viseme` = ceil(kết thúc lớn nhất · fps) + 1). O(khung · kênh dùng + âm vị · kênh dùng).
pub fn dong_phat_am_vi(am_vi: &[(AmVi, f32, f32)], fps: f32, ts: &ThamSoDongPhat) -> Vec<TrongNut> {
    let het = am_vi.iter().map(|a| a.2).fold(0.0, f32::max);
    let so = (het * fps).ceil() as usize + 1;
    let mut ra = vec![[0.0f32; 52]; so];
    let khoa = dung_khoa(&chia_doan(am_vi, so as f32 / fps), fps, so, ts);
    let bang: [TrongNut; 15] = Viseme::TAT_CA.map(trong_nut_viseme);
    let k: Vec<usize> = khoa.iter().map(|x| x.khung).collect();
    let w: Vec<f32> = khoa.iter().map(|x| x.uu).collect();
    let s = buoc_an_toan(ts.toc_do / fps);
    let (mut v, mut u, mut dem) = (Vec::with_capacity(khoa.len()), Vec::with_capacity(khoa.len()), BoDem::default());
    for c in 0..52 {
        if bang.iter().all(|b| b[c] == 0.0) {
            continue;
        }
        v.clear();
        v.extend(khoa.iter().map(|x| bang[x.vis as usize][c]));
        giai_khoa(&v, &w, &k, s, &mut u, &mut dem);
        dien_kenh(&mut ra, c, &khoa, &u, s);
    }
    ra
}

/// Điền kênh `c` giữa các khoá: giữ, đổi tuyến tính dốc `s`/khung quanh biên, kẹp trong [khoá trước, khoá sau].
fn dien_kenh(ra: &mut [TrongNut], c: usize, khoa: &[Khoa], u: &[f32], s: f32) {
    let (Some(dau), Some(cuoi)) = (khoa.first(), khoa.last()) else { return };
    ra[..dau.khung].iter_mut().for_each(|x| x[c] = u[0]);
    ra[cuoi.khung..].iter_mut().for_each(|x| x[c] = u[u.len() - 1]);
    for i in 0..khoa.len() - 1 {
        let (ka, kb, ua, ub) = (khoa[i].khung, khoa[i + 1].khung, u[i], u[i + 1]);
        let dt = (ub - ua).abs() / s.max(1e-9);
        let t0 = (khoa[i].bien - 0.5 * dt).min(kb as f32 - dt).max(ka as f32);
        for (f, x) in ra[ka..kb].iter_mut().enumerate().map(|(j, x)| (ka + j, x)) {
            let a = if dt > 0.0 { ((f as f32 - t0) / dt).clamp(0.0, 1.0) } else { 0.0 };
            x[c] = ua + (ub - ua) * a;
        }
    }
}

/// Giới hạn |w[f] − w[f−1]| ≤ toc_do_toi_da / fps cho mọi kênh (đơn vị: trọng số/giây). Chỉ trễ, không nhìn trước
/// (bộ lọc cũ; `dong_phat_am_vi` là đường MAT-8.4).
pub fn dong_phat(khung: &mut [TrongNut], fps: f32, toc_do_toi_da: f32) {
    let buoc = buoc_an_toan(toc_do_toi_da / fps);
    for f in 1..khung.len() {
        let truoc = khung[f - 1];
        for (x, p) in khung[f].iter_mut().zip(truoc) {
            *x = x.clamp(p - buoc, p + buoc);
        }
    }
}

#[cfg(test)]
#[path = "dong_phat_thu.rs"]
mod thu;
