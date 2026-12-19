//! Chuyển tiếp a → b: trộn chéo hoặc quán tính (inertialization) (DONG-5.3).
//!
//! QUYẾT ĐỊNH:
//! - Kết quả KHÔNG lặp, fps + số xương + tên/thứ tự theo `a` (xương a có mà b thiếu → tiếp tục a). Khung k ở giây
//!   t = k/fps; t < tai → a(t) (khung nguyên giữ từng bit); t ≥ tai → b ở giây τ = t − tai. Số khung =
//!   ⌊(tai + (F_b − 1)/fps_b)·fps⌋ + 1 (phát tới khung cuối của b). a tiếp tục chạy trong lúc chuyển (lặp → vòng,
//!   có dịch chu kỳ của `tron::dich_chu_ky_xuong`; không lặp → kẹp cuối).
//! - Gốc: xương 0 (luôn là gốc vì cha đứng trước con) của b được dời NGANG (x, z) cho khớp a lúc chuyển — nhân vật đi
//!   tiếp từ chỗ a dừng, không giật về gốc toạ độ của b. Phần đứng (y) để trộn/quán tính xử lý.
//! - dai THỰC = max(dai xin, `dai_toi_thieu`) ≤ (F_b − 1)/fps_b, ghi ở meta `KHOA_CHUYEN_TIEP` (dai ≤ 0 xin = cắt
//!   thẳng, vẫn bị nâng). tai kẹp [0, thời lượng a] (a lặp: ≤ `VONG_TOI_DA` vòng). Clip hỏng → bản sao clip kia.
//! - Trộn chéo: w = `duong_cong`(τ/dai, `TI_LE_DOI_TOC`); slerp xoay, lerp tịnh tiến, nút gạt.
//! - Quán tính: phát b, cộng độ lệch `DoLech` tắt dần (khớp vị trí + vận tốc, C¹; bậc 5 C² của vòng 1 cho đỉnh cao
//!   hơn nên bỏ). Xoay: x = véc-tơ quay của a·b⁻¹ (nhân TRÁI: q = exp(x)·b).
//! - Meta: xem `meta_ra`.

use crate::kieu::{ChuyenDong, KieuChuyenTiep, Q, V3};
use crate::noi_suy::{slerp_ban_cau, thoi_luong};
use crate::tron::{dich_chu_ky_xuong, hinh_tai, hop_le, kenh_hinh_hop, tinh_tien_tai, vi_tri, xoay_tai, ViTri, KHOA_LECH_PHA};

/// Độ lệch quán tính (véc-tơ) tắt dần trong T: x(τ) = x₀·(1 − w(σ)) + v₀·T·g(σ), σ = τ/T, w = `duong_cong`,
/// g(σ) = σ(1 − σ)² (g(0) = 0, g'(0) = 1, g(1) = g'(1) = 0). Khớp vị trí + vận tốc tại mối (C¹), về 0 cùng vận tốc 0.
#[derive(Clone, Copy, Debug, Default)]
struct DoLech {
    x0: V3,
    v0: V3,
}

impl DoLech {
    fn tai(&self, tau: f64, t: f64) -> V3 {
        let s = (tau / t).clamp(0.0, 1.0);
        self.x0 * (1.0 - duong_cong(s, 0.5)) + self.v0 * (t * s * (1.0 - s) * (1.0 - s))
    }
}

/// Mẫu một clip ở giây `giay` (fps của clip), có dịch chu kỳ.
struct Mau<'a> {
    cd: &'a ChuyenDong,
    dich: Vec<V3>,
}

impl Mau<'_> {
    fn vt(&self, giay: f64) -> ViTri {
        vi_tri(self.cd, giay * self.cd.fps as f64)
    }
    fn q(&self, v: &ViTri, b: usize) -> Q {
        xoay_tai(self.cd, v, b)
    }
    fn t(&self, v: &ViTri, b: usize) -> V3 {
        tinh_tien_tai(self.cd, v, b, self.dich[b])
    }
}

/// Véc-tơ quay (log) của q, chọn bán cầu w ≥ 0.
fn log_q(q: Q) -> V3 {
    let q = if q.w < 0.0 { -q } else { q };
    q.to_scaled_axis()
}

/// Bảng đa thức quán tính: mỗi xương (xoay, tịnh tiến) + mỗi kênh nút gạt (thành phần x).
struct QuanTinh {
    xoay: Vec<DoLech>,
    tinh_tien: Vec<DoLech>,
    hinh: Vec<DoLech>,
}

/// Dựng bảng quán tính lúc chuyển (giây `tai` của a, giây 0 của b). Vận tốc: a sai phân trung tâm, b sai phân tiến
/// bậc 2, bước dt = 1/fps ra. Xoay: x₀ = log(a·b⁻¹), v₀ = ω_a − (a·b⁻¹)·ω_b (véc-tơ quay nhân trái).
fn dung_quan_tinh(a: &Mau, b: &Mau, tai: f64, dt: f64, nb_b: usize, dich_goc: V3, kenh: &[Vec<Option<usize>>]) -> QuanTinh {
    let va: [ViTri; 3] = [a.vt(tai - dt), a.vt(tai), a.vt(tai + dt)];
    let vb: [ViTri; 3] = [b.vt(0.0), b.vt(dt), b.vt(2.0 * dt)];
    let van_toc = |xa: [V3; 3], xb: [V3; 3]| (xa[2] - xa[0]) / (2.0 * dt) - (xb[1] * 4.0 - xb[2] - xb[0] * 3.0) / (2.0 * dt);
    let (mut xoay, mut tinh_tien) = (Vec::with_capacity(nb_b), Vec::with_capacity(nb_b));
    for x in 0..nb_b {
        let qa = va.map(|v| a.q(&v, x));
        let qb = vb.map(|v| b.q(&v, x));
        let lech = qa[1] * qb[0].inverse();
        let ra = [log_q(qa[0] * qa[1].inverse()), V3::ZERO, log_q(qa[2] * qa[1].inverse())];
        let rb = [V3::ZERO, log_q(qb[1] * qb[0].inverse()), log_q(qb[2] * qb[0].inverse())];
        let wa = van_toc(ra, [V3::ZERO; 3]);
        let wb = van_toc([V3::ZERO; 3], rb);
        xoay.push(DoLech { x0: log_q(lech), v0: wa + lech * wb });
        let d = if x == 0 { dich_goc } else { V3::ZERO };
        let (ta, tb) = (va.map(|v| a.t(&v, x)), vb.map(|v| b.t(&v, x) + d));
        tinh_tien.push(DoLech { x0: ta[1] - tb[0], v0: van_toc(ta, tb) });
    }
    let hinh = kenh
        .iter()
        .map(|k| {
            let ha = k[0].map_or([0.0; 3], |c| va.map(|v| hinh_tai(&a.cd.hinh[c].1, &v)));
            let hb = k[1].map_or([0.0; 3], |c| vb.map(|v| hinh_tai(&b.cd.hinh[c].1, &v)));
            DoLech { x0: V3::X * (ha[1] - hb[0]), v0: van_toc(ha.map(|h| V3::X * h), hb.map(|h| V3::X * h)) }
        })
        .collect();
    QuanTinh { xoay, tinh_tien, hinh }
}

/// Đường cong 0 → 1 dạng gia tốc hình thang: tăng tốc đều trên [0, r], vận tốc đều, giảm tốc đều trên [1 − r, 1];
/// vận tốc đỉnh 1/(1 − r), |w''| = 1/(r(1 − r)). r = ½ là bang-bang (|w''| = 4, nhỏ nhất có thể; smootherstep 5,77).
/// Vận tốc liên tục, gia tốc nhảy bậc (không gai).
fn duong_cong(s: f64, r: f64) -> f64 {
    let s = s.clamp(0.0, 1.0);
    let v = 1.0 / (1.0 - r);
    if s <= r {
        0.5 * v / r * s * s
    } else if s <= 1.0 - r {
        0.5 * v * r + v * (s - r)
    } else {
        1.0 - 0.5 * v / r * (1.0 - s) * (1.0 - s)
    }
}

/// Tỉ lệ đoạn đổi tốc r của trộn chéo, CỐ ĐỊNH theo dai (không theo fps): |w''| = 1/(r(1 − r)) = 7,2/T². Trộn chéo
/// cộng 2w'·(b' − a') + w''·(b − a) vào gia tốc hai clip; vận tốc trộn gần đều với đổi tốc ngắn cho đỉnh thấp nhất
/// ở 30 fps (quét r ∈ {0,1; 0,2; 0,3; 0,5}); 1/6 = đúng một khung ở dai 0,2 s @ 30 fps (giữ số đo vòng 2).
pub const TI_LE_DOI_TOC: f64 = 1.0 / 6.0;
/// Số vòng tối đa clip a lặp được trước mốc chuyển (chặn `tai_giay` cực lớn xin bộ nhớ khổng lồ).
pub const VONG_TOI_DA: f64 = 64.0;
/// Hệ số c, k_v và trần (giây) của luật dai tối thiểu (xem `dai_toi_thieu`). 4 (hệ số x₀) = đỉnh bang-bang; c, k_v
/// KHỚP THỰC NGHIỆM trên golden đi P1/P2/P3 + nghỉ (30 fps): k_v = 1 (k_v = 2 nâng đi→đi); c chỉ hợp trong khoảng
/// hẹp (0,331; 0,349) — đi P1→P2 ≤ 0,1 s cần c ≥ 0,331, đi P1→nghỉ ≥ 0,2 s cần c ≤ 0,349 — lấy giữa 0,34.
pub const HE_SO_DAI: f64 = 0.34;
pub const HE_SO_VAN_TOC: f64 = 1.0;
pub const TRAN_DAI: f64 = 1.0;
/// Đoạn chi chuẩn (m): gia tốc góc → thang gia tốc khớp cho kênh tịnh tiến (dời cả cây con; hông riêng chỉ ~3 m/s²).
pub const DOAN_CHUAN: f64 = 0.4;
/// Khoá meta ghi chuyển tiếp thực dùng: JSON {"tai_giay", "dai_xin", "dai_giay", "kieu"}.
pub const KHOA_CHUYEN_TIEP: &str = "chuyen_tiep";

/// Phần chung của `chuyen_tiep` / `dai_toi_thieu`: tai đã kẹp, mẫu hai clip, số xương chung, dời gốc ngang.
struct ChuanBi<'a> {
    tai: f64,
    ma: Mau<'a>,
    mb: Mau<'a>,
    nb_b: usize,
    dich_goc: V3,
}

fn chuan_bi<'a>(a: &'a ChuyenDong, b: &'a ChuyenDong, tai_giay: f64) -> ChuanBi<'a> {
    let tai_max = thoi_luong(a) * if a.lap { VONG_TOI_DA } else { 1.0 };
    let tai = if tai_giay.is_finite() { tai_giay.clamp(0.0, tai_max) } else { 0.0 };
    let (ma, mb) = (Mau { cd: a, dich: dich_chu_ky_xuong(a) }, Mau { cd: b, dich: dich_chu_ky_xuong(b) });
    let nb_b = a.so_xuong.min(b.so_xuong);
    let lech = if nb_b > 0 { ma.t(&ma.vt(tai), 0) - mb.t(&mb.vt(0.0), 0) } else { V3::ZERO };
    ChuanBi { tai, ma, mb, nb_b, dich_goc: V3::new(lech.x, 0.0, lech.z) }
}

/// Bước sai phân (giây) CỐ ĐỊNH của `dai_toi_thieu`: luật theo giây, không theo fps dựng (clip `doi_fps` gãy khúc không phồng A).
pub const BUOC_DO: f64 = 1.0 / 30.0;

/// Gia tốc đỉnh của clip lấy mẫu mỗi `BUOC_DO` giây: (góc cục bộ rad/s², tịnh tiến m/s²); lặp → qua mối.
fn gia_toc_dinh(m: &Mau) -> (f64, f64) {
    let (h, n) = (BUOC_DO, (thoi_luong(m.cd) / BUOC_DO).round() as isize);
    let (dau, cuoi) = if m.cd.lap { (0, n) } else { (1, n) };
    let mut g = (0.0f64, 0.0f64);
    for k in dau..cuoi {
        let v = [-1, 0, 1].map(|d| m.vt((k + d) as f64 * h));
        for x in 0..m.cd.so_xuong {
            let (q, t) = (v.map(|v| m.q(&v, x)), v.map(|v| m.t(&v, x)));
            g.0 = g.0.max((log_q(q[2] * q[1].inverse()) - log_q(q[1] * q[0].inverse())).length() / (h * h));
            g.1 = g.1.max((t[2] - t[1] * 2.0 + t[0]).length() / (h * h));
        }
    }
    g
}

/// T nhỏ nhất để đỉnh gia tốc độ lệch dự kiến 4|x₀|/T² + k_v|v₀|/T ≤ c·A: T = (k_v·v + √(k_v²v² + 16·cA·x)) / (2cA).
fn thoi_gian_can(d: &DoLech, a_max: f64) -> f64 {
    let (x, v) = (d.x0.length(), d.v0.length());
    if x + v <= 1e-9 {
        return 0.0;
    }
    if !(a_max > 1e-9) {
        return TRAN_DAI;
    }
    let ca = HE_SO_DAI * a_max;
    (HE_SO_VAN_TOC * v + (HE_SO_VAN_TOC * HE_SO_VAN_TOC * v * v + 16.0 * ca * x).sqrt()) / (2.0 * ca)
}

/// Độ dài chuyển tiếp tối thiểu (giây) để gia tốc tại mối ≤ 1,5 × max(a, b) — luật chung theo độ lệch thực ở mối:
/// mỗi xương, x₀ = độ lệch xoay (véc-tơ quay a·b⁻¹) / tịnh tiến (gốc đã dời ngang), v₀ = chênh vận tốc (như quán
/// tính). A: kênh xoay = gia tốc góc đỉnh hai clip; kênh tịnh tiến = max(gia tốc tịnh tiến đỉnh, A_góc·`DOAN_CHUAN`).
/// dai_min = min(`TRAN_DAI`, max mọi kênh `thoi_gian_can`); sai phân bước `BUOC_DO` giây. Clip hỏng → 0.
pub fn dai_toi_thieu(a: &ChuyenDong, b: &ChuyenDong, tai_giay: f64) -> f64 {
    if !(hop_le(a) && hop_le(b)) {
        return 0.0;
    }
    dai_toi_thieu_cb(&chuan_bi(a, b, tai_giay))
}

fn dai_toi_thieu_cb(c: &ChuanBi) -> f64 {
    let qt = dung_quan_tinh(&c.ma, &c.mb, c.tai, BUOC_DO, c.nb_b, c.dich_goc, &[]);
    let (ga, gb) = (gia_toc_dinh(&c.ma), gia_toc_dinh(&c.mb));
    let ar = ga.0.max(gb.0);
    let at = ga.1.max(gb.1).max(ar * DOAN_CHUAN);
    let xoay = qt.xoay.iter().map(|d| thoi_gian_can(d, ar));
    xoay.chain(qt.tinh_tien.iter().map(|d| thoi_gian_can(d, at))).fold(0.0, f64::max).min(TRAN_DAI)
}

/// Meta ra: meta a giữ nguyên; khoá chỉ b có → thêm; khoá trùng mà khác giá trị → giá trị b ghi ở `sau.<khoá>`.
/// Bỏ khoá chu kỳ (`quang_duong_chu_ky`, `lech_pha`, kể cả bản `sau.`) vì kết quả không lặp.
fn meta_ra(a: &ChuyenDong, b: &ChuyenDong) -> std::collections::BTreeMap<String, String> {
    let mut meta = a.meta.clone();
    for (k, v) in &b.meta {
        match meta.get(k) {
            None => drop(meta.insert(k.clone(), v.clone())),
            Some(cu) if cu != v => drop(meta.insert(format!("sau.{k}"), v.clone())),
            _ => {}
        }
    }
    for k in ["quang_duong_chu_ky", KHOA_LECH_PHA] {
        meta.remove(k);
        meta.remove(&format!("sau.{k}"));
    }
    meta
}

/// Phát `a` tới `tai_giay`, chuyển sang `b` trong `dai_giay` (b bắt đầu từ giây 0 của nó), rồi phát hết `b`.
pub fn chuyen_tiep(a: &ChuyenDong, b: &ChuyenDong, tai_giay: f64, dai_giay: f64, kieu: KieuChuyenTiep) -> ChuyenDong {
    match (hop_le(a), hop_le(b)) {
        (true, true) => {}
        (false, true) => return b.clone(),
        _ => return a.clone(),
    }
    let fps = a.fps as f64;
    let c = chuan_bi(a, b, tai_giay);
    let dai_xin = if dai_giay.is_finite() && dai_giay > 0.0 { dai_giay } else { 0.0 };
    let dai = dai_xin.max(dai_toi_thieu_cb(&c)).min((b.so_khung - 1) as f64 / b.fps as f64);
    let ChuanBi { tai, ma, mb, nb_b, dich_goc } = c;
    let r_tron = TI_LE_DOI_TOC;
    let so_khung = ((tai + (b.so_khung - 1) as f64 / b.fps as f64) * fps + 1e-9).floor() as usize + 1;
    let nb = a.so_xuong;
    let (ten_hinh, kenh) = kenh_hinh_hop(&[a, b]);
    let kenh: Vec<Vec<Option<usize>>> = (0..ten_hinh.len()).map(|h| vec![kenh[0][h], kenh[1][h]]).collect();
    let qt = (kieu == KieuChuyenTiep::QuanTinh && dai > 0.0)
        .then(|| dung_quan_tinh(&ma, &mb, tai, 1.0 / fps, nb_b, dich_goc, &kenh));
    let mut meta = meta_ra(a, b);
    let mo_ta = format!(r#"{{"tai_giay":{tai},"dai_xin":{dai_xin},"dai_giay":{dai},"kieu":"{kieu:?}"}}"#);
    meta.insert(KHOA_CHUYEN_TIEP.into(), mo_ta);
    let mut ra = ChuyenDong { ten: format!("{}→{}", a.ten, b.ten), fps: a.fps, so_khung, so_xuong: nb, lap: false, meta, ..Default::default() };
    ra.xoay.reserve(so_khung * nb);
    ra.tinh_tien.reserve(so_khung * nb);
    ra.hinh = ten_hinh.into_iter().map(|t| (t, Vec::with_capacity(so_khung))).collect();
    for k in 0..so_khung {
        let t = k as f64 / fps;
        let va = ma.vt(t);
        if t < tai - 1e-12 {
            khung_mot_clip(&ma, &va, &kenh, 0, &mut ra);
            continue;
        }
        let tau = t - tai;
        let vb = mb.vt(tau);
        let s = if dai > 0.0 { tau / dai } else { 1.0 };
        let xong = s >= 1.0 - 1e-9; // hết cửa sổ (dung sai làm tròn τ/dai) → b nguyên
        for x in 0..nb {
            let (q, tt) = if x >= nb_b {
                (ma.q(&va, x), ma.t(&va, x))
            } else {
                let (qb, tb) = (mb.q(&vb, x), mb.t(&vb, x) + if x == 0 { dich_goc } else { V3::ZERO });
                match (&qt, xong) {
                    (_, true) => (qb, tb),
                    (Some(qt), _) => {
                        let q = (Q::from_scaled_axis(qt.xoay[x].tai(tau, dai)) * qb).normalize();
                        (q, tb + qt.tinh_tien[x].tai(tau, dai))
                    }
                    (None, _) => {
                        let w = duong_cong(s, r_tron);
                        (slerp_ban_cau(ma.q(&va, x), qb, w), ma.t(&va, x).lerp(tb, w))
                    }
                }
            };
            ra.xoay.push(q.as_quat());
            ra.tinh_tien.push(tt.as_vec3());
        }
        for (h, (_, v)) in ra.hinh.iter_mut().enumerate() {
            let hb = kenh[h][1].map_or(0.0, |c| hinh_tai(&b.hinh[c].1, &vb));
            let x = match (&qt, xong) {
                (_, true) => hb,
                (Some(qt), _) => hb + qt.hinh[h].tai(tau, dai).x,
                (None, _) => {
                    let ha = kenh[h][0].map_or(0.0, |c| hinh_tai(&a.hinh[c].1, &va));
                    ha + (hb - ha) * duong_cong(s, r_tron)
                }
            };
            v.push(x as f32);
        }
    }
    ra
}

/// Đẩy nguyên một khung của một clip (chỉ số clip `nguon` trong `kenh`).
fn khung_mot_clip(m: &Mau, v: &ViTri, kenh: &[Vec<Option<usize>>], nguon: usize, ra: &mut ChuyenDong) {
    for x in 0..ra.so_xuong {
        ra.xoay.push(m.q(v, x).as_quat());
        ra.tinh_tien.push(m.t(v, x).as_vec3());
    }
    for (h, (_, ds)) in ra.hinh.iter_mut().enumerate() {
        ds.push(kenh[h][nguon].map_or(0.0, |c| hinh_tai(&m.cd.hinh[c].1, v)) as f32);
    }
}
