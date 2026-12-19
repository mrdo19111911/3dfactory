//! ĐẨY LƯỚI HIỂN THỊ của mảnh rộng ra khỏi thân (VAI-3.6). Lưới đẹp dựng lại từ proxy (`ap_proxy`) có phần KHÔNG mô
//! phỏng (vỏ rời đi theo thân/vải — `vo_theo`; đỉnh đẹp giữa các đỉnh proxy) và proxy được phép chìm nhẹ vào thân
//! (giới hạn giãn ưu tiên hơn va chạm, `xuong_pbd::buoc_phu::gioi_han_gian`) → bước cuối đẩy lưới hiển thị ra ≥
//! `KHE_DEP` khỏi HỢP thân tư thế, rồi giới hạn giãn chính lưới đó.
//!
//! VÒNG 7 — CHỌN PHÍA THEO VẾT THỜI GIAN (thay máy đẩy đi bộ `DayAoNhanh` + "chặn đẩy xa" của vòng 4–5): ở chỗ thân
//! tự chồng (đùi đè bụng khi ngồi xổm) đẩy theo mặt gần nhất ném đỉnh sang mặt bên kia (giữa hai đùi) trong khi láng
//! giềng ở mặt trước → một cạnh hiển thị giãn hàng trăm %. Luật, mỗi đỉnh đẹp p có kc(p) < `KHE_DEP`:
//! 1. vị trí hiển thị KHUNG TRƯỚC c (khởi đầu = lưới đẹp ở tư thế nghỉ, đã ngoài thân) còn ngoài (kc(c) ≥ KHE_DEP) →
//!    chia đôi đoạn p–c `CHIA_DOI` lần, lấy điểm ngoài sát mặt: đỉnh thoát về PHÍA nó đến (liên tục theo thời gian);
//! 2. không thì `thoat`: lặp q += n·(KHE_DEP − kc(q)) (≤ `SO_BUOC` bước, dời ≤ `DOI_MAX`) — pháp tuyến mặt gần nhất
//!    nằm trong phần thân khác thì bước sau đến lượt mặt đó → ra MẶT NGOÀI CÙNG của hợp (như `day_vay_than`).
//! Trường kc PHẢI là kc của HỢP thân (`KcHop`): dấu đúng ở vùng tự chồng.
//! VỎ CỨNG ĐẨY NGUYÊN KHỐI (vòng 5): thành phần hiển thị mà mọi đỉnh bám CÙNG một tam giác proxy được tịnh tiến
//! nguyên khối theo độ dời dài nhất trong nó, đỉnh còn trong khe `thoat` thêm.
//! GIỚI HẠN GIÃN (vòng 6, `voi_canh`): xen kẽ co cạnh vượt l0·(1 + `GIOI_DEP`) và `thoat` đỉnh vừa dời.
//! KHUNG THEO ĐỈNH PROXY (vòng cuối B1, `khung_dinh`): lưới đẹp dựng bằng `KhungDinh` thay `ap_proxy` (cờ
//! `KHUNG_DINH`). `dinh_ghi` trả thêm lưới ở từng giai đoạn (dựng → thoát → [trơn] → khối cứng → giới hạn) để đo.
//! B0 (đo 2026-12-14, `tests/rong_giai_doan.rs`): dựng từ proxy chỉ giãn 6–20 %; vỡ ở THOÁT (từng đỉnh tự thoát,
//! 100–11361 %) và ở KHỐI CỨNG (tịnh tiến rồi `thoat` lại TỪNG đỉnh → 298–434 %). Vì vậy:
//! - KHỐI CỨNG LẶP: tịnh tiến cả khối, cộng thêm độ dời thoát dài nhất của đỉnh còn trong khe, ≤ `VONG_KHOI` lần
//!   (khối giữ cứng), chỉ phần dư cuối mới `thoat` từng đỉnh.
//! - TRƠN (B2, cờ `TRON`): đỉnh đã thoát gom thành MẢNG liên thông theo cạnh hiển thị; đỉnh không có vết thoát theo
//!   hướng trung bình của các đỉnh có vết trong mảng; rồi trường dời D giải màn chắn (L + diag(w))·D = w⊙δ
//!   (`giai_lap::giai_tq`, w = `W_RANG` ở đỉnh đã thoát, `W_TU_DO` chỗ khác → dốc trải ~1/√W_TU_DO cạnh), bù một
//!   phía (đỉnh còn trong khe thành ràng) ≤ `LUOT_BU` lượt, khởi động ấm từ khung trước; cuối cùng `thoat` phần dư.
//!   ĐO 2026-12-14 (`_thu/vai/vong_cuoi/B_b2*_giai_doan.log`): TỆ hơn ở mọi ô xổm/ngồi (cạnh < 1 mm hai đầu
//!   lệch vài mm sau phần dư; Skirt xổm 276 → 589 %, LowerBody 276 → 726 %) và 1,7× ms → TẮT, giữ mã.
//!   B1 (`KHUNG_DINH`) cũng tắt: dựng thô do_chien 6 → 399 %, LowerBody 15 → 45 %.
//! THOÁT TRƯỢT (vòng 2, cờ `TRUOT`, `day_truot`): thay `gioi_han` (tệp `day_dep_gioi.rs`) bằng co cạnh một phía xen
//! chiếu lên mặt tiếp xúc khoá phía, cụm cạnh < 2 mm cứng; giai đoạn chụp "truot".
//! Tất định (thứ tự chỉ số / cạnh cố định).

use crate::day_truot::{DayTruot, SoTruot};
use crate::khung_dinh_proxy::KhungDinh;
use crate::giai_lap::{LapLuoi, NhoLap};
use crate::kieu::{MoPhongRong, SoDoDay, Vec3};
use crate::proxy::ap_proxy;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

/// Khoảng hở tối thiểu (m) giữa lưới hiển thị mảnh rộng và thân sau khi đẩy.
pub const KHE_DEP: f32 = 0.002;
/// Giới hạn giãn của lưới hiển thị (tỉ lệ, chừa 0,5 % cho bước đẩy cuối) và số vòng tối đa (`DayDep::gioi_han`).
pub const GIOI_DEP: f32 = 0.045;
pub const VONG_DEP: usize = 64;
/// Số lần chia đôi đoạn [đỉnh, vị trí khung trước]; số bước và trần dời (m) của `thoat`.
pub const CHIA_DOI: u32 = 12;
pub const SO_BUOC: usize = 16;
pub const DOI_MAX: f32 = 0.10;
// B2 `lam_tron` (tách tệp cho ≤ 300 dòng; mô-đun con, không sửa `lib.rs`).
#[path = "day_dep_tron.rs"]
mod tron;
// Giới hạn giãn cũ + thoát trượt (vòng 2).
#[path = "day_dep_gioi.rs"]
mod gioi;
/// Mặc định thay `gioi_han` bằng thoát trượt (`day_truot`, kèm `gioi_han` dự phòng).
/// ĐO 2026-12-14 (`_thu/vai/vong_2/B_gd6_G*.log`, `B_ba_bo_T*.log`, cùng bản dựng): 24/24 ô rộng không tệ hơn; váy
/// xổm/ngồi 296,9/126,6 → 109,1/81,8 %, LowerBody 276,3/230,6 → 191,2/38,1 %, Skirt 276,0/106,8 → 155,6/81,9 %
/// (xuyên 1 đỉnh 1,72 → 1,68 / 1,83 mm như cũ), do_chien 4,5/4,5; thời gian đẩy +3–4 % (đo xen kẽ) → BẬT.
pub const TRUOT: bool = true;
/// Mặc định dựng lưới đẹp bằng khung theo đỉnh proxy (B1) thay `ap_proxy`.
pub const KHUNG_DINH: bool = false;
/// Số lần tịnh tiến bổ sung tối đa của khối cứng; trần tổng dời (m).
pub const VONG_KHOI: usize = 8;
pub const DOI_KHOI_MAX: f32 = 0.3;
/// B2 (xem đầu tệp): mặc định, trọng số, số lượt bù, số vòng CG.
pub const TRON: bool = false;
pub const W_RANG: f32 = 1.0;
pub const W_TU_DO: f32 = 0.02;
pub const LUOT_BU: usize = 4;
pub const VONG_CG_TRON: u32 = 64;
pub const W_CANH_MAX: f32 = 100.0;

/// Máy đẩy lưới hiển thị của một mảnh rộng (dựng một lần ở tư thế nghỉ, giữ vị trí khung trước giữa các lần gọi).
#[derive(Clone, Debug)]
pub struct DayDep {
    /// Lưới hiển thị khung trước (khởi đầu: lưới đẹp nghỉ).
    truoc: Vec<Vec3>,
    /// Nhóm đỉnh hiển thị đẩy nguyên khối (mỗi nhóm một vỏ cứng, chỉ số tăng dần).
    khoi: Vec<Vec<u32>>,
    /// Cạnh lưới hiển thị (a < b, độ dài nghỉ) cho giới hạn giãn (`voi_canh`; rỗng = tắt).
    canh: Vec<(u32, u32, f32)>,
    /// B1: khung xoay theo đỉnh proxy (None = `ap_proxy`) và R mỗi đỉnh proxy khung trước.
    khung: Option<KhungDinh>,
    nho_xoay: Vec<[[f32; 3]; 3]>,
    /// B2: Laplace lưới hiển thị (đỉnh trùng gộp; dựng ở `voi_canh`), bật, D khung trước, bộ nhớ CG.
    lap: Option<LapLuoi>,
    tron: bool,
    d_truoc: Vec<Vec3>,
    nho_lap: NhoLap,
    /// Vòng 2: máy thoát trượt (dựng ở `voi_canh`), bật, số đo lần gần nhất.
    truot: Option<DayTruot>,
    dung_truot: bool,
    so_truot: SoTruot,
    /// Bộ nhớ dùng lại: kc tại lưới dựng (mỗi đỉnh) và bản sau khối cứng (cho `gioi_han` dự phòng).
    kc_dung: Vec<(f32, Vec3)>,
    nho_khoi: Vec<Vec3>,
}

/// Ảnh chụp lưới hiển thị theo giai đoạn (tên, đỉnh) — `DayDep::dinh_ghi`.
pub type GiaiDoan = Vec<(&'static str, Vec<Vec3>)>;

/// Đưa `p` ra ngoài hợp thân tới kc ≥ `KHE_DEP` theo pháp tuyến lặp (xem đầu tệp, bước 2).
pub fn thoat(kc: &dyn TruongKc, p: Vec3) -> Vec3 {
    let mut q = p;
    for _ in 0..SO_BUOC {
        let (s, n) = kc.kc(q);
        if s >= KHE_DEP || !s.is_finite() || !n.is_finite() {
            break;
        }
        q += n * (KHE_DEP - s);
    }
    let d = q - p;
    if d.length() > DOI_MAX { p + d * (DOI_MAX / d.length()) } else { q }
}

/// Thoát về phía vị trí `c` của khung trước nếu `c` còn ngoài, không thì `thoat` (xem đầu tệp, bước 1–2).
fn thoat_theo_vet(kc: &dyn TruongKc, p: Vec3, c: Option<Vec3>) -> Vec3 {
    thoat_vet(kc, p, c).0
}

/// Như `thoat_theo_vet`, trả kèm cờ "đã thoát theo vết".
fn thoat_vet(kc: &dyn TruongKc, p: Vec3, c: Option<Vec3>) -> (Vec3, bool) {
    if let Some(c) = c.filter(|c| kc.kc(*c).0 >= KHE_DEP) {
        let (mut a, mut b) = (p, c);
        for _ in 0..CHIA_DOI {
            let m = (a + b) * 0.5;
            if kc.kc(m).0 < KHE_DEP { a = m } else { b = m }
        }
        return (b, true);
    }
    (thoat(kc, p), false)
}

impl DayDep {
    /// Dựng từ trạng thái nghỉ `mp` (thân nghỉ chỉ để kiểm hợp lệ). Lỗi: đỉnh không hữu hạn / thân rỗng.
    pub fn moi(mp: &MoPhongRong, than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> Result<DayDep, String> {
        let dep = ap_proxy(&mp.proxy, &mp.vai.x);
        if let Some(i) = dep.iter().position(|p| !p.is_finite()) {
            return Err(format!("DayDep: đỉnh đẹp {i} không hữu hạn"));
        }
        if than_dinh.is_empty() || than_tam.is_empty() {
            return Err("DayDep: thân rỗng".into());
        }
        let d = DayDep { truoc: dep, khoi: Vec::new(), canh: Vec::new(), khung: None, nho_xoay: Vec::new(), lap: None, tron: TRON,
            d_truoc: Vec::new(), nho_lap: NhoLap::default(), truot: None, dung_truot: gioi::truot_mac_dinh(), so_truot: SoTruot::default(), kc_dung: Vec::new(), nho_khoi: Vec::new() };
        Ok(if KHUNG_DINH { d.khung_dinh(mp, true) } else { d })
    }

    /// Bật/tắt dựng lưới đẹp bằng khung theo đỉnh proxy (B1); đặt lại vết khung trước theo `mp` (trạng thái nghỉ).
    pub fn khung_dinh(mut self, mp: &MoPhongRong, bat: bool) -> DayDep {
        self.khung = bat.then(|| KhungDinh::moi(&mp.proxy));
        self.nho_xoay.clear();
        self.truoc = self.dung(mp);
        self
    }

    /// Bật/tắt làm trơn trường đẩy (B2; cần `voi_canh`).
    pub fn tron(mut self, bat: bool) -> DayDep {
        (self.tron, self.d_truoc) = (bat, Vec::new());
        self
    }

    /// Lưới đẹp dựng từ proxy hiện tại (B1 hoặc `ap_proxy`).
    fn dung(&mut self, mp: &MoPhongRong) -> Vec<Vec3> {
        match &self.khung {
            Some(k) => {
                let mut ra = Vec::new();
                k.ap(&mp.proxy, &mp.vai.x, &mut self.nho_xoay, &mut ra);
                ra
            }
            None => ap_proxy(&mp.proxy, &mp.vai.x),
        }
    }

    /// Đánh dấu vỏ cứng (xem đầu tệp) theo tam giác hiển thị `tam_dep` (cùng chỉ số đỉnh với lưới đẹp của `mp`).
    pub fn vo_cung(mut self, mp: &MoPhongRong, tam_dep: &[[u32; 3]]) -> DayDep {
        let bam = &mp.proxy.bam_dep.tam_than;
        let n = bam.len();
        if n == 0 {
            return self;
        }
        let (ma, so) = crate::manh_nho::thanh_phan_tam(n, tam_dep);
        let mut tam_vo = vec![(u32::MAX, true); so];
        for (t, &c) in tam_dep.iter().zip(&ma) {
            for &v in t {
                let e = &mut tam_vo[c as usize];
                let ti = bam[v as usize];
                *e = if e.0 == u32::MAX { (ti, e.1) } else { (e.0, e.1 && e.0 == ti) };
            }
        }
        let mut khoi = vec![Vec::new(); so];
        let mut da = vec![false; n];
        for (t, &c) in tam_dep.iter().zip(&ma).filter(|(_, &c)| tam_vo[c as usize].1) {
            t.iter().filter(|&&v| !std::mem::replace(&mut da[v as usize], true)).for_each(|&v| khoi[c as usize].push(v));
        }
        khoi.iter_mut().for_each(|k| k.sort_unstable());
        self.khoi = khoi.into_iter().filter(|k| k.len() >= 3).collect();
        self
    }

    /// Đặt cạnh lưới hiển thị cho bước giới hạn giãn: `goc`, `tam` = lưới hiển thị NGHỈ (độ dài gốc của thước).
    pub fn voi_canh(mut self, goc: &[Vec3], tam: &[[u32; 3]]) -> DayDep {
        let mut c: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
        (c.sort_unstable(), c.dedup());
        self.canh = c.into_iter().filter(|&(_, b)| (b as usize) < goc.len()).map(|(a, b)| (a, b, goc[a as usize].distance(goc[b as usize]))).filter(|x| x.2 > 0.0).collect();
        // Đỉnh trùng vị trí (đường may) gộp một ẩn trong Laplace của B2.
        let mut id: Vec<u32> = (0..goc.len() as u32).collect();
        let khoa = |i: u32| goc[i as usize].to_array().map(f32::to_bits);
        id.sort_by_key(|&i| (khoa(i), i));
        let mut dai: Vec<u32> = (0..goc.len() as u32).collect();
        for k in 1..id.len() {
            if khoa(id[k]) == khoa(id[k - 1]) {
                dai[id[k] as usize] = dai[id[k - 1] as usize];
            }
        }
        // Trọng số cạnh l̄/l0 (trần `W_CANH_MAX`): cạnh rất ngắn gần như cứng trong trường dời (thước đếm mọi cạnh).
        let mut lap = LapLuoi::moi(goc.len(), tam, Some(&dai));
        let tb = self.canh.iter().map(|c| c.2 as f64).sum::<f64>() as f32 / self.canh.len().max(1) as f32;
        lap.dat_trong_so(|a, b| (tb / goc[a as usize].distance(goc[b as usize])).min(W_CANH_MAX));
        self.lap = Some(lap);
        self.truot = Some(gioi::dung_truot(goc, tam, &self.khoi));
        self
    }

    /// Lưới hiển thị của `mp` đã đẩy khỏi thân tư thế (dựng `KcHop` của thân). Gọi theo thứ tự khung.
    pub fn dinh(&mut self, mp: &MoPhongRong, than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> (Vec<Vec3>, SoDoDay) {
        self.dinh_voi(mp, than_dinh, than_tam, &KcHop::moi(than_dinh, than_tam, 1e-6))
    }

    /// Như `dinh` với trường kc HỢP thân `kc` dựng sẵn (thân/tam giác chỉ giữ cho giao diện cũ).
    pub fn dinh_voi(&mut self, mp: &MoPhongRong, _than_dinh: &[Vec3], _than_tam: &[[u32; 3]], kc: &dyn TruongKc) -> (Vec<Vec3>, SoDoDay) {
        self.dinh_ghi(mp, kc, None)
    }

    /// Như `dinh_voi`; `ghi` (nếu có) nhận lưới sau từng giai đoạn: "dung", "thoat", "khoi", "gioi_han" | "truot".
    pub fn dinh_ghi(&mut self, mp: &MoPhongRong, kc: &dyn TruongKc, mut ghi: Option<&mut GiaiDoan>) -> (Vec<Vec3>, SoDoDay) {
        let mut chup = |ten: &'static str, v: &[Vec3]| if let Some(g) = ghi.as_deref_mut() { g.push((ten, v.to_vec())) };
        let goc = self.dung(mp);
        chup("dung", &goc);
        let co_vet = self.truoc.len() == goc.len();
        let mut vet = vec![false; goc.len()];
        self.kc_dung.clear();
        let mut dep: Vec<Vec3> = goc
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let k = if p.is_finite() { kc.kc(p) } else { (f32::NAN, Vec3::ZERO) };
                self.kc_dung.push(k);
                if !p.is_finite() || k.0 >= KHE_DEP { return p; }
                let (q, v) = thoat_vet(kc, p, co_vet.then(|| self.truoc[i]));
                vet[i] = v;
                q
            })
            .collect();
        chup("thoat", &dep);
        if self.tron && self.lap.as_ref().is_some_and(|l| l.n == goc.len()) {
            self.lam_tron(&goc, &mut dep, &vet, kc, co_vet);
            chup("tron", &dep);
        }
        let mut so = SoDoDay::default();
        for k in &self.khoi {
            let dai = |a: Vec3, b: Vec3| if b.length() > a.length() { b } else { a };
            let mut doi = k.iter().map(|&i| dep[i as usize] - goc[i as usize]).fold(Vec3::ZERO, dai);
            for _ in 0..VONG_KHOI {
                let them = k.iter().map(|&i| goc[i as usize] + doi).filter(|q| q.is_finite() && kc.kc(*q).0 < KHE_DEP).map(|q| thoat(kc, q) - q).fold(Vec3::ZERO, dai);
                if them == Vec3::ZERO || (doi + them).length() > DOI_KHOI_MAX {
                    break;
                }
                doi += them;
            }
            for &i in k {
                dep[i as usize] = thoat(kc, goc[i as usize] + doi);
            }
        }
        chup("khoi", &dep);
        let ten = self.gioi_hoac_truot(&mut dep, &goc, kc);
        chup(ten, &dep);
        so.so_day =dep.iter().zip(&goc).filter(|(a, b)| a != b).count() as u32;
        self.truoc.clone_from(&dep);
        (dep, so)
    }
}
