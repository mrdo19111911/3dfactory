//! BVH → (BoKhung, ChuyenDong): Euler theo thứ tự kênh → quaternion, OFFSET → khung nghỉ, đổi đơn vị + trục.
//!
//! Quy ước BVH (giống bộ nhập BVH của Blender): khớp j có ma trận thế giới G_j = G_cha · T(t_j) · R_j, với
//! R_j = R_kênh1 · R_kênh2 · R_kênh3 (thứ tự khai trong CHANNELS, áp lên véc-tơ cột) và t_j = OFFSET, trừ khi khớp
//! có kênh vị trí: khi đó t_j = giá trị kênh (THAY OFFSET; trục nào thiếu kênh giữ thành phần OFFSET). Lúc nghỉ
//! (mọi góc 0) hệ khớp trùng trục thế giới, đầu khớp ở P_j = Σ OFFSET dọc chuỗi tổ tiên.
//!
//! Khung nghỉ: mỗi khớp một xương; đầu = P_j; đuôi = khớp con đầu tiên có OFFSET ≠ 0, không có thì End Site
//! (≠ 0), không có nữa thì nối dài hướng cha→khớp 5 cm (hoặc +y 5 cm). Hướng phụ (roll) tất định: trục phụ
//! `TRUOC` (+z glTF) qua `nghi_tu_dau_duoi_d`. Xương nghỉ: nghi_j = T(P_j) · R0_j.
//!
//! Đổi quy ước sang `ChuyenDong` (độ lệch nhân SAU xoay nghỉ, tịnh tiến trong hệ cha nghỉ), suy từ đòi hỏi
//! W_j (FK lõi) = G_j · R0_j:
//!   q_j  = R0_jᵀ · R_j · R0_j
//!   tt_j = R0_chaᵀ · (t_j − o_j)      (o_j = P_j − P_cha = OFFSET; gốc: R0_cha = I, o = P_gốc)
//! Đơn vị: mọi độ dài × `don_vi_m` (0,01 cho file cm). Đổi trục `DoiTruc::ZLenSangYLen`: điểm/véc-tơ p → C·p,
//! C = [[1,0,0],[0,0,1],[0,−1,0]] ((x, y, z) → (x, z, −y)); xoay R → C·R·Cᵀ (quaternion: phần véc-tơ đổi như
//! điểm, giữ w). `GiuNguyen`: file đã y lên, mặt +z như glTF. fps = 1 / Frame Time (Frame Time ≤ 0 → 30).
//!
//! Không panic với `Bvh` dựng tay vi phạm bất biến của `doc_bvh`: OFFSET/End Site không hữu hạn → 0, `cha` không
//! trỏ về nút TRƯỚC → coi là gốc, `don_vi_m` không hữu hạn/≤ 0 → 1; khung vẫn không dựng được → khung rỗng.

use crate::kieu::{BoKhung, Bvh, ChuyenDong, DoiTruc, KenhBvh, M3, M4, Q, V3};
use xuong_dong::gia::{khung_tu_nghi, nghi_tu_dau_duoi_d};
use xuong_dong::huong::{xoay_nghi, TRUOC};

/// Độ dài dưới ngưỡng này (mét) coi như 0 khi chọn đuôi xương.
const NGUONG_DAI: f64 = 1e-9;
/// Độ dài xương dự phòng khi không có đuôi tự nhiên (mét).
const DAI_DU_PHONG: f64 = 0.05;

/// Góc Euler (ĐỘ, theo thứ tự xuất hiện của các kênh xoay trong `kenh`) → quaternion (xoay nội tại theo thứ tự đó):
/// q = q_kênh1 · q_kênh2 · q_kênh3. Kênh vị trí trong `kenh` bị bỏ qua; thiếu góc → coi là 0.
pub fn euler_sang_q(goc_do: &[f64], kenh: &[KenhBvh]) -> Q {
    let mut goc = goc_do.iter();
    let mut q = Q::IDENTITY;
    for k in kenh {
        let truc = match k {
            KenhBvh::Xrot => V3::X,
            KenhBvh::Yrot => V3::Y,
            KenhBvh::Zrot => V3::Z,
            _ => continue,
        };
        let a = goc.next().copied().unwrap_or(0.0).to_radians();
        q = q * Q::from_axis_angle(truc, a);
    }
    q
}

/// Đổi trục một điểm/véc-tơ theo `truc`.
pub(crate) fn doi_v(v: V3, truc: DoiTruc) -> V3 {
    match truc {
        DoiTruc::GiuNguyen => v,
        DoiTruc::ZLenSangYLen => V3::new(v.x, v.z, -v.y),
    }
}

/// Đổi trục một quaternion xoay (R → C·R·Cᵀ).
fn doi_q(q: Q, truc: DoiTruc) -> Q {
    let v = doi_v(V3::new(q.x, q.y, q.z), truc);
    Q::from_xyzw(v.x, v.y, v.z, q.w)
}

/// Đầu khớp lúc nghỉ (thế giới, mét, sau đổi trục).
fn dau_nghi(b: &Bvh, u: f64, truc: DoiTruc) -> Vec<V3> {
    let mut p: Vec<V3> = Vec::with_capacity(b.nut.len());
    for n in &b.nut {
        let o = doi_v(n.lech * u, truc);
        p.push(match n.cha {
            Some(c) => p[c] + o,
            None => o,
        });
    }
    p
}

/// Đuôi xương của khớp `j` (xem doc đầu file).
fn duoi_nghi(b: &Bvh, p: &[V3], u: f64, truc: DoiTruc, j: usize) -> V3 {
    let con = (j + 1..b.nut.len()).filter(|&i| b.nut[i].cha == Some(j));
    if let Some(i) = con.into_iter().find(|&i| (p[i] - p[j]).length() > NGUONG_DAI) {
        return p[i];
    }
    if let Some(c) = b.nut[j].cuoi.map(|c| doi_v(c * u, truc)).filter(|c| c.length() > NGUONG_DAI) {
        return p[j] + c;
    }
    let huong = match b.nut[j].cha {
        Some(c) => (p[j] - p[c]).try_normalize(),
        None => None,
    };
    p[j] + huong.unwrap_or(V3::Y) * DAI_DU_PHONG
}

/// Tên xương duy nhất: tên trùng thêm hậu tố `_<chỉ số>`.
fn ten_duy_nhat(b: &Bvh) -> Vec<String> {
    let mut ra: Vec<String> = Vec::with_capacity(b.nut.len());
    for (i, n) in b.nut.iter().enumerate() {
        let mut t = if ra.contains(&n.ten) { format!("{}_{i}", n.ten) } else { n.ten.clone() };
        while ra.contains(&t) {
            t.push('_'); // hậu tố vẫn trùng tên có sẵn (vd "a", "a", "a_1")
        }
        ra.push(t);
    }
    ra
}

/// Khung nghỉ từ OFFSET (không gán TenVrm; việc đó thuộc `anh_xa_ten`/`gan_vrm`). Không dựng được (số quá lớn
/// tràn f32...) → khung rỗng; xương suy biến (đuôi ≡ đầu) → hệ trục thế giới tại đầu.
fn dung_khung(b: &Bvh, p: &[V3], u: f64, truc: DoiTruc) -> BoKhung {
    let n = b.nut.len();
    let mut nghi: Vec<M4> = Vec::with_capacity(n);
    let mut dai = Vec::with_capacity(n);
    for j in 0..n {
        let duoi = duoi_nghi(b, p, u, truc, j);
        nghi.push(nghi_tu_dau_duoi_d(p[j], duoi, TRUOC).unwrap_or_else(|_| M4::from_translation(p[j])));
        dai.push((duoi - p[j]).length());
    }
    let cha: Vec<Option<usize>> = b.nut.iter().map(|x| x.cha).collect();
    khung_tu_nghi(&ten_duy_nhat(b), &cha, &nghi, &dai, &[]).unwrap_or_else(|_| BoKhung::rong())
}

/// `Bvh` có vi phạm bất biến của `doc_bvh` không (OFFSET/End Site không hữu hạn, cha không đứng trước con).
fn can_sach(b: &Bvh) -> bool {
    b.nut.iter().enumerate().any(|(i, n)| {
        !n.lech.is_finite() || n.cuoi.is_some_and(|c| !c.is_finite()) || n.cha.is_some_and(|c| c >= i)
    })
}

/// Bản sạch: véc-tơ không hữu hạn → 0, cha sai → gốc (xem doc đầu file).
fn lam_sach(b: &Bvh) -> Bvh {
    let mut s = b.clone();
    for (i, n) in s.nut.iter_mut().enumerate() {
        if !n.lech.is_finite() {
            n.lech = V3::ZERO;
        }
        n.cuoi = n.cuoi.map(|c| if c.is_finite() { c } else { V3::ZERO });
        n.cha = n.cha.filter(|&c| c < i);
    }
    s
}

/// Một khung hình: (t_j thô theo đơn vị file — `None` nếu khớp không có kênh vị trí, R_j thô) cho mọi khớp.
fn doc_khung_hinh(b: &Bvh, hang: &[f64]) -> Vec<(Option<V3>, Q)> {
    let mut i = 0;
    let mut ra = Vec::with_capacity(b.nut.len());
    for n in &b.nut {
        let mut t: Option<V3> = None;
        let mut q = Q::IDENTITY;
        for k in &n.kenh {
            let g = hang.get(i).copied().unwrap_or(0.0);
            i += 1;
            let truc = match k {
                KenhBvh::Xpos | KenhBvh::Ypos | KenhBvh::Zpos => {
                    let v = t.get_or_insert(n.lech);
                    match k {
                        KenhBvh::Xpos => v.x = g,
                        KenhBvh::Ypos => v.y = g,
                        _ => v.z = g,
                    }
                    continue;
                }
                KenhBvh::Xrot => V3::X,
                KenhBvh::Yrot => V3::Y,
                KenhBvh::Zrot => V3::Z,
            };
            q = q * Q::from_axis_angle(truc, g.to_radians());
        }
        ra.push((t, q));
    }
    ra
}

/// Quaternion của ma trận xoay, chuẩn hoá, w ≥ 0.
fn q_tu_mt(m: &M3) -> Q {
    let q = Q::from_mat3(m).normalize();
    if q.w < 0.0 { -q } else { q }
}

/// Dựng khung nghỉ (tư thế OFFSET; `don_vi_m` = số mét mỗi đơn vị file) và chuyển động (độ lệch so với nghỉ).
pub fn bvh_sang_cd(b: &Bvh, don_vi_m: f64, truc: DoiTruc) -> (BoKhung, ChuyenDong) {
    let sach;
    let b = if can_sach(b) { sach = lam_sach(b); &sach } else { b };
    let fps = if b.giay_moi_khung > 0.0 { 1.0 / b.giay_moi_khung } else { 30.0 };
    let u = if don_vi_m.is_finite() && don_vi_m > 0.0 { don_vi_m } else { 1.0 };
    let p = dau_nghi(b, u, truc);
    let k = if b.nut.is_empty() { BoKhung::rong() } else { dung_khung(b, &p, u, truc) };
    let mut cd = ChuyenDong::nghi(&k, b.so_khung, fps as f32, "bvh");
    cd.lap = false;
    let nb = b.nut.len();
    if nb == 0 || k.so_xuong() != nb {
        return (k, cd);
    }
    let r0: Vec<M3> = (0..nb).map(|j| xoay_nghi(&k, j)).collect();
    let tong_kenh: usize = b.nut.iter().map(|n| n.kenh.len()).sum();
    for f in 0..b.so_khung {
        let a = (f * tong_kenh).min(b.du_lieu.len());
        let z = ((f + 1) * tong_kenh).min(b.du_lieu.len());
        for (j, (t, q)) in doc_khung_hinh(b, &b.du_lieu[a..z]).into_iter().enumerate() {
            let o = cd.o(f, j);
            let r = M3::from_quat(doi_q(q, truc));
            cd.xoay[o] = q_tu_mt(&(r0[j].transpose() * r * r0[j])).as_quat();
            if let Some(t) = t {
                let lech = doi_v(b.nut[j].lech * u, truc);
                let d = doi_v(t * u, truc) - lech;
                let d = match b.nut[j].cha {
                    Some(c) => r0[c].transpose() * d,
                    None => d,
                };
                cd.tinh_tien[o] = d.as_vec3();
            }
        }
    }
    (k, cd)
}
