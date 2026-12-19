//! Ca vàng LOI-1.2: `toan.rs` so với `xuong/vang/loi/toan.npz` (Python `bo_xuong.dong_hoc`).
//! Thiếu file → BỎ QUA (trừ khi `XUONG_VANG_BAT_BUOC=1`).

use glam::{DMat4, DVec3, DVec4, Mat3, Mat4, Quat, Vec3};
use xuong_kieu::toan::{khung_tu_dau_duoi, ma_tran_thanh_q, q_tu_truc_goc};
use xuong_vang::kieu::{BaoCao, KetQua, Nguong};
use xuong_vang::nap::nap;
use xuong_vang::so;

/// Ngưỡng của mục LOI-1.2 (01_loi_nguon.md): golden `loi/toan` lệch ≤ 1e-6.
const NGUONG: f64 = 1e-6;
/// Ca nhiễu: Rust trực chuẩn hoá (Gram–Schmidt Y rồi Z), Python dùng Bar-Itzhack trên ma trận nhiễu — hai cách
/// cùng ước lượng `q_sach`, lệch tỉ lệ với σ (đo bằng numpy: Python/q_sach ≤ 2,7σ, GS/q_sach ≤ 3,5σ,
/// GS/Python ≤ 2,2σ). Ngưỡng 10σ + 1e-6 rad.
const HE_SO_NHIEU: f64 = 10.0;

/// Đổi trục Python → glTF: (x, y, z) → (x, z, −y).
fn c3() -> Mat3 {
    Mat3::from_cols(Vec3::X, Vec3::new(0.0, 0.0, -1.0), Vec3::Y)
}

/// Góc (rad, f64) giữa hai quat, q ≡ −q — cùng công thức `so::so_quat`.
fn goc64(a: Quat, b: Quat) -> f64 {
    let f = |q: Quat| DVec4::from(q.to_array().map(f64::from)).normalize();
    let (a, b) = (f(a), f(b));
    let b = if a.dot(b) < 0.0 { -b } else { b };
    4.0 * (a - b).length().atan2((a + b).length())
}

/// Ma trận 3×3 lưu theo hàng (numpy) → Mat3 glam.
fn mat3_tu_hang(h: &[f64]) -> Mat3 {
    let a: [f32; 9] = std::array::from_fn(|i| h[i] as f32);
    Mat3::from_cols_array(&a).transpose()
}

#[test]
fn vang_toan() {
    let Some(v) = nap("loi", "toan").unwrap() else {
        println!("BỎ QUA: thiếu golden loi/toan");
        return;
    };
    let mut bc = BaoCao::moi("loi/toan");

    let q: Vec<Quat> = v.vec3("vao.truc_goc.v").unwrap().into_iter().map(q_tu_truc_goc).collect();
    let q: Vec<f64> = q.iter().flat_map(|q| q.to_array().map(f64::from)).collect();
    bc.them(so::so_so("ra.truc_goc.q", &q, &v.f64("ra.truc_goc.q").unwrap(), Nguong::tuyet_doi(NGUONG)));

    them_ma_tran(&v, &mut bc);
    them_khung(&v, &mut bc);
    bc.kiem();
}

fn them_ma_tran(v: &xuong_vang::kieu::Vang, bc: &mut BaoCao) {
    let m = v.f64("vao.ma_tran_q.m").unwrap();
    let thuc: Vec<Quat> = m.as_chunks::<9>().0.iter().map(|h| ma_tran_thanh_q(mat3_tu_hang(h))).collect();
    let vang = v.quat("ra.ma_tran_q.q").unwrap();
    let (sigma, sach) = (v.f64("vao.ma_tran_q.sigma").unwrap(), v.quat("vao.ma_tran_q.q_sach").unwrap());
    let sach_het = sigma.iter().position(|&s| s > 0.0).unwrap_or(sigma.len());
    bc.them(so::so_quat("ra.ma_tran_q.q[sạch]", &thuc[..sach_het], &vang[..sach_het], NGUONG));
    // Ca nhiễu: lệch chia cho (10σ + 1e-6) phải ≤ 1.
    let ti_le = |doi: &[Quat]| -> Vec<f64> {
        (sach_het..thuc.len()).map(|i| goc64(thuc[i], doi[i]) / (HE_SO_NHIEU * sigma[i] + NGUONG)).collect()
    };
    let khong = vec![0.0; thuc.len() - sach_het];
    let mut kq = so::so_so("ra.ma_tran_q.q[nhiễu] / (10σ+1e-6)", &ti_le(&vang), &khong, Nguong::tuyet_doi(1.0));
    kq.ghi_chu = format!("so với Python; {}", kq.ghi_chu);
    bc.them(kq);
    let mut kq = so::so_so("vao.ma_tran_q.q_sach[nhiễu] / (10σ+1e-6)", &ti_le(&sach), &khong, Nguong::tuyet_doi(1.0));
    kq.ghi_chu = format!("so với q_sach; {}", kq.ghi_chu);
    bc.them(kq);
}

fn them_khung(v: &xuong_vang::kieu::Vang, bc: &mut BaoCao) {
    let (dau, duoi, phu) =
        (v.vec3("vao.khung.dau").unwrap(), v.vec3("vao.khung.duoi").unwrap(), v.vec3("vao.khung.truc_phu").unwrap());
    let vang = v.mat4("ra.khung.m").unwrap();
    let du_phong = v.i64("ra.khung.du_phong").unwrap();
    let n = dau.len();
    let (thuong, so_dp) = ((0..n).filter(|&i| du_phong[i] == 0).collect::<Vec<_>>(), du_phong.iter().filter(|&&x| x != 0).count());
    // Đầu vào golden là f64, hàm Rust nhận Vec3 f32: chỉ riêng việc làm tròn đầu/đuôi sang f32 đã làm hướng xương
    // (dài tới 1,2 cm) lệch ~u·(|đầu|+|đuôi|)/dài. Đo bằng numpy: CHÍNH hàm Python chạy trên đầu vào đã làm tròn f32
    // lệch golden 3,08e-6 (3/200 ca > 1e-6) — đúng bằng lệch của Rust. Nên so 2 tầng:
    // (a) chặt ≤ 1e-6 với công thức Python tính f64 trên CÙNG đầu vào f32 (`tham_chieu`);
    // (b) với golden: lệch ≤ 1e-6 + 4·chặn lượng tử f32 (tỉ lệ ≤ 1; numpy đo tỉ lệ thật ≤ 0,69).
    let c = c3();
    let c4 = Mat4::from_mat3(c);
    let thuc: Vec<Mat4> = (0..n).map(|i| khung_tu_dau_duoi(c * dau[i], c * duoi[i], c * phu[i]).unwrap()).collect();
    let tc: Vec<Mat4> = (0..n).map(|i| c4 * tham_chieu(dau[i], duoi[i], phu[i])).collect();
    let mut kq = so::so_mat4("khung (glTF) vs công thức Python f64 trên đầu vào f32", &thuc, &tc, Nguong::tuyet_doi(NGUONG));
    kq.ghi_chu = format!("mọi ca, {so_dp} ca dự phòng; {}", kq.ghi_chu);
    bc.them(kq);
    let vang_gltf: Vec<Mat4> = vang.iter().map(|m| c4 * *m).collect();
    let lech: Vec<f64> = (0..n).map(|i| lech_mat4(&thuc[i], &vang_gltf[i])).collect();
    let ti_le: Vec<f64> = (0..n).map(|i| lech[i] / (NGUONG + 4.0 * chan_f32(dau[i], duoi[i], phu[i], du_phong[i] != 0))).collect();
    let mut kq = so::so_so("ra.khung.m[mọi ca, đổi glTF] / (1e-6+4·chặn f32)", &ti_le, &vec![0.0; n], Nguong::tuyet_doi(1.0));
    let (i_max, l_max) = lech.iter().copied().enumerate().fold((0, 0.0), |a, (i, x)| if x > a.1 { (i, x) } else { a });
    let qua = lech.iter().filter(|&&x| x > NGUONG).count();
    kq.ghi_chu = format!("lệch thô max {l_max:.3e} ở ca {i_max}, {qua}/{n} ca > 1e-6; {}", kq.ghi_chu);
    bc.them(kq);
    // Ca thường gọi thẳng ở hệ Python (không đổi trục) cũng phải cùng mức.
    let thuc_py: Vec<Mat4> = thuong.iter().map(|&i| khung_tu_dau_duoi(dau[i], duoi[i], phu[i]).unwrap()).collect();
    let tc_py: Vec<Mat4> = thuong.iter().map(|&i| tham_chieu(dau[i], duoi[i], phu[i])).collect();
    bc.them(so::so_mat4("khung (thường, hệ Python) vs công thức f64", &thuc_py, &tc_py, Nguong::tuyet_doi(NGUONG)));
    // 3) Ca lỗi: độ dài < 1e-9 → Err.
    let (d, t, p) = (v.vec3("vao.khung_loi.dau").unwrap(), v.vec3("vao.khung_loi.duoi").unwrap(), v.vec3("vao.khung_loi.truc_phu").unwrap());
    let loi: Vec<i64> = (0..d.len()).map(|i| khung_tu_dau_duoi(d[i], t[i], p[i]).is_err() as i64).collect();
    bc.them(so::so_nguyen("ra.khung_loi.la_loi", &loi, &v.i64("ra.khung_loi.la_loi").unwrap()));
    bc.them(dem_du_phong_literal(&dau, &duoi, &phu, &vang, &du_phong));
}

/// `khung_xuong_tu_dau_duoi` của Python chép NGUYÊN VĂN (hệ Python, f64) trên đầu vào đã là f32.
fn tham_chieu(dau: Vec3, duoi: Vec3, phu: Vec3) -> Mat4 {
    let (d, p) = (dau.as_dvec3(), phu.as_dvec3());
    let y = (duoi.as_dvec3() - d).normalize();
    let mut z = p - p.dot(y) * y;
    if z.length() < 1e-6 {
        let khac = if y.x.abs() < 0.9 { DVec3::X } else { DVec3::Z };
        z = khac - khac.dot(y) * y;
    }
    let z = z.normalize();
    DMat4::from_cols(y.cross(z).extend(0.0), y.extend(0.0), z.extend(0.0), d.extend(1.0)).as_mat4()
}

/// Chặn sai số do làm tròn đầu vào sang f32: u·(|đầu|+|đuôi|)/dài (+ u·|phụ|/|phần ⟂ của phụ| nếu không dự phòng).
fn chan_f32(dau: Vec3, duoi: Vec3, phu: Vec3, du_phong: bool) -> f64 {
    let u = f64::from(f32::EPSILON) / 2.0;
    let (d, t, p) = (dau.as_dvec3(), duoi.as_dvec3(), phu.as_dvec3());
    let y = (t - d).normalize();
    let mut b = u * (d.length() + t.length()) / (t - d).length();
    if !du_phong {
        b += u * p.length() / (p - p.dot(y) * y).length();
    }
    b
}

fn lech_mat4(a: &Mat4, b: &Mat4) -> f64 {
    (*a - *b).to_cols_array().iter().fold(0.0f64, |m, x| m.max(f64::from(x.abs())))
}

/// Thông tin: số ca dự phòng mà hàm Rust (hệ glTF) gọi THẲNG trên đầu vào hệ Python khác Python (|Y.x| ≥ 0,9:
/// Python lấy (0,0,1), Rust lấy +Y). Không phải lỗi — luôn đạt, chỉ để ghi số liệu vào bảng.
fn dem_du_phong_literal(dau: &[Vec3], duoi: &[Vec3], phu: &[Vec3], vang: &[Mat4], dp: &[i64]) -> KetQua {
    let lech: Vec<f64> = (0..dau.len())
        .filter(|&i| dp[i] != 0)
        .map(|i| {
            let m = khung_tu_dau_duoi(dau[i], duoi[i], phu[i]).unwrap();
            (m.z_axis - vang[i].z_axis).abs().max_element() as f64
        })
        .collect();
    let khac = lech.iter().filter(|&&x| x > 1e-3).count();
    let mut kq = so::so_so("(tham khảo) dự phòng gọi thẳng hệ Python", &lech, &vec![0.0; lech.len()], Nguong::tuyet_doi(f64::INFINITY));
    kq.ghi_chu = format!("{khac}/{} ca khác Python do khác hệ trục (Rust theo glTF); {}", lech.len(), kq.ghi_chu);
    kq
}
