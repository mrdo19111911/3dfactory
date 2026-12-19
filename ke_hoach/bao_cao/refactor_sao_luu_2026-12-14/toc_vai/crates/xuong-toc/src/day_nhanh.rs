//! Đẩy đỉnh tóc (đã gắn da) ra ngoài da thân MỖI KHUNG, nhanh — TOC-3.6, đường trong app. Thay cho
//! `day_dinh` (dựng lại trường thân `KcHop` mỗi tư thế ~90 ms).
//!
//! Thuật toán (mỗi khung, O(1)/đỉnh khi chuyển động mượt; chỉ cấp phát khi chia luồng — so_luong):
//! 1. Gom vị trí đỉnh vùng thân của khung (lưới thân ĐÃ gắn da, có sẵn mỗi khung); độ dời Δb của chúng có hộp
//!    bao tâm `v`, nửa đường chéo `r` → mọi |Δb − v| ≤ r (bỏ phần tịnh tiến chung: nhân vật đi bộ không làm
//!    mọi đỉnh phải đo lại).
//! 2. Lọc theo cận dưới khoảng cách: `du[i]` (kc tới da sau lần đo gần nhất, chặn trên `TRAN`) giảm đi
//!    |Δp − v| + r mỗi khung (kc bất biến khi cùng dời v); còn > `XET` → bỏ qua (cận Lipschitz).
//! 3. Đỉnh cần đo: ĐI BỘ trên lưới vùng từ tam giác nhớ của khung trước sang tam giác kề tới tam giác có
//!    lăng trụ chứa điểm (toạ độ trọng tâm của hình chiếu ≥ −ε) → kc = kc tới mặt phẳng tam giác (ý của
//!    `xuong_vai::day_ao::DayAoNhanh`). Kẹt/biên → điểm gần nhất trên tam giác cuối, dấu theo pháp tuyến mặt.
//! 4. kc < `toi_thieu` → đẩy ra đúng `toi_thieu` theo pháp tuyến; đo lại một lượt (vùng lõm). kc < −`SAU_MAX`
//!    → nghi bám nhầm mặt (mặt bên kia của đầu): KHÔNG đẩy, đếm `so_bo_sau`.
//! 5. Chỗ lõm (sau vành tai, khe): đi bộ có thể dừng ở lăng trụ của mặt XA (mặt sau vành tai) khi điểm đã lọt
//!    vào sọ → kc dương sai. Tam giác "nghi ngờ" (đánh dấu lúc dựng) được kiểm lại bằng cây tư thế nghỉ.
//! Khởi tạo: tam giác gần nhất qua cây `KcLuoi` của vùng, MỘT lần (hoặc khi dịch chuyển tức thời).
//! NHIỀU PHẦN (`day_phan`): phần 0 = đầu/cổ/ngực/vai, các phần sau = từng xương tay. Mỗi phần có cận `du`,
//! tam giác nhớ, hộp độ dời (v, r) riêng; phần tay thêm cận viên nang bao. Mỗi đỉnh tóc đi qua các phần TAY
//! trước rồi phần 0 (đầu thắng khi tóc kẹp giữa tay và đầu); giới hạn đổi độ dời tính trên tổng.

use crate::day_mot::do_mot;
use crate::day_phan::{can_vien, KhungPhan, PhanDay};
use crate::kieu::{DayTocNhanh, DemDay, ThanVung, Vec3};

/// Số bước đi bộ tối đa mỗi lượt đo.
pub const BUOC_DI_TOI_DA: usize = 48;
/// Đỉnh có cận dưới kc > mức này (m) không cần đo khung này. 3 mm (trước 10 mm): tóc nằm sát da đầu 3–10 mm
/// không còn bị đo lại mỗi khung khi đứng yên (đo trên tóc thật: số lượt đo/khung 3,3k → 1,4k, 0 xuyên).
pub const XET: f32 = 0.003;
/// Chặn trên của cận `du` (m): kc mặt phẳng có thể lớn hơn kc thật tới vùng khác của thân.
pub const TRAN: f32 = 0.04;
/// Sâu hơn mức này (m) dưới mặt phẳng tam giác đang bám → coi là bám nhầm, không đẩy.
pub const SAU_MAX: f32 = 0.08;
/// Số lượt đo/đẩy mỗi đỉnh mỗi khung.
const LUOT: usize = 2;
/// Mỗi luồng ít nhất chừng này đỉnh phải đo (theo khung trước; ít hơn → một luồng, khỏi tốn tạo luồng).
pub const DINH_MOI_LUONG: usize = 2048;
/// Số phần tối đa (1 + 4 xương tay; dư chỗ).
pub const MAX_PHAN: usize = 8;

/// Dữ liệu chỉ đọc dùng chung cho mọi đỉnh của một khung.
struct Chung<'a> {
    phan: &'a [PhanDay],
    khung: &'a [KhungPhan],
    toi: f32,
    gioi_han: f32,
}

/// Trạng thái của một đoạn đỉnh tóc liên tiếp (mỗi luồng một đoạn rời). `tam`/`du`/`cu` xếp [đỉnh][phần].
struct Doan<'a> {
    toc: &'a mut [Vec3],
    p_truoc: &'a mut [Vec3],
    lech: &'a mut [Vec3],
    tam: &'a mut [u32],
    du: &'a mut [f32],
    cu: &'a mut [bool],
}

/// Đo + đẩy một đỉnh với một phần (tối đa `LUOT` lượt). Trả (điểm đích, kc sau cùng). Chỉ lượt 1 (điểm CHƯA
/// đẩy, liên tục giữa các khung) cập nhật tam giác nhớ; lượt sau đi bộ trên bản sao — nếu không, tam giác nhớ
/// nhảy qua lại giữa "của điểm chưa đẩy" và "của điểm đã đẩy" → giật.
/// MẶT ĐỐI DIỆN GẦN (lượt 1): tam giác tới được nằm ở chỗ lõm (`NghiNgo`: sau vành tai, khe) → kiểm bằng cây
/// tư thế nghỉ (`NghiNgo::kiem`); có mặt gần hơn thì bám sang đó, đếm `so_nhay`.
fn do_day(ph: &PhanDay, toi: f32, t: &mut u32, p: Vec3, dem: &mut DemDay) -> (Vec3, f32) {
    let (vung, than): (&ThanVung, &[Vec3]) = (&ph.vung, &ph.than);
    let (mut q, mut kc) = (p, f32::INFINITY);
    let mut t_sao = *t;
    for luot in 0..LUOT {
        let tt = if luot == 0 { &mut *t } else { &mut t_sao };
        let (mut d, mut moi) = do_mot(q, tt, vung, than, toi);
        if luot == 0 {
            if let Some((t2, d2, m2)) = ph.nghi.kiem(q, *tt, d, vung, than, toi) {
                dem.so_nhay += 1;
                (*tt, d, moi) = (t2, d2, m2);
            }
            t_sao = *tt;
        }
        kc = d;
        if !(d < toi) || d < -SAU_MAX {
            dem.so_bo_sau += (d < -SAU_MAX) as u32;
            break;
        }
        q = moi;
        kc = toi;
    }
    (q, kc)
}

/// Xử lý một đoạn đỉnh: mỗi phần lọc theo cận `du` (+ viên nang), đo/đẩy; rồi giới hạn tốc độ đổi độ dời.
fn xu_ly(c: &Chung, d: Doan) -> DemDay {
    let np = c.phan.len();
    let mut dem = DemDay::default();
    for (i, p) in d.toc.iter_mut().enumerate() {
        if !p.is_finite() {
            dem.khong_huu_han += 1;
            continue;
        }
        let mut dich = *p;
        let mut hong = false;
        // Điểm sau phần k (cận `du` của phần k tính tại đó; sau cùng trừ quãng tới vị trí chốt).
        let mut sau = [Vec3::ZERO; MAX_PHAN];
        let mut lw = (dich - d.p_truoc[i]).length();
        for k in (0..np).map(|k| (k + 1) % np) {
            let (ph, kh, j) = (&c.phan[k], &c.khung[k], i * np + k);
            // Cận thô |w − v| ≤ |w| + |v| (một căn mỗi đỉnh); chỉ tính đúng khi cận thô không đủ bỏ qua.
            let mut du = d.du[j] - (lw + kh.v_dai + kh.r);
            if !(du > XET) {
                du = d.du[j] - ((dich - d.p_truoc[i] - kh.v).length() + kh.r);
            }
            if !(du > XET) {
                du = du.max(can_vien(dich, kh.vien));
            }
            if du > XET {
                (d.du[j], d.cu[j], sau[k]) = (du, true, dich);
                continue;
            }
            dem.so_xet += 1;
            if d.cu[j] && ph.vien.is_some() {
                d.tam[j] = ph.nghi.tim_lai(dich, d.tam[j], &ph.vung, &ph.than);
            }
            d.cu[j] = false;
            let (mut q, mut kc) = do_day(ph, c.toi, &mut d.tam[j], dich, &mut dem);
            // Mỗi phần là lưới HỞ (vai cắt khỏi tay, tay cắt khỏi thân): đi bộ dừng ở mép cho "sâu" giả → đỉnh bị
            // đo lại mỗi khung. Tìm lại tam giác gần nhất bằng cây rồi đo lại; vẫn sâu → điểm ở ngoài mép (không
            // đẩy), cận = |kc| tới tam giác gần nhất (chặn `TRAN`).
            let tay_sau = kc < -SAU_MAX;
            if tay_sau {
                d.tam[j] = ph.nghi.tim_lai(dich, d.tam[j], &ph.vung, &ph.than);
                (q, kc) = do_day(ph, c.toi, &mut d.tam[j], dich, &mut dem);
            }
            if !q.is_finite() || kc.is_nan() {
                (hong, d.du[j]) = (true, 0.0);
                break;
            }
            d.du[j] = if tay_sau && kc < -SAU_MAX { (-kc).min(TRAN) } else { kc.clamp(0.0, TRAN) };
            (dich, sau[k]) = (q, q);
            lw = (dich - d.p_truoc[i]).length();
        }
        if hong {
            dem.khong_huu_han += 1;
            continue;
        }
        // Giới hạn tốc độ đổi độ dời đẩy (chống giật); đỉnh chưa từng lệch và không cần đẩy: giữ nguyên bit.
        let muon = dich - *p;
        let lech = if c.gioi_han.is_finite() { d.lech[i] + (muon - d.lech[i]).clamp_length_max(c.gioi_han) } else { muon };
        if lech != muon {
            d.du[i * np..(i + 1) * np].fill(0.0);
        }
        d.lech[i] = lech;
        if lech != Vec3::ZERO {
            dem.so_day += 1;
            *p += lech;
        }
        if np > 1 && lech != Vec3::ZERO {
            for (k, q) in sau[..np].iter().enumerate() {
                let du = &mut d.du[i * np + k];
                *du = (*du - p.distance(*q)).max(0.0);
            }
        }
        d.p_truoc[i] = *p;
    }
    dem
}

impl DayTocNhanh {
    /// Dựng MỘT phần (không viên nang): `than` = toàn bộ đỉnh lưới thân GỐC ở tư thế hiện tại (đánh số như lúc
    /// dựng `vung`), `toc` = đỉnh tóc đã gắn da cùng khung. Vùng rỗng → panic.
    pub fn moi(vung: ThanVung, than: &[Vec3], toc: &[Vec3]) -> DayTocNhanh {
        Self::moi_nhieu(vec![vung], than, toc)
    }

    /// Dựng nhiều phần (`vung_than::cac_vung`): phần 0 như `moi`, các phần sau là tay (có viên nang bao,
    /// tìm lại tam giác khi cũ). Danh sách rỗng hoặc phần rỗng → panic.
    pub fn moi_nhieu(vungs: Vec<ThanVung>, than: &[Vec3], toc: &[Vec3]) -> DayTocNhanh {
        assert!((1..=MAX_PHAN).contains(&vungs.len()), "DayTocNhanh: số phần {} ngoài 1..={MAX_PHAN}", vungs.len());
        let (n, np) = (toc.len(), vungs.len());
        let mut tam_dinh = vec![0u32; n * np];
        let mut phan = Vec::with_capacity(np);
        for (k, v) in vungs.into_iter().enumerate() {
            let (ph, tam) = PhanDay::moi(v, than, toc, k > 0);
            tam.iter().enumerate().for_each(|(i, &t)| tam_dinh[i * np + k] = t);
            phan.push(ph);
        }
        let so_luong = std::thread::available_parallelism().map_or(1, |x| x.get()).min(4);
        DayTocNhanh {
            khung: vec![KhungPhan::default(); np],
            phan,
            tam_dinh,
            p_truoc: toc.to_vec(),
            du: vec![0.0; n * np],
            cu: vec![false; n * np],
            lech: vec![Vec3::ZERO; n],
            gioi_han_buoc: f32::INFINITY,
            so_luong,
            xet_truoc: n as u32,
        }
    }

    /// Số tam giác vùng "nghi ngờ" (chỗ lõm có mặt đối diện gần, xem `day_nghi`), mọi phần.
    pub fn so_tam_nghi_ngo(&self) -> usize {
        self.phan.iter().map(|p| p.nghi.so_co()).sum()
    }

    /// Số đỉnh tóc lúc dựng.
    pub fn so_dinh(&self) -> usize {
        self.p_truoc.len()
    }

    /// Một khung: đẩy `toc` (thế giới, cùng số đỉnh lúc dựng) ra ≥ `toi_thieu` (m) khỏi mọi phần của lưới
    /// thân `than` (toàn bộ đỉnh, khung này). Đỉnh không cần đẩy giữ nguyên bit. Kết quả không phụ thuộc số
    /// luồng (mỗi đỉnh độc lập; đếm cộng theo thứ tự đoạn).
    pub fn day(&mut self, toc: &mut [Vec3], than: &[Vec3], toi_thieu: f32) -> DemDay {
        assert_eq!(toc.len(), self.p_truoc.len(), "DayTocNhanh::day: số đỉnh tóc khác lúc dựng");
        for (ph, kh) in self.phan.iter_mut().zip(self.khung.iter_mut()) {
            *kh = ph.cap_nhat(than);
        }
        let c = Chung { phan: &self.phan, khung: &self.khung, toi: toi_thieu, gioi_han: self.gioi_han_buoc };
        let (n, np) = (toc.len(), self.phan.len());
        // Chia luồng theo số lượt ĐO của khung trước (tạo luồng ~ chục µs, chỉ đáng khi nhiều việc).
        let k = self.so_luong.clamp(1, (self.xet_truoc as usize / DINH_MOI_LUONG).max(1));
        let co = n.div_ceil(k).max(1);
        let doan = toc
            .chunks_mut(co)
            .zip(self.p_truoc.chunks_mut(co))
            .zip(self.lech.chunks_mut(co))
            .zip(self.tam_dinh.chunks_mut(co * np))
            .zip(self.du.chunks_mut(co * np))
            .zip(self.cu.chunks_mut(co * np))
            .map(|(((((toc, p_truoc), lech), tam), du), cu)| Doan { toc, p_truoc, lech, tam, du, cu });
        let mut tong = DemDay::default();
        let mut cong = |d: DemDay| {
            tong.so_xet += d.so_xet;
            tong.so_day += d.so_day;
            tong.so_bo_sau += d.so_bo_sau;
            tong.so_nhay += d.so_nhay;
            tong.khong_huu_han += d.khong_huu_han;
        };
        if k == 1 {
            doan.for_each(|d| cong(xu_ly(&c, d)));
        } else {
            let c = &c;
            std::thread::scope(|s| {
                let tay: Vec<_> = doan.map(|d| s.spawn(move || xu_ly(c, d))).collect();
                tay.into_iter().for_each(|t| cong(t.join().expect("luồng đẩy tóc")));
            });
        }
        self.xet_truoc = tong.so_xet;
        tong
    }
}
