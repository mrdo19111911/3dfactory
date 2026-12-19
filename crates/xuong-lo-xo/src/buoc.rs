//! Ghép bước lò xo: cập nhật cả cây chuỗi theo thứ tự cha → con — mục TOC-2.6.
//!
//! Mỗi khớp, đúng thứ tự: verlet → ràng độ dài → va chạm (tự ràng lại độ dài) → quaternion cục bộ → cập
//! nhật `mt[xương]`. Trạng thái hạt f64; đầu ra f32. dt cố định: nơi gọi dùng `DongHo::so_buoc` rồi gọi
//! `buoc` đúng số lần với `dt = DongHo::dt` — cùng chuỗi chuyển động gốc theo BƯỚC thì 30/60/144 fps cho
//! cùng trạng thái từng bit. Thứ tự: chuỗi theo `c`, khớp theo `ChuoiLoXo::khop`; không song song, không
//! HashMap, không cấp phát trong `buoc`.

use crate::do_dai::giu_do_dai_d;
use crate::kieu::{BoKhung, ChuoiLoXo, DVec3, DemBuoc, KhopLoXo, Mat4, NghiKhop, TrangThaiLoXo, Trs, TuThe};
use crate::kieu::VaChamTheGioi;
use crate::loc_gan::LocGan;
use crate::va_cham_gan::va_cham_khop_gan;
use crate::va_cham_khop::va_cham_khop_d;
use crate::verlet::{huong_nghi, verlet_d};
use crate::xoay::xoay_cuc_bo_d;
use xuong_kieu::kieu::nghi_cuc_bo;

/// Khớp có độ dài dưới ngưỡng này (m) không mô phỏng (xương lá dài 0, như joint cuối của VRM).
pub const L0_TOI_THIEU: f64 = 1e-6;
/// Khớp có danh sách hình va chạm không quá ngắn này thì không dùng lọc gần (`loc_gan`).
const IT_HINH: usize = 4;

/// Dựng trạng thái ban đầu: với mỗi chuỗi, mỗi khớp tính `NghiKhop` từ `khung` (nghỉ) và đặt
/// `hien = truoc = đuôi ở tư thế hiện tại` (`mt[b]` · đuôi trong hệ xương, f64). `mt` = ma trận xương →
/// thế giới của tư thế hiện tại (thiếu xương → dùng ma trận nghỉ). Đuôi nghỉ của khớp k = đầu xương của
/// khớp k+1 nếu có, không thì `BoKhung::duoi`. Xương ngoài `khung` → khớp l0 = 0 (bị bỏ qua khi bước).
pub fn khoi_tao(c: &[ChuoiLoXo], khung: &BoKhung, mt: &[Mat4]) -> Vec<TrangThaiLoXo> {
    let cb = nghi_cuc_bo(khung);
    c.iter().map(|ch| khoi_tao_chuoi(ch, khung, &cb, mt)).collect()
}

fn khoi_tao_chuoi(ch: &ChuoiLoXo, khung: &BoKhung, cb: &[Trs], mt: &[Mat4]) -> TrangThaiLoXo {
    let n = ch.khop.len();
    let mut tt = TrangThaiLoXo { hien: Vec::with_capacity(n), truoc: Vec::with_capacity(n), nghi: Vec::with_capacity(n) };
    let so = khung.so_xuong();
    for (j, k) in ch.khop.iter().enumerate() {
        let b = k.xuong;
        if b >= so {
            tt.nghi.push(NghiKhop { xuong: b, ..Default::default() });
            tt.hien.push(DVec3::ZERO);
            tt.truoc.push(DVec3::ZERO);
            continue;
        }
        let duoi_nghi = match ch.khop.get(j + 1) {
            Some(kk) if kk.xuong < so => khung.dau(kk.xuong),
            _ => khung.duoi(b),
        };
        let duoi_cb = khung.xuong[b].nghi.as_dmat4().inverse().transform_point3(duoi_nghi.as_dvec3());
        let m = mt.get(b).copied().unwrap_or(khung.xuong[b].nghi).as_dmat4();
        let duoi = m.transform_point3(duoi_cb);
        let l0 = (duoi - m.w_axis.truncate()).length();
        let truc = duoi_cb.try_normalize().unwrap_or(DVec3::Y).as_vec3();
        tt.nghi.push(NghiKhop { xuong: b, cha: khung.xuong[b].cha, cb: cb[b], truc, l0 });
        tt.hien.push(duoi);
        tt.truoc.push(duoi);
    }
    tt
}

/// MỘT bước cố định `dt` cho mọi chuỗi, theo thứ tự `c` rồi thứ tự khớp (cha trước con; chuỗi mọc từ
/// xương của chuỗi khác phải đứng sau chuỗi đó). Mỗi khớp: verlet → giữ độ dài → va chạm (`vc`, nhóm
/// `ChuoiLoXo::nhom_va_cham`) → ghi xoay cục bộ vào `tu_the.cuc_bo[xương].r` và cập nhật `mt[xương]`
/// (để khớp con dùng ma trận cha mới). Xương ngoài chuỗi không đổi trong `mt` — nơi gọi tự FK lại nếu cần.
/// `tt` dài bằng `c` (từ `khoi_tao`); `khung` chỉ để kiểm cỡ. Trả `DemBuoc`: NaN/Inf KHÔNG vào trạng thái
/// (khớp lỗi được đặt lại và đếm), ca va chạm bất khả và khớp bỏ qua được đếm.
pub fn buoc(
    c: &[ChuoiLoXo],
    tt: &mut [TrangThaiLoXo],
    khung: &BoKhung,
    tu_the: &mut TuThe,
    mt: &mut [Mat4],
    vc: &VaChamTheGioi,
    dt: f32,
) -> DemBuoc {
    let mut dem = DemBuoc::default();
    if !(dt.is_finite() && dt > 0.0) {
        dem.dt_sai = true;
        return dem;
    }
    let so = khung.so_xuong().min(mt.len()).min(tu_the.cuc_bo.len());
    let mut gan = LocGan::moi();
    for (ch, st) in c.iter().zip(tt.iter_mut()) {
        gan.nap_nhom(vc, &ch.nhom_va_cham);
        let nhom = |_| (ch.nhom_va_cham.as_slice(), f64::INFINITY);
        buoc_chuoi(ch, st, nhom, vc, (dt as f64, CheDoVa::MacDinh), so, tu_the, mt, &mut dem, &mut gan);
    }
    dem
}

/// Đường va chạm của một bước. `MacDinh` = `va_cham_khop_d` (điểm ngoài mọi collider trên mặt cầu `l0`);
/// `Doan` = như mặc định + `va_cham_doan::day_doan`; `DacTa` = `va_cham_dac_ta::va_cham_tuan_tu_d` (kiểu
/// tham chiếu: lần lượt từng collider, đẩy rồi chiếu lại, không lặp — CHỈ để đối chiếu golden).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CheDoVa {
    MacDinh,
    Doan,
    DacTa,
}

impl From<bool> for CheDoVa {
    fn from(doan: bool) -> Self {
        if doan { CheDoVa::Doan } else { CheDoVa::MacDinh }
    }
}

/// Bước MỘT chuỗi; khớp j dùng nhóm va chạm `nhom(j).0` (vào `vc`) — `buoc` đưa `ch.nhom_va_cham`,
/// `buoc_loc` đưa danh sách hình đã lọc theo tầm với — và `nhom(j).1` = giới hạn tầm với cho `gan` (ứng
/// viên của lọc gần đã nạp cho chuỗi này, xem `loc_gan`). `so` = min(số xương, `mt.len()`,
/// `tu_the.cuc_bo.len()`); `dt_che_do` = (dt > 0, đường va chạm). Trả số lần đẩy (chỉ đếm ở `CheDoVa::DacTa`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn buoc_chuoi<'a>(
    ch: &ChuoiLoXo,
    st: &mut TrangThaiLoXo,
    nhom: impl Fn(usize) -> (&'a [u32], f64),
    vc: &VaChamTheGioi,
    dt_che_do: (f64, CheDoVa),
    so: usize,
    tu_the: &mut TuThe,
    mt: &mut [Mat4],
    dem: &mut DemBuoc,
    gan: &mut LocGan,
) -> u32 {
    let (dt, che_do) = dt_che_do;
    let n = ch.khop.len().min(st.nghi.len()).min(st.hien.len()).min(st.truoc.len());
    let mut day = 0;
    for j in 0..n {
        let (nh, gioi_han) = nhom(j);
        let mc = MotKhop { k: &ch.khop[j], nhom: nh, gioi_han, vc, dt, so, che_do };
        day += mc.chay(st, j, tu_the, mt, dem, gan);
    }
    day
}

/// Tham số chung của một lần bước một khớp.
struct MotKhop<'a> {
    k: &'a KhopLoXo,
    nhom: &'a [u32],
    gioi_han: f64,
    vc: &'a VaChamTheGioi,
    dt: f64,
    so: usize,
    che_do: CheDoVa,
}

impl MotKhop<'_> {
    /// Bước một khớp; trả số lần đẩy va chạm (chỉ `CheDoVa::DacTa` đếm).
    #[inline]
    fn chay(&self, st: &mut TrangThaiLoXo, j: usize, tu_the: &mut TuThe, mt: &mut [Mat4], dem: &mut DemBuoc, gan: &mut LocGan) -> u32 {
        let ng = st.nghi[j];
        let b = ng.xuong;
        if !(ng.l0 >= L0_TOI_THIEU) || b >= self.so || ng.cha.is_some_and(|p| p >= self.so) {
            dem.bo_qua += 1;
            return 0;
        }
        let m_cha = ng.cha.map_or(Mat4::IDENTITY, |p| mt[p]);
        let hien_cb = tu_the.cuc_bo[b];
        let cbh = Trs { t: hien_cb.t, r: ng.cb.r, s: hien_cb.s };
        let dau = m_cha.as_dmat4().transform_point3(cbh.t.as_dvec3());
        let huong = huong_nghi(&m_cha, &cbh, ng.truc).as_dvec3();
        dem.khop += 1;
        if !(dau.is_finite() && huong.is_finite()) {
            dem.khong_huu_han += 1;
            return 0;
        }
        let du = verlet_d(st.hien[j], st.truoc[j], huong, self.k, self.dt);
        let du = giu_do_dai_d(dau, du, ng.l0);
        let (mut moi, bat_kha, day) = if self.che_do == CheDoVa::DacTa {
            let (p, d) = crate::va_cham_dac_ta::va_cham_tuan_tu_d(dau, du, ng.l0, self.k.r_cham, self.vc, self.nhom);
            (p, false, d)
        } else {
            // Lọc gần (không đổi bit, xem `loc_gan`); không lọc được → đường cũ trên cả nhóm.
            let (l0, rc) = (ng.l0, self.k.r_cham);
            // Danh sách ngắn (≤ `IT_HINH` hình) thì đường cũ rẻ hơn lọc (đo so bật/tắt trên `buoc_loc`).
            let so_hinh: usize = self.nhom.iter().map(|&g| self.vc.nhom.get(g as usize).map_or(0, |v| v.len())).sum();
            let loc_duoc = so_hinh > IT_HINH && gan.chon(dau, l0, rc as f64, self.gioi_han);
            let (mut p, bk) = if loc_duoc {
                va_cham_khop_gan(dau, du, l0, rc, self.vc, gan, self.gioi_han, self.nhom)
            } else {
                va_cham_khop_d(dau, du, l0, rc, self.vc, self.nhom)
            };
            if self.che_do == CheDoVa::Doan && !bk {
                p = if loc_duoc {
                    crate::va_cham_doan::day_doan_ds(dau, p, l0, rc, self.vc, gan.ds())
                } else {
                    crate::va_cham_doan::day_doan(dau, p, l0, rc, self.vc, self.nhom)
                };
            }
            (p, bk, 0)
        };
        if moi.is_finite() {
            dem.bat_kha += bat_kha as u32;
            st.truoc[j] = st.hien[j];
        } else {
            // Phân kỳ: đặt lại về hướng nghỉ, vận tốc 0 — không để NaN vào trạng thái.
            dem.khong_huu_han += 1;
            moi = dau + huong * ng.l0;
            st.truoc[j] = moi;
        }
        st.hien[j] = moi;
        let q = xoay_cuc_bo_d(&m_cha, &cbh, ng.truc, moi);
        tu_the.cuc_bo[b].r = q;
        mt[b] = m_cha * Trs { t: cbh.t, r: q, s: cbh.s }.ma_tran();
        day
    }
}

impl DemBuoc {
    /// Cộng dồn đếm của bước khác vào đây (`dt_sai` = hoặc).
    pub fn cong(&mut self, o: &DemBuoc) {
        self.khop += o.khop;
        self.bo_qua += o.bo_qua;
        self.bat_kha += o.bat_kha;
        self.khong_huu_han += o.khong_huu_han;
        self.dt_sai |= o.dt_sai;
    }
}
