//! Dựng cảnh golden TOC-2.7 (`vang/toc/lo_xo.npz`, xem `vang/toc/KHOA_lo_xo.md`) TỪ `vao.*` rồi chạy `buoc`.
//! Khung Rust: xương 0 "Dau", 1 "Nguc" (gốc, nghỉ = đơn vị), khớp golden j ↔ xương 2+j. Chuỗi c có 8 khớp
//! Rust (k = 0..7); xương đuôi k = 7 dài 0 → `l0 = 0` → `buoc` bỏ qua (đúng golden: k = 7 không mô phỏng).
//! Mỗi chuỗi một nhóm va chạm = các collider có mặt nạ[c, i].

use xuong_kieu::kieu::{BoVaCham, Cau, DMat4, DQuat, DVec3, HinhVaCham, LopXuong, VienNang, Xuong};
use xuong_lo_xo::buoc::{buoc, khoi_tao};
use xuong_lo_xo::kieu::*;
use xuong_lo_xo::va_cham_dac_ta::buoc_dac_ta;
use xuong_va_cham::the_gioi::ra_the_gioi;
use xuong_vang::kieu::Vang;

pub const SO_CHUOI: usize = 4;
pub const SO_KHOP: usize = 8;
/// Số khớp mô phỏng mỗi chuỗi (cột của `ra.duoi`: 7c + k).
pub const SO_MP: usize = 7;

/// Đầu vào + đáp án golden, f64.
pub struct Vao {
    pub so_buoc: usize,
    pub goc: Vec<[DMat4; 2]>,
    pub t0: Vec<DVec3>,
    pub q0: Vec<DQuat>,
    pub khop: Vec<[f64; 4]>, // stiffness, dragForce, gravityPower, hitRadius
    pub huong_trong: Vec<DVec3>,
    pub mat_na: Vec<bool>,
    pub vc: Vec<(bool, usize, DVec3, DVec3, f64)>, // (là cầu, xương, tâm, đuôi, r)
    pub duoi: Vec<DVec3>,
    pub q: Vec<DQuat>,
    pub day: Vec<i64>,
}

fn v3(a: &[f64]) -> Vec<DVec3> {
    a.chunks(3).map(|c| DVec3::new(c[0], c[1], c[2])).collect()
}

fn q4(a: &[f64]) -> Vec<DQuat> {
    a.chunks(4).map(|c| DQuat::from_xyzw(c[0], c[1], c[2], c[3])).collect()
}

/// Nạp golden; thiếu file → None (test bỏ qua như các crate khác).
pub fn nap() -> Option<Vao> {
    let v: Vang = xuong_vang::nap::nap("toc", "lo_xo").expect("đọc golden toc/lo_xo")?;
    let f = |k: &str| v.f64(k).unwrap_or_else(|e| panic!("{k}: {e}"));
    let m: Vec<DMat4> = f("vao.xuong_goc.the_gioi").chunks(16).map(|c| DMat4::from_cols_slice(c).transpose()).collect();
    let (cung, can, luc, rc) = (f("vao.khop.stiffness"), f("vao.khop.drag_force"), f("vao.khop.gravity_power"), f("vao.khop.hit_radius"));
    let loai = v.chuoi("vao.va_cham.loai").unwrap();
    let xg = v.i64("vao.va_cham.xuong").unwrap();
    let (tam, duoi_vc, r) = (v3(&f("vao.va_cham.tam")), v3(&f("vao.va_cham.duoi")), f("vao.va_cham.ban_kinh"));
    Some(Vao {
        so_buoc: v.i64("vao.so_buoc").unwrap()[0] as usize,
        goc: m.chunks(2).map(|c| [c[0], c[1]]).collect(),
        t0: v3(&f("vao.khop.nghi_t")),
        q0: q4(&f("vao.khop.nghi_q")),
        khop: (0..cung.len()).map(|j| [cung[j], can[j], luc[j], rc[j]]).collect(),
        huong_trong: v3(&f("vao.khop.gravity_dir")),
        mat_na: f("vao.chuoi.mat_na_va_cham").iter().map(|&x| x != 0.0).collect(),
        vc: (0..r.len()).map(|i| (loai[i] == "cau", xg[i] as usize, tam[i], duoi_vc[i], r[i])).collect(),
        duoi: v3(&f("ra.duoi")),
        q: q4(&f("ra.q_cuc_bo")),
        day: v.i64("ra.so_lan_day").unwrap(),
    })
}

/// Cảnh Rust dựng từ `Vao`.
pub struct Canh {
    pub khung: BoKhung,
    pub chuoi: Vec<ChuoiLoXo>,
    pub bo: BoVaCham,
    pub tt: TuThe,
    pub mt: Vec<Mat4>,
    pub st: Vec<TrangThaiLoXo>,
}

/// Dựng khung (nghỉ: Dau = đơn vị, khớp = tích t0/q0 dọc chuỗi), chuỗi, collider, tư thế t = 0, `khoi_tao`.
pub fn dung(v: &Vao) -> Canh {
    let n = SO_CHUOI * SO_KHOP;
    let mut xuong = vec![xg("Dau", None, DMat4::IDENTITY, 0.0), xg("Nguc", None, DMat4::IDENTITY, 0.0)];
    let mut wr = vec![DMat4::IDENTITY; n];
    for j in 0..n {
        let k = j % SO_KHOP;
        let cha = if k == 0 { DMat4::IDENTITY } else { wr[j - 1] };
        wr[j] = cha * DMat4::from_rotation_translation(v.q0[j], v.t0[j]);
        let dai = if k + 1 < SO_KHOP { v.t0[j + 1].length() } else { 0.0 };
        xuong.push(xg(&format!("k{j}"), Some(if k == 0 { 0 } else { 1 + j }), wr[j], dai));
    }
    let khung = BoKhung::moi(xuong, Vec::new()).expect("khung hợp lệ");
    let chuoi = (0..SO_CHUOI)
        .map(|c| ChuoiLoXo { khop: (0..SO_KHOP).map(|k| khop(v, c * SO_KHOP + k)).collect(), nhom_va_cham: vec![c as u32], tam: None })
        .collect();
    let mut tt = TuThe { cuc_bo: vec![Trs::DON_VI; n + 2], hinh: Vec::new() };
    for j in 0..n {
        tt.cuc_bo[2 + j] = Trs { t: v.t0[j].as_vec3(), r: v.q0[j].as_quat(), s: Vec3::ONE };
    }
    let mut c = Canh { khung, chuoi, bo: bo_va_cham(v), tt, mt: vec![Mat4::IDENTITY; n + 2], st: Vec::new() };
    dat_goc(&mut c, v, 0);
    for b in 2..n + 2 {
        let cha = c.khung.xuong[b].cha.unwrap();
        c.mt[b] = c.mt[cha] * c.tt.cuc_bo[b].ma_tran();
    }
    c.st = khoi_tao(&c.chuoi, &c.khung, &c.mt);
    c
}

fn xg(ten: &str, cha: Option<usize>, nghi: DMat4, dai: f64) -> Xuong {
    Xuong { ten: ten.into(), cha, nghi: nghi.as_mat4(), dai: dai as f32, lop: LopXuong::Mem }
}

fn khop(v: &Vao, j: usize) -> KhopLoXo {
    let [cung, can, luc, rc] = v.khop[j].map(|x| x as f32);
    KhopLoXo { xuong: 2 + j, r_cham: rc, cung, luc_trong: luc, huong_trong: v.huong_trong[j].as_vec3(), can }
}

fn bo_va_cham(v: &Vao) -> BoVaCham {
    let hinh = v.vc.iter().map(|&(cau, x, a, b, r)| {
        let (xuong, r) = (x as u32, r as f32);
        if cau {
            HinhVaCham::Cau(Cau { xuong, tam: a.as_vec3(), r })
        } else {
            HinhVaCham::VienNang(VienNang { xuong, a: a.as_vec3(), b: b.as_vec3(), r })
        }
    });
    let so = v.vc.len();
    let nhom = (0..SO_CHUOI).map(|c| (format!("c{c}"), (0..so as u32).filter(|&i| v.mat_na[c * so + i as usize]).collect())).collect();
    BoVaCham { hinh: hinh.collect(), nhom }
}

/// Đặt ma trận 2 xương gốc theo golden tại chỉ số thời gian `i`.
pub fn dat_goc(c: &mut Canh, v: &Vao, i: usize) {
    c.mt[0] = v.goc[i][0].as_mat4();
    c.mt[1] = v.goc[i][1].as_mat4();
}

/// Một bước tới chỉ số `i` (t = i·dt): gốc ← golden[i], collider thế giới, `buoc` (hoặc `buoc_dac_ta`).
/// Trả số lần đẩy (chỉ `dac_ta` đếm).
pub fn buoc_toi(c: &mut Canh, v: &Vao, i: usize, dac_ta: bool) -> u32 {
    dat_goc(c, v, i);
    let vc = ra_the_gioi(&c.bo, &c.mt);
    if dac_ta {
        buoc_dac_ta(&c.chuoi, &mut c.st, &c.khung, &mut c.tt, &mut c.mt, &vc, DT_CHUAN).1
    } else {
        buoc(&c.chuoi, &mut c.st, &c.khung, &mut c.tt, &mut c.mt, &vc, DT_CHUAN);
        0
    }
}

/// Nạp trạng thái hạt golden ngay trước bước `i` (cur = duoi[i−1], prev = duoi[max(i−2, 0)]).
pub fn nap_trang_thai(c: &mut Canh, v: &Vao, i: usize) {
    let (a, b) = ((i - 1) * SO_CHUOI * SO_MP, i.saturating_sub(2) * SO_CHUOI * SO_MP);
    for (ch, st) in c.st.iter_mut().enumerate() {
        for k in 0..SO_MP {
            st.hien[k] = v.duoi[a + ch * SO_MP + k];
            st.truoc[k] = v.duoi[b + ch * SO_MP + k];
        }
    }
}

/// Lệch (m, rad) lớn nhất của chuỗi `ch` giữa Rust và golden tại chỉ số `i` (đuôi 7 khớp, q 8 khớp).
pub fn lech_chuoi(c: &Canh, v: &Vao, i: usize, ch: usize) -> (f64, f64) {
    let mut m = (0.0f64, 0.0f64);
    for k in 0..SO_MP {
        m.0 = m.0.max((c.st[ch].hien[k] - v.duoi[(i * SO_CHUOI + ch) * SO_MP + k]).length());
    }
    for k in 0..SO_KHOP {
        let j = ch * SO_KHOP + k;
        // Góc của qa⁻¹·qb qua atan2 (acos của tích vô hướng sai cỡ √ε khi quat f32 không chuẩn tuyệt đối).
        let r = c.tt.cuc_bo[2 + j].r.as_dquat().normalize().conjugate() * v.q[i * SO_CHUOI * SO_KHOP + j].normalize();
        m.1 = m.1.max(2.0 * r.xyz().length().atan2(r.w.abs()));
    }
    m
}

/// Khoảng hở nhỏ nhất (m, golden f64) của các đuôi chuỗi `ch` tới collider có mặt nạ, tại chỉ số `i`.
pub fn ho_vang(v: &Vao, i: usize, ch: usize) -> f64 {
    let so = v.vc.len();
    let mut ho = f64::INFINITY;
    for k in 0..SO_MP {
        let x = v.duoi[(i * SO_CHUOI + ch) * SO_MP + k];
        for (ic, &(cau, b, a0, b0, r)) in v.vc.iter().enumerate() {
            if !v.mat_na[ch * so + ic] {
                continue;
            }
            let (a, bb) = (v.goc[i][b].transform_point3(a0), v.goc[i][b].transform_point3(b0));
            let ab = bb - a;
            let u = if cau || ab.length_squared() == 0.0 { 0.0 } else { ((x - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) };
            ho = ho.min((x - (a + ab * u)).length() - r - v.khop[ch * SO_KHOP + k][3]);
        }
    }
    ho
}
