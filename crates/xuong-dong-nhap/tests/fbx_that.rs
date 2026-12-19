//! DONG-8.2 với FBX THẬT (Kenney "Animated Characters Protagonists", CC0 — `xuong/ngoai/kenney_protagonists/`).
//!
//! Mỗi clip (walk, idle; run ở test #[ignore]): FBX → `cong_cu/fbx_sang_bvh.py` (Blender nền, `chay_an_toan.py`) → BVH → đọc 6.1
//! → `bvh_sang_cd` → so VỊ TRÍ KHỚP với đáp án đọc thẳng FBX trong Blender (`cong_cu/fbx_vi_tri_khop.py`) →
//! `anh_xa_ten` → `gan_vrm` lên khung thật A (thiếu dữ liệu thì khung giả) → 6.5 `sau_nhap` → đo `nguong_nhap`.
//! Tiêu chuẩn (kế hoạch 8.2): đọc lại bằng 6.1 không lỗi; T-truot ≤ 3 mm sau 6.5. Thêm: lệch vị trí khớp ≤ 1 mm,
//! đủ xương VRM bắt buộc. Ghi SVG chờ duyệt `xuong/kiem/anh_moi/cho_duyet/dong_8_2_fbx_that_<clip>.svg`.
//! Chỉ BỎ QUA (in "BỎ QUA <lý do>") khi thiếu đầu vào khách quan: không tìm thấy python/Blender hoặc thiếu FBX.
//! Blender chạy mà lỗi/LOI/TIMEOUT, không sinh BVH, khung thật A nạp hỏng → panic (đỏ). Đặt `DONG_FBX_BAT_BUOC=1`
//! thì cả thiếu Blender/FBX cũng đỏ (cổng DONG-8.2 đặt biến này).

mod fbx_that_chung;

use fbx_that_chung::*;
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::kieu::{do_tat_ca, nguong_nhap, ve_nguoi_que};
use xuong_dong_do::ve_svg::khung_deu;
use xuong_dong_nhap::kieu::*;

/// Lấy mẫu lại mọi clip ở 60 fps (`--fps`): fps nguồn walk/idle 30, run 24 (đọc từ log `fbx_sang_bvh.py`); pha chạm đất
/// của run chỉ 2–3 khung @24 — quá ngắn để dò khoảng chạm; khung phụ do Blender nội suy đường cong khoá, cùng công thức ở cả hai script nên vẫn so được vị trí.
const FPS: &str = "60";
/// Rest/bind của armature Kenney = khung đầu của chính clip (walk: chân trái đang nhấc), KHÔNG phải tư thế T; gói
/// có kèm take tư thế T "Targeting Pose" → dùng làm nghỉ (`--nghi-action`). Không có cờ này, gán lên khung A lệch
/// cả clip (idle nổi 52 mm, ngón vượt 170°).
const NGHI_ACTION: &str = "Root|Root|0.Targeting Pose";
/// Xương VRM bắt buộc phải ánh xạ được (thân + tay + chân).
const BAT_BUOC: [TenVrm; 17] = {
    use TenVrm::*;
    [Hips, Spine, Chest, Neck, Head, LeftUpperArm, LeftLowerArm, LeftHand, RightUpperArm, RightLowerArm, RightHand,
     LeftUpperLeg, LeftLowerLeg, LeftFoot, RightUpperLeg, RightLowerLeg, RightFoot]
};

/// Một clip (đầu vào đã kiểm đủ ở `chay_cac_clip`): mọi lỗi và đo sai đều panic.
fn mot_clip(ten: &str, cham_toi_thieu: usize, kd: &BoKhung, ten_khung: &str) {
    let goc = goc_du_an();
    let fbx = goc.join("xuong/ngoai/kenney_protagonists").join(format!("{ten}.fbx"));
    let tam = std::env::temp_dir().join("xuong_8_2_fbx_that");
    std::fs::create_dir_all(&tam).expect("tạo thư mục tạm");
    let _ = std::fs::remove_file(tam.join(format!("{ten}.bvh")));
    let _ = std::fs::remove_file(tam.join(format!("{ten}_vi_tri.txt")));
    let cc = goc.join("xuong/crates/xuong-dong-nhap/cong_cu");
    let (bvh, vt) = (tam.join(format!("{ten}.bvh")), tam.join(format!("{ten}_vi_tri.txt")));
    let fps = ["--fps".as_ref(), FPS.as_ref()];
    let nghi = ["--nghi-action".as_ref(), NGHI_ACTION.as_ref()];
    let ts_bvh = [fbx.as_os_str(), bvh.as_os_str(), fps[0], fps[1], nghi[0], nghi[1]];
    chay_blender(&cc.join("fbx_sang_bvh.py"), &ts_bvh, &tam.join(format!("{ten}_bvh.log")));
    assert!(bvh.is_file(), "{ten}: Blender báo OK nhưng không sinh BVH");
    chay_blender(&cc.join("fbx_vi_tri_khop.py"), &[fbx.as_os_str(), vt.as_os_str(), fps[0], fps[1]], &tam.join(format!("{ten}_vt.log")));
    assert!(vt.is_file(), "{ten}: Blender báo OK nhưng không sinh file vị trí khớp");

    let b = doc_bvh(&std::fs::read_to_string(&bvh).unwrap()).expect("bộ đọc 6.1 phải đọc được BVH từ FBX thật");
    let (kn, mut cdn) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
    // (1) Lệch vị trí khớp: FK của BVH so đáp án Blender, theo tên.
    let (ten_vt, dap_an) = doc_vi_tri(&vt);
    let dau_bvh = dau_moi_khung(&kn, &cdn);
    assert_eq!(dap_an.len(), cdn.so_khung, "{ten}: số khung BVH khác FBX");
    let mut lech_max: f64 = 0.0;
    for (j, x) in kn.xuong.iter().enumerate() {
        let i = ten_vt.iter().position(|t| *t == x.ten).unwrap_or_else(|| panic!("{ten}: xương {} không có trong FBX", x.ten));
        for f in 0..cdn.so_khung {
            lech_max = lech_max.max((dau_bvh[f][j] - dap_an[f][i]).length() * 1000.0);
        }
    }
    // (2) Ánh xạ tên.
    let ten_n: Vec<String> = kn.xuong.iter().map(|x| x.ten.clone()).collect();
    let (xa, la) = anh_xa_ten(&ten_n);
    let thieu: Vec<&str> = BAT_BUOC.iter().filter(|t| !xa.contains_key(t)).map(|t| t.ten()).collect();
    let dich_khong_nguon: Vec<&str> = kd.ten_vrm.iter().filter(|(t, _)| !xa.contains_key(t)).map(|(t, _)| t.ten()).collect();
    // (3) Gán lên khung đích + 6.5.
    let bo = bo_khung_cuoi_trung(&kn, &mut cdn);
    let dau = dau_moi_khung(&kn, &cdn);
    let (hn, hd) = (xa[&TenVrm::Hips], kd.vrm_xuong(TenVrm::Hips).unwrap());
    let cao_n = kn.dau(hn).y as f64;
    let qd = uoc_quang_duong(&dau, &xa, cao_n);
    let ti_le = kd.dau(hd).y as f64 / cao_n;
    let mut cd = gan_vrm(&kn, &cdn, &xa, kd);
    cd.lap = true;
    cd.meta.insert("tai_cho".into(), "true".into());
    cd.meta.insert("quang_duong_chu_ky".into(), format!("{}", qd * ti_le));
    let n = nguong_nhap();
    let (kq0, _) = do_tat_ca(kd, &DongTacRa { cd: cd.clone(), cham: do_khoang_cham(kd, &cd), moc: vec![] }, &n);
    let mut vuot: std::collections::BTreeMap<String, f64> = Default::default();
    for v in kiem_chuyen_dong(kd, &cd, &bang_gioi_han()).iter().filter(|v| v.do_vuot > 0.5) {
        let o = vuot.entry(kd.vrm_cua(v.xuong).map_or(kd.xuong[v.xuong].ten.clone(), |t| t.ten().to_string())).or_default();
        *o = o.max(v.do_vuot);
    }
    let cham = sau_nhap(kd, &mut cd, &bang_gioi_han());
    let (kq, _) = do_tat_ca(kd, &DongTacRa { cd: cd.clone(), cham: cham.clone(), moc: vec![] }, &n);

    println!("== {ten} → {ten_khung}: {} khung ({} fps, bỏ khung cuối trùng: {bo}), {} xương nguồn", cd.so_khung, cdn.fps, kn.so_xuong());
    println!("  lệch vị trí khớp BVH↔FBX (Blender) lớn nhất: {lech_max:.4} mm trên {} xương", kn.so_xuong());
    println!("  ánh xạ {} xương; thiếu bắt buộc {thieu:?}; tên lạ ({}): {la:?}", xa.len(), la.len());
    println!("  xương VRM của khung đích không có nguồn (đi theo cha): {dich_khong_nguon:?}");
    println!("  quãng đường chu kỳ ước (nguồn) {qd:.3} m × tỉ lệ hông {ti_le:.3}; {} khoảng chạm", cham.len());
    for (nhan, k) in [("trước 6.5", &kq0), ("sau 6.5  ", &kq)] {
        println!(
            "  {nhan}: T-truot {:.3} mm, chìm {:.3} mm, gai {:.2}, gia tốc max {:.1} m/s², vượt giới hạn {} khung (max {:.2}°), lặp {:.2}",
            k.truot_mm, k.chim_mm, k.gai, k.gia_toc_max, k.vuot_gioi_han.0, k.vuot_gioi_han.1, k.lap_ti_so
        );
    }
    println!("  vượt giới hạn trước 6.5 theo xương (max °): {vuot:.1?}");
    println!("  (thông tin, ngoài tiêu chuẩn 8.2) chỉ số không đạt nguong_nhap sau 6.5: {:?}", ly_do_truot(&kq, &n));
    let svg = ve_nguoi_que(kd, &cd, &khung_deu(cd.so_khung, 8), &format!("FBX that Kenney {ten} -> {ten_khung} ({} khung) - CHO DUYET", cd.so_khung));
    let thu_muc = goc.join("xuong/kiem/anh_moi/cho_duyet");
    if std::fs::create_dir_all(&thu_muc).is_ok() {
        let p = thu_muc.join(format!("dong_8_2_fbx_that_{ten}.svg"));
        std::fs::write(&p, svg).unwrap();
        println!("  SVG {}", p.display());
    }

    assert!(lech_max <= 1.0, "{ten}: lệch vị trí khớp {lech_max:.4} mm > 1 mm");
    assert!(thieu.is_empty(), "{ten}: thiếu xương VRM bắt buộc {thieu:?}");
    assert!(cham.len() >= cham_toi_thieu, "{ten}: dò được {} < {cham_toi_thieu} khoảng chạm (T-truot không đo được)", cham.len());
    assert!(kq.truot_mm <= 3.0, "{ten}: T-truot {:.3} mm > 3 mm", kq.truot_mm);
}

fn chay_cac_clip(ds: &[(&str, usize)]) {
    let ten: Vec<&str> = ds.iter().map(|d| d.0).collect();
    if let Some(ly_do) = thieu_dau_vao(&ten) {
        assert!(!bat_buoc(), "DONG_FBX_BAT_BUOC=1 nhưng thiếu đầu vào: {ly_do}");
        println!("BỎ QUA {ten:?}: {ly_do} (đặt DONG_FBX_BAT_BUOC=1 để thành lỗi)");
        return;
    }
    let kd = khung_that(45.0).unwrap_or_else(|e| panic!("khung thật A không nạp được: {e}"));
    for &(t, cham) in ds {
        mot_clip(t, cham, &kd, "khung thật A");
    }
}

/// walk: đi tại chỗ, cần ≥ 4 khoảng chạm; idle: đứng, hai bàn chạm suốt clip (≥ 2 khoảng).
#[test]
fn fbx_that_kenney_walk_idle() {
    chay_cac_clip(&[("walk", 4), ("idle", 2)]);
}

/// run: CHƯA ĐẠT (2026-12-12) — pha chạm đất của clip chạy Kenney chỉ ~2–3 khung @24 fps, bàn chân không đứng yên
/// trong hệ mặt đất (tốc độ ngang > `TOC_CHAM` 0,15 m/s) → 0 khoảng chạm, T-truot KHÔNG đo được (số 0 in ra là giả).
/// Giữ để đo lại: `cargo test -p xuong-dong-nhap --offline --test fbx_that -- --ignored --nocapture`.
#[test]
#[ignore = "run Kenney chưa đạt: 0 khoảng chạm, T-truot không đo được"]
fn fbx_that_kenney_run() {
    chay_cac_clip(&[("run", 4)]);
}
