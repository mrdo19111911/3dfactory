//! TOC-1.5 trên thân A THẬT (antonia_e qua `xuong-nguon`, tư thế nghỉ, hệ glTF): mỗi xương trong 14 xương
//! chính, hợp các hình suy được bao ≥ 90 % đỉnh của xương trong r + 5 mm và không lồi ra ngoài da > 10 mm.
//! Không có file nguồn (máy khác) → in lý do và bỏ qua êm. CHỈ đọc dữ liệu thân.
//!
//! "Ngoài da" đo bằng `KcHop` (hàn + vá khe mắt + hợp các khối). `KcLuoi` trên cả lưới (in kèm để đối chiếu)
//! sai dấu ở trong đầu vì nhãn cầu/tròng là khối kín lồng trong hốc mắt: điểm trong đầu gần mặt sau nhãn
//! cầu bị tính "ngoài". Test kiểm chéo: các điểm mặt hình mà `KcLuoi` cả lưới báo lồi > 10 mm đều có số
//! cuộn (winding number, vét cạn f64, không phụ thuộc pháp tuyến/lỗ) > 0.5, tức nằm TRONG thân.

mod do_suy;

use std::path::Path;
use std::time::Instant;
use xuong_kieu::kieu::{NhanVat, TuyChonDung};
use xuong_va_cham::kieu::*;
use xuong_va_cham::suy_luoi::suy_tu_luoi;
use xuong_va_cham::the_gioi::ra_the_gioi;

const CAN: [&str; 14] = [
    "hips", "spine", "chest", "upperChest", "neck", "head", "leftShoulder", "leftUpperArm", "leftLowerArm",
    "leftUpperLeg", "leftLowerLeg", "leftFoot", "rightUpperArm", "rightUpperLeg",
];

/// Nạp antonia_e (gốc dự án = CARGO_MANIFEST_DIR/../../..); None khi thiếu file hoặc lỗi đọc.
fn nap() -> Option<NhanVat> {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let p = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    if !p.exists() {
        println!("bỏ qua: không có {}", p.display());
        return None;
    }
    let nv = match xuong_nguon::doc_ncm::nap(&p) {
        Ok(nv) => nv,
        Err(e) => {
            println!("bỏ qua: đọc {} lỗi {e}", p.display());
            return None;
        }
    };
    match xuong_nguon::dung::tu_newcharmorph(&nv, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()) {
        Ok(kq) => Some(kq.nv),
        Err(e) => {
            println!("bỏ qua: dựng lỗi {e}");
            None
        }
    }
}

/// Số cuộn tổng quát (Jacobson 2013) của lưới tại `p`, vét cạn f64: ~1 trong, ~0 ngoài, ~2 trong khối lồng.
fn so_cuon(p: Vec3, dinh: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    let f = |v: Vec3| [(v.x - p.x) as f64, (v.y - p.y) as f64, (v.z - p.z) as f64];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut s = 0.0;
    for t in tam {
        let [a, b, c] = t.map(|i| f(dinh[i as usize]));
        let (la, lb, lc) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
        let x = [b[1] * c[2] - b[2] * c[1], b[2] * c[0] - b[0] * c[2], b[0] * c[1] - b[1] * c[0]];
        s += 2.0 * dot(a, x).atan2(la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb);
    }
    s / (4.0 * std::f64::consts::PI)
}

#[test]
fn than_a_bao_va_loi() {
    let Some(nv) = nap() else { return };
    let Some(da) = nv.da.as_ref() else { panic!("antonia_e phải có da") };
    let mt: Vec<Mat4> = nv.khung.xuong.iter().map(|x| x.nghi).collect();
    println!("thân A: {} đỉnh, {} tam giác, {} xương", nv.dinh.len(), nv.tam.len(), nv.khung.so_xuong());
    let t0 = Instant::now();
    let bo = suy_tu_luoi(&nv.khung, &mt, &nv.dinh, &nv.tam, da, &CAN);
    println!("suy {} hình / {} xương trong {:.2} s", bo.hinh.len(), bo.nhom.len(), t0.elapsed().as_secs_f64());
    let bang = do_suy::do_bo(&bo, &nv.khung, &mt, &nv.dinh, &nv.tam, da);
    assert_eq!(bang.len(), CAN.len(), "phải suy được đủ 14 xương");
    for (ten, so, bao, loi, _) in &bang {
        assert!(*bao >= 0.90, "{ten}: bao {bao}");
        assert!(*loi <= 0.010, "{ten}: lồi {loi}");
        assert!(*so <= 24, "{ten}: {so} hình");
    }
    kiem_cheo_so_cuon(&bo, &mt, &nv);
    let bo2 = suy_tu_luoi(&nv.khung, &mt, &nv.dinh, &nv.tam, da, &CAN);
    assert_eq!(format!("{bo:?}"), format!("{bo2:?}"), "lặp lại từng bit");
}

/// Điểm mặt hình mà `KcLuoi` cả lưới báo > 10 mm: lấy đều ≤ 48 điểm, số cuộn vét cạn phải > 0.5 (trong thân).
fn kiem_cheo_so_cuon(bo: &BoVaCham, mt: &[Mat4], nv: &NhanVat) {
    let kc1 = KcLuoi::moi(&nv.dinh, &nv.tam);
    let tg = ra_the_gioi(bo, mt);
    let mut nghi: Vec<(f32, Vec3)> =
        tg.hinh.iter().flat_map(do_suy::mau_mat).map(|p| (kc1.kc(p).0, p)).filter(|x| x.0 > 0.010).collect();
    nghi.sort_by(|a, b| b.0.total_cmp(&a.0));
    let buoc = nghi.len().div_ceil(48).max(1);
    let mut min_cuon = f64::INFINITY;
    for &(_, p) in nghi.iter().step_by(buoc) {
        min_cuon = min_cuon.min(so_cuon(p, &nv.dinh, &nv.tam));
    }
    println!("KcLuoi cả lưới báo lồi > 10 mm ở {} điểm mẫu; số cuộn nhỏ nhất trên {} điểm kiểm = {min_cuon:.3}", nghi.len(), nghi.len().div_ceil(buoc));
    assert!(nghi.is_empty() || min_cuon > 0.5, "có điểm thật sự ngoài da: số cuộn {min_cuon}");
}
