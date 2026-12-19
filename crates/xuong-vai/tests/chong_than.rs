//! ĐO THÂN TỰ CHỒNG dưới mảnh RỘNG (VAI-3.6 vòng 7, `#[ignore]`, chỉ in số cho điều phối quyết). 3 bộ chuẩn qua
//! `nap_kho`, mọi mảnh Rong, tư thế ngồi xổm + ngồi (tên tư thế chứa "squat" / "ngoi"). Cách đo:
//! 1. Bám mỗi đỉnh hiển thị NGHỈ vào điểm gần nhất trên thân nghỉ (`KcLuoi::diem_gan`: tam giác + toạ độ trọng tâm)
//!    và độ cao có dấu h = kc nghỉ. "Vải theo da" ở tư thế = điểm trọng tâm trên tam giác đã LBS + h·pháp tuyến nó.
//! 2. Tam giác thân "dưới vải" = tam giác có ít nhất một đỉnh vải bám vào. Ở tư thế, tam giác đó "bị phủ" khi trọng
//!    tâm của nó nằm TRONG hợp thân sâu > 1 mm (`KcHop`, kc < −1 mm) — tức phần thân khác (đùi) đè lên. In số tam
//!    giác, diện tích nghỉ (cm²) và độ sâu max (mm).
//! 3. Cạnh vải bắt buộc giãn: vải theo da rồi đưa ra MẶT NGOÀI CÙNG của hợp (`day_dep::thoat`, lặp theo pháp tuyến,
//!    khe 2 mm) — đếm cạnh (l0 > 0) dài hơn 1,05·l0, và riêng số cạnh đó mà KHÔNG giãn khi chưa đưa ra (= giãn do
//!    tự chồng, không do da tự giãn). Đây là số đo theo một phép đặt vải cụ thể (vải bám da), KHÔNG phải cận dưới
//!    chặt: vải tự do có thể trượt; dùng để thấy cỡ mâu thuẫn.
//! Chạy: `cargo test --release --offline -p xuong-vai --test chong_than -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::ThanThat;
use chung_that::buoc::than_cuoi;
use chung_that::kho::KhoThat;
use chung_vua::mac;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::day_dep::thoat;
use xuong_vai::kieu::{LoaiManh, Manh, TruongKc, Vec3};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

/// Toạ độ trọng tâm của q trong tam giác (a, b, c).
fn bary(q: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (v0, v1, v2) = (b - a, c - a, q - a);
    let (d00, d01, d11, d20, d21) = (v0.dot(v0), v0.dot(v1), v1.dot(v1), v2.dot(v0), v2.dot(v1));
    let mau = d00 * d11 - d01 * d01;
    if !(mau.abs() > 0.0) {
        return Vec3::new(1.0, 0.0, 0.0);
    }
    let (v, w) = ((d11 * d20 - d01 * d21) / mau, (d00 * d21 - d01 * d20) / mau);
    Vec3::new(1.0 - v - w, v, w)
}

/// Số cạnh (l0 > 0) của `m` giãn > 5 % theo vị trí `x`; trả (cờ mỗi cạnh, số đếm).
fn canh_gian(m: &Manh, x: &[Vec3]) -> (Vec<bool>, usize) {
    let mut co = Vec::new();
    for t in &m.tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = m.dinh[a].distance(m.dinh[b]);
            if l0 > 0.0 {
                co.push(x[a].distance(x[b]) > 1.05 * l0);
            }
        }
    }
    let n = co.iter().filter(|&&b| b).count();
    (co, n)
}

fn do_manh(t: &ThanThat, m: &Manh) {
    let nv = &t.nv;
    let kl = KcLuoi::moi(&nv.dinh, &nv.tam);
    // (tam giác, trọng tâm, h) mỗi đỉnh vải.
    let bam: Vec<(usize, Vec3, f32)> = m.dinh.iter().map(|&p| {
        let (q, ti) = kl.diem_gan(p);
        let [a, b, c] = nv.tam[ti as usize].map(|i| nv.dinh[i as usize]);
        (ti as usize, bary(q, a, b, c), kl.kc(p).0)
    }).collect();
    let mut duoi = vec![false; nv.tam.len()];
    bam.iter().for_each(|b| duoi[b.0] = true);
    for (ten, den) in t.tu_the.iter().filter(|(n, _)| n.contains("squat") || n.contains("ngoi")) {
        let fin = than_cuoi(t, den);
        let kc = KcHop::moi(&fin, &nv.tam, 1e-6);
        let (mut so, mut dt, mut sau) = (0usize, 0.0f64, 0.0f32);
        for (ti, tr) in nv.tam.iter().enumerate().filter(|(ti, _)| duoi[*ti]) {
            let [a, b, c] = tr.map(|i| fin[i as usize]);
            let d = kc.kc((a + b + c) / 3.0).0;
            if d < -1e-3 {
                let [a0, b0, c0] = tr.map(|i| nv.dinh[i as usize]);
                (so, dt, sau) = (so + 1, dt + 0.5 * (b0 - a0).cross(c0 - a0).length() as f64, sau.max(-d));
            }
        }
        let theo_da: Vec<Vec3> = bam.iter().map(|&(ti, w, h)| {
            let [a, b, c] = nv.tam[ti].map(|i| fin[i as usize]);
            let n = (b - a).cross(c - a).normalize_or_zero();
            w.x * a + w.y * b + w.z * c + h * n
        }).collect();
        let ra: Vec<Vec3> = theo_da.iter().map(|&p| thoat(&kc, p)).collect();
        let (c0, n0) = canh_gian(m, &theo_da);
        let (c1, n1) = canh_gian(m, &ra);
        let do_chong = c1.iter().zip(&c0).filter(|(a, b)| **a && !**b).count();
        let xuyen = theo_da.iter().filter(|p| kc.kc(**p).0 < 0.0).count();
        println!("CHONG {} | {ten}: tam giác thân dưới vải {} , bị phủ {so} ({:.1} cm², sâu max {:.1} mm) | vải theo da: {xuyen}/{} đỉnh trong hợp thân, cạnh > 1,05·l0 {n0}/{} | sau đưa ra mặt ngoài: {n1} cạnh (do tự chồng {do_chong})",
            m.ten, duoi.iter().filter(|&&b| b).count(), dt * 1e4, sau * 1e3, m.dinh.len(), c0.len());
    }
}

#[test]
#[ignore = "đo thân tự chồng dưới mảnh rộng: --release --test chong_than -- --ignored --nocapture"]
fn chong_than() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    for bo in kho.ten().into_iter().filter(|b| ["vay_xanh_mu", "do_chien", "bo_cong_so"].contains(&b.as_str())) {
        let (mut b, cao) = kho.nap(&bo).expect("nạp");
        phan_loai_bo(&mut b, &than, &t.kc, &[]);
        let (moi, _) = vua_dang_do(&b, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        for m in moi.manh.iter().filter(|m| m.loai == LoaiManh::Rong) {
            do_manh(&t, m);
        }
    }
}
