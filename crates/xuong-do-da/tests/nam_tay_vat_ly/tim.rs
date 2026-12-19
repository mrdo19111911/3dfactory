//! Tư thế ỨNG VIÊN "nắm tay vật lý" (vòng 3): 4 ngón dài như cổng; ngón cái TÌM theo ĐÚNG trục và giới hạn của bảng khớp
//! (`xuong-dong/src/gioi_han_bang.rs` dòng 86–88, chép ở `goc_bang.rs`; góc theo `gioi_han.rs`).
//! 9 tham số p = [CMC xoắn, gập, dạng, MCP xoắn, gập, dạng, IP xoắn, gập, dạng] (độ), kẹp trong giới hạn.
//!
//! RÀNG BUỘC CỨNG: hở capsule cái–{trỏ, giữa, nhẫn, út, lòng bàn} ≥ `le` với MỌI bộ bán kính trong `sets` (mặc định: trung vị
//! và phân vị 75 % của ca; test thêm cả hai cấu hình); đầu cái (đuôi Distal) ở phía LƯNG đốt giữa trỏ hoặc giữa.
//! MỤC TIÊU "cuộn sát" (KHÔNG dùng chấm da): khoảng cách đầu cái → điểm mặt lưng đốt giữa (mm) + 0,3 × góc ngón cái–mặt phẳng
//! lòng bàn (độ) + phạt nhẹ khi tham số cách biên giới hạn < 1,5°.
use crate::ban_kinh::phan_vi;
use crate::capsule::{doan_bk, kc_doan, Doan};
use crate::ctx::{doan_xuong, kc_doan_diem, Ca};
use crate::goc_bang::{q_tu_truc, truc_bang, Truc, GH_CAI};
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::*;

/// Hở tối thiểu mặc định lúc TÌM (m): dư 0,1 mm để sai số f32 giữa hai đường tính không lật dấu.
pub const LE_AN_TOAN: f64 = 1e-4;
pub type P = [f64; 9];
/// Tên 5 cặp ngón cái.
pub const TEN_CAI: [&str; 5] = ["trỏ", "giữa", "nhẫn", "út", "lòng bàn"];
pub const TEN_KHOP: [&str; 9] = ["CMC xoắn", "CMC gập", "CMC dạng", "MCP xoắn", "MCP gập", "MCP dạng", "IP xoắn", "IP gập", "IP dạng"];

/// Giới hạn (min, max) độ của tham số thứ `i` (khớp i/3, thành phần i%3 = xoắn/gập/dạng).
pub fn gh(i: usize) -> (f64, f64) {
    GH_CAI[i / 3][i % 3]
}

/// Kẹp `p` vào giới hạn bảng.
pub fn kep(p: &mut P) {
    for i in 0..9 {
        p[i] = p[i].clamp(gh(i).0, gh(i).1);
    }
}

/// Phạt nhẹ khi tham số cách biên giới hạn < 1,5° (đơn vị ~ mm của hàm mục tiêu).
pub fn phat_bien(p: &P) -> f64 {
    (0..9).map(|i| { let d = (p[i] - gh(i).0).min(gh(i).1 - p[i]); ((1.5 - d) / 1.5).max(0.0) }).sum()
}

/// Kết quả tìm cho một tay.
#[derive(Clone, Debug)]
pub struct Goc {
    pub p: P,
    /// Hở 5 cặp cái–{trỏ, giữa, nhẫn, út, lòng bàn} (m), nhỏ nhất trên mọi bộ bán kính.
    pub ho: [f64; 5],
    /// Khoảng cách đầu cái → điểm mặt lưng đốt giữa trỏ/giữa gần nhất (m).
    pub xa: f64,
    /// Góc ngón cái (đầu Metacarpal → đầu cái) so với mặt phẳng lòng bàn (độ).
    pub goc: f64,
    /// Thoả mọi ràng buộc cứng.
    pub kha_thi: bool,
    /// Không dùng (chấm da đã bỏ); NaN.
    pub da: f64,
    pub ghi_chu: String,
}

/// Số đo hình học của một dáng ngón cái.
#[derive(Clone, Debug)]
pub struct Cham {
    pub ho: [f64; 5],
    /// (cặp, bộ bán kính) cho hở nhỏ nhất.
    pub tai: (usize, usize),
    pub xa: f64,
    /// `xa` trừ bán kính trung vị đốt cuối ngón cái (≈ 0 = chạm mặt).
    pub xa_mat: f64,
    pub lung: bool,
    pub goc: f64,
    pub kha: bool,
}

/// Đốt giữa trỏ/giữa ở dáng cổng: (đầu, cuối, bán kính, pháp tuyến lưng).
pub struct Lung {
    pub a: DVec3,
    pub e: DVec3,
    pub r: f64,
    pub n: DVec3,
}

/// Dữ liệu cố định của một tay (4 ngón như cổng) để chấm nhanh ngón cái.
pub struct Tay<'a> {
    pub ca: &'a Ca,
    pub s: usize,
    pub cai: [usize; 3],
    pub goc_cai: Mat4,
    /// Mỗi bộ bán kính: (nhãn, bán kính theo xương, đoạn cố định của 4 ngón + lòng bàn).
    pub sets: Vec<(String, Vec<f64>, Vec<Doan>)>,
    pub le: f64,
    pub lung: Vec<Lung>,
    pub nghi: Vec<Trs>,
    pub truc: [Truc; 3],
    pub nm: DVec3,
}

impl<'a> Tay<'a> {
    /// Mặc định: hai bộ bán kính của `ca` (trung vị, phân vị 75 %), hở ≥ `LE_AN_TOAN`.
    pub fn moi(ca: &'a Ca, tg_cong: &[Mat4], s: usize) -> Tay<'a> {
        let sets = [("trung vị".to_string(), ca.bk.clone()), ("p75".to_string(), phan_vi(ca, 0.75))];
        Tay::moi_voi(ca, tg_cong, s, &sets, LE_AN_TOAN)
    }

    /// `tg_cong` = ma trận thế giới của tư thế cổng (4 ngón + bàn dùng nguyên); `sets` = (nhãn, bán kính theo chỉ số xương).
    pub fn moi_voi(ca: &'a Ca, tg_cong: &[Mat4], s: usize, sets: &[(String, Vec<f64>)], le: f64) -> Tay<'a> {
        let k = &ca.nv.khung;
        let c = &ca.dai[s][1];
        let cai = [c[0], c[1], c[2]];
        assert_eq!((k.xuong[c[1]].cha, k.xuong[c[2]].cha, k.xuong[c[0]].cha), (Some(c[0]), Some(c[1]), Some(ca.dai[s][0][0])));
        let sets = sets.iter().map(|(n, bk)| {
            (n.clone(), bk.clone(), doan_bk(ca, tg_cong, s, bk).into_iter().filter(|d| d.ch != 1).collect())
        }).collect();
        // pháp tuyến lòng bàn lúc nghỉ; dấu theo chiều đầu ngón dài dịch khi gập (phía lòng bàn)
        let h = |i: usize| k.dau(i).as_dvec3();
        let (b, tr, ut) = (ca.dai[s][0][0], ca.dai[s][2][0], ca.dai[s][5][0]);
        let nm = (h(tr) - h(b)).cross(h(ut) - h(b)).normalize();
        let dich: f64 = (2..6).map(|ch| {
            let d = *ca.dai[s][ch].last().unwrap();
            (doan_xuong(&tg_cong[d], k.xuong[d].dai).1 - doan_xuong(&k.xuong[d].nghi, k.xuong[d].dai).1).dot(nm)
        }).sum();
        let lung0 = if dich >= 0.0 { -nm } else { nm };
        let lung = [2usize, 3].iter().map(|&ch| {
            let d = ca.dai[s][ch][1];
            let (a, e) = doan_xuong(&tg_cong[d], k.xuong[d].dai);
            let dq = DMat3::from_mat4(tg_cong[d].as_dmat4()) * DMat3::from_mat4(k.xuong[d].nghi.as_dmat4()).inverse();
            Lung { a, e, r: ca.bk[d], n: (dq * lung0).normalize() }
        }).collect();
        let truc = [0, 1, 2].map(|i| truc_bang(ca, cai[i], true));
        Tay { ca, s, cai, goc_cai: tg_cong[ca.dai[s][0][0]], sets, le, lung, nghi: nghi_cuc_bo(k), truc, nm }
    }

    /// Phép xoay cục bộ (f32) của 3 xương cái cho tham số `p` (độ theo trục bảng).
    pub fn xoay(&self, p: &P) -> [Quat; 3] {
        std::array::from_fn(|i| q_tu_truc(&self.truc[i], [p[3 * i], p[3 * i + 1], p[3 * i + 2]]))
    }

    /// Ma trận thế giới của 3 xương cái.
    pub fn the_gioi(&self, p: &P) -> [Mat4; 3] {
        let q = self.xoay(p);
        let (mut w, mut ra) = (self.goc_cai, [Mat4::IDENTITY; 3]);
        for i in 0..3 {
            let n = &self.nghi[self.cai[i]];
            w *= Trs { r: (n.r * q[i]).normalize(), ..n.clone() }.ma_tran();
            ra[i] = w;
        }
        ra
    }

    /// Số đo của ngón cái ở ma trận thế giới `w` (3 xương).
    pub fn do_tu_the_gioi(&self, w: &[Mat4; 3]) -> Cham {
        let k = &self.ca.nv.khung;
        let seg: Vec<(DVec3, DVec3)> = (0..3).map(|i| doan_xuong(&w[i], k.xuong[self.cai[i]].dai)).collect();
        let mut ho = [f64::INFINITY; 5];
        let mut tai = (0, 0);
        let mut nho = f64::INFINITY;
        for (si, (_, bk, co_dinh)) in self.sets.iter().enumerate() {
            for (j, &ch) in [2usize, 3, 4, 5, 0].iter().enumerate() {
                for (i, &(a, e)) in seg.iter().enumerate() {
                    let r = bk[self.cai[i]];
                    for y in co_dinh.iter().filter(|y| y.ch == ch && !(ch == 0 && i == 0)) {
                        let h = kc_doan(a, e, y.a, y.e) - r - y.r;
                        ho[j] = ho[j].min(h);
                        if h < nho { (nho, tai) = (h, (j, si)) }
                    }
                }
            }
        }
        let tip = seg[2].1;
        let (mut xa, mut lung) = (f64::INFINITY, false);
        for l in &self.lung {
            xa = xa.min(tip.distance((l.a + l.e) * 0.5 + l.n * l.r));
            let (_, t) = kc_doan_diem(tip, l.a, l.e);
            lung |= (tip - (l.a + (l.e - l.a) * t)).dot(l.n) > 0.0;
        }
        let dir = tip - w[0].w_axis.truncate().as_dvec3();
        let goc = (dir.dot(self.nm).abs() / dir.length().max(1e-12)).clamp(0.0, 1.0).asin().to_degrees();
        let r_cuoi = self.sets.first().map_or(0.0, |s| s.1[self.cai[2]]);
        Cham { ho, tai, xa, xa_mat: xa - r_cuoi, lung, goc, kha: lung && nho >= self.le }
    }

    /// Số đo của tham số `p`.
    pub fn cham(&self, p: &P) -> Cham {
        self.do_tu_the_gioi(&self.the_gioi(p))
    }

    /// Thoả ràng buộc cứng?
    pub fn kha_thi(&self, p: &P) -> bool {
        self.cham(p).kha
    }

    /// Hàm mục tiêu (nhỏ hơn = tốt hơn); ∞ nếu vi phạm ràng buộc cứng.
    pub fn chi_phi(&self, p: &P) -> f64 {
        let c = self.cham(p);
        if c.kha { c.xa * 1e3 + 0.3 * c.goc + phat_bien(p) } else { f64::INFINITY }
    }

    /// Mô tả ràng buộc đang chặn ở `p`: khớp nằm đúng biên + cặp/bộ bán kính có hở nhỏ nhất.
    pub fn rang_buoc(&self, p: &P) -> String {
        let c = self.cham(p);
        let bien: Vec<String> = (0..9).filter(|&i| (p[i] - gh(i).0).min(gh(i).1 - p[i]) < 0.05).map(|i| format!("{} {:+.1} (biên)", TEN_KHOP[i], p[i])).collect();
        format!("hở nhỏ nhất {:.2} mm tại cái–{} / bán kính '{}'; khớp ở biên: {}", c.ho[c.tai.0] * 1e3, TEN_CAI[c.tai.0], self.sets[c.tai.1].0,
                if bien.is_empty() { "không".into() } else { bien.join(", ") })
    }

    /// Dựng tư thế: `base` (cổng) với ngón cái của tay này đặt theo `p`.
    pub fn dung(&self, base: &TuTheChuan, p: &P) -> TuTheChuan {
        let mut t = base.clone();
        self.ap_dung(&mut t, p);
        t
    }

    /// Ghi xoay ngón cái theo `p` vào `t`.
    pub fn ap_dung(&self, t: &mut TuTheChuan, p: &P) {
        let q = self.xoay(p);
        for i in 0..3 {
            let b = self.cai[i];
            t.xoay[b] = q[i];
            let n = &self.nghi[b];
            t.tu_the.cuc_bo[b] = Trs { r: (n.r * q[i]).normalize(), ..n.clone() };
        }
    }
}

/// Tư thế cổng + ngón cái thay bằng góc `g` (trái, phải); 4 ngón giữ nguyên.
pub fn ung_vien(ca: &Ca, tay: [&Tay; 2], g: [&Goc; 2]) -> TuTheChuan {
    let mut t = ca.tt_nam.clone();
    for s in 0..2 {
        tay[s].ap_dung(&mut t, &g[s].p);
    }
    t.ten = "nam_tay_vat_ly".into();
    t
}
