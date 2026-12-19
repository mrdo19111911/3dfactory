//! BẢN ĐỐI CHIẾU: thuật toán gắn da + pháp tuyến của `xuong-xem/src/da.rs` (chép nguyên phép tính, chỉ đổi
//! kiểu vào là `xuong_kieu::Da`/`Mat4`), cùng dữ liệu giả của `xuong-xem/src/gia.rs` và `tests/da.rs`
//! viết lại theo kiểu lõi `xuong_kieu` (Xuong.nghi = ma trận thế giới thay cho TRS + nghich_gan).
//! Không phụ thuộc crate xuong-xem.

use glam::{Quat, Vec3A};
use xuong_da::kieu::{BoKhung, Da, Mat4, NhanVat, Vec3};
use xuong_kieu::kieu::{Hinh, LopXuong, TuThe, Xuong};

use super::Ngau;

/// Ma trận da 3×4 như bản xem: ba cột xoay–co giãn và cột dời.
type Ma34 = [Vec3A; 4];

/// Mat4 → Ma34 (như `ma_tran_da` của xem, bước cất dạng 3×4).
pub fn ma34(ma: &[Mat4]) -> Vec<Ma34> {
    ma.iter()
        .map(|m| [Vec3A::from_vec4(m.x_axis), Vec3A::from_vec4(m.y_axis), Vec3A::from_vec4(m.z_axis), Vec3A::from_vec4(m.w_axis)])
        .collect()
}

/// `gan_xuong` của xem, nguyên văn.
pub fn gan_xuong_cu(da: &Da, ma: &[Ma34], dinh: &mut [Vec3]) {
    let n = dinh.len().min(da.con_tro.len().saturating_sub(1));
    for (p, c) in dinh[..n].iter_mut().zip(da.con_tro.windows(2)) {
        let (a, b) = (c[0] as usize, c[1] as usize);
        if a >= b {
            continue;
        }
        let (Some(xs), Some(ws)) = (da.xuong.get(a..b), da.trong_so.get(a..b)) else { continue };
        let mut m = [Vec3A::ZERO; 4];
        for (&x, &w) in xs.iter().zip(ws) {
            let Some(k) = ma.get(x as usize) else { continue };
            m[0] += k[0] * w;
            m[1] += k[1] * w;
            m[2] += k[2] * w;
            m[3] += k[3] * w;
        }
        *p = Vec3::from(m[0] * p.x + m[1] * p.y + m[2] * p.z + m[3]);
    }
}

/// `phap_tuyen` (scatter) của xem, nguyên văn.
pub fn phap_tuyen_cu(dinh: &[Vec3], tam: &[[u32; 3]], phap: &mut Vec<Vec3>) {
    phap.clear();
    phap.resize(dinh.len(), Vec3::ZERO);
    let n = dinh.len();
    for t in tam {
        let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
        if a >= n || b >= n || c >= n {
            continue;
        }
        let pa = Vec3A::from(dinh[a]);
        let m = Vec3::from((Vec3A::from(dinh[b]) - pa).cross(Vec3A::from(dinh[c]) - pa));
        phap[a] += m;
        phap[b] += m;
        phap[c] += m;
    }
    for p in phap.iter_mut() {
        *p = p.try_normalize().unwrap_or(Vec3::Y);
    }
}

pub const KHUYU: f32 = 0.30;
pub const CO_TAY: f32 = 0.55;
pub const CUOI: f32 = 0.65;
pub const BAN_KINH: f32 = 0.04;
pub const CAO: f32 = 1.2;

/// `gia::nhan_vat_gia` của xem: ống cánh tay 3 xương dọc trục x, nút gạt "phinh" (bỏ hoạt ảnh — không thuộc DA).
pub fn nhan_vat_gia(so_vong: usize, so_tang: usize) -> NhanVat {
    let mut dinh = Vec::new();
    for t in 0..so_tang {
        let x = CUOI * t as f32 / (so_tang - 1) as f32;
        for v in 0..so_vong {
            let g = std::f32::consts::TAU * v as f32 / so_vong as f32;
            dinh.push(Vec3::new(x, CAO + BAN_KINH * g.cos(), BAN_KINH * g.sin()));
        }
    }
    let mut tam = Vec::new();
    for t in 0..so_tang - 1 {
        for v in 0..so_vong {
            let (a, b) = ((t * so_vong + v) as u32, (t * so_vong + (v + 1) % so_vong) as u32);
            let n = so_vong as u32;
            tam.push([a, b, a + n]);
            tam.push([b, b + n, a + n]);
        }
    }
    let goc = [Vec3::new(0.0, CAO, 0.0), Vec3::new(KHUYU, CAO, 0.0), Vec3::new(CO_TAY, CAO, 0.0)];
    let dai = [KHUYU, CO_TAY - KHUYU, CUOI - CO_TAY];
    let ten = ["canh_tay", "cang_tay", "ban_tay"];
    let xs = (0..3)
        .map(|i| Xuong { ten: ten[i].into(), cha: i.checked_sub(1), nghi: Mat4::from_translation(goc[i]), dai: dai[i], lop: LopXuong::Chinh })
        .collect();
    let (mut con_tro, mut xu, mut ws) = (vec![0u32], Vec::new(), Vec::new());
    for p in &dinh {
        let a = ((p.x - (KHUYU - 0.05)) / 0.10).clamp(0.0, 1.0);
        let b = ((p.x - (CO_TAY - 0.05)) / 0.10).clamp(0.0, 1.0);
        for (i, w) in [(0u32, 1.0 - a), (1, a * (1.0 - b)), (2, a * b)] {
            if w > 0.0 {
                xu.push(i);
                ws.push(w);
            }
        }
        con_tro.push(xu.len() as u32);
    }
    let chi_so: Vec<u32> = (0..dinh.len() as u32).filter(|&i| (dinh[i as usize].x - 0.15).abs() < 0.1).collect();
    let delta = chi_so.iter().map(|&i| (dinh[i as usize] - Vec3::new(dinh[i as usize].x, CAO, 0.0)) * 0.5).collect();
    NhanVat {
        ten: "gia".into(),
        dinh,
        tam,
        khung: BoKhung::moi(xs, Vec::new()).unwrap(),
        da: Some(Da { con_tro, xuong: xu, trong_so: ws }),
        hinh: vec![Hinh { ten: "phinh".into(), chi_so, delta }],
        ..Default::default()
    }
}

fn v3(g: &mut Ngau) -> Vec3 {
    Vec3::new(g.f() - 0.5, g.f() - 0.5, g.f() - 0.5)
}

/// `luoi_ngau` của xem tests/da.rs: `nd` đỉnh, `nt` tam giác, `nx` xương, `moi` xương/đỉnh, `nh` nút gạt.
pub fn luoi_ngau(nd: usize, nt: usize, nx: usize, moi: usize, nh: usize, co_hinh: usize) -> NhanVat {
    let mut g = Ngau(12345);
    let dinh: Vec<Vec3> = (0..nd).map(|_| v3(&mut g) * 2.0).collect();
    let tam = (0..nt).map(|_| [g.n(nd) as u32, g.n(nd) as u32, g.n(nd) as u32]).collect();
    let mut xs: Vec<Xuong> = Vec::new();
    for i in 0..nx {
        let cha = if i == 0 { None } else { Some(g.n(i)) };
        let t = v3(&mut g) * 0.3;
        let r = Quat::from_euler(glam::EulerRot::XYZ, g.f(), g.f(), g.f());
        let m = cha.map_or(Mat4::IDENTITY, |c| xs[c].nghi) * Mat4::from_rotation_translation(r, t);
        xs.push(Xuong { ten: format!("x{i}"), cha, nghi: m, dai: 0.1, lop: LopXuong::Chinh });
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..nd {
        let ws: Vec<f32> = (0..moi).map(|_| g.f() + 0.01).collect();
        let tong: f32 = ws.iter().sum();
        for w in ws {
            da.xuong.push(g.n(nx) as u32);
            da.trong_so.push(w / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let hinh = (0..nh)
        .map(|k| {
            let mut chi_so: Vec<u32> = (0..co_hinh).map(|_| g.n(nd) as u32).collect();
            chi_so.sort_unstable();
            chi_so.dedup();
            let delta = chi_so.iter().map(|_| v3(&mut g) * 0.05).collect();
            Hinh { ten: format!("h{k}"), chi_so, delta }
        })
        .collect();
    NhanVat { ten: "ngau".into(), dinh, tam, khung: BoKhung::moi(xs, Vec::new()).unwrap(), da: Some(da), hinh, ..Default::default() }
}

/// `tu_the_ngau` của xem: xoay thêm mỗi xương, bật mọi nút gạt.
pub fn tu_the_ngau(nv: &NhanVat, hat: u64) -> TuThe {
    let mut g = Ngau(hat);
    let mut tt = nv.tu_the_nghi();
    for cb in &mut tt.cuc_bo {
        cb.r = (cb.r * Quat::from_euler(glam::EulerRot::XYZ, g.f() - 0.5, g.f() - 0.5, g.f() - 0.5)).normalize();
        cb.t += v3(&mut g) * 0.05;
    }
    for h in &mut tt.hinh {
        *h = g.f() + 0.1;
    }
    tt
}
