//! Váy → lò xo VRM khi xuất (VAI-3.4, Q24: lò xo): chia mảnh rộng thành `so_chuoi` (12–16) dải dọc theo góc
//! quanh trục váy, mỗi dải một chuỗi `so_dot` xương (cha đầu chuỗi = Hips), da váy theo góc + độ sâu từ eo
//! (`da_vay`), collider chân (`va_cham_chan`). Dùng lại xuong-toc: `dung_chuoi` (đường giữa + chia đều dây
//! cung), `gan_lo_xo` (tham số theo độ sâu, kẹp miền VRMC_springBone).
//!
//! Eo = vòng biên có y trung bình cao nhất; trục váy = đường đứng (+y) qua trọng tâm eo; θ = atan2(x, z)
//! (0 = mặt trước +z); chuỗi đặt đều + kéo về góc đùi (`goc_chuoi`), đỉnh thuộc chuỗi có tâm gần nhất; độ sâu = khoảng cách trắc địa trên cạnh lưới từ eo (Dijkstra f64, hoà → chỉ số nhỏ).
//! Đánh số xương GỘP như `xuong_toc::kieu` (xương mới thứ j = `than.khung.so_xuong() + j`), tên `vay_<i>_<k>`.

use crate::bam_truot::kiem_luoi;
use crate::da_vay::da_vay;
use crate::ke_tam::{ds_canh, vong_bien};
use crate::kieu::{KetQuaToc, Manh, ThanMac, Vec3};
use crate::va_cham_chan::vien_nang_chan;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use crate::goc_chuoi::{goc_dui, tam_chuoi, tam_gan_nhat};
use std::f32::consts::TAU;
use xuong_kieu::kieu::TenVrm;
use xuong_toc::dung_chuoi::dung_chuoi;
use crate::day_dinh_vay::DayDinhVay;
use xuong_toc::kieu::{CumToc, MoPhongToc, ThamSoLoXoToc};
use xuong_toc::va_cham_toc::{diem_nghi, gan_lo_xo, gioi_han_r_cham};

/// Dựng xương lò xo cho mảnh rộng `m`. `KetQuaToc::da` = da của `m` (số đỉnh = `m.dinh.len()`).
/// Đầu vào hỏng → panic kèm lý do (xem `thu_vay_thanh_lo_xo`).
pub fn vay_thanh_lo_xo(m: &Manh, than: &ThanMac, so_chuoi: u32, so_dot: u32, lo_xo: &ThamSoLoXoToc) -> KetQuaToc {
    thu_vay_thanh_lo_xo(m, than, so_chuoi, so_dot, lo_xo).unwrap_or_else(|e| panic!("vay_thanh_lo_xo: {e}"))
}

/// Như `vay_thanh_lo_xo`; lỗi: lưới hỏng, không có vòng biên, khung thiếu Hips, so_chuoi/so_dot = 0.
pub fn thu_vay_thanh_lo_xo(
    m: &Manh,
    than: &ThanMac,
    so_chuoi: u32,
    so_dot: u32,
    lo_xo: &ThamSoLoXoToc,
) -> Result<KetQuaToc, String> {
    kiem_luoi("mảnh", &m.dinh, &m.tam)?;
    if so_chuoi == 0 || so_dot == 0 {
        return Err(format!("so_chuoi = {so_chuoi}, so_dot = {so_dot} phải ≥ 1"));
    }
    let hong = than.khung.vrm_xuong(TenVrm::Hips).ok_or("khung thân thiếu Hips")?;
    let tb_y = |v: &Vec<u32>| v.iter().map(|&i| m.dinh[i as usize].y as f64).sum::<f64>() / v.len() as f64;
    let eo = vong_bien(&m.tam)
        .into_iter()
        .filter(|v| v.len() >= 3)
        .max_by(|a, b| tb_y(a).total_cmp(&tb_y(b)))
        .ok_or_else(|| format!("mảnh {}: không có vòng biên (eo)", m.ten))?;
    let tam = eo.iter().fold(Vec3::ZERO, |s, &i| s + m.dinh[i as usize]) / eo.len() as f32;
    let do_sau = trac_dia(m.dinh.len(), &m.tam, &m.dinh, &eo);
    let goc: Vec<f32> = m.dinh.iter().map(|p| (p.x - tam.x).atan2(p.z - tam.z)).collect();
    let n = so_chuoi as usize;
    let tam_c = tam_chuoi(n, &goc_dui(than, &m.dinh, tam));
    let mut cum = vec![CumToc::default(); n];
    let mut la_eo = vec![false; m.dinh.len()];
    eo.iter().for_each(|&i| la_eo[i as usize] = true);
    for (i, &t) in goc.iter().enumerate() {
        let c = &mut cum[tam_gan_nhat(&tam_c, t)];
        c.dinh.push(i as u32);
        if la_eo[i] {
            c.chan.push(i as u32);
        }
        if do_sau[i].is_finite() {
            c.do_sau_max = c.do_sau_max.max(do_sau[i]);
        }
    }
    let so_xuong_than = than.khung.so_xuong();
    let (mut xuong_moi, chuoi) = dung_chuoi(&m.dinh, &do_sau, &cum, so_dot, hong, so_xuong_than);
    let khac_rong: Vec<usize> = (0..n).filter(|&s| !cum[s].dinh.is_empty()).collect();
    for (j, xs) in chuoi.iter().enumerate() {
        for (k, &b) in xs.iter().enumerate() {
            xuong_moi[b - so_xuong_than].ten = format!("vay_{}_{k}", khac_rong[j]);
        }
    }
    let goc_chuoi: Vec<f32> = khac_rong.iter().map(|&s| tam_c[s]).collect();
    let d_max: Vec<f32> = khac_rong.iter().map(|&s| cum[s].do_sau_max).collect();
    let da = da_vay(&goc, &do_sau, &goc_chuoi, &d_max, &chuoi, hong);
    let va_cham = vien_nang_chan(than);
    let nhom: Vec<u32> = if va_cham.hinh.is_empty() { Vec::new() } else { vec![0] };
    let mut lx = gan_lo_xo(&chuoi, lo_xo, &nhom);
    for c in &mut lx {
        for k in &mut c.khop {
            let x = &xuong_moi[k.xuong - so_xuong_than];
            let duoi = x.nghi.transform_point3(Vec3::Y * x.dai) - tam;
            let rho = (duoi.x * duoi.x + duoi.z * duoi.z).sqrt();
            k.r_cham = k.r_cham.max(HE_SO_R_CHAM * TAU * rho / n as f32);
        }
    }
    // Lúc nghỉ không cầu chạm nào được chạm collider chân: váy nghỉ giữ đúng dáng (chỉ còn võng do lò xo).
    let mt: Vec<xuong_kieu::kieu::Mat4> = than.khung.xuong.iter().map(|x| x.nghi).collect();
    gioi_han_r_cham(&mut lx, &diem_nghi(&xuong_moi, &chuoi, so_xuong_than), &va_cham, &mt, HO_NGHI);
    Ok(KetQuaToc { xuong_moi, da, chuoi: lx, va_cham })
}

/// Đường sản phẩm mỗi khung: gắn da váy theo trạng thái lò xo `mp` (đỉnh nghỉ `dinh_nghi`, da `kq.da`) RỒI
/// đẩy đỉnh ra khỏi viên nang chân (`DayDinhVay`, dựng một lần bằng `DayDinhVay::moi(m, &kq.va_cham, than)`).
pub fn gan_da_vay(mp: &MoPhongToc, dinh_nghi: &[Vec3], kq: &KetQuaToc, day: &DayDinhVay, ra: &mut Vec<Vec3>) {
    mp.gan_da(dinh_nghi, &kq.da, ra);
    day.day(ra, &mp.mt);
}

/// Bán kính chạm của khớp = hệ số × khoảng cách cung giữa hai chuỗi kề tại đuôi khớp (cầu chạm phủ vòng váy
/// → đùi không lọt vào khe giữa hai chuỗi, nơi da nội suy xuyên đùi), RỒI chặn bởi khoảng hở lúc nghỉ tới
/// collider chân trừ `HO_NGHI` (`gioi_han_r_cham`): cầu không chạm chân lúc nghỉ → váy nghỉ không méo.
/// Thay cho phồng collider 5 cm (luật trên thân giả; trên thân A thật làm váy nghỉ lệch 145–320 mm).
/// Đo trên thân A thật, 12/16 chuỗi, 6 tư thế (`tests/vay_than_that.rs`): hệ số 0,6 → ngồi xuyên 11 mm;
/// 0,7–0,8 → 0; 0,9–1,0 → squat xuyên 24–26 mm (cầu lớn đẩy chuỗi trước lệch sang khe). Chọn giữa dải: 0,75.
pub const HE_SO_R_CHAM: f32 = 0.75;
/// Khoảng hở tối thiểu cầu chạm ↔ collider chân lúc nghỉ (m).
pub const HO_NGHI: f32 = 0.003;

/// Khoảng cách trắc địa trên cạnh lưới từ tập nguồn `nguon` (Dijkstra, f64; không tới được → ∞).
pub fn trac_dia(so_dinh: usize, tam: &[[u32; 3]], dinh: &[Vec3], nguon: &[u32]) -> Vec<f32> {
    let canh = ds_canh(tam);
    let mut con_tro = vec![0usize; so_dinh + 1];
    for &(a, b) in &canh {
        con_tro[a as usize + 1] += 1;
        con_tro[b as usize + 1] += 1;
    }
    for i in 0..so_dinh {
        con_tro[i + 1] += con_tro[i];
    }
    let mut ghi = con_tro.clone();
    let mut ke = vec![0u32; canh.len() * 2];
    for &(a, b) in &canh {
        (ke[ghi[a as usize]], ke[ghi[b as usize]]) = (b, a);
        (ghi[a as usize], ghi[b as usize]) = (ghi[a as usize] + 1, ghi[b as usize] + 1);
    }
    let mut d = vec![f64::INFINITY; so_dinh];
    let mut dong: BinaryHeap<Reverse<(u64, u32)>> = BinaryHeap::new();
    for &s in nguon {
        d[s as usize] = 0.0;
        dong.push(Reverse((0f64.to_bits(), s)));
    }
    while let Some(Reverse((bit, u))) = dong.pop() {
        let du = f64::from_bits(bit);
        if du > d[u as usize] {
            continue;
        }
        for &v in &ke[con_tro[u as usize]..con_tro[u as usize + 1]] {
            let nd = du + (dinh[u as usize] - dinh[v as usize]).as_dvec3().length();
            if nd < d[v as usize] {
                d[v as usize] = nd;
                dong.push(Reverse((nd.to_bits(), v)));
            }
        }
    }
    d.iter().map(|&x| x as f32).collect()
}
