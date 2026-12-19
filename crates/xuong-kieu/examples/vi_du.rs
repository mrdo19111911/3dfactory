//! Ví dụ dùng lõi kiểu từ đầu tới cuối trên người giả: dựng nhân vật → chuyển động → hoạt ảnh → lấy mẫu
//! theo giây → LBS → pháp tuyến; kèm trục bản lề khuỷu theo luật mới.
//!
//! Chạy: `cargo run -p xuong-kieu --example vi_du`

use xuong_kieu::kieu::*;

fn main() {
    // 1. Nhân vật giả (ống 12 × 25 đỉnh, 4 xương) + chuyển động gập khuỷu 0 → 90° → 0.
    let nv = gia::nhan_vat_gia(12, 25);
    nv.kiem().expect("nhân vật giả phải hợp lệ");
    let cd = gia::chuyen_dong_gia(&nv, 31);
    cd.kiem(&nv.khung).expect("chuyển động giả phải hợp lệ");
    println!("nhân vật '{}': {} đỉnh, {} tam giác, {} xương", nv.ten, nv.dinh.len(), nv.tam.len(), nv.khung.so_xuong());

    // 2. Trục bản lề khuỷu: luật mới với hướng tới = trước (+Z glTF), và góc cần xoay để gập đúng 60°.
    let khuyu = nv.khung.vi_tri("cang_tay").expect("có xương cang_tay");
    let (truc, gap_san) = truc_ban_le_toi(&nv.khung, khuyu, Some(Vec3::Z));
    let th = goc_quay_toi(&nv.khung, khuyu, truc, 60f32.to_radians());
    println!("trục khuỷu {truc:.3}, gập sẵn {:.2}°, xoay {:.2}° để gập 60°", gap_san.to_degrees(), th.to_degrees());

    // 3. Đổi sang hoạt ảnh tuyệt đối kiểu glTF rồi phát theo giây, không cấp phát mỗi khung.
    let ha = sang_hoat_anh(&nv, &cd);
    let nghi = nghi_cuc_bo(&nv.khung);
    let (mut tt, mut tam, mut dinh, mut phap) = (TuThe::default(), BoNhoLbs::default(), Vec::new(), Vec::new());
    for buoc in 0..=4 {
        let giay = buoc as f32 * ha.dai_giay() / 8.0;
        lay_mau_nghi(&nghi, nv.hinh.len(), &ha, giay, &mut tt);
        lbs_vao(&nv, &tt, &mut tam, &mut dinh);
        phap_tuyen(&dinh, &nv.tam, &mut phap);
        let goc = goc_gap(&nv.khung, &tam.the_gioi, khuyu).to_degrees();
        let dau_ong = dinh[dinh.len() - 1];
        println!("t = {giay:.3} s: khuỷu {goc:6.2}°, nút gạt {:.2}, đỉnh cuối {dau_ong:.3}", tt.hinh[0]);
    }

    // 4. Kề đỉnh + băm để so nhanh hai lưới.
    let (con_tro, ke) = ke_dinh(&nv.tam, nv.dinh.len());
    let phang: Vec<f32> = dinh.iter().flat_map(|v| v.to_array()).collect();
    println!("đỉnh 0 có {} đỉnh kề ({} cạnh nửa); băm lưới cuối {:016x}", con_tro[1], ke.len(), bam_f32(&phang));
}
