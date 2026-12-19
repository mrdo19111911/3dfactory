//! Đóng gói ràng buộc cho `buoc` (gói tối ưu VAI-1.8/1.9): chép các ràng buộc hợp lệ sang dạng `nhan::Goi*`
//! (chỉ số đã kiểm, w hai/bốn đầu chép sẵn — đỉnh ghim CỨNG có w = 0 —, α̃, 1/mẫu số kéo) để vòng lặp nóng
//! không tra w, không kiểm chỉ số. Ràng buộc chỉ số sai / mẫu số hỏng không vào gói, chỉ được ĐẾM (mỗi lượt
//! `buoc` cộng vào `DemBoQua` như bản tham chiếu bỏ qua từng lần).
//!
//! THỨ TỰ KÉO: theo khoảng cách trắc địa lúc nghỉ (`trac_dia_mat`, nguồn ảo) tới ghim cứng gần nhất (min hai
//! đầu) tăng dần, hoà → chỉ số ràng buộc, rồi xếp xen kẽ (`xen_ke`). `buoc` quét xuôi rồi NGƯỢC thứ tự này. Gauss–Seidel quét từ ghim ra ngoài thì phần sửa của trọng lực truyền
//! dọc vải ngay trong MỘT lượt (dải 20 cm, 16 × 1: giãn max 4,9 % → 2,6 %; quét ngược chiều: ~150 %).
//! Không ghim cứng → thứ tự gốc của `dung`. Uốn: thứ tự gốc, xếp xen kẽ.
//!
//! NEO TẦM XA: nhiều ghim mỗi đỉnh (`neo_nhieu`, `SO_NEO`).
//!
//! BỘ NHỚ: thứ tự + neo tầm xa dựng lại khi KHOÁ (số đỉnh, số kéo, số uốn, tập đỉnh ghim cứng) đổi; gói
//! dựng lại khi khoá, w hiệu dụng hoặc bước con đổi. NỘI DUNG `k`/`u` (l0, goc0, mem) coi như không đổi
//! suốt đời một `BoGiai` (đổi thì tạo `BoGiai` mới) — điểm đích ghim đọc trực tiếp từ `g` mỗi lượt.

use crate::kieu::{Ghim, RangBuocKeo, RangBuocUon};
use crate::neo_nhieu::{dung_neo_nhieu, SO_NEO};
use crate::neo_xa::NeoXa;
use crate::trac_dia_mat::trac_dia_mat;
use crate::nhan::{GoiKeo, GoiNeo, GoiUon};
use crate::to_mau::to_mau;
use crate::xen_ke::{xen_ke, XEN_KEO};

/// Dữ liệu đóng gói + phần dựng một lần (thứ tự kéo/uốn, neo tầm xa).
#[derive(Clone, Debug, Default)]
pub struct Goi {
    pub keo: Vec<GoiKeo>,
    pub uon: Vec<GoiUon>,
    pub neo: Vec<GoiNeo>,
    /// Số ràng buộc kéo / uốn bị bỏ qua MỖI LƯỢT (chỉ số ngoài mảng, mẫu số âm/không hữu hạn).
    pub keo_hong: u64,
    pub uon_hong: u64,
    /// Biên màu uốn: màu c = `uon[dau_uon[c]..dau_uon[c + 1]]` (xem `to_mau`); màu cuối là nhóm TUẦN TỰ nếu
    /// `uon_tuan_tu`.
    pub dau_uon: Vec<usize>,
    pub uon_tuan_tu: bool,
    tt_keo: Vec<u32>,
    tt_uon: Vec<u32>,
    neo_xa: Vec<NeoXa>,
    /// (số đỉnh, số kéo, số uốn, đỉnh của từng ghim — u32::MAX nếu ghim mềm).
    khoa: (usize, usize, usize, Vec<u32>),
    /// w hiệu dụng và (dt kéo, dt uốn) của lần đóng gói trước.
    w_cu: Vec<f32>,
    dt_cu: (f32, f32),
}

fn dinh_khoa(r: &Ghim) -> u32 {
    if r.mem == 0.0 { r.dinh } else { u32::MAX }
}

/// Thứ tự kéo theo khoảng cách tới ghim cứng (xem đầu file), rồi xếp xen kẽ.
fn thu_tu_keo(n: usize, k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim]) -> Vec<u32> {
    let (kc, _) = trac_dia_mat(n, k, u, g);
    let khoa = |r: &RangBuocKeo| {
        let f = |i: u32| kc.get(i as usize).copied().unwrap_or(f64::INFINITY);
        f(r.a).min(f(r.b))
    };
    let mut tt: Vec<u32> = (0..k.len() as u32).collect();
    tt.sort_by(|&p, &q| khoa(&k[p as usize]).total_cmp(&khoa(&k[q as usize])).then(p.cmp(&q)));
    xen_ke(&tt, |j| [k[j as usize].a, k[j as usize].b, u32::MAX, u32::MAX], XEN_KEO)
}

impl Goi {
    /// Số màu uốn giải song song được (trừ nhóm tuần tự).
    pub fn so_mau_song_song(&self) -> usize {
        self.dau_uon.len().saturating_sub(1) - self.uon_tuan_tu as usize
    }

    /// Chuẩn bị gói cho khung này. `w` = w hiệu dụng (ghim cứng = 0), độ dài = số đỉnh; `dt_keo`, `dt_uon`
    /// = bước dùng cho compliance của kéo / uốn. Không cấp phát khi kích thước và khoá không đổi. Trả `true` nếu gói vừa
    /// dựng lại.
    pub fn cap_nhat(&mut self, w: &[f32], k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim], dt_keo: f32, dt_uon: f32) -> bool {
        let n = w.len();
        let cung = self.khoa.0 == n
            && self.khoa.1 == k.len()
            && self.khoa.2 == u.len()
            && self.khoa.3.iter().copied().eq(g.iter().map(dinh_khoa));
        if !cung {
            self.tt_keo = thu_tu_keo(n, k, u, g);
            // Uốn: chỉ ràng buộc chỉ số hợp lệ, tô màu theo thứ tự gốc (gói song song).
            let tt: Vec<u32> = (0..u.len() as u32).filter(|&j| u[j as usize].p.iter().all(|&i| (i as usize) < n)).collect();
            let bang = to_mau(&tt, n, |j| u[j as usize].p);
            (self.tt_uon, self.dau_uon, self.uon_tuan_tu) = (bang.thu_tu, bang.dau, bang.tuan_tu);
            self.neo_xa = dung_neo_nhieu(n, k, u, g, SO_NEO);
            self.khoa = (n, k.len(), u.len(), g.iter().map(dinh_khoa).collect());
        } else if self.w_cu == w && self.dt_cu == (dt_keo, dt_uon) {
            return false;
        }
        self.w_cu.clear();
        self.w_cu.extend_from_slice(w);
        self.dt_cu = (dt_keo, dt_uon);
        self.dong_goi(w, k, u, g, dt_keo, dt_uon);
        true
    }

    fn dong_goi(&mut self, w: &[f32], k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim], dt_keo: f32, dt_uon: f32) {
        let n = w.len();
        let hop = |i: u32| (i as usize) < n;
        let (nk, nu) = ((dt_keo * dt_keo).recip(), (dt_uon * dt_uon).recip());
        self.keo.clear();
        self.keo_hong = 0;
        for &j in &self.tt_keo {
            let r = &k[j as usize];
            if !(hop(r.a) && hop(r.b)) {
                self.keo_hong += 1;
                continue;
            }
            let (wa, wb, alpha) = (w[r.a as usize], w[r.b as usize], r.mem * nk);
            let mau = wa + wb + alpha;
            // mau = 0: hai đầu cố định, cứng → không có gì để dời (không phải suy biến, như `keo::giai_keo`).
            if mau > 0.0 && mau.is_finite() {
                self.keo.push(GoiKeo { a: r.a, b: r.b, l0: r.l0, wa, wb, alpha, nghich_mau: mau.recip() });
            } else if mau != 0.0 {
                self.keo_hong += 1;
            }
        }
        self.uon.clear();
        for &j in &self.tt_uon {
            let r = &u[j as usize];
            if r.p.iter().all(|&i| hop(i)) {
                self.uon.push(GoiUon { p: r.p, goc0: r.goc0, alpha: r.mem * nu, w: r.p.map(|i| w[i as usize]) });
            }
        }
        self.uon_hong = (u.len() - self.uon.len()) as u64;
        self.neo.clear();
        for nx in &self.neo_xa {
            if (nx.dinh as usize) < n && w[nx.dinh as usize] != 0.0 && (nx.ghim as usize) < g.len() {
                self.neo.push(GoiNeo { dinh: nx.dinh, ghim: nx.ghim, d: nx.d });
            }
        }
    }
}
